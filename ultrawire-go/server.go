package ultrawire

import (
	"bufio"
	"bytes"
	"context"
	"crypto/sha1"
	"encoding/base64"
	"encoding/binary"
	"encoding/json"
	"fmt"
	"io"
	"math"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"time"
)

const (
	wsGUID   = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11"
	probeTTL = time.Second
)

// Hub coordinates Android AGY live graph streaming, kokoro-tiny male voice selection,
// GAIA-3 live Beehive session prompts, spoken PCM16 audio, 64B .m8a MEMNET checkpointing,
// and .jsonl environmental telemetry capture.
type Hub struct {
	mu            sync.RWMutex
	fileMu        sync.Mutex
	probeMu       sync.Mutex
	cachedProbe   ProbeSnapshot
	cachedAt      time.Time
	voice         string
	dogfoodPath   string
	repoRoot      string
	dyadBin       string
	ollamaURL     string
	llmModel      string
	ttsModel      string
	huTTSDir      string
	asrURL        string
	cheetURL      string
	httpClient    *http.Client
	sessionName   string
	turnSeq       uint64
	lastPrompt    string
	lastReply     string
	lastWitnesses string
	lastFpq64     string
	audioSeq      uint64
	lastAudioPCM  []byte
	dogfoodCount  uint64
	lastM8AEpoch  uint64
	lastM8A       [M8AFrameBytes]byte
	hasM8A        bool
	droppedFrames atomic.Uint64
	weightEpoch      uint64
	lastWeightTgt    string
	lastWeightFpq    string
	weightOverlay    string
	dreamEpoch       uint64
	dreamCycles      uint32
	lastDreamSeal    string
	lastDreamB3      string
	lastDreamPruned  uint64
	lastDreamAt      string
	lastDreamTurnSeq uint64
	lastGlassWaAt    time.Time
	lastActivityUnix atomic.Int64
	dreamRunning     atomic.Bool
	subscribers      map[chan string]struct{}
	homepod          *HomePodManager
}

func detectLatestSessionName(repoRoot string) string {
	best := 16
	entries, err := os.ReadDir(repoRoot)
	if err == nil {
		maxFound := 0
		for _, ent := range entries {
			name := ent.Name()
			if strings.HasPrefix(name, "session-") && strings.HasSuffix(name, ".md") && len(name) == 14 {
				if n, convErr := strconv.Atoi(name[8:11]); convErr == nil && n > maxFound {
					maxFound = n
				}
			}
		}
		if maxFound > 0 {
			best = maxFound
		}
	}
	return fmt.Sprintf("session-%03d", best)
}

// NewHub initializes a thread-safe ULTRA-WIRE multiplexer hub.
func NewHub(voice, dogfoodPath string) *Hub {
	return NewHubWithGaia(voice, dogfoodPath, "", "")
}

// NewHubWithGaia initializes a GAIA-3 enabled ULTRA-WIRE hub wired to dyad-mapping and the dyad CLI.
func NewHubWithGaia(voice, dogfoodPath, repoRoot, dyadBin string) *Hub {
	return NewHubWithSOTA(voice, dogfoodPath, repoRoot, dyadBin, "", "", "", "")
}

// NewHubWithSOTA initializes ULTRA-WIRE wired to dyad CLI, Ollama SOTA LLM/TTS (foundation64k-v5 + phonon:latest), and Whisper ASR.
func NewHubWithSOTA(voice, dogfoodPath, repoRoot, dyadBin, ollamaURL, llmModel, ttsModel, asrURL string) *Hub {
	if !IsAllowedMaleVoice(voice) {
		voice = "am_michael"
	}
	if strings.TrimSpace(dogfoodPath) == "" {
		dogfoodPath = filepath.Join(os.TempDir(), "agy_env_dogfood.jsonl")
	}
	sesName := "session-016"
	if strings.TrimSpace(repoRoot) != "" {
		sesName = detectLatestSessionName(repoRoot)
	}
	initReply := "GAIA-3 Beehive active: Phonon 24kHz + foundation64k-v5 {<3,<3,<3}+1"
	initAudio := SynthesizeGaiaChimePCM16(1, voice)
	h := &Hub{
		voice:         voice,
		dogfoodPath:   dogfoodPath,
		repoRoot:      repoRoot,
		dyadBin:       dyadBin,
		ollamaURL:     strings.TrimSpace(ollamaURL),
		llmModel:      strings.TrimSpace(llmModel),
		ttsModel:      strings.TrimSpace(ttsModel),
		asrURL:        strings.TrimSpace(asrURL),
		httpClient:    &http.Client{Timeout: 25 * time.Second},
		sessionName:   sesName,
		turnSeq:       1,
		lastPrompt:    "itt es most ~= ahogy a dolgok vannak",
		lastReply:     initReply,
		lastWitnesses: "al-Biruni, Thich Nhat Hanh, Cseh Tamas",
		lastFpq64:     "0x5555510000030002",
		audioSeq:      1,
		lastAudioPCM:  initAudio,
		dreamCycles:   108,
		lastDreamB3:   "uninit",
		subscribers:   make(map[chan string]struct{}),
		homepod:       NewHomePodManager(),
	}
	h.lastActivityUnix.Store(time.Now().Unix())
	h.loadDreamStateSnapshot()
	return h
}

// SetHuTTSDir configures the sherpa-onnx + Piper Hungarian neural TTS directory.
func (h *Hub) SetHuTTSDir(dir string) {
	h.mu.Lock()
	h.huTTSDir = strings.TrimSpace(dir)
	h.mu.Unlock()
}

func (h *Hub) snapshotProbes() ProbeSnapshot {
	now := time.Now()
	h.probeMu.Lock()
	defer h.probeMu.Unlock()
	if !h.cachedAt.IsZero() && now.Sub(h.cachedAt) < probeTTL {
		return h.cachedProbe
	}
	snap := ProbeSnapshotAll()
	h.cachedProbe = snap
	h.cachedAt = time.Now()
	return snap
}

func (h *Hub) subscribe() chan string {
	ch := make(chan string, 32)
	h.mu.Lock()
	h.subscribers[ch] = struct{}{}
	h.mu.Unlock()
	return ch
}

func (h *Hub) unsubscribe(ch chan string) {
	h.mu.Lock()
	delete(h.subscribers, ch)
	close(ch)
	h.mu.Unlock()
}

func (h *Hub) broadcast(frame string) {
	h.mu.RLock()
	for ch := range h.subscribers {
		select {
		case ch <- frame:
		default:
			h.droppedFrames.Add(1)
		}
	}
	h.mu.RUnlock()
}

type statusPayload struct {
	Stack          string          `json:"stack"`
	Target         string          `json:"target"`
	LoveSeal       string          `json:"love_seal"`
	GoRuntime      string          `json:"go_runtime"`
	Voice          string          `json:"voice"`
	DogfoodPath    string          `json:"dogfood_path"`
	DogfoodCount   uint64          `json:"dogfood_count"`
	LastM8AEpoch   uint64          `json:"last_m8a_epoch"`
	LastWaveRoot   string          `json:"last_wave_root,omitempty"`
	DroppedFrames  uint64          `json:"dropped_frames"`
	SessionTurnSeq uint64          `json:"session_turn_seq"`
	AudioSeq       uint64          `json:"audio_seq"`
	Hermes         HermesStatus    `json:"hermes"`
	MemPalace      MemPalaceStatus `json:"mempalace"`
	WaStream       WaStreamStatus  `json:"wa_stream"`
	Envelope       string          `json:"envelope"`
}

func (h *Hub) currentStatus() statusPayload {
	snap := h.snapshotProbes()
	h.mu.RLock()
	voice := h.voice
	dfPath := h.dogfoodPath
	dfCount := h.dogfoodCount
	m8aEpoch := h.lastM8AEpoch
	sesTurn := h.turnSeq
	audSeq := h.audioSeq
	var waveRootHex string
	if h.hasM8A {
		waveRootHex = fmt.Sprintf("0x%016x", binary.LittleEndian.Uint64(h.lastM8A[40:48]))
	}
	h.mu.RUnlock()
	dropped := h.droppedFrames.Load()

	var sb strings.Builder
	sb.Grow(144)
	sb.WriteString("target=")
	sb.WriteString(AndroidTarget)
	sb.WriteString("|go=")
	sb.WriteString(runtime.GOOS)
	sb.WriteByte('/')
	sb.WriteString(runtime.GOARCH)
	sb.WriteString("|voice=")
	sb.WriteString(voice)
	sb.WriteString("|hermes_9119=")
	sb.WriteString(strconv.FormatBool(snap.Hermes.Port9119Open))
	sb.WriteString("|mp_56708=")
	sb.WriteString(strconv.FormatBool(snap.MemPalace.Port56708Open))
	sb.WriteString("|dogfood=")
	sb.WriteString(strconv.FormatUint(dfCount, 10))
	sb.WriteString("|m8a_epoch=")
	sb.WriteString(strconv.FormatUint(m8aEpoch, 10))
	sb.WriteString("|dropped=")
	sb.WriteString(strconv.FormatUint(dropped, 10))

	return statusPayload{
		Stack:         "rust+arm64-asm+golang",
		Target:        AndroidTarget,
		LoveSeal:      LoveSeal,
		GoRuntime:     runtime.GOOS + "/" + runtime.GOARCH,
		Voice:         voice,
		DogfoodPath:   dfPath,
		DogfoodCount:  dfCount,
		LastM8AEpoch:  m8aEpoch,
		LastWaveRoot:   waveRootHex,
		DroppedFrames:  dropped,
		SessionTurnSeq: sesTurn,
		AudioSeq:       audSeq,
		Hermes:         snap.Hermes,
		MemPalace:     snap.MemPalace,
		WaStream:      snap.WaStream,
		Envelope:      PackGoEnvelope("status", sb.String()),
	}
}

