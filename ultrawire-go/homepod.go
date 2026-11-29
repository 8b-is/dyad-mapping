package ultrawire

import (
	"bytes"
	"context"
	"encoding/binary"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"time"
)

const (
	HomePodDeviceName  = "Living Room"
	HomePodModel       = "AudioAccessory5,1"
	HomePodDefaultHost = "172.16.47.31"
	HomePodLocalHost   = "Living-Room.local"
	HomePodMAC         = "DA:0E:08:0E:9E:0A"
	HomePodAirPlayPort = 7000
	HomePodHAPPort     = 60163
	DefaultFFmpegBin   = "/Users/peterlodri/.hermes/tools/ffmpeg-9.0.1-darwin-arm64/ffmpeg"
	EnvEarLogRelPath   = ".ultramesh-mem/environment-ear.jsonl"

	ListenerModeSentinel    = "sentinel"
	ListenerModeInteractive = "interactive"
	ListenerModeFocusSilent = "focus_silent"
)

var (
	reFocusTrigger     = regexp.MustCompile(`(?i)\b(mahakala|nsdr|meditation|meditáció|focus mode|quiet mode|silent mode)\b`)
	reSentinelTrigger  = regexp.MustCompile(`(?i)\b(sentinel mode|listen mode)\b`)
	reInteractiveTrig  = regexp.MustCompile(`(?i)\b(interactive mode|wake up dyad)\b`)
	reWakePrefix       = regexp.MustCompile(`(?i)^(?:hey\s+)?(?:dyad|agy|riva|homepod)\b[\s,:;-]*(.+)$`)
	reGroupLoopPrefix  = regexp.MustCompile(`(?i)^(?:group\s*loop|grouploop)\b[\s,:;-]*(.+)$`)
	reNonAlnumNoise    = regexp.MustCompile(`[^a-zA-Z0-9áéíóöőúüűÁÉÍÓÖŐÚÜŰ]+`)
)

// HomePodLiveSnapshot holds network, AirPlay, media, and ambient-ear state.
type HomePodLiveSnapshot struct {
	OK              bool              `json:"ok"`
	Device          string            `json:"device"`
	Model           string            `json:"model"`
	Host            string            `json:"host"`
	MAC             string            `json:"mac"`
	AirPlayPort7000 bool              `json:"airplay_port_7000"`
	HAPSensor60163  bool              `json:"hap_sensor_60163"`
	Selected        bool              `json:"selected"`
	Volume          int               `json:"volume"`
	PlaybackState   string            `json:"playback_state,omitempty"`
	NowPlaying      string            `json:"now_playing,omitempty"`
	Listener        EnvListenerStatus `json:"listener"`
	Seal            string            `json:"seal"`
}

// EnvListenerStatus reports continuous local room listening metrics without floats.
type EnvListenerStatus struct {
	Active          bool   `json:"active"`
	Mode            string `json:"mode"`
	MicDevice       string `json:"mic_device"`
	ChunksProcessed uint64 `json:"chunks_processed"`
	SpeechEvents    uint64 `json:"speech_events"`
	LastMeanAbs     int64  `json:"last_mean_abs"`
	LastPeak        int32  `json:"last_peak"`
	LastTranscript  string `json:"last_transcript"`
	LastEventAt     string `json:"last_event_at"`
}

// HomePodManager coordinates Living Room HomePod mini control and the ambient sentinel.
type HomePodManager struct {
	mu               sync.RWMutex
	host             string
	mac              string
	mode             string
	micDevice        string
	ffmpegBin        string
	listenerActive   bool
	chunksProcessed  uint64
	speechEvents     uint64
	lastMeanAbs      int64
	lastPeak         int32
	lastTranscript   string
	lastEventAt      string
	lastVolume       int
	lastSelected     bool
	speaking         atomic.Bool
	speakCooldownEnd atomic.Int64

	probePortFn   func(host string, port int) bool
	runAtvFn      func(timeout time.Duration, args ...string) (string, error)
	runOsaFn      func(timeout time.Duration, script string) (string, error)
	postWA        func(to, text string) error
}