func writeJSONError(w http.ResponseWriter, status int, code, message string) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":    false,
		"code":  code,
		"error": message,
		"seal":  LoveSeal,
	})
}

// Handler returns the HTTP + RFC 6455 WebSocket multiplexer handler.
func (h *Hub) Handler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("/v1/wire/status", h.handleStatus)
	mux.HandleFunc("/v1/voice/select", h.handleVoiceSelect)
	mux.HandleFunc("/v1/voice/audio.pcm", h.handleVoiceAudioPCM)
	mux.HandleFunc("/v1/voice/mic", h.handleVoiceMic)
	mux.HandleFunc("/v1/session/live", h.handleSessionLive)
	mux.HandleFunc("/v1/session/prompt", h.handleSessionPrompt)
	mux.HandleFunc("/v1/weights/status", h.handleWeightsStatus)
	mux.HandleFunc("/v1/weights/program", h.handleWeightsProgram)
	mux.HandleFunc("/v1/dream/status", h.handleDreamStatus)
	mux.HandleFunc("/v1/dream/cycle", h.handleDreamCycle)
	mux.HandleFunc("/v1/dogfood/ingest", h.handleDogfoodIngest)
	mux.HandleFunc("/v1/m8a/ingest", h.handleM8AIngest)
	mux.HandleFunc("/v1/m8a/latest", h.handleM8ALatest)
	mux.HandleFunc("/v1/homepod/status", h.handleHomePodStatus)
	mux.HandleFunc("/v1/homepod/control", h.handleHomePodControl)
	mux.HandleFunc("/v1/grouploop/ingest", h.handleGroupLoopIngest)
	mux.HandleFunc("/", h.handleSmartGlassPage)
	mux.HandleFunc("/viz", h.handleSmartGlassPage)
	mux.HandleFunc("/glass", h.handleSmartGlassPage)
	mux.HandleFunc("/lens", h.handleSmartGlassPage)
	mux.HandleFunc("/lens.html", h.handleSmartGlassPage)
	mux.HandleFunc("/v1/lens/manifest", h.handleLensManifest)
	mux.HandleFunc("/v1/lens/osc9000.wasm", h.handleOsc9000Wasm)
	mux.HandleFunc("/v1/osc/status", h.handleOscStatus)
	mux.HandleFunc("/v1/glass/status", h.handleGlassStatus)
	mux.HandleFunc("/v1/glass/step", h.handleGlassStep)
	mux.HandleFunc("/v1/tokenlab/models", h.handleTokenLabModels)
	mux.HandleFunc("/v1/tokenlab/decide", h.handleTokenLabDecide)
	mux.HandleFunc("/v1/cheet/status", h.handleCheetStatus)
	mux.HandleFunc("/v1/cheet/chat", h.handleCheetChat)
	mux.HandleFunc("/v1/cheet/mem8", h.handleCheetMem8)
	mux.HandleFunc("/v1/clock/triad", h.handleClockTriad)
	mux.HandleFunc("/v1/pqtrn/audit", h.handlePqtrnAudit)
	mux.HandleFunc("/agents.md", h.handleAgentsMd)
	mux.HandleFunc("/v1/foken/status", h.handleFokenStatus)
	mux.HandleFunc("/v1/smol/compass", h.handleSmolCompass)
	mux.HandleFunc("/ws/agy-graph", h.handleWebSocketGraph)
	return mux
}

func (h *Hub) handleM8AIngest(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	raw, err := io.ReadAll(io.LimitReader(r.Body, M8AFrameBytes+64))
	if err != nil {
		writeJSONError(w, http.StatusBadRequest, "read_error", "failed reading m8a body")
		return
	}
	frame, err := DecodeAndVerifyM8A(raw)
	if err != nil {
		writeJSONError(w, http.StatusBadRequest, "m8a_invalid", err.Error())
		return
	}
	if !frame.CollapseAllowed() {
		writeJSONError(w, http.StatusConflict, "percolation_refused", "supercritical kappa > 2 refuses collapse")
		return
	}

	h.mu.Lock()
	if h.hasM8A && frame.Epoch <= h.lastM8AEpoch {
		prev := h.lastM8AEpoch
		h.mu.Unlock()
		writeJSONError(w, http.StatusConflict, "stale_epoch", fmt.Sprintf("epoch %d <= last %d", frame.Epoch, prev))
		return
	}
	copy(h.lastM8A[:], raw)
	h.lastM8AEpoch = frame.Epoch
	h.hasM8A = true
	h.mu.Unlock()

	pulse := PackGoEnvelope(
		"m8a_resurrect",
		fmt.Sprintf("epoch=%d|kappa=%d/%d|wave_root=0x%016x|recalc_ppm=%d",
			frame.Epoch, frame.KappaNum, frame.KappaDen, frame.WaveRootHash, frame.UltraRecalcPPM),
	)
	h.broadcast(pulse)

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]any{
		"accepted":       true,
		"epoch":          frame.Epoch,
		"wave_root_hash": fmt.Sprintf("0x%016x", frame.WaveRootHash),
		"seal_hash":      fmt.Sprintf("0x%016x", frame.SealHash),
		"envelope":       pulse,
	})
}

func (h *Hub) handleM8ALatest(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	h.mu.RLock()
	has := h.hasM8A
	epoch := h.lastM8AEpoch
	snapshot := h.lastM8A
	h.mu.RUnlock()
	if !has {
		writeJSONError(w, http.StatusNotFound, "m8a_empty", "no .m8a checkpoint stored yet")
		return
	}
	w.Header().Set("Content-Type", "application/octet-stream")
	w.Header().Set("X-AGY-Epoch", strconv.FormatUint(epoch, 10))
	w.Header().Set("X-AGY-Seal", LoveSeal)
	_, _ = w.Write(snapshot[:])
}

func (h *Hub) handleStatus(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(h.currentStatus())
}

func (h *Hub) handleVoiceSelect(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	var req struct {
		Voice string `json:"voice"`
	}
	if err := json.NewDecoder(io.LimitReader(r.Body, 4096)).Decode(&req); err != nil {
		writeJSONError(w, http.StatusBadRequest, "invalid_json", "invalid json body")
		return
	}
	if !IsAllowedMaleVoice(req.Voice) {
		writeJSONError(w, http.StatusBadRequest, "invalid_voice", "voice must be one of am_michael, am_adam, bm_george, bm_lewis")
		return
	}
	h.mu.Lock()
	h.voice = strings.TrimSpace(req.Voice)
	v := h.voice
	h.mu.Unlock()

	env := PackGoEnvelope("voice_switch", "voice="+v+"|engine=kokoro-tiny|target="+AndroidTarget)
	h.broadcast(env)

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]string{
		"voice":    v,
		"envelope": env,
	})
}

func (h *Hub) handleDogfoodIngest(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	bodyBytes, err := io.ReadAll(io.LimitReader(r.Body, 256*1024))
	if err != nil {
		writeJSONError(w, http.StatusBadRequest, "read_error", "read failed")
		return
	}
	raw := strings.TrimSpace(string(bodyBytes))
	if raw == "" {
		writeJSONError(w, http.StatusBadRequest, "empty_payload", "empty dogfood payload")
		return
	}

	kind := "dogfood_raw"
	recordLine := raw
	if strings.HasPrefix(raw, "<~~0o0|ANDROID_AGY:") {
		verifiedKind, verifiedPayload, err := VerifyGoEnvelope(raw)
		if err != nil {
			writeJSONError(w, http.StatusBadRequest, "envelope_invalid", err.Error())
			return
		}
		kind = verifiedKind
		recordLine = verifiedPayload
	}

	entry := map[string]any{
		"ts_utc": time.Now().UTC().Format(time.RFC3339Nano),
		"kind":   kind,
		"seal":   LoveSeal,
		"line":   recordLine,
	}
	encoded, _ := json.Marshal(entry)
	encoded = append(encoded, '\n')

	h.fileMu.Lock()
	if err := os.MkdirAll(filepath.Dir(h.dogfoodPath), 0o755); err != nil {
		h.fileMu.Unlock()
		writeJSONError(w, http.StatusInternalServerError, "dogfood_dir_error", err.Error())
		return
	}
	f, err := os.OpenFile(h.dogfoodPath, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644)
	if err != nil {
		h.fileMu.Unlock()
		writeJSONError(w, http.StatusInternalServerError, "dogfood_open_error", err.Error())
		return
	}
	_, writeErr := f.Write(encoded)
	closeErr := f.Close()
	h.fileMu.Unlock()

	if writeErr != nil || closeErr != nil {
		writeJSONError(w, http.StatusInternalServerError, "dogfood_write_error", "dogfood write failed")
		return
	}

	h.mu.Lock()
	h.dogfoodCount++
	cnt := h.dogfoodCount
	h.mu.Unlock()
	h.lastActivityUnix.Store(time.Now().Unix())

	pulse := PackGoEnvelope("dogfood_pulse", fmt.Sprintf("count=%d|kind=%s|bytes=%d", cnt, kind, len(recordLine)))
	h.broadcast(pulse)

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]any{
		"accepted":      true,
		"kind":          kind,
		"dogfood_count": cnt,
		"envelope":      pulse,
	})
}

func computeWSAccept(key string) string {
	sum := sha1.Sum([]byte(strings.TrimSpace(key) + wsGUID))
	return base64.StdEncoding.EncodeToString(sum[:])
}

var wsFramePool = sync.Pool{
	New: func() any {
		return new([522]byte)
	},
}

// WriteWSFrame writes an unmasked RFC 6455 server frame with zero heap allocations up to 512B payloads.
func WriteWSFrame(w io.Writer, opcode byte, payload []byte) error {
	var hdr [10]byte
	hdr[0] = 0x80 | opcode
	n := len(payload)
	hdrLen := 2
	switch {
	case n <= 125:
		hdr[1] = byte(n)
	case n <= 65535:
		hdr[1] = 126
		binary.BigEndian.PutUint16(hdr[2:4], uint16(n))
		hdrLen = 4
	default:
		hdr[1] = 127
		binary.BigEndian.PutUint64(hdr[2:10], uint64(n))
		hdrLen = 10
	}

	if hdrLen+n <= 522 {
		bufPtr := wsFramePool.Get().(*[522]byte)
		copy(bufPtr[:hdrLen], hdr[:hdrLen])
		copy(bufPtr[hdrLen:], payload)
		_, err := w.Write(bufPtr[:hdrLen+n])
		wsFramePool.Put(bufPtr)
		return err
	}

	buf := make([]byte, hdrLen+n)
	copy(buf[:hdrLen], hdr[:hdrLen])
	copy(buf[hdrLen:], payload)
	_, err := w.Write(buf)
	return err
}

// ReadWSFrame reads a client/server RFC 6455 frame and unmasks it if the mask bit is set.
func ReadWSFrame(r io.Reader) (opcode byte, payload []byte, err error) {
	var hdr [2]byte
	if _, err = io.ReadFull(r, hdr[:]); err != nil {
		return 0, nil, err
	}
	opcode = hdr[0] & 0x0F
	masked := (hdr[1] & 0x80) != 0
	length := uint64(hdr[1] & 0x7F)
	switch length {
	case 126:
		var ext [2]byte
		if _, err = io.ReadFull(r, ext[:]); err != nil {
			return 0, nil, err
		}
		length = uint64(binary.BigEndian.Uint16(ext[:]))
	case 127:
		var ext [8]byte
		if _, err = io.ReadFull(r, ext[:]); err != nil {
			return 0, nil, err
		}
		length = binary.BigEndian.Uint64(ext[:])
	}
	if length > 1024*1024 {
		return 0, nil, fmt.Errorf("ws frame too large: %d", length)
	}
	var maskKey [4]byte
	if masked {
		if _, err = io.ReadFull(r, maskKey[:]); err != nil {
			return 0, nil, err
		}
	}
	payload = make([]byte, length)
	if length > 0 {
		if _, err = io.ReadFull(r, payload); err != nil {
			return 0, nil, err
		}
		if masked {
			for i := range payload {
				payload[i] ^= maskKey[i%4]
			}
		}
	}
	return opcode, payload, nil
}

// SynthesizeGaiaChimePCM16 generates a pure-integer 24 kHz mono PCM16 "Three Little Birds"
// major triad ({<3,<3,<3}+1) without any floating-point arithmetic.
func SynthesizeGaiaChimePCM16(seed uint64, voice string) []byte {
	const sampleRate = 24000
	const totalSamples = 21600 // 0.90s at 24 kHz
	baseFreqs := [4]int{262, 330, 392, 523}
	pitchShift := 0
	switch voice {
	case "am_adam":
		pitchShift = -16
	case "bm_george":
		pitchShift = -28
	case "bm_lewis":
		pitchShift = 18
	}
	if (seed & 1) == 1 {
		pitchShift += 6
	}

	pcm := make([]byte, totalSamples*2)
	phase := 0
	noteLen := totalSamples / 4
	for i := 0; i < totalSamples; i++ {
		noteIdx := i / noteLen
		if noteIdx > 3 {
			noteIdx = 3
		}
		freq := baseFreqs[noteIdx] + pitchShift
		if freq < 110 {
			freq = 110
		}
		local := i % noteLen
		env := 4096
		if local < 600 {
			env = (local * 4096) / 600
		} else if noteLen-local < 1200 {
			env = ((noteLen - local) * 4096) / 1200
		}
		step := (freq * 65536) / sampleRate
		phase = (phase + step) & 0xFFFF
		var tri int
		if phase < 32768 {
			tri = phase - 16384
		} else {
			tri = 49152 - phase
		}
		sample := int16((tri * env) >> 14)
		binary.LittleEndian.PutUint16(pcm[i*2:i*2+2], uint16(sample))
	}
	return pcm
}

func phononVoiceForPreset(preset string) string {
	switch preset {
	case "am_adam":
		return "Alfie"
	case "bm_george":
		return "Hugh"
	case "bm_lewis":
		return "Russell"
	default:
		return "Edwin"
	}
}

func cleanTextForSpeech(raw string) string {
	noSeal := strings.ReplaceAll(raw, "{<3,<3,<3}+1", "")
	var out strings.Builder
	out.Grow(len(noSeal))
	inStar := false
	for _, r := range noSeal {
		if r == '*' {
			inStar = !inStar
			continue
		}
		if inStar {
			continue
		}
		switch r {
		case '"', '`', '#', '_', '“', '”', '«', '»':
			continue
		case '\n', '\r', '\t':
			out.WriteByte(' ')
		default:
			out.WriteRune(r)
		}
	}
	fields := strings.Fields(out.String())
	var filtered []string
	for _, f := range fields {
		low := strings.ToLower(f)
		if strings.HasPrefix(low, "0x") && len(low) >= 6 {
			continue
		}
		filtered = append(filtered, f)
	}
	cleaned := strings.Join(filtered, " ")
	if len(cleaned) > 260 {
		cleaned = cleaned[:260]
	}
	return strings.TrimSpace(cleaned)
}

func isHungarianText(s string) bool {
	for _, r := range s {
		switch r {
		case 'á', 'Á', 'é', 'É', 'í', 'Í', 'ó', 'Ó', 'ö', 'Ö', 'ő', 'Ő', 'ú', 'Ú', 'ü', 'Ü', 'ű', 'Ű':
			return true
		}
	}
	low := " " + strings.ToLower(s) + " "
	for _, w := range []string{
		" szia ", " igen ", " hogy ", " vagy ", " itt ", " most ",
		" minden ", " testver", " hallasz", " rendben", " koszon", " este ",
	} {
		if strings.Contains(low, w) {
			return true
		}
	}
	return false
}