func NewHomePodManager() *HomePodManager {
	return &HomePodManager{
		host:        HomePodDefaultHost,
		mac:         HomePodMAC,
		mode:        ListenerModeSentinel,
		micDevice:   ":1",
		ffmpegBin:   DefaultFFmpegBin,
		lastVolume:  42,
		probePortFn: defaultProbeTCP,
		runAtvFn:    defaultRunAtvRemote,
		runOsaFn:    defaultRunOsascript,
		postWA:      defaultPostWhatsApp,
	}
}

func defaultProbeTCP(host string, port int) bool {
	addr := fmt.Sprintf("%s:%d", host, port)
	c, err := net.DialTimeout("tcp", addr, 800*time.Millisecond)
	if err != nil {
		if host != HomePodLocalHost {
			c2, err2 := net.DialTimeout("tcp", fmt.Sprintf("%s:%d", HomePodLocalHost, port), 800*time.Millisecond)
			if err2 == nil {
				_ = c2.Close()
				return true
			}
		}
		return false
	}
	_ = c.Close()
	return true
}

func defaultRunAtvRemote(timeout time.Duration, args ...string) (string, error) {
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	base := []string{
		"--with", "srptools==0.2.0",
		"--from", "pyatv",
		"atvremote",
		"-s", HomePodDefaultHost,
		"--id", HomePodMAC,
		"--protocol", "raop",
	}
	full := append(base, args...)
	cmd := exec.CommandContext(ctx, "uvx", full...)
	out, err := cmd.CombinedOutput()
	return strings.TrimSpace(string(out)), err
}

func defaultRunOsascript(timeout time.Duration, script string) (string, error) {
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	cmd := exec.CommandContext(ctx, "osascript", "-e", script)
	out, err := cmd.CombinedOutput()
	return strings.TrimSpace(string(out)), err
}

func defaultPostWhatsApp(to, text string) error {
	payload, _ := json.Marshal(map[string]any{
		"dir":  "out",
		"to":   to,
		"text": text,
	})
	client := &http.Client{Timeout: 8 * time.Second}
	resp, err := client.Post("http://127.0.0.1:8790/agy", "application/json", bytes.NewReader(payload))
	if err != nil {
		return err
	}
	_ = resp.Body.Close()
	if resp.StatusCode >= 300 {
		return fmt.Errorf("wa-stream /agy status %d", resp.StatusCode)
	}
	return nil
}

// ComputePCM16Stats computes integer mean absolute amplitude and peak from s16le bytes.
func ComputePCM16Stats(pcm []byte) (samples int, meanAbs int64, peak int32) {
	samples = len(pcm) / 2
	if samples == 0 {
		return 0, 0, 0
	}
	var sumAbs int64
	for i := 0; i < samples; i++ {
		s := int16(binary.LittleEndian.Uint16(pcm[i*2 : i*2+2]))
		mag := int32(s)
		if mag < 0 {
			mag = -mag
		}
		if mag > peak {
			peak = mag
		}
		sumAbs += int64(mag)
	}
	meanAbs = sumAbs / int64(samples)
	return samples, meanAbs, peak
}

// IsNoiseTranscript filters silence markers and Whisper hallucination phrases.
func IsNoiseTranscript(s string) bool {
	trimmed := strings.TrimSpace(s)
	if trimmed == "" {
		return true
	}
	low := strings.ToLower(trimmed)
	for _, tok := range []string{
		"[blank_audio]",
		"(music)",
		"[music]",
		"(applause)",
		"(wind)",
		"thank you.",
		"thank you",
		"thanks for watching!",
		"thanks for watching.",
		"you",
		"köszönöm.",
		"köszönöm",
	} {
		if low == tok {
			return true
		}
	}
	alnumOnly := reNonAlnumNoise.ReplaceAllString(trimmed, "")
	return len([]rune(alnumOnly)) < 3
}