func extractWAVPCM16AndRate(wav []byte) ([]byte, int) {
	if len(wav) < 44 || string(wav[0:4]) != "RIFF" || string(wav[8:12]) != "WAVE" {
		return nil, 0
	}
	pos := 12
	audioFmt := uint16(1)
	nCh := uint16(1)
	sampleRate := 24000
	bps := uint16(16)
	var dataChunk []byte

	for pos+8 <= len(wav) {
		id := string(wav[pos : pos+4])
		rawSz := binary.LittleEndian.Uint32(wav[pos+4 : pos+8])
		dataStart := pos + 8
		sz := int(rawSz)
		if rawSz == 0xFFFFFFFF || sz <= 0 || dataStart+sz > len(wav) {
			sz = len(wav) - dataStart
		}
		if sz < 0 {
			break
		}
		chunk := wav[dataStart : dataStart+sz]
		switch id {
		case "fmt ":
			if len(chunk) >= 16 {
				audioFmt = binary.LittleEndian.Uint16(chunk[0:2])
				nCh = binary.LittleEndian.Uint16(chunk[2:4])
				sampleRate = int(binary.LittleEndian.Uint32(chunk[4:8]))
				bps = binary.LittleEndian.Uint16(chunk[14:16])
			}
		case "data":
			const maxRawBytes = 1920000
			if len(chunk) > maxRawBytes {
				chunk = chunk[:maxRawBytes]
			}
			dataChunk = chunk
		}
		if len(dataChunk) > 0 && rawSz == 0xFFFFFFFF {
			break
		}
		pos = dataStart + sz
		if (sz & 1) == 1 {
			pos++
		}
	}
	if len(dataChunk) == 0 || nCh == 0 {
		return nil, 0
	}
	if sampleRate <= 0 {
		sampleRate = 24000
	}

	var samples []int16
	switch {
	case audioFmt == 1 && bps == 16:
		frameBytes := int(nCh) * 2
		frames := len(dataChunk) / frameBytes
		samples = make([]int16, frames)
		for i := 0; i < frames; i++ {
			var acc int32
			for c := 0; c < int(nCh); c++ {
				off := i*frameBytes + c*2
				acc += int32(int16(binary.LittleEndian.Uint16(dataChunk[off : off+2])))
			}
			samples[i] = int16(acc / int32(nCh))
		}
	case audioFmt == 3 && bps == 32:
		frameBytes := int(nCh) * 4
		frames := len(dataChunk) / frameBytes
		samples = make([]int16, frames)
		for i := 0; i < frames; i++ {
			var acc float64
			for c := 0; c < int(nCh); c++ {
				off := i*frameBytes + c*4
				f := math.Float32frombits(binary.LittleEndian.Uint32(dataChunk[off : off+4]))
				if !math.IsNaN(float64(f)) && !math.IsInf(float64(f), 0) {
					acc += float64(f)
				}
			}
			v := (acc / float64(nCh)) * 32767.0
			if v > 32767.0 {
				v = 32767.0
			} else if v < -32768.0 {
				v = -32768.0
			}
			samples[i] = int16(v)
		}
	default:
		return nil, 0
	}

	out := make([]byte, len(samples)*2)
	for i, s := range samples {
		binary.LittleEndian.PutUint16(out[i*2:i*2+2], uint16(s))
	}
	return out, sampleRate
}

func resamplePCM16Mono(pcm []byte, srcRate, dstRate int) []byte {
	if len(pcm) < 4 || srcRate <= 0 || dstRate <= 0 || srcRate == dstRate {
		return pcm[:len(pcm)&^1]
	}
	inFrames := len(pcm) / 2
	outFrames := (inFrames * dstRate) / srcRate
	if outFrames < 1 {
		return pcm[:len(pcm)&^1]
	}
	out := make([]byte, outFrames*2)
	for i := 0; i < outFrames; i++ {
		num := i * srcRate
		idx := num / dstRate
		rem := num % dstRate
		if idx >= inFrames-1 {
			s := pcm[(inFrames-1)*2 : (inFrames-1)*2+2]
			out[i*2], out[i*2+1] = s[0], s[1]
			continue
		}
		s0 := int32(int16(binary.LittleEndian.Uint16(pcm[idx*2 : idx*2+2])))
		s1 := int32(int16(binary.LittleEndian.Uint16(pcm[(idx+1)*2 : (idx+1)*2+2])))
		interp := s0 + ((s1-s0)*int32(rem))/int32(dstRate)
		binary.LittleEndian.PutUint16(out[i*2:i*2+2], uint16(int16(interp)))
	}
	return out
}

func applyFadeInOutPCM16(pcm []byte, fadeSamples int) []byte {
	n := len(pcm) / 2
	if n == 0 {
		return pcm
	}
	out := make([]byte, n*2)
	copy(out, pcm[:n*2])
	if fadeSamples*2 > n {
		fadeSamples = n / 2
	}
	if fadeSamples <= 0 {
		return out
	}
	for i := 0; i < fadeSamples; i++ {
		s := int32(int16(binary.LittleEndian.Uint16(out[i*2 : i*2+2])))
		scaled := int16((s * int32(i)) / int32(fadeSamples))
		binary.LittleEndian.PutUint16(out[i*2:i*2+2], uint16(scaled))

		tailIdx := n - 1 - i
		ts := int32(int16(binary.LittleEndian.Uint16(out[tailIdx*2 : tailIdx*2+2])))
		tScaled := int16((ts * int32(i)) / int32(fadeSamples))
		binary.LittleEndian.PutUint16(out[tailIdx*2:tailIdx*2+2], uint16(tScaled))
	}
	return out
}

func synthesizePiperHungarian24k(huTTSDir, text string) []byte {
	if huTTSDir == "" || text == "" {
		return nil
	}
	binPath := filepath.Join(huTTSDir, "bin", "sherpa-onnx-offline-tts")
	modelPath := filepath.Join(huTTSDir, "vits-piper-hu_HU-imre-medium", "hu_HU-imre-medium.onnx")
	tokPath := filepath.Join(huTTSDir, "vits-piper-hu_HU-imre-medium", "tokens.txt")
	espeakDir := filepath.Join(huTTSDir, "vits-piper-hu_HU-imre-medium", "espeak-ng-data")
	libDir := filepath.Join(huTTSDir, "lib")
	if _, err := os.Stat(binPath); err != nil {
		return nil
	}
	if _, err := os.Stat(modelPath); err != nil {
		return nil
	}
	tmpDir, err := os.MkdirTemp("", "agy_hu_tts_*")
	if err != nil {
		return nil
	}
	defer os.RemoveAll(tmpDir)
	outWav := filepath.Join(tmpDir, "hu.wav")

	ctx, cancel := context.WithTimeout(context.Background(), 6*time.Second)
	defer cancel()
	cmd := exec.CommandContext(
		ctx,
		binPath,
		"--vits-model="+modelPath,
		"--vits-tokens="+tokPath,
		"--vits-data-dir="+espeakDir,
		"--output-filename="+outWav,
		text,
	)
	cmd.Env = append(os.Environ(), "DYLD_LIBRARY_PATH="+libDir)
	if err := cmd.Run(); err != nil {
		return nil
	}
	wavBytes, err := os.ReadFile(outWav)
	if err != nil {
		return nil
	}
	pcm, sr := extractWAVPCM16AndRate(wavBytes)
	if len(pcm) == 0 {
		return nil
	}
	return applyFadeInOutPCM16(resamplePCM16Mono(pcm, sr, 24000), 360)
}

func (h *Hub) synthesizeOpenWeightPCM24k(seed uint64, text, voice string) []byte {
	chime := SynthesizeGaiaChimePCM16(seed, voice)
	cleanText := cleanTextForSpeech(text)
	if cleanText == "" {
		return chime
	}

	h.mu.RLock()
	ollamaURL := h.ollamaURL
	ttsModel := h.ttsModel
	huTTSDir := h.huTTSDir
	client := h.httpClient
	h.mu.RUnlock()

	if isHungarianText(cleanText) {
		if huPCM := synthesizePiperHungarian24k(huTTSDir, cleanText); len(huPCM) > 0 {
			return huPCM
		}
	}

	if ollamaURL == "" || ttsModel == "" {
		return chime
	}
	if client == nil {
		client = &http.Client{Timeout: 8 * time.Second}
	}

	reqBody, _ := json.Marshal(map[string]string{
		"model":           ttsModel,
		"input":           cleanText,
		"voice":           phononVoiceForPreset(voice),
		"response_format": "wav",
	})
	ctx, cancel := context.WithTimeout(context.Background(), 6*time.Second)
	defer cancel()
	endpoint := strings.TrimRight(ollamaURL, "/") + "/v1/audio/speech"
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, endpoint, bytes.NewReader(reqBody))
	if err != nil {
		return chime
	}
	req.Header.Set("Content-Type", "application/json")
	resp, err := client.Do(req)
	if err != nil {
		return chime
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return chime
	}
	wavBytes, err := io.ReadAll(io.LimitReader(resp.Body, 4*1024*1024))
	if err != nil {
		return chime
	}
	pcmSpeech, sr := extractWAVPCM16AndRate(wavBytes)
	if len(pcmSpeech) == 0 {
		return chime
	}
	return applyFadeInOutPCM16(resamplePCM16Mono(pcmSpeech, sr, 24000), 360)
}