// ClassifyTranscriptCommand maps transcribed speech to workflow or voice actions.
func ClassifyTranscriptCommand(transcript string) (kind string, arg string) {
	trimmed := strings.TrimSpace(transcript)
	if trimmed == "" {
		return "none", ""
	}
	if reFocusTrigger.MatchString(trimmed) {
		return "mode", ListenerModeFocusSilent
	}
	if reSentinelTrigger.MatchString(trimmed) {
		return "mode", ListenerModeSentinel
	}
	if reInteractiveTrig.MatchString(trimmed) {
		return "mode", ListenerModeInteractive
	}
	if m := reGroupLoopPrefix.FindStringSubmatch(trimmed); len(m) == 2 && strings.TrimSpace(m[1]) != "" {
		return "grouploop", strings.TrimSpace(m[1])
	}
	if m := reWakePrefix.FindStringSubmatch(trimmed); len(m) == 2 && strings.TrimSpace(m[1]) != "" {
		return "voice_prompt", strings.TrimSpace(m[1])
	}
	return "ambient", trimmed
}

// ParseVolumeInteger extracts a clamped 0..100 integer percentage from text (zero float math).
func ParseVolumeInteger(raw string) (int, bool) {
	for _, line := range strings.Split(raw, "\n") {
		trimmed := strings.TrimSpace(line)
		if trimmed == "" || strings.Contains(trimmed, ":") {
			continue
		}
		fields := strings.Fields(trimmed)
		for i := len(fields) - 1; i >= 0; i-- {
			tok := strings.TrimSuffix(fields[i], "%")
			if tok == "" {
				continue
			}
			intPart, fracPart, hasDot := strings.Cut(tok, ".")
			n, err := strconv.Atoi(intPart)
			if err != nil {
				continue
			}
			if hasDot && len(fracPart) > 0 && fracPart[0] >= '5' && fracPart[0] <= '9' {
				n++
			}
			if n < 0 {
				n = 0
			} else if n > 100 {
				n = 100
			}
			return n, true
		}
	}
	return 0, false
}

func parseAtvPlayingSummary(raw string) (state string, nowPlaying string) {
	var title, artist string
	for _, line := range strings.Split(raw, "\n") {
		k, v, ok := strings.Cut(line, ":")
		if !ok {
			continue
		}
		key := strings.ToLower(strings.TrimSpace(k))
		val := strings.TrimSpace(v)
		switch key {
		case "device state":
			state = val
		case "title":
			title = val
		case "artist":
			artist = val
		}
	}
	if title != "" && artist != "" {
		nowPlaying = title + " - " + artist
	} else if title != "" {
		nowPlaying = title
	}
	return state, nowPlaying
}

// WrapPCM16AsWAV encodes mono 24kHz PCM16 bytes into a canonical RIFF WAV container.
func WrapPCM16AsWAV(pcm []byte, sampleRate int) []byte {
	if sampleRate <= 0 {
		sampleRate = 24000
	}
	evenLen := len(pcm) &^ 1
	dataLen := uint32(evenLen)
	byteRate := uint32(sampleRate * 2)
	var buf bytes.Buffer
	buf.Grow(44 + evenLen)
	buf.WriteString("RIFF")
	_ = binary.Write(&buf, binary.LittleEndian, uint32(36)+dataLen)
	buf.WriteString("WAVE")
	buf.WriteString("fmt ")
	_ = binary.Write(&buf, binary.LittleEndian, uint32(16))
	_ = binary.Write(&buf, binary.LittleEndian, uint16(1))
	_ = binary.Write(&buf, binary.LittleEndian, uint16(1))
	_ = binary.Write(&buf, binary.LittleEndian, uint32(sampleRate))
	_ = binary.Write(&buf, binary.LittleEndian, byteRate)
	_ = binary.Write(&buf, binary.LittleEndian, uint16(2))
	_ = binary.Write(&buf, binary.LittleEndian, uint16(16))
	buf.WriteString("data")
	_ = binary.Write(&buf, binary.LittleEndian, dataLen)
	buf.Write(pcm[:evenLen])
	return buf.Bytes()
}

func (m *HomePodManager) IsPausedForSpeech() bool {
	if m.speaking.Load() {
		return true
	}
	return time.Now().UnixMilli() < m.speakCooldownEnd.Load()
}

func (m *HomePodManager) SetMode(mode string) bool {
	switch strings.ToLower(strings.TrimSpace(mode)) {
	case ListenerModeSentinel, ListenerModeInteractive, ListenerModeFocusSilent:
		m.mu.Lock()
		m.mode = strings.ToLower(strings.TrimSpace(mode))
		m.mu.Unlock()
		return true
	default:
		return false
	}
}

func (m *HomePodManager) Snapshot() HomePodLiveSnapshot {
	airplayUp := m.probePortFn(m.host, HomePodAirPlayPort)
	hapUp := m.probePortFn(m.host, HomePodHAPPort)

	selected := false
	if osaOut, err := m.runOsaFn(3*time.Second, `tell application "Music" to get {selected, sound volume} of AirPlay device "Living Room"`); err == nil {
		parts := strings.Split(osaOut, ",")
		if len(parts) >= 1 && strings.Contains(strings.ToLower(parts[0]), "true") {
			selected = true
		}
		if len(parts) >= 2 {
			if v, ok := ParseVolumeInteger(parts[1]); ok {
				m.mu.Lock()
				m.lastVolume = v
				m.lastSelected = selected
				m.mu.Unlock()
			}
		}
	}

	var pbState, nowPlay string
	if airplayUp {
		if atvOut, err := m.runAtvFn(5*time.Second, "playing", "volume"); err == nil {
			pbState, nowPlay = parseAtvPlayingSummary(atvOut)
			if v, ok := ParseVolumeInteger(atvOut); ok {
				m.mu.Lock()
				m.lastVolume = v
				m.mu.Unlock()
			}
		}
	}

	m.mu.RLock()
	snap := HomePodLiveSnapshot{
		OK:              true,
		Device:          HomePodDeviceName,
		Model:           HomePodModel,
		Host:            m.host,
		MAC:             m.mac,
		AirPlayPort7000: airplayUp,
		HAPSensor60163:  hapUp,
		Selected:        selected || m.lastSelected,
		Volume:          m.lastVolume,
		PlaybackState:   pbState,
		NowPlaying:      nowPlay,
		Listener: EnvListenerStatus{
			Active:          m.listenerActive,
			Mode:            m.mode,
			MicDevice:       m.micDevice,
			ChunksProcessed: m.chunksProcessed,
			SpeechEvents:    m.speechEvents,
			LastMeanAbs:     m.lastMeanAbs,
			LastPeak:        m.lastPeak,
			LastTranscript:  m.lastTranscript,
			LastEventAt:     m.lastEventAt,
		},
		Seal: LoveSeal,
	}
	m.mu.RUnlock()
	return snap
}

func (m *HomePodManager) appendEnvEarEvent(repoRoot, kind, text string, meanAbs int64, peak int32, routedTo string) {
	if strings.TrimSpace(repoRoot) == "" {
		return
	}
	logPath := filepath.Join(repoRoot, EnvEarLogRelPath)
	entry := map[string]any{
		"ts_utc":    time.Now().UTC().Format(time.RFC3339),
		"kind":      kind,
		"mode":      m.mode,
		"mean_abs":  meanAbs,
		"peak":      peak,
		"text":      text,
		"routed_to": routedTo,
		"seal":      LoveSeal,
	}
	b, _ := json.Marshal(entry)
	b = append(b, '\n')
	if err := os.MkdirAll(filepath.Dir(logPath), 0o755); err == nil {
		if f, err := os.OpenFile(logPath, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644); err == nil {
			_, _ = f.Write(b)
			_ = f.Close()
		}
	}
}