func sanitizeHUDASCII(raw string, maxLen int) string {
	var b strings.Builder
	b.Grow(maxLen)
	replacer := strings.NewReplacer(
		"á", "A", "Á", "A", "é", "E", "É", "E",
		"í", "I", "Í", "I", "ó", "O", "Ó", "O",
		"ö", "O", "Ö", "O", "ő", "O", "Ő", "O",
		"ú", "U", "Ú", "U", "ü", "U", "Ü", "U",
		"ű", "U", "Ű", "U", "—", "-", "·", " ",
	)
	norm := strings.ToUpper(replacer.Replace(strings.TrimSpace(raw)))
	for i := 0; i < len(norm) && b.Len() < maxLen; i++ {
		c := norm[i]
		if c >= 32 && c <= 126 {
			b.WriteByte(c)
		} else if c == '\n' || c == '\r' || c == '\t' {
			b.WriteByte(' ')
		}
	}
	if b.Len() == 0 {
		return "GAIA-3 READY"
	}
	return b.String()
}

func (h *Hub) appendTelemetryRecord(kind, prompt, reply, witnesses, fpq64, voice string) uint64 {
	entry := map[string]any{
		"ts_utc":              time.Now().UTC().Format(time.RFC3339Nano),
		"kind":                kind,
		"mode":                "GAIA-3",
		"seal":                LoveSeal,
		"voice":               voice,
		"asr_raw":             prompt,
		"asr_corrected":       reply,
		"witnesses":           witnesses,
		"fpq64":               fpq64,
		"orpo_pair":           true,
		"think_budget_tokens": 1024,
	}
	encoded, _ := json.Marshal(entry)
	encoded = append(encoded, '\n')

	h.fileMu.Lock()
	if err := os.MkdirAll(filepath.Dir(h.dogfoodPath), 0o755); err == nil {
		if f, err := os.OpenFile(h.dogfoodPath, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644); err == nil {
			_, _ = f.Write(encoded)
			_ = f.Close()
		}
	}
	h.fileMu.Unlock()

	h.mu.Lock()
	h.dogfoodCount++
	cnt := h.dogfoodCount
	h.mu.Unlock()
	h.lastActivityUnix.Store(time.Now().Unix())
	return cnt
}

func (h *Hub) queryOllamaSotaLLM(prompt, witnesses, fpq64, fallbackReply string) string {
	h.mu.RLock()
	ollamaURL := h.ollamaURL
	llmModel := h.llmModel
	client := h.httpClient
	overlay := h.weightOverlay
	h.mu.RUnlock()

	if ollamaURL == "" || llmModel == "" {
		return fallbackReply
	}
	if client == nil {
		client = &http.Client{Timeout: 16 * time.Second}
	}
	sysMsg := "You are AGY, a warm, natural voice companion in the Vaked GAIA-3 system. Reply in 1 or 2 clear, natural spoken sentences in the user's language (Hungarian or English). Output plain spoken text only: never use asterisks, markdown, quotes, stage directions, or hex numbers."
	if strings.TrimSpace(witnesses) != "" {
		sysMsg += " Active council witnesses: " + witnesses + "."
	}
	if strings.TrimSpace(overlay) != "" {
		sysMsg += " Active weight lens: " + overlay + "."
	}
	reqBody, _ := json.Marshal(map[string]any{
		"model":  llmModel,
		"think":  false,
		"stream": false,
		"messages": []map[string]string{
			{"role": "system", "content": sysMsg},
			{"role": "user", "content": prompt},
		},
		"options": map[string]any{
			"num_predict": 96,
			"temperature": 0.35,
		},
	})
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	endpoint := strings.TrimRight(ollamaURL, "/") + "/api/chat"
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, endpoint, bytes.NewReader(reqBody))
	if err != nil {
		return fallbackReply
	}
	req.Header.Set("Content-Type", "application/json")
	resp, err := client.Do(req)
	if err != nil {
		return fallbackReply
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return fallbackReply
	}
	var parsed struct {
		Message struct {
			Content string `json:"content"`
		} `json:"message"`
	}
	if err := json.NewDecoder(io.LimitReader(resp.Body, 256*1024)).Decode(&parsed); err != nil {
		return fallbackReply
	}
	clean := cleanTextForSpeech(parsed.Message.Content)
	if clean == "" {
		return fallbackReply
	}
	return clean
}

func (h *Hub) routePromptViaBeehive(prompt string) (reply, witnesses, fpq64 string) {
	h.mu.RLock()
	dyadBin := h.dyadBin
	repoRoot := h.repoRoot
	h.mu.RUnlock()

	if dyadBin != "" {
		ctx, cancel := context.WithTimeout(context.Background(), 2*time.Second)
		defer cancel()
		cmd := exec.CommandContext(ctx, dyadBin, "gaia", "--json", prompt)
		if repoRoot != "" {
			cmd.Dir = repoRoot
		}
		var out bytes.Buffer
		cmd.Stdout = &out
		if err := cmd.Run(); err == nil {
			var parsed struct {
				SpokenReply string `json:"spoken_reply"`
				Witnesses   string `json:"witnesses"`
				FusedFpq64  string `json:"fused_fpq64"`
			}
			if json.Unmarshal(out.Bytes(), &parsed) == nil && parsed.SpokenReply != "" {
				sotaReply := h.queryOllamaSotaLLM(prompt, parsed.Witnesses, parsed.FusedFpq64, parsed.SpokenReply)
				return sotaReply, parsed.Witnesses, parsed.FusedFpq64
			}
		}
	}

	hVal, b3 := FoldB3Seal([]byte(prompt))
	fpq := fmt.Sprintf("0x555551%010X", (hVal&0x00FF_FFFF_FFF)|1)
	witnesses = "al-Biruni, Thich Nhat Hanh, Cseh Tamas"
	fallback := fmt.Sprintf("GAIA-3 [%s] b3=%s fpq=%s: %s | %s", witnesses, b3, fpq, sanitizeHUDASCII(prompt, 36), LoveSeal)
	reply = h.queryOllamaSotaLLM(prompt, witnesses, fpq, fallback)
	return reply, witnesses, fpq
}

func (h *Hub) processPrompt(prompt, voiceOverride, sourceKind string) map[string]any {
	cleanPrompt := strings.TrimSpace(prompt)
	if cleanPrompt == "" {
		cleanPrompt = "itt es most ahogy a dolgok vannak"
	}

	h.mu.RLock()
	voice := h.voice
	llmName := h.llmModel
	ttsName := h.ttsModel
	h.mu.RUnlock()
	if IsAllowedMaleVoice(voiceOverride) {
		voice = strings.TrimSpace(voiceOverride)
	}
	if llmName == "" {
		llmName = "beehive-1.58b"
	}
	if ttsName == "" {
		ttsName = "chime-24k"
	}

	reply, witnesses, fpq64 := h.routePromptViaBeehive(cleanPrompt)

	h.mu.RLock()
	nextSeed := h.audioSeq + 1
	h.mu.RUnlock()
	pcm := h.synthesizeOpenWeightPCM24k(nextSeed, reply, voice)

	h.mu.Lock()
	if voiceOverride != "" && IsAllowedMaleVoice(voiceOverride) {
		h.voice = voice
	}
	h.turnSeq++
	turn := h.turnSeq
	h.lastPrompt = cleanPrompt
	h.lastReply = reply
	h.lastWitnesses = witnesses
	h.lastFpq64 = fpq64
	h.audioSeq++
	audSeq := h.audioSeq
	h.lastAudioPCM = pcm
	ses := h.sessionName
	m8aEp := h.lastM8AEpoch
	h.mu.Unlock()
	h.lastActivityUnix.Store(time.Now().Unix())

	dfCnt := h.appendTelemetryRecord(sourceKind, cleanPrompt, reply, witnesses, fpq64, voice)
	env := PackGoEnvelope("session_turn", fmt.Sprintf("session=%s|turn=%d|fpq=%s|voice=%s|audio_seq=%d", ses, turn, fpq64, voice, audSeq))
	h.broadcast(env)

	return map[string]any{
		"ok":              true,
		"mode":            "GAIA-3",
		"session":         ses,
		"turn_seq":        turn,
		"last_prompt":     cleanPrompt,
		"last_reply":      reply,
		"witnesses":       witnesses,
		"fpq64":           fpq64,
		"voice":           voice,
		"llm_model":       llmName,
		"tts_model":       ttsName,
		"sample_rate":     24000,
		"telemetry_count": dfCnt,
		"last_m8a_epoch":  m8aEp,
		"audio_seq":       audSeq,
		"audio_bytes":     len(pcm),
		"hud_line_in":     sanitizeHUDASCII(cleanPrompt, 48),
		"hud_line_out":    sanitizeHUDASCII(reply, 48),
		"seal":            LoveSeal,
		"envelope":        env,
	}
}