func (h *Hub) handleHomePodStatus(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(h.homepod.Snapshot())
}

func (h *Hub) SpeakOnHomePod(text, lang string, volOverride *int) error {
	h.homepod.speaking.Store(true)
	defer func() {
		h.homepod.speakCooldownEnd.Store(time.Now().Add(900 * time.Millisecond).UnixMilli())
		h.homepod.speaking.Store(false)
	}()

	if volOverride != nil {
		vol := *volOverride
		if vol < 0 {
			vol = 0
		} else if vol > 100 {
			vol = 100
		}
		_, _ = h.homepod.runAtvFn(5*time.Second, fmt.Sprintf("set_volume=%d", vol))
		_, _ = h.homepod.runOsaFn(3*time.Second, fmt.Sprintf(`tell application "Music" to set sound volume of AirPlay device "Living Room" to %d`, vol))
	}

	h.mu.RLock()
	seed := h.audioSeq + 1
	voice := h.voice
	h.mu.RUnlock()

	speakInput := text
	if strings.EqualFold(lang, "hu") && !isHungarianText(speakInput) {
		speakInput = "Szia. " + speakInput
	}
	pcm := h.synthesizeOpenWeightPCM24k(seed, speakInput, voice)
	wavBytes := WrapPCM16AsWAV(pcm, 24000)

	tmpDir, err := os.MkdirTemp("", "homepod_tts_*")
	if err != nil {
		return err
	}
	defer os.RemoveAll(tmpDir)
	wavPath := filepath.Join(tmpDir, "homepod.wav")
	if err := os.WriteFile(wavPath, wavBytes, 0o644); err != nil {
		return err
	}

	_, err = h.homepod.runAtvFn(20*time.Second, "stream_file="+wavPath)
	return err
}

func (h *Hub) handleHomePodControl(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	var req struct {
		Action string `json:"action"`
		Volume *int   `json:"volume"`
		Mode   string `json:"mode"`
		Text   string `json:"text"`
		Lang   string `json:"lang"`
	}
	if err := json.NewDecoder(io.LimitReader(r.Body, 16*1024)).Decode(&req); err != nil {
		writeJSONError(w, http.StatusBadRequest, "invalid_json", "invalid json control payload")
		return
	}
	action := strings.ToLower(strings.TrimSpace(req.Action))
	if action == "" {
		action = "status"
	}

	var actionErr error
	switch action {
	case "status":
		// Snapshot below returns full live state.
	case "volume":
		if req.Volume == nil {
			writeJSONError(w, http.StatusBadRequest, "missing_volume", "volume 0..100 required")
			return
		}
		vol := *req.Volume
		if vol < 0 {
			vol = 0
		} else if vol > 100 {
			vol = 100
		}
		_, actionErr = h.homepod.runAtvFn(6*time.Second, fmt.Sprintf("set_volume=%d", vol))
		_, _ = h.homepod.runOsaFn(3*time.Second, fmt.Sprintf(`tell application "Music" to set sound volume of AirPlay device "Living Room" to %d`, vol))
		h.homepod.mu.Lock()
		h.homepod.lastVolume = vol
		h.homepod.mu.Unlock()
	case "select":
		_, actionErr = h.homepod.runOsaFn(4*time.Second, `tell application "Music" to set selected of AirPlay device "Living Room" to true`)
		if actionErr == nil {
			h.homepod.mu.Lock()
			h.homepod.lastSelected = true
			h.homepod.mu.Unlock()
		}
	case "deselect":
		_, actionErr = h.homepod.runOsaFn(4*time.Second, `tell application "Music" to set selected of AirPlay device "Living Room" to false`)
		if actionErr == nil {
			h.homepod.mu.Lock()
			h.homepod.lastSelected = false
			h.homepod.mu.Unlock()
		}
	case "play":
		_, actionErr = h.homepod.runAtvFn(6*time.Second, "play")
		if actionErr != nil {
			_, actionErr = h.homepod.runOsaFn(4*time.Second, `tell application "Music" to play`)
		}
	case "pause", "stop":
		_, actionErr = h.homepod.runAtvFn(6*time.Second, action)
		if actionErr != nil {
			_, actionErr = h.homepod.runOsaFn(4*time.Second, `tell application "Music" to `+action)
		}
	case "mode":
		if !h.homepod.SetMode(req.Mode) {
			writeJSONError(w, http.StatusBadRequest, "invalid_mode", "mode must be sentinel, interactive, or focus_silent")
			return
		}
	case "speak":
		clean := strings.TrimSpace(req.Text)
		if clean == "" {
			writeJSONError(w, http.StatusBadRequest, "missing_text", "text is required for speak")
			return
		}
		actionErr = h.SpeakOnHomePod(clean, req.Lang, req.Volume)
	default:
		writeJSONError(w, http.StatusBadRequest, "invalid_action", "unsupported HomePod control action")
		return
	}

	snap := h.homepod.Snapshot()
	if actionErr != nil {
		snap.OK = false
	}
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":                actionErr == nil,
		"action":            action,
		"error":             errString(actionErr),
		"device":            snap.Device,
		"model":             snap.Model,
		"host":              snap.Host,
		"airplay_port_7000": snap.AirPlayPort7000,
		"hap_sensor_60163":  snap.HAPSensor60163,
		"selected":          snap.Selected,
		"volume":            snap.Volume,
		"playback_state":    snap.PlaybackState,
		"now_playing":       snap.NowPlaying,
		"listener":          snap.Listener,
		"seal":              LoveSeal,
	})
}