func (h *Hub) handleSessionLive(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	h.mu.RLock()
	llmName := h.llmModel
	ttsName := h.ttsModel
	if llmName == "" {
		llmName = "beehive-1.58b"
	}
	if ttsName == "" {
		ttsName = "chime-24k"
	}
	doc := map[string]any{
		"ok":                 true,
		"mode":               "GAIA-3",
		"version":            "0.8.1",
		"session":            h.sessionName,
		"turn_seq":           h.turnSeq,
		"last_prompt":        h.lastPrompt,
		"last_reply":         h.lastReply,
		"witnesses":          h.lastWitnesses,
		"fpq64":              h.lastFpq64,
		"voice":              h.voice,
		"llm_model":          llmName,
		"tts_model":          ttsName,
		"sample_rate":        24000,
		"telemetry_count":    h.dogfoodCount,
		"last_m8a_epoch":     h.lastM8AEpoch,
		"weight_epoch":       h.weightEpoch,
		"last_weight_target": h.lastWeightTgt,
		"audio_seq":          h.audioSeq,
		"hud_line_in":        sanitizeHUDASCII(h.lastPrompt, 48),
		"hud_line_out":       sanitizeHUDASCII(h.lastReply, 48),
		"seal":               LoveSeal,
	}
	h.mu.RUnlock()

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(doc)
}

func (h *Hub) handleSessionPrompt(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	rawBytes, err := io.ReadAll(io.LimitReader(r.Body, 16*1024))
	if err != nil {
		writeJSONError(w, http.StatusBadRequest, "read_error", "failed to read prompt body")
		return
	}
	raw := strings.TrimSpace(string(rawBytes))
	if raw == "" {
		writeJSONError(w, http.StatusBadRequest, "empty_prompt", "prompt cannot be empty")
		return
	}
	prompt := raw
	voiceOverride := ""
	source := "android_prompt"
	if strings.HasPrefix(raw, "{") {
		var req struct {
			Prompt string `json:"prompt"`
			Voice  string `json:"voice"`
			Source string `json:"source"`
		}
		if err := json.Unmarshal(rawBytes, &req); err != nil {
			writeJSONError(w, http.StatusBadRequest, "invalid_json", "invalid json prompt payload")
			return
		}
		prompt = strings.TrimSpace(req.Prompt)
		voiceOverride = strings.TrimSpace(req.Voice)
		if strings.TrimSpace(req.Source) != "" {
			source = strings.TrimSpace(req.Source)
		}
	}
	if prompt == "" {
		writeJSONError(w, http.StatusBadRequest, "empty_prompt", "prompt cannot be empty")
		return
	}
	respDoc := h.processPrompt(prompt, voiceOverride, source)
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(respDoc)
}

func (h *Hub) queryEdgeWeightState() map[string]any {
	h.mu.RLock()
	asrURL := h.asrURL
	client := h.httpClient
	h.mu.RUnlock()
	if asrURL == "" {
		return nil
	}
	if client == nil {
		client = &http.Client{Timeout: 8 * time.Second}
	}
	ctx, cancel := context.WithTimeout(context.Background(), 4*time.Second)
	defer cancel()
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, strings.TrimRight(asrURL, "/")+"/v1/weights/state", nil)
	if err != nil {
		return nil
	}
	resp, err := client.Do(req)
	if err != nil {
		return nil
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return nil
	}
	var out map[string]any
	if err := json.NewDecoder(io.LimitReader(resp.Body, 64*1024)).Decode(&out); err != nil {
		return nil
	}
	return out
}

func (h *Hub) handleWeightsStatus(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	h.mu.RLock()
	dyadBin := h.dyadBin
	repoRoot := h.repoRoot
	wEpoch := h.weightEpoch
	wTarget := h.lastWeightTgt
	wFpq := h.lastWeightFpq
	wOverlay := h.weightOverlay
	h.mu.RUnlock()

	var ternaryState map[string]any
	if dyadBin != "" {
		ctx, cancel := context.WithTimeout(context.Background(), 3*time.Second)
		cmd := exec.CommandContext(ctx, dyadBin, "weights", "--status", "--json")
		if repoRoot != "" {
			cmd.Dir = repoRoot
		}
		var out bytes.Buffer
		cmd.Stdout = &out
		if err := cmd.Run(); err == nil {
			_ = json.Unmarshal(out.Bytes(), &ternaryState)
		}
		cancel()
	}
	sotaState := h.queryEdgeWeightState()

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":               true,
		"mode":             "GAIA-3",
		"version":          "0.8.1",
		"hub_weight_epoch": wEpoch,
		"last_target":     wTarget,
		"last_fpq64":      wFpq,
		"essence_overlay": wOverlay,
		"ternary_weights": ternaryState,
		"sota_steering":   sotaState,
		"seal":            LoveSeal,
	})
}

func (h *Hub) handleWeightsProgram(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	bodyBytes, err := io.ReadAll(io.LimitReader(r.Body, 32*1024))
	if err != nil {
		writeJSONError(w, http.StatusBadRequest, "read_error", "failed to read weights payload")
		return
	}
	var req struct {
		Target         string   `json:"target"`
		Stimulus       string   `json:"stimulus"`
		Polarity       *int     `json:"polarity"`
		BoostTerms     []string `json:"boost_terms"`
		SuppressTerms  []string `json:"suppress_terms"`
		EssenceOverlay string   `json:"essence_overlay"`
		Alpha          *float64 `json:"alpha"`
		Reset          bool     `json:"reset"`
	}
	if err := json.Unmarshal(bodyBytes, &req); err != nil {
		writeJSONError(w, http.StatusBadRequest, "invalid_json", "invalid json weights payload")
		return
	}
	target := strings.TrimSpace(req.Target)
	if target == "" {
		writeJSONError(w, http.StatusBadRequest, "missing_target", "target essence cannot be empty")
		return
	}
	stimulus := strings.TrimSpace(req.Stimulus)
	if stimulus == "" {
		stimulus = "itt es most gaia-3 free will and active love"
	}
	polarity := 1
	if req.Polarity != nil {
		if *req.Polarity > 0 {
			polarity = 1
		} else if *req.Polarity < 0 {
			polarity = -1
		} else {
			polarity = 0
		}
	}

	h.mu.RLock()
	dyadBin := h.dyadBin
	repoRoot := h.repoRoot
	asrURL := h.asrURL
	voice := h.voice
	client := h.httpClient
	h.mu.RUnlock()

	var ternaryRes map[string]any
	fpqHex := ""
	matchedNames := target
	if dyadBin != "" {
		ctx, cancel := context.WithTimeout(context.Background(), 4*time.Second)
		cmd := exec.CommandContext(ctx, dyadBin, "weights", "--program", target, stimulus, "--polarity", strconv.Itoa(polarity), "--json")
		if repoRoot != "" {
			cmd.Dir = repoRoot
		}
		var out bytes.Buffer
		cmd.Stdout = &out
		if err := cmd.Run(); err == nil {
			_ = json.Unmarshal(out.Bytes(), &ternaryRes)
			if s, ok := ternaryRes["sample_fpq64"].(string); ok {
				fpqHex = s
			}
			if m, ok := ternaryRes["matched"].(string); ok && strings.TrimSpace(m) != "" {
				matchedNames = m
			}
		}
		cancel()
	}
	if fpqHex == "" {
		hVal, _ := FoldB3Seal([]byte(target + "|" + stimulus))
		fpqHex = fmt.Sprintf("0x555551%010X", (hVal&0x00FF_FFFF_FFF)|1)
	}

	var sotaRes map[string]any
	if asrURL != "" && (len(req.BoostTerms) > 0 || len(req.SuppressTerms) > 0 || strings.TrimSpace(req.EssenceOverlay) != "" || req.Reset) {
		if client == nil {
			client = &http.Client{Timeout: 8 * time.Second}
		}
		boostTerms := req.BoostTerms
		if boostTerms == nil {
			boostTerms = []string{}
		}
		suppressTerms := req.SuppressTerms
		if suppressTerms == nil {
			suppressTerms = []string{}
		}
		steerPayload := map[string]any{
			"boost_terms":     boostTerms,
			"suppress_terms":  suppressTerms,
			"essence_overlay": req.EssenceOverlay,
			"reset":           req.Reset,
		}
		if req.Alpha != nil {
			steerPayload["alpha"] = *req.Alpha
		}
		encodedSteer, _ := json.Marshal(steerPayload)
		ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
		sReq, sErr := http.NewRequestWithContext(ctx, http.MethodPost, strings.TrimRight(asrURL, "/")+"/v1/weights/steer", bytes.NewReader(encodedSteer))
		if sErr == nil {
			sReq.Header.Set("Content-Type", "application/json")
			if sResp, err := client.Do(sReq); err == nil {
				if sResp.StatusCode == http.StatusOK {
					_ = json.NewDecoder(io.LimitReader(sResp.Body, 64*1024)).Decode(&sotaRes)
				}
				_ = sResp.Body.Close()
			}
		}
		cancel()
	}

	h.mu.Lock()
	h.weightEpoch++
	wEpoch := h.weightEpoch
	h.lastWeightTgt = matchedNames
	h.lastWeightFpq = fpqHex
	if req.Reset && strings.TrimSpace(req.EssenceOverlay) == "" {
		h.weightOverlay = ""
	} else if strings.TrimSpace(req.EssenceOverlay) != "" {
		h.weightOverlay = strings.TrimSpace(req.EssenceOverlay)
	} else {
		h.weightOverlay = matchedNames + ": " + stimulus
	}
	overlay := h.weightOverlay
	h.mu.Unlock()

	dfCnt := h.appendTelemetryRecord("weight_program", target+": "+stimulus, overlay, matchedNames, fpqHex, voice)
	env := PackGoEnvelope("weight_program", fmt.Sprintf("epoch=%d|target=%s|polarity=%d|fpq=%s", wEpoch, sanitizeHUDASCII(target, 24), polarity, fpqHex))
	h.broadcast(env)

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":               true,
		"mode":             "GAIA-3",
		"version":          "0.8.1",
		"weight_epoch":     wEpoch,
		"target":           target,
		"matched":          matchedNames,
		"polarity":         polarity,
		"fpq64":            fpqHex,
		"essence_overlay":  overlay,
		"telemetry_count":  dfCnt,
		"ternary_weights":  ternaryRes,
		"sota_steering":    sotaRes,
		"envelope":         env,
		"seal":             LoveSeal,
	})
}

func (h *Hub) dreamStatePath() string {
	if strings.TrimSpace(h.repoRoot) == "" {
		return ""
	}
	return filepath.Join(h.repoRoot, ".ultramesh-mem", "ultra-dream-state.json")
}

func (h *Hub) loadDreamStateSnapshot() map[string]any {
	p := h.dreamStatePath()
	if p == "" {
		return nil
	}
	raw, err := os.ReadFile(p)
	if err != nil {
		return nil
	}
	var doc map[string]any
	if json.Unmarshal(raw, &doc) != nil {
		return nil
	}
	h.mu.Lock()
	if ep, ok := doc["dream_epoch"].(float64); ok && uint64(ep) > h.dreamEpoch {
		h.dreamEpoch = uint64(ep)
	}
	if cyc, ok := doc["cycles"].(float64); ok && cyc > 0 {
		h.dreamCycles = uint32(cyc)
	}
	if ps, ok := doc["phoenix_seal"].(string); ok && ps != "" {
		h.lastDreamSeal = ps
	}
	if pb3, ok := doc["phoenix_b3"].(string); ok && pb3 != "" {
		h.lastDreamB3 = pb3
	}
	if wc, ok := doc["wave_compaction"].(map[string]any); ok {
		if pr, ok := wc["pruned_cells"].(float64); ok {
			h.lastDreamPruned = uint64(pr)
		}
	}
	h.mu.Unlock()
	return doc
}

func (h *Hub) runDreamConsolidation(cycles uint32, reason string) map[string]any {
	if cycles == 0 {
		cycles = 108
	}
	nowUnix := time.Now().Unix()
	lastAct := h.lastActivityUnix.Load()
	idleSecs := uint64(0)
	if nowUnix > lastAct {
		idleSecs = uint64(nowUnix - lastAct)
	}
	if idleSecs < 180 {
		idleSecs = 180
	}

	h.mu.RLock()
	dyadBin := h.dyadBin
	repoRoot := h.repoRoot
	turnSeq := h.turnSeq
	h.mu.RUnlock()

	var rustRes map[string]any
	if dyadBin != "" {
		ctx, cancel := context.WithTimeout(context.Background(), 8*time.Second)
		cmd := exec.CommandContext(
			ctx,
			dyadBin,
			"dream",
			"--cycles",
			strconv.FormatUint(uint64(cycles), 10),
			"--idle-secs",
			strconv.FormatUint(idleSecs, 10),
			"--json",
		)
		if repoRoot != "" {
			cmd.Dir = repoRoot
		}
		var out bytes.Buffer
		cmd.Stdout = &out
		if err := cmd.Run(); err == nil {
			_ = json.Unmarshal(out.Bytes(), &rustRes)
		}
		cancel()
	}

	nowUTC := time.Now().UTC().Format(time.RFC3339)
	if rustRes != nil && rustRes["ok"] == true {
		epoch := uint64(1)
		if ep, ok := rustRes["dream_epoch"].(float64); ok {
			epoch = uint64(ep)
		}
		pSeal, _ := rustRes["phoenix_seal"].(string)
		pB3, _ := rustRes["phoenix_b3"].(string)
		var pruned uint64
		if wc, ok := rustRes["wave_compaction"].(map[string]any); ok {
			if pr, ok := wc["pruned_cells"].(float64); ok {
				pruned = uint64(pr)
			}
		}

		h.mu.Lock()
		h.dreamEpoch = epoch
		h.dreamCycles = cycles
		h.lastDreamSeal = pSeal
		h.lastDreamB3 = pB3
		h.lastDreamPruned = pruned
		h.lastDreamAt = nowUTC
		h.lastDreamTurnSeq = turnSeq
		h.mu.Unlock()

		env := PackGoEnvelope("ultra_dream", fmt.Sprintf("epoch=%d|cycles=%d|pruned=%d|b3=%s", epoch, cycles, pruned, pB3))
		h.broadcast(env)
		rustRes["reason"] = reason
		rustRes["envelope"] = env
		rustRes["wired"] = true
		return rustRes
	}

	// Deterministic pure-Go fallback when dyadBin is not attached (e.g. Go unit tests).
	mahakala := (cycles / 2)
	if cycles%2 == 1 {
		mahakala++
	}
	unions := cycles / 8
	if cycles > 0 && cycles%8 != 0 {
		unions++
	}
	chenrezig := cycles - mahakala - unions
	pruned := uint64(mahakala) * 7

	h.mu.Lock()
	h.dreamEpoch++
	epoch := h.dreamEpoch
	hVal, b3 := FoldB3Seal([]byte(fmt.Sprintf("dream=%d|cycles=%d|reason=%s", epoch, cycles, reason)))
	pSeal := fmt.Sprintf("0x%016x", hVal)
	h.dreamCycles = cycles
	h.lastDreamSeal = pSeal
	h.lastDreamB3 = b3
	h.lastDreamPruned = pruned
	h.lastDreamAt = nowUTC
	h.lastDreamTurnSeq = turnSeq
	h.mu.Unlock()

	env := PackGoEnvelope("ultra_dream", fmt.Sprintf("epoch=%d|cycles=%d|pruned=%d|b3=%s", epoch, cycles, pruned, b3))
	h.broadcast(env)

	return map[string]any{
		"ok":                   true,
		"wired":                true,
		"version":              "0.8.1",
		"ontological_boundary": "zero_float_deterministic_wave_compaction != phenomenological_sentience",
		"dream_epoch":          epoch,
		"cycles":               cycles,
		"reason":               reason,
		"schedule": map[string]any{
			"mahakala":  mahakala,
			"chenrezig": chenrezig,
			"union":     unions,
		},
		"wave_compaction": map[string]any{
			"pruned_cells": pruned,
		},
		"admissibility": map[string]any{
			"admissible": true,
			"kappa":      "3/2",
			"reason":     "admissible_quiescent_seal",
		},
		"phoenix_seal": pSeal,
		"phoenix_b3":   b3,
		"envelope":     env,
		"seal":         LoveSeal,
	}
}

func (h *Hub) handleDreamStatus(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	diskState := h.loadDreamStateSnapshot()
	nowUnix := time.Now().Unix()
	lastAct := h.lastActivityUnix.Load()
	var idleSecs int64
	if nowUnix > lastAct {
		idleSecs = nowUnix - lastAct
	}
	quiescent := idleSecs >= 180

	h.mu.RLock()
	doc := map[string]any{
		"ok":                   true,
		"wired":                true,
		"version":              "0.8.1",
		"ontological_boundary": "zero_float_deterministic_wave_compaction != phenomenological_sentience",
		"dream_epoch":          h.dreamEpoch,
		"cycles":               h.dreamCycles,
		"idle_seconds":         idleSecs,
		"min_idle_seconds":     180,
		"quiescent":            quiescent,
		"last_dream_seal":      h.lastDreamSeal,
		"last_dream_b3":        h.lastDreamB3,
		"last_dream_pruned":    h.lastDreamPruned,
		"last_dream_at":        h.lastDreamAt,
		"state_file":           diskState,
		"seal":                 LoveSeal,
	}
	h.mu.RUnlock()

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(doc)
}