func errString(err error) string {
	if err == nil {
		return ""
	}
	return err.Error()
}

func (h *Hub) handleGroupLoopIngest(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	var req struct {
		From         string `json:"from"`
		Jid          string `json:"jid"`
		Text         string `json:"text"`
		HasKickstart bool   `json:"hasKickstart"`
	}
	if err := json.NewDecoder(io.LimitReader(r.Body, 64*1024)).Decode(&req); err != nil {
		writeJSONError(w, http.StatusBadRequest, "invalid_json", "invalid grouploop json payload")
		return
	}
	text := strings.TrimSpace(req.Text)
	if text == "" {
		writeJSONError(w, http.StatusBadRequest, "empty_text", "text cannot be empty")
		return
	}
	hVal, b3 := FoldB3Seal([]byte(text))
	fpq64 := fmt.Sprintf("0x555551%010X", (hVal&0x00FF_FFFF_FFF)|1)
	witnesses := "al-Biruni, Neumann, Matyas kiraly"
	dfCnt := h.appendTelemetryRecord("grouploop_in", fmt.Sprintf("[%s] %s", req.From, text), "queued", witnesses, fpq64, h.voice)
	env := PackGoEnvelope("grouploop", fmt.Sprintf("from=%s|kickstart=%t|b3=%s|fpq=%s", sanitizeHUDASCII(req.From, 20), req.HasKickstart, b3, fpq64))
	h.broadcast(env)

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":              true,
		"b3":              b3,
		"fpq64":           fpq64,
		"witnesses":       witnesses,
		"telemetry_count": dfCnt,
		"envelope":        env,
		"seal":            LoveSeal,
	})
}

// StartEnvironmentSentinel captures 4s 16kHz PCM windows and transcribes speech via Whisper (:9122).
func (h *Hub) StartEnvironmentSentinel(ctx context.Context, ffmpegBin, micInput string) {
	if strings.TrimSpace(ffmpegBin) == "" {
		ffmpegBin = DefaultFFmpegBin
	}
	if _, err := os.Stat(ffmpegBin); err != nil {
		return
	}
	if strings.TrimSpace(micInput) == "" {
		micInput = ":2"
	}
	h.homepod.mu.Lock()
	h.homepod.ffmpegBin = ffmpegBin
	h.homepod.micDevice = micInput
	h.homepod.listenerActive = true
	h.homepod.mu.Unlock()

	go func() {
		defer func() {
			h.homepod.mu.Lock()
			h.homepod.listenerActive = false
			h.homepod.mu.Unlock()
		}()
		fallbackInputs := []string{micInput, ":2", ":0"}
		inputIdx := 0

		for {
			select {
			case <-ctx.Done():
				return
			default:
			}

			if h.homepod.IsPausedForSpeech() {
				select {
				case <-ctx.Done():
					return
				case <-time.After(600 * time.Millisecond):
				}
				continue
			}

			curMic := fallbackInputs[inputIdx%len(fallbackInputs)]
			capCtx, cancel := context.WithTimeout(ctx, 8*time.Second)
			cmd := exec.CommandContext(
				capCtx,
				ffmpegBin,
				"-nostdin",
				"-hide_banner",
				"-loglevel", "error",
				"-f", "avfoundation",
				"-i", curMic,
				"-t", "4",
				"-ac", "1",
				"-ar", "16000",
				"-f", "s16le",
				"-",
			)
			var outBuf bytes.Buffer
			cmd.Stdout = &outBuf
			err := cmd.Run()
			cancel()

			pcm := outBuf.Bytes()
			if err != nil || len(pcm) < 3200 {
				inputIdx++
				select {
				case <-ctx.Done():
					return
				case <-time.After(1500 * time.Millisecond):
				}
				continue
			}

			_, meanAbs, peak := ComputePCM16Stats(pcm)
			nowStr := time.Now().UTC().Format(time.RFC3339)

			h.homepod.mu.Lock()
			h.homepod.micDevice = curMic
			h.homepod.chunksProcessed++
			h.homepod.lastMeanAbs = meanAbs
			h.homepod.lastPeak = peak
			h.homepod.mu.Unlock()

			if peak < 250 || meanAbs < 45 {
				continue
			}

			tx := h.transcribeMicViaWhisperASR(pcm)
			if IsNoiseTranscript(tx) {
				continue
			}

			kind, arg := ClassifyTranscriptCommand(tx)
			routedTo := ""

			h.homepod.mu.Lock()
			h.homepod.speechEvents++
			h.homepod.lastTranscript = tx
			h.homepod.lastEventAt = nowStr
			curMode := h.homepod.mode
			h.homepod.mu.Unlock()

			switch kind {
			case "mode":
				h.homepod.SetMode(arg)
				routedTo = "mode:" + arg
				if arg == ListenerModeFocusSilent {
					vol := 18
					_, _ = h.homepod.runAtvFn(4*time.Second, fmt.Sprintf("set_volume=%d", vol))
				}
			case "grouploop":
				if err := h.homepod.postWA("grouploop", "[Room Voice -> groupLoop] "+arg); err == nil {
					routedTo = "whatsapp:grouploop"
				}
			case "voice_prompt":
				resp := h.processPrompt(arg, "", "homepod_env_ear")
				if curMode != ListenerModeFocusSilent {
					if replyText, ok := resp["last_reply"].(string); ok && replyText != "" {
						_ = h.SpeakOnHomePod(replyText, "en", nil)
						routedTo = "homepod:speak"
					}
				}
			}

			h.mu.RLock()
			repoRoot := h.repoRoot
			h.mu.RUnlock()
			h.homepod.appendEnvEarEvent(repoRoot, kind, tx, meanAbs, peak, routedTo)
			env := PackGoEnvelope("env_ear", fmt.Sprintf("kind=%s|peak=%d|mean=%d", kind, peak, meanAbs))
			h.broadcast(env)
		}
	}()
}