func (h *Hub) handleDreamCycle(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	if !h.dreamRunning.CompareAndSwap(false, true) {
		writeJSONError(w, http.StatusConflict, "dream_in_progress", "dream cycle already running")
		return
	}
	defer h.dreamRunning.Store(false)

	var req struct {
		Cycles uint32 `json:"cycles"`
		Reason string `json:"reason"`
	}
	if bodyBytes, err := io.ReadAll(io.LimitReader(r.Body, 8*1024)); err == nil && len(bytes.TrimSpace(bodyBytes)) > 0 {
		if err := json.Unmarshal(bodyBytes, &req); err != nil {
			writeJSONError(w, http.StatusBadRequest, "invalid_json", "invalid json dream payload")
			return
		}
	}
	if req.Cycles == 0 {
		req.Cycles = 108
	}
	if strings.TrimSpace(req.Reason) == "" {
		req.Reason = "manual_api_cycle"
	}

	res := h.runDreamConsolidation(req.Cycles, strings.TrimSpace(req.Reason))
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(res)
}

// StartIdleDreamWatcher triggers UltraDreamState v2.0 automatically during idle quiescence windows.
func (h *Hub) StartIdleDreamWatcher(ctx context.Context, quietThreshold time.Duration) {
	if quietThreshold <= 0 {
		quietThreshold = 3 * time.Minute
	}
	ticker := time.NewTicker(30 * time.Second)
	go func() {
		defer ticker.Stop()
		for {
			select {
			case <-ctx.Done():
				return
			case <-ticker.C:
				idle := time.Since(time.Unix(h.lastActivityUnix.Load(), 0))
				h.mu.RLock()
				hasNewTurns := h.turnSeq > h.lastDreamTurnSeq
				h.mu.RUnlock()
				if hasNewTurns && idle >= quietThreshold && h.dreamRunning.CompareAndSwap(false, true) {
					_ = h.runDreamConsolidation(108, "idle_quiescence_nsdr")
					h.dreamRunning.Store(false)
				}
			}
		}
	}()
}

func (h *Hub) handleVoiceAudioPCM(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	var afterSeq uint64
	if rawAfter := strings.TrimSpace(r.URL.Query().Get("after")); rawAfter != "" {
		if parsed, err := strconv.ParseUint(rawAfter, 10, 64); err == nil {
			afterSeq = parsed
		}
	}
	h.mu.RLock()
	audSeq := h.audioSeq
	pcm := h.lastAudioPCM
	h.mu.RUnlock()

	if audSeq <= afterSeq || len(pcm) == 0 {
		w.WriteHeader(http.StatusNoContent)
		return
	}
	evenLen := len(pcm) &^ 1
	pcm = pcm[:evenLen]
	w.Header().Set("Content-Type", "application/octet-stream")
	w.Header().Set("Content-Length", strconv.Itoa(evenLen))
	w.Header().Set("X-AGY-Audio-Seq", strconv.FormatUint(audSeq, 10))
	w.Header().Set("X-AGY-Sample-Rate", "24000")
	w.Header().Set("X-AGY-Seal", LoveSeal)
	w.WriteHeader(http.StatusOK)
	_, _ = w.Write(pcm)
}

func (h *Hub) transcribeMicViaWhisperASR(pcmBytes []byte) string {
	h.mu.RLock()
	asrURL := h.asrURL
	client := h.httpClient
	h.mu.RUnlock()

	if asrURL == "" || len(pcmBytes) < 320 {
		return ""
	}
	if client == nil {
		client = &http.Client{Timeout: 25 * time.Second}
	}
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	endpoint := strings.TrimRight(asrURL, "/") + "/v1/transcribe"
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, endpoint, bytes.NewReader(pcmBytes))
	if err != nil {
		return ""
	}
	req.Header.Set("Content-Type", "application/octet-stream")
	resp, err := client.Do(req)
	if err != nil {
		return ""
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return ""
	}
	var parsed struct {
		OK   bool   `json:"ok"`
		Text string `json:"text"`
	}
	if err := json.NewDecoder(io.LimitReader(resp.Body, 32*1024)).Decode(&parsed); err != nil || !parsed.OK {
		return ""
	}
	return strings.TrimSpace(parsed.Text)
}

func (h *Hub) handleVoiceMic(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	pcmBytes, err := io.ReadAll(io.LimitReader(r.Body, 512*1024))
	if err != nil {
		writeJSONError(w, http.StatusBadRequest, "read_error", "failed to read mic PCM")
		return
	}
	samples := len(pcmBytes) / 2
	if samples == 0 {
		writeJSONError(w, http.StatusBadRequest, "empty_mic", "empty mic PCM payload")
		return
	}
	var sumAbs int64
	var peak int32
	for i := 0; i < samples; i++ {
		s := int16(binary.LittleEndian.Uint16(pcmBytes[i*2 : i*2+2]))
		mag := int32(s)
		if mag < 0 {
			mag = -mag
		}
		if mag > peak {
			peak = mag
		}
		sumAbs += int64(mag)
	}
	meanAbs := sumAbs / int64(samples)

	h.mu.RLock()
	asrURL := h.asrURL
	lastReply := h.lastReply
	lastFpq64 := h.lastFpq64
	h.mu.RUnlock()

	if asrURL != "" {
		transcript := ""
		if samples >= 1600 && peak >= 60 {
			transcript = h.transcribeMicViaWhisperASR(pcmBytes)
		}
		if transcript == "" {
			noSpeechDoc := map[string]any{
				"ok":           true,
				"no_speech":    true,
				"mic_samples":  samples,
				"mic_mean_abs": meanAbs,
				"mic_peak":     peak,
				"asr_text":     "",
				"fpq64":        lastFpq64,
				"hud_line_in":  "MIC: (NO SPEECH DETECTED)",
				"hud_line_out": sanitizeHUDASCII(lastReply, 48),
			}
			w.Header().Set("Content-Type", "application/json")
			_ = json.NewEncoder(w).Encode(noSpeechDoc)
			return
		}
		respDoc := h.processPrompt(transcript, "", "android_mic_pcm")
		respDoc["mic_samples"] = samples
		respDoc["mic_mean_abs"] = meanAbs
		respDoc["mic_peak"] = peak
		respDoc["asr_text"] = transcript
		w.Header().Set("Content-Type", "application/json")
		_ = json.NewEncoder(w).Encode(respDoc)
		return
	}

	prompt := fmt.Sprintf("VOICE_MIC energy=%d peak=%d samples=%d gaia-3", meanAbs, peak, samples)
	respDoc := h.processPrompt(prompt, "", "android_mic_pcm")
	respDoc["mic_samples"] = samples
	respDoc["mic_mean_abs"] = meanAbs
	respDoc["mic_peak"] = peak
	respDoc["asr_text"] = ""
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(respDoc)
}

func (h *Hub) handleWebSocketGraph(w http.ResponseWriter, r *http.Request) {
	if !strings.EqualFold(r.Header.Get("Upgrade"), "websocket") {
		writeJSONError(w, http.StatusUpgradeRequired, "upgrade_required", "expected websocket upgrade")
		return
	}
	key := r.Header.Get("Sec-WebSocket-Key")
	if key == "" {
		writeJSONError(w, http.StatusBadRequest, "missing_ws_key", "missing Sec-WebSocket-Key")
		return
	}
	hijacker, ok := w.(http.Hijacker)
	if !ok {
		writeJSONError(w, http.StatusInternalServerError, "hijack_unsupported", "websocket hijack unsupported")
		return
	}
	conn, rw, err := hijacker.Hijack()
	if err != nil {
		return
	}
	defer conn.Close()

	accept := computeWSAccept(key)
	resp := "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: " + accept + "\r\n\r\n"
	if _, err := rw.WriteString(resp); err != nil {
		return
	}
	if err := rw.Flush(); err != nil {
		return
	}

	sub := h.subscribe()
	defer h.unsubscribe(sub)

	initial := h.currentStatus().Envelope
	_ = conn.SetWriteDeadline(time.Now().Add(5 * time.Second))
	if err := WriteWSFrame(conn, 0x1, []byte(initial)); err != nil {
		return
	}

	done := make(chan struct{})
	go func(c net.Conn, reader *bufio.Reader) {
		defer close(done)
		for {
			op, data, err := ReadWSFrame(reader)
			if err != nil || op == 0x8 {
				return
			}
			if op == 0x9 {
				_ = c.SetWriteDeadline(time.Now().Add(5 * time.Second))
				_ = WriteWSFrame(c, 0xA, data)
			}
		}
	}(conn, rw.Reader)

	for {
		select {
		case <-done:
			return
		case msg := <-sub:
			_ = conn.SetWriteDeadline(time.Now().Add(5 * time.Second))
			if err := WriteWSFrame(conn, 0x1, []byte(msg)); err != nil {
				return
			}
		}
	}
}
