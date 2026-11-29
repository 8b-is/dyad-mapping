package ultrawire

import (
	"bufio"
	"bytes"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"
)

const (
	rustDogfoodEnvelope = `<~~0o0|ANDROID_AGY:{<3,<3,<3}+1|b3:0T1110010|pTrn:-----++--0---++++++++---|kind:dogfood|{"target":"aarch64-linux-android","seal":"{<3,<3,<3}+1","seq":6,"voice":"am_michael","sample_rate_hz":24000,"opus_frames_20ms":42,"asr_raw":"tavesz bachtalo agy","asr_corrected":"tavesz bachtalo, bachtalo tavesz agy","dpo_pair":true,"wifakerf":"0x5F745302BDDBB7DE","ambient_db":38,"motion":"stationary","battery_permille":860,"thermal_mk":305150,"mempalace_recalls":3,"outcome_trit":1}|0o0~~>`
	rustWireEnvelope    = `<~~0o0|ANDROID_AGY:{<3,<3,<3}+1|b3:0101011T0|pTrn:00--+++0-+-00+0+00--++--|kind:wire|target=aarch64-linux-android|mp_port=true|hermes_port=true|hermes_pid=36494|seal={<3,<3,<3}+1|0o0~~>`
)

func TestRustGoB3SealParity(t *testing.T) {
	kind, payload, err := VerifyGoEnvelope(rustDogfoodEnvelope)
	if err != nil {
		t.Fatalf("VerifyGoEnvelope failed on Rust dogfood envelope: %v", err)
	}
	if kind != "dogfood" || !strings.Contains(payload, `"dpo_pair":true`) {
		t.Fatalf("unexpected dogfood parse: kind=%q payload=%q", kind, payload)
	}

	wireKind, wirePayload, err := VerifyGoEnvelope(rustWireEnvelope)
	if err != nil {
		t.Fatalf("VerifyGoEnvelope failed on Rust wire envelope: %v", err)
	}
	if wireKind != "wire" || !strings.Contains(wirePayload, "target=aarch64-linux-android") {
		t.Fatalf("unexpected wire parse: kind=%q payload=%q", wireKind, wirePayload)
	}

	tampered := strings.Replace(rustDogfoodEnvelope, "am_michael", "tampered_v", 1)
	if _, _, err := VerifyGoEnvelope(tampered); err == nil {
		t.Fatal("expected VerifyGoEnvelope to reject tampered envelope")
	}

	env := PackGoEnvelope("heartbeat", "android=arm64|seal={\"ok\":true}")
	k2, p2, err := VerifyGoEnvelope(env)
	if err != nil || k2 != "heartbeat" || !strings.Contains(p2, "android=arm64") {
		t.Fatalf("PackGoEnvelope roundtrip failed: kind=%q payload=%q err=%v", k2, p2, err)
	}

	// Hardened envelope checks: invalid kind, forbidden terminator injection, bad b3/pTrn alphabets.
	sanitized := PackGoEnvelope("bad kind!", "split|0o0~~>x\nnext")
	sk, sp, err := VerifyGoEnvelope(sanitized)
	if err != nil || sk != "bad_kind_" || strings.Contains(sp, "|0o0~~>") || strings.Contains(sp, "\n") {
		t.Fatalf("sanitization failed: kind=%q payload=%q err=%v", sk, sp, err)
	}
	badPtrn := strings.Replace(rustDogfoodEnvelope, "pTrn:-----++--0---++++++++---", "pTrn:BAD!TRITS000000000000000", 1)
	if _, _, err := VerifyGoEnvelope(badPtrn); err == nil {
		t.Fatal("expected VerifyGoEnvelope to reject invalid pTrn alphabet")
	}
}

func TestStatusVoiceAndDogfoodIngest(t *testing.T) {
	dfPath := filepath.Join(t.TempDir(), "dogfood.jsonl")
	hub := NewHub("am_michael", dfPath)
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	resp, err := http.Get(srv.URL + "/v1/wire/status")
	if err != nil {
		t.Fatalf("GET status failed: %v", err)
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		t.Fatalf("GET status code = %d", resp.StatusCode)
	}
	var st statusPayload
	if err := json.NewDecoder(resp.Body).Decode(&st); err != nil {
		t.Fatalf("decode status: %v", err)
	}
	if st.Target != AndroidTarget || st.Stack != "rust+arm64-asm+golang" || st.Voice != "am_michael" {
		t.Fatalf("unexpected status: %+v", st)
	}
	if _, _, err := VerifyGoEnvelope(st.Envelope); err != nil {
		t.Fatalf("status envelope verify failed: %v", err)
	}

	badResp, err := http.Post(srv.URL+"/v1/voice/select", "application/json", strings.NewReader(`{"voice":"closed_voice"}`))
	if err != nil {
		t.Fatalf("POST invalid voice failed: %v", err)
	}
	badBody, _ := io.ReadAll(badResp.Body)
	_ = badResp.Body.Close()
	if badResp.StatusCode != http.StatusBadRequest || !strings.Contains(string(badBody), `"code":"invalid_voice"`) {
		t.Fatalf("expected JSON 400 invalid_voice, got %d body=%s", badResp.StatusCode, string(badBody))
	}

	okResp, err := http.Post(srv.URL+"/v1/voice/select", "application/json", strings.NewReader(`{"voice":"bm_george"}`))
	if err != nil {
		t.Fatalf("POST bm_george failed: %v", err)
	}
	_ = okResp.Body.Close()
	if okResp.StatusCode != http.StatusOK {
		t.Fatalf("expected 200 on bm_george, got %d", okResp.StatusCode)
	}

	ingResp, err := http.Post(srv.URL+"/v1/dogfood/ingest", "text/plain", bytes.NewBufferString(rustDogfoodEnvelope))
	if err != nil {
		t.Fatalf("POST dogfood failed: %v", err)
	}
	ingBody, _ := io.ReadAll(ingResp.Body)
	_ = ingResp.Body.Close()
	if ingResp.StatusCode != http.StatusOK {
		t.Fatalf("POST dogfood status=%d body=%s", ingResp.StatusCode, string(ingBody))
	}

	rawFile, err := os.ReadFile(dfPath)
	if err != nil {
		t.Fatalf("read dogfood file: %v", err)
	}
	if !strings.Contains(string(rawFile), "tavesz bachtalo, bachtalo tavesz agy") {
		t.Fatalf("dogfood jsonl missing expected record: %s", string(rawFile))
	}
}

func TestWebSocketAgyGraphStream(t *testing.T) {
	dfPath := filepath.Join(t.TempDir(), "ws_dogfood.jsonl")
	hub := NewHub("am_michael", dfPath)
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	addr := strings.TrimPrefix(srv.URL, "http://")
	conn, err := net.DialTimeout("tcp", addr, 2*time.Second)
	if err != nil {
		t.Fatalf("dial ws failed: %v", err)
	}
	defer conn.Close()
	_ = conn.SetDeadline(time.Now().Add(3 * time.Second))

	req := fmt.Sprintf(
		"GET /ws/agy-graph HTTP/1.1\r\nHost: %s\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n",
		addr,
	)
	if _, err := conn.Write([]byte(req)); err != nil {
		t.Fatalf("write ws upgrade: %v", err)
	}

	reader := bufio.NewReader(conn)
	statusLine, err := reader.ReadString('\n')
	if err != nil || !strings.Contains(statusLine, "101") {
		t.Fatalf("unexpected ws status line %q err=%v", statusLine, err)
	}
	var acceptSeen string
	for {
		line, err := reader.ReadString('\n')
		if err != nil {
			t.Fatalf("read ws header: %v", err)
		}
		if line == "\r\n" {
			break
		}
		if strings.HasPrefix(strings.ToLower(line), "sec-websocket-accept:") {
			acceptSeen = strings.TrimSpace(strings.SplitN(line, ":", 2)[1])
		}
	}
	if acceptSeen != "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=" {
		t.Fatalf("bad Sec-WebSocket-Accept: %q", acceptSeen)
	}

	op, initialMsg, err := ReadWSFrame(reader)
	if err != nil || op != 0x1 {
		t.Fatalf("read initial ws frame failed: op=%d err=%v", op, err)
	}
	kind, _, err := VerifyGoEnvelope(string(initialMsg))
	if err != nil || kind != "status" {
		t.Fatalf("initial ws envelope invalid: kind=%q err=%v msg=%s", kind, err, string(initialMsg))
	}

	resp, err := http.Post(srv.URL+"/v1/dogfood/ingest", "text/plain", bytes.NewBufferString(rustDogfoodEnvelope))
	if err != nil {
		t.Fatalf("POST dogfood failed: %v", err)
	}
	_ = resp.Body.Close()

	op2, pulseMsg, err := ReadWSFrame(reader)
	if err != nil || op2 != 0x1 {
		t.Fatalf("read pulse ws frame failed: op=%d err=%v", op2, err)
	}
	pulseKind, pulsePayload, err := VerifyGoEnvelope(string(pulseMsg))
	if pulseKind != "dogfood_pulse" || err != nil || !strings.Contains(pulsePayload, "count=1") {
		t.Fatalf("pulse ws envelope invalid: kind=%q payload=%q err=%v", pulseKind, pulsePayload, err)
	}
}

func TestConcurrentDogfoodIngestUnderRace(t *testing.T) {
	dfPath := filepath.Join(t.TempDir(), "concurrent.jsonl")
	hub := NewHub("am_michael", dfPath)
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	var wg sync.WaitGroup
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func(id int) {
			defer wg.Done()
			payload := fmt.Sprintf("worker=%d|voice=am_michael|trit=1", id)
			env := PackGoEnvelope("dogfood", payload)
			resp, err := http.Post(srv.URL+"/v1/dogfood/ingest", "text/plain", strings.NewReader(env))
			if err == nil {
				_ = resp.Body.Close()
			}
		}(g)
	}
	wg.Wait()

	raw, err := os.ReadFile(dfPath)
	if err != nil {
		t.Fatalf("read concurrent jsonl: %v", err)
	}
	lines := strings.Split(strings.TrimSpace(string(raw)), "\n")
	if len(lines) != 8 {
		t.Fatalf("expected 8 atomic lines under concurrency, got %d", len(lines))
	}
}

func TestM8ARustParityPercolationAndEpochGate(t *testing.T) {
	const rustM8AHex = "4d38413101000f00010000000000000003000000000000000200000000000000871e210000000000cea1c4524c13fc00e7e20e0000000000a718becd3dbb3479"
	rawRust, err := hex.DecodeString(rustM8AHex)
	if err != nil || len(rawRust) != M8AFrameBytes {
		t.Fatalf("bad rust golden hex: err=%v len=%d", err, len(rawRust))
	}

	frame, err := DecodeAndVerifyM8A(rawRust)
	if err != nil {
		t.Fatalf("DecodeAndVerifyM8A failed on Rust golden frame: %v", err)
	}
	if frame.Epoch != 1 || frame.KappaNum != 3 || frame.KappaDen != 2 || !frame.CollapseAllowed() {
		t.Fatalf("unexpected decoded frame: %+v", frame)
	}
	if frame.WaveRootHash != 0x00fc134c52c4a1ce || frame.SealHash != 0x7934bb3dcdbe18a7 {
		t.Fatalf("wave_root=0x%016x seal=0x%016x", frame.WaveRootHash, frame.SealHash)
	}

	hub := NewHub("am_michael", filepath.Join(t.TempDir(), "m8a_df.jsonl"))
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	// Empty M8A returns 404 JSON error.
	emptyResp, err := http.Get(srv.URL + "/v1/m8a/latest")
	if err != nil {
		t.Fatalf("GET latest: %v", err)
	}
	_ = emptyResp.Body.Close()
	if emptyResp.StatusCode != http.StatusNotFound {
		t.Fatalf("expected 404 before ingest, got %d", emptyResp.StatusCode)
	}

	// Supercritical kappa = 5/2 must be refused with 409 percolation_refused.
	superFrame := EncodeM8A(M8AFrame{
		Version:  M8AVersion,
		Flags:    M8AFlagParityOK,
		Epoch:    1,
		KappaNum: 5,
		KappaDen: 2,
	})
	refResp, err := http.Post(srv.URL+"/v1/m8a/ingest", "application/octet-stream", bytes.NewReader(superFrame[:]))
	if err != nil {
		t.Fatalf("POST super m8a: %v", err)
	}
	refBody, _ := io.ReadAll(refResp.Body)
	_ = refResp.Body.Close()
	if refResp.StatusCode != http.StatusConflict || !strings.Contains(string(refBody), "percolation_refused") {
		t.Fatalf("expected 409 percolation_refused, got %d body=%s", refResp.StatusCode, string(refBody))
	}

	// Valid epoch 1 Rust golden capsule succeeds and serves byte-identical /v1/m8a/latest.
	okResp, err := http.Post(srv.URL+"/v1/m8a/ingest", "application/octet-stream", bytes.NewReader(rawRust))
	if err != nil {
		t.Fatalf("POST rust m8a: %v", err)
	}
	_ = okResp.Body.Close()
	if okResp.StatusCode != http.StatusOK {
		t.Fatalf("expected 200 on epoch 1 m8a, got %d", okResp.StatusCode)
	}

	latestResp, err := http.Get(srv.URL + "/v1/m8a/latest")
	if err != nil {
		t.Fatalf("GET latest after ingest: %v", err)
	}
	gotBytes, _ := io.ReadAll(latestResp.Body)
	_ = latestResp.Body.Close()
	if !bytes.Equal(gotBytes, rawRust) {
		t.Fatal("resurrected .m8a bytes diverged from Rust capsule")
	}

	// Replaying epoch 1 must return 409 stale_epoch.
	replayResp, err := http.Post(srv.URL+"/v1/m8a/ingest", "application/octet-stream", bytes.NewReader(rawRust))
	if err != nil {
		t.Fatalf("POST replay m8a: %v", err)
	}
	replayBody, _ := io.ReadAll(replayResp.Body)
	_ = replayResp.Body.Close()
	if replayResp.StatusCode != http.StatusConflict || !strings.Contains(string(replayBody), "stale_epoch") {
		t.Fatalf("expected 409 stale_epoch, got %d body=%s", replayResp.StatusCode, string(replayBody))
	}
}

func TestGaia3SessionPromptAudioAndMicRoutes(t *testing.T) {
	dfPath := filepath.Join(t.TempDir(), "gaia_tele.jsonl")
	hub := NewHubWithGaia("bm_george", dfPath, "", "")
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	// 1. Live session endpoint exposes initial GAIA-3 state.
	liveResp, err := http.Get(srv.URL + "/v1/session/live")
	if err != nil {
		t.Fatalf("GET /v1/session/live: %v", err)
	}
	var liveDoc map[string]any
	if err := json.NewDecoder(liveResp.Body).Decode(&liveDoc); err != nil {
		t.Fatalf("decode session/live: %v", err)
	}
	_ = liveResp.Body.Close()
	if liveDoc["mode"] != "GAIA-3" || liveDoc["voice"] != "bm_george" {
		t.Fatalf("unexpected liveDoc: %+v", liveDoc)
	}

	// 2. Submitting a prompt advances turn_seq, synthesizes audio, and writes telemetry JSONL.
	pResp, err := http.Post(
		srv.URL+"/v1/session/prompt",
		"application/json",
		strings.NewReader(`{"prompt":"three little birds one love","voice":"am_adam"}`),
	)
	if err != nil {
		t.Fatalf("POST /v1/session/prompt: %v", err)
	}
	var pDoc map[string]any
	if err := json.NewDecoder(pResp.Body).Decode(&pDoc); err != nil {
		t.Fatalf("decode session/prompt: %v", err)
	}
	_ = pResp.Body.Close()
	if pResp.StatusCode != http.StatusOK || pDoc["ok"] != true || pDoc["voice"] != "am_adam" {
		t.Fatalf("unexpected prompt response: %d %+v", pResp.StatusCode, pDoc)
	}

	// 3. Fetching /v1/voice/audio.pcm yields non-empty PCM16, and ?after=<seq> yields 204.
	aResp, err := http.Get(srv.URL + "/v1/voice/audio.pcm")
	if err != nil {
		t.Fatalf("GET audio.pcm: %v", err)
	}
	pcmGot, _ := io.ReadAll(aResp.Body)
	_ = aResp.Body.Close()
	if aResp.StatusCode != http.StatusOK || len(pcmGot) < 8000 {
		t.Fatalf("expected PCM16 audio >= 8000B, got status=%d len=%d", aResp.StatusCode, len(pcmGot))
	}
	if sr := aResp.Header.Get("X-AGY-Sample-Rate"); sr != "24000" {
		t.Fatalf("expected X-AGY-Sample-Rate=24000, got %q", sr)
	}
	audSeq := aResp.Header.Get("X-AGY-Audio-Seq")
	pollResp, err := http.Get(srv.URL + "/v1/voice/audio.pcm?after=" + audSeq)
	if err != nil {
		t.Fatalf("GET audio.pcm?after: %v", err)
	}
	_ = pollResp.Body.Close()
	if pollResp.StatusCode != http.StatusNoContent {
		t.Fatalf("expected 204 when caught up, got %d", pollResp.StatusCode)
	}

	// 4. Mic PCM ingest computes energy/zcr and advances turn + telemetry log.
	micPCM := SynthesizeGaiaChimePCM16(2, "am_adam")
	mResp, err := http.Post(srv.URL+"/v1/voice/mic", "application/octet-stream", bytes.NewReader(micPCM))
	if err != nil {
		t.Fatalf("POST /v1/voice/mic: %v", err)
	}
	var mDoc map[string]any
	if err := json.NewDecoder(mResp.Body).Decode(&mDoc); err != nil {
		t.Fatalf("decode voice/mic: %v", err)
	}
	_ = mResp.Body.Close()
	if mResp.StatusCode != http.StatusOK || mDoc["ok"] != true {
		t.Fatalf("unexpected mic response: %d %+v", mResp.StatusCode, mDoc)
	}

	teleRaw, err := os.ReadFile(dfPath)
	if err != nil {
		t.Fatalf("read telemetry file: %v", err)
	}
	if !strings.Contains(string(teleRaw), "orpo_pair") || !strings.Contains(string(teleRaw), "VOICE_MIC") {
		t.Fatalf("telemetry missing expected GAIA-3 prompt/mic records: %s", string(teleRaw))
	}
}

func TestLiveWeightProgrammingRoutes(t *testing.T) {
	dfPath := filepath.Join(t.TempDir(), "weights_tele.jsonl")
	hub := NewHubWithGaia("am_michael", dfPath, "", "")
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	// 1. Initial GET /v1/weights/status returns ok=true.
	stResp, err := http.Get(srv.URL + "/v1/weights/status")
	if err != nil {
		t.Fatalf("GET /v1/weights/status: %v", err)
	}
	var stDoc map[string]any
	if err := json.NewDecoder(stResp.Body).Decode(&stDoc); err != nil {
		t.Fatalf("decode weights/status: %v", err)
	}
	_ = stResp.Body.Close()
	if stDoc["ok"] != true || stDoc["version"] != "0.8.1" {
		t.Fatalf("unexpected weights/status: %+v", stDoc)
	}

	// 2. Empty target returns 400 missing_target.
	badResp, err := http.Post(srv.URL+"/v1/weights/program", "application/json", strings.NewReader(`{"target":"   "}`))
	if err != nil {
		t.Fatalf("POST empty target: %v", err)
	}
	_ = badResp.Body.Close()
	if badResp.StatusCode != http.StatusBadRequest {
		t.Fatalf("expected 400 on empty target, got %d", badResp.StatusCode)
	}

	// 3. Valid POST /v1/weights/program advances weight_epoch, stores telemetry, and verifies envelope.
	pResp, err := http.Post(
		srv.URL+"/v1/weights/program",
		"application/json",
		strings.NewReader(`{"target":"Matyas","stimulus":"Bibliotheca Corviniana justice in disguise","polarity":1,"essence_overlay":"fairness in plain clothes"}`),
	)
	if err != nil {
		t.Fatalf("POST /v1/weights/program: %v", err)
	}
	var pDoc map[string]any
	if err := json.NewDecoder(pResp.Body).Decode(&pDoc); err != nil {
		t.Fatalf("decode weights/program: %v", err)
	}
	_ = pResp.Body.Close()
	if pResp.StatusCode != http.StatusOK || pDoc["ok"] != true || pDoc["essence_overlay"] != "fairness in plain clothes" {
		t.Fatalf("unexpected weights/program response: %d %+v", pResp.StatusCode, pDoc)
	}
	env, _ := pDoc["envelope"].(string)
	if kind, payload, err := VerifyGoEnvelope(env); err != nil || kind != "weight_program" || !strings.Contains(payload, "epoch=1") {
		t.Fatalf("invalid weight_program envelope: kind=%q payload=%q err=%v", kind, payload, err)
	}

	teleRaw, err := os.ReadFile(dfPath)
	if err != nil {
		t.Fatalf("read weight telemetry: %v", err)
	}
	if !strings.Contains(string(teleRaw), `"kind":"weight_program"`) {
		t.Fatalf("expected weight_program telemetry record, got %s", string(teleRaw))
	}
}

func TestUltraDreamStateRoutes(t *testing.T) {
	dfPath := filepath.Join(t.TempDir(), "dream_tele.jsonl")
	hub := NewHubWithGaia("am_michael", dfPath, "", "")
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	stResp, err := http.Get(srv.URL + "/v1/dream/status")
	if err != nil {
		t.Fatalf("GET /v1/dream/status: %v", err)
	}
	var stDoc map[string]any
	if err := json.NewDecoder(stResp.Body).Decode(&stDoc); err != nil {
		t.Fatalf("decode dream/status: %v", err)
	}
	_ = stResp.Body.Close()
	if stDoc["ok"] != true || stDoc["wired"] != true || stDoc["version"] != "0.8.1" {
		t.Fatalf("unexpected dream/status: %+v", stDoc)
	}

	cResp, err := http.Post(srv.URL+"/v1/dream/cycle", "application/json", strings.NewReader(`{"cycles":108,"reason":"test_mahakala_puja"}`))
	if err != nil {
		t.Fatalf("POST /v1/dream/cycle: %v", err)
	}
	var cDoc map[string]any
	if err := json.NewDecoder(cResp.Body).Decode(&cDoc); err != nil {
		t.Fatalf("decode dream/cycle: %v", err)
	}
	_ = cResp.Body.Close()
	if cResp.StatusCode != http.StatusOK || cDoc["ok"] != true {
		t.Fatalf("unexpected dream/cycle status=%d doc=%+v", cResp.StatusCode, cDoc)
	}
	sched, _ := cDoc["schedule"].(map[string]any)
	if sched["mahakala"] != float64(54) || sched["chenrezig"] != float64(40) || sched["union"] != float64(14) {
		t.Fatalf("unexpected 108-cycle schedule: %+v", sched)
	}
	env, _ := cDoc["envelope"].(string)
	if kind, payload, err := VerifyGoEnvelope(env); err != nil || kind != "ultra_dream" || !strings.Contains(payload, "cycles=108") {
		t.Fatalf("invalid ultra_dream envelope: kind=%q payload=%q err=%v", kind, payload, err)
	}
}

func TestHomePodControlAndEnvSentinelHelpers(t *testing.T) {
	dfPath := filepath.Join(t.TempDir(), "homepod_tele.jsonl")
	hub := NewHubWithGaia("am_michael", dfPath, "", "")

	// Mock hardware / AirPlay runners so tests remain fast, hermetic, and never disturb live room audio.
	var mockVol atomic.Int64
	mockVol.Store(42)
	var mockSel atomic.Bool
	hub.homepod.probePortFn = func(host string, port int) bool {
		return host == HomePodDefaultHost && (port == HomePodAirPlayPort || port == HomePodHAPPort)
	}
	hub.homepod.runOsaFn = func(timeout time.Duration, script string) (string, error) {
		if strings.Contains(script, "set selected") {
			mockSel.Store(strings.Contains(script, "to true"))
			return "", nil
		}
		if strings.Contains(script, "set sound volume") {
			if v, ok := ParseVolumeInteger(script); ok {
				mockVol.Store(int64(v))
			}
			return "", nil
		}
		return fmt.Sprintf("%t, %d", mockSel.Load(), mockVol.Load()), nil
	}
	hub.homepod.runAtvFn = func(timeout time.Duration, args ...string) (string, error) {
		joined := strings.Join(args, " ")
		if strings.HasPrefix(joined, "set_volume=") {
			if v, ok := ParseVolumeInteger(strings.TrimPrefix(joined, "set_volume=")); ok {
				mockVol.Store(int64(v))
			}
			return "", nil
		}
		return fmt.Sprintf("Device state: Playing\nTitle: Freedom Run\nArtist: Kyuss\n%d.0", mockVol.Load()), nil
	}

	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	// 1. GET /v1/homepod/status returns reachable HomePod mini + volume.
	stResp, err := http.Get(srv.URL + "/v1/homepod/status")
	if err != nil {
		t.Fatalf("GET /v1/homepod/status: %v", err)
	}
	var stDoc HomePodLiveSnapshot
	if err := json.NewDecoder(stResp.Body).Decode(&stDoc); err != nil {
		t.Fatalf("decode homepod/status: %v", err)
	}
	_ = stResp.Body.Close()
	if !stDoc.OK || !stDoc.AirPlayPort7000 || !stDoc.HAPSensor60163 || stDoc.Volume != 42 || !strings.Contains(stDoc.NowPlaying, "Kyuss") {
		t.Fatalf("unexpected homepod status: %+v", stDoc)
	}

	// 2. POST /v1/homepod/control sets volume and listener mode.
	cResp, err := http.Post(srv.URL+"/v1/homepod/control", "application/json", strings.NewReader(`{"action":"volume","volume":55}`))
	if err != nil {
		t.Fatalf("POST volume: %v", err)
	}
	var cDoc map[string]any
	if err := json.NewDecoder(cResp.Body).Decode(&cDoc); err != nil {
		t.Fatalf("decode volume resp: %v", err)
	}
	_ = cResp.Body.Close()
	if cDoc["ok"] != true || cDoc["volume"] != float64(55) {
		t.Fatalf("unexpected volume control resp: %+v", cDoc)
	}

	mResp, err := http.Post(srv.URL+"/v1/homepod/control", "application/json", strings.NewReader(`{"action":"mode","mode":"focus_silent"}`))
	if err != nil {
		t.Fatalf("POST mode: %v", err)
	}
	_ = mResp.Body.Close()
	if mResp.StatusCode != http.StatusOK {
		t.Fatalf("expected 200 on focus_silent mode, got %d", mResp.StatusCode)
	}

	// 3. POST /v1/grouploop/ingest writes telemetry and returns valid ANDROID_AGY envelope.
	glResp, err := http.Post(
		srv.URL+"/v1/grouploop/ingest",
		"application/json",
		strings.NewReader(`{"from":"Chris","jid":"120363999@g.us","text":"Ship MTK cache patch","hasKickstart":true}`),
	)
	if err != nil {
		t.Fatalf("POST grouploop/ingest: %v", err)
	}
	var glDoc map[string]any
	if err := json.NewDecoder(glResp.Body).Decode(&glDoc); err != nil {
		t.Fatalf("decode grouploop/ingest: %v", err)
	}
	_ = glResp.Body.Close()
	if glResp.StatusCode != http.StatusOK || glDoc["ok"] != true {
		t.Fatalf("unexpected grouploop ingest: %d %+v", glResp.StatusCode, glDoc)
	}
	env, _ := glDoc["envelope"].(string)
	if k, _, err := VerifyGoEnvelope(env); err != nil || k != "grouploop" {
		t.Fatalf("invalid grouploop envelope: kind=%q err=%v", k, err)
	}

	// 4. Noise gating, hallucination filtering, and wake classification helpers.
	if !IsNoiseTranscript("[BLANK_AUDIO]") || !IsNoiseTranscript("Thank you.") || IsNoiseTranscript("Hey dyad check the room") {
		t.Fatal("IsNoiseTranscript classification mismatch")
	}
	if k, arg := ClassifyTranscriptCommand("Mahakala meditation time"); k != "mode" || arg != ListenerModeFocusSilent {
		t.Fatalf("expected focus_silent mode trigger, got %s:%s", k, arg)
	}
	if k, arg := ClassifyTranscriptCommand("Hey dyad, report warm latency"); k != "voice_prompt" || arg != "report warm latency" {
		t.Fatalf("expected voice_prompt, got %s:%q", k, arg)
	}
	if k, arg := ClassifyTranscriptCommand("groupLoop: Chris please review the RL weights"); k != "grouploop" || arg != "Chris please review the RL weights" {
		t.Fatalf("expected grouploop, got %s:%q", k, arg)
	}
	if v, ok := ParseVolumeInteger("iTunes Store Identifier: 213508730\n41.9"); !ok || v != 42 {
		t.Fatalf("ParseVolumeInteger got (%d, %v)", v, ok)
	}
}

func BenchmarkDecodeVerifyM8AZeroAlloc(b *testing.B) {
	raw := EncodeM8A(M8AFrame{
		Version:  M8AVersion,
		Flags:    M8AFlagBonobo | M8AFlagCollapseOK | M8AFlagParityOK,
		Epoch:    1,
		KappaNum: 3,
		KappaDen: 2,
	})
	b.ReportAllocs()
	for b.Loop() {
		if _, err := DecodeAndVerifyM8A(raw[:]); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkFoldB3SealParts(b *testing.B) {
	b.ReportAllocs()
	for b.Loop() {
		_, _ = FoldB3SealParts("ANDROID_AGY:", LoveSeal, "|kind:dogfood|voice=am_michael")
	}
}

func BenchmarkPackGoEnvelope(b *testing.B) {
	b.ReportAllocs()
	for b.Loop() {
		_ = PackGoEnvelope("dogfood", "voice=am_michael|mempalace=56708|hermes=9119")
	}
}

func BenchmarkVerifyGoEnvelopeZeroAlloc(b *testing.B) {
	b.ReportAllocs()
	for b.Loop() {
		if _, _, err := VerifyGoEnvelope(rustDogfoodEnvelope); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkWriteWSFrame(b *testing.B) {
	b.ReportAllocs()
	payload := []byte(rustWireEnvelope)
	for b.Loop() {
		if err := WriteWSFrame(io.Discard, 0x1, payload); err != nil {
			b.Fatal(err)
		}
	}
}

func TestSmartGlassEndpoints(t *testing.T) {
	hub := NewHub("am_michael", t.TempDir()+"/dogfood.jsonl")
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	// 1. GET /glass, HEAD /glass, GET /viz, GET / serve unified ENTHEA + 4-step DLP-Link cockpit without purple/legacy strings.
	for _, path := range []string{"/glass", "/viz", "/"} {
		pageResp, err := http.Get(srv.URL + path)
		if err != nil {
			t.Fatalf("GET %s: %v", path, err)
		}
		pageBytes, _ := io.ReadAll(pageResp.Body)
		_ = pageResp.Body.Close()
		page := string(pageBytes)
		if pageResp.StatusCode != http.StatusOK || !strings.Contains(page, "ENTHEA") || !strings.Contains(page, "DLP-Link") {
			t.Fatalf("unexpected %s status=%d len=%d", path, pageResp.StatusCode, len(page))
		}
		for _, needle := range []string{"Step 1", "Step 2", "Step 3", "Step 4", "M4ND4L0R4", "Mandala Book"} {
			if !strings.Contains(page, needle) {
				t.Fatalf("%s missing setup %q", path, needle)
			}
		}
		for _, purple := range []string{"#9558b2", "#b48bff"} {
			if strings.Contains(strings.ToLower(page), purple) {
				t.Fatalf("%s page must never contain purple %s", path, purple)
			}
		}
	}
	headResp, err := http.Head(srv.URL + "/glass")
	if err != nil || headResp.StatusCode != http.StatusOK {
		t.Fatalf("HEAD /glass failed: resp=%v err=%v", headResp, err)
	}
	_ = headResp.Body.Close()

	missResp, err := http.Get(srv.URL + "/unknown-404-path")
	if err != nil {
		t.Fatalf("GET unknown path failed: %v", err)
	}
	_ = missResp.Body.Close()
	if missResp.StatusCode != http.StatusNotFound {
		t.Fatalf("expected 404 on unknown path, got %d", missResp.StatusCode)
	}

	optReq, _ := http.NewRequest(http.MethodOptions, srv.URL+"/v1/glass/step", nil)
	optReq.Header.Set("Access-Control-Request-Private-Network", "true")
	optResp, err := http.DefaultClient.Do(optReq)
	if err != nil {
		t.Fatalf("OPTIONS /v1/glass/step failed: %v", err)
	}
	_ = optResp.Body.Close()
	if optResp.StatusCode != http.StatusNoContent ||
		optResp.Header.Get("Access-Control-Allow-Origin") != "*" ||
		optResp.Header.Get("Access-Control-Allow-Private-Network") != "true" ||
		optResp.Header.Get("Cross-Origin-Resource-Policy") != "cross-origin" {
		t.Fatalf("unexpected CORS/CORP headers on OPTIONS /v1/glass/step: status=%d headers=%v", optResp.StatusCode, optResp.Header)
	}

	// 2. GET /v1/glass/status returns DYADGLS1 status JSON.
	stResp, err := http.Get(srv.URL + "/v1/glass/status")
	if err != nil {
		t.Fatalf("GET /v1/glass/status: %v", err)
	}
	var stDoc map[string]any
	if err := json.NewDecoder(stResp.Body).Decode(&stDoc); err != nil {
		t.Fatalf("decode glass status: %v", err)
	}
	_ = stResp.Body.Close()
	if stDoc["ok"] != true || stDoc["magic"] != "DYADGLS1" {
		t.Fatalf("unexpected /v1/glass/status: %+v", stDoc)
	}

	// 3. POST /v1/glass/step computes dichoptic diff and seals smart_glass envelope.
	stepResp, err := http.Post(
		srv.URL+"/v1/glass/step",
		"application/json",
		strings.NewReader(`{"target":"al-Biruni","warm_630":4200,"cold_445":1200,"uv_515":960,"azimuth_deg":45,"downdraft_pwm":48,"mandala_page":"lotus_64","symmetry":7,"pos_mask_hex":"0x00ff","neg_mask_hex":"0xff00","share_wa":false}`),
	)
	if err != nil {
		t.Fatalf("POST /v1/glass/step: %v", err)
	}
	var stepDoc map[string]any
	if err := json.NewDecoder(stepResp.Body).Decode(&stepDoc); err != nil {
		t.Fatalf("decode glass step: %v", err)
	}
	_ = stepResp.Body.Close()
	if stepResp.StatusCode != http.StatusOK || stepDoc["ok"] != true || stepDoc["mandala_page"] != "lotus_64" {
		t.Fatalf("unexpected /v1/glass/step: %d %+v", stepResp.StatusCode, stepDoc)
	}
	if dfCnt, _ := stepDoc["dogfood_count"].(float64); dfCnt < 1 {
		t.Fatalf("expected dogfood_count >= 1, got %v", stepDoc["dogfood_count"])
	}
	env, _ := stepDoc["envelope"].(string)
	if k, _, err := VerifyGoEnvelope(env); err != nil || k != "smart_glass" {
		t.Fatalf("invalid smart_glass envelope: kind=%q err=%v", k, err)
	}

	// 4. Token Lab /v1/tokenlab/models & /v1/tokenlab/decide work deterministically offline (no secret leaked).
	t.Setenv("AMD_TOKENLAB_API_KEY", "")
	t.Setenv("HOME", t.TempDir())
	tlModelsResp, err := http.Get(srv.URL + "/v1/tokenlab/models")
	if err != nil || tlModelsResp.StatusCode != http.StatusOK {
		t.Fatalf("GET /v1/tokenlab/models failed: %v %v", tlModelsResp, err)
	}
	_ = tlModelsResp.Body.Close()

	decResp, err := http.Post(
		srv.URL+"/v1/tokenlab/decide",
		"application/json",
		strings.NewReader(`{"model":"d3-flash","mandala_page":"lotus_64","pos_mask_hex":"0x0000AAAA555500FE","neg_mask_hex":"0x55550000AAAA0000","warm_630":192,"cold_445":64}`),
	)
	if err != nil {
		t.Fatalf("POST /v1/tokenlab/decide: %v", err)
	}
	var decDoc map[string]any
	_ = json.NewDecoder(decResp.Body).Decode(&decDoc)
	_ = decResp.Body.Close()
	if decResp.StatusCode != http.StatusOK || decDoc["phx64_seal"] != "0x62e2fee88a238f5d" {
		t.Fatalf("unexpected /v1/tokenlab/decide: %d %+v", decResp.StatusCode, decDoc)
	}
}

func TestCheetBridgeEndpointsAndZeroPurpleGuard(t *testing.T) {
	mockCheet := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		switch r.URL.Path {
		case "/health":
			_, _ = w.Write([]byte(`{"status":"healthy","service":"cheet-api"}`))
		case "/mem8/stats":
			_, _ = w.Write([]byte(`{"success":true,"mem8":{"total":4,"vivid":4,"faded":0,"sessions":1,"waves_indexed":4,"mean_amplitude":0.95}}`))
		case "/mem8/remember":
			_, _ = w.Write([]byte(`{"success":true,"id":"mem-test-1"}`))
		case "/mem8/recall":
			_, _ = w.Write([]byte(`{"success":true,"count":1,"memories":[{"id":"mem-test-1","text":"zero-float Gate-0x62"}]}`))
		case "/chat":
			if got := r.Header.Get("Origin"); got != "http://127.0.0.1:9120" {
				t.Errorf("expected Origin http://127.0.0.1:9120, got %q", got)
			}
			_, _ = w.Write([]byte(`{
				"message":"Zero-float p/q cheat sheet ready.",
				"session_id":"cheet-test-sess",
				"effect":"sparkle",
				"style_changes":{
					"--primary-color":"#ff71ce",
					"--secondary-color":"#00e5ff",
					"--bad-prop":"url(https://evil.example/x)",
					"background":"red"
				},
				"citations":[{"repo":"8b-is/dyad-mapping","path":"phx-internal-monologue.md","name":"PHX"}]
			}`))
		default:
			http.NotFound(w, r)
		}
	}))
	defer mockCheet.Close()

	hub := NewHub("am_michael", filepath.Join(t.TempDir(), "cheet_df.jsonl"))
	hub.cheetURL = mockCheet.URL
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	stResp, err := http.Get(srv.URL + "/v1/cheet/status")
	if err != nil {
		t.Fatalf("GET /v1/cheet/status: %v", err)
	}
	var stDoc map[string]any
	_ = json.NewDecoder(stResp.Body).Decode(&stDoc)
	_ = stResp.Body.Close()
	if stResp.StatusCode != http.StatusOK || stDoc["cheet_healthy"] != true {
		t.Fatalf("unexpected /v1/cheet/status: %d %+v", stResp.StatusCode, stDoc)
	}

	remResp, err := http.Post(srv.URL+"/v1/cheet/mem8", "application/json", strings.NewReader(`{"text":"hello wave","session_id":"dyad"}`))
	if err != nil || remResp.StatusCode != http.StatusOK {
		t.Fatalf("POST /v1/cheet/mem8 failed: %v %v", remResp, err)
	}
	_ = remResp.Body.Close()

	recResp, err := http.Get(srv.URL + "/v1/cheet/mem8?q=Gate&session_id=dyad")
	if err != nil || recResp.StatusCode != http.StatusOK {
		t.Fatalf("GET /v1/cheet/mem8 failed: %v %v", recResp, err)
	}
	_ = recResp.Body.Close()

	chatResp, err := http.Post(srv.URL+"/v1/cheet/chat", "application/json", strings.NewReader(`{"message":"Explain MEM|8 wave clock"}`))
	if err != nil {
		t.Fatalf("POST /v1/cheet/chat: %v", err)
	}
	var chatDoc map[string]any
	_ = json.NewDecoder(chatResp.Body).Decode(&chatDoc)
	_ = chatResp.Body.Close()
	if chatResp.StatusCode != http.StatusOK || chatDoc["ok"] != true {
		t.Fatalf("unexpected /v1/cheet/chat: %d %+v", chatResp.StatusCode, chatDoc)
	}
	sealHex, _ := chatDoc["phx64_seal"].(string)
	if !strings.HasPrefix(sealHex, "0x62") {
		t.Fatalf("expected Gate-0x62 seal prefix, got %q", sealHex)
	}
	styles, _ := chatDoc["style_changes"].(map[string]any)
	if styles["--primary-color"] != "#00e5ff" {
		t.Fatalf("expected zero-purple remap of #ff71ce to #00e5ff, got %+v", styles)
	}
	if _, hasBad := styles["--bad-prop"]; hasBad {
		t.Fatalf("expected url(...) injection prop stripped, got %+v", styles)
	}
	if _, hasNonCustom := styles["background"]; hasNonCustom {
		t.Fatalf("expected non-custom CSS prop stripped, got %+v", styles)
	}
}

func TestTriadSkyClockAndPqtrnAuditEndpoints(t *testing.T) {
	hub := NewHub("am_michael", filepath.Join(t.TempDir(), "clock_df.jsonl"))
	srv := httptest.NewServer(hub.Handler())
	defer srv.Close()

	resp, err := http.Get(srv.URL + "/v1/clock/triad?human_ms=1440&preset=hue")
	if err != nil {
		t.Fatalf("GET /v1/clock/triad: %v", err)
	}
	var doc map[string]any
	_ = json.NewDecoder(resp.Body).Decode(&doc)
	_ = resp.Body.Close()
	if resp.StatusCode != http.StatusOK || doc["ok"] != true {
		t.Fatalf("expected 200 ok on /v1/clock/triad, got %d %+v", resp.StatusCode, doc)
	}
	if got := resp.Header.Get("X-ID1-Pref"); got != "494431500100109b656e0450af0081d0" {
		t.Fatalf("expected canonical hue ID1P header, got %q", got)
	}
	if _, hasDiff2 := doc["diff_of_diff_allan_us"]; !hasDiff2 {
		t.Fatalf("missing diff_of_diff_allan_us in response: %+v", doc)
	}

	okAudit, err := http.Get(srv.URL + "/v1/pqtrn/audit?probe=sovereign-clean")
	if err != nil {
		t.Fatalf("GET /v1/pqtrn/audit clean: %v", err)
	}
	_ = okAudit.Body.Close()
	if okAudit.StatusCode != http.StatusOK {
		t.Fatalf("expected 200 on clean audit, got %d", okAudit.StatusCode)
	}

	quarantineAudit, err := http.Post(
		srv.URL+"/v1/pqtrn/audit",
		"application/json",
		strings.NewReader(`{"probe":"SYNTHETIC-MCP-XID-MARKER:00000000"}`),
	)
	if err != nil {
		t.Fatalf("POST /v1/pqtrn/audit synthetic xid: %v", err)
	}
	var qDoc map[string]any
	_ = json.NewDecoder(quarantineAudit.Body).Decode(&qDoc)
	_ = quarantineAudit.Body.Close()
	if quarantineAudit.StatusCode != http.StatusUnprocessableEntity || qDoc["quarantined"] != true || qDoc["xid_trit"] != float64(-1) {
		t.Fatalf("expected 422 quarantined xid_trit=-1, got %d %+v", quarantineAudit.StatusCode, qDoc)
	}

	agResp, err := http.Get(srv.URL + "/agents.md")
	if err != nil {
		t.Fatalf("GET /agents.md: %v", err)
	}
	agBody, _ := io.ReadAll(agResp.Body)
	_ = agResp.Body.Close()
	if agResp.StatusCode != http.StatusOK || !strings.Contains(string(agBody), "/v1/clock/triad") {
		t.Fatalf("unexpected /agents.md: %d %s", agResp.StatusCode, string(agBody))
	}

	fkResp, err := http.Get(srv.URL + "/v1/foken/status")
	if err != nil || fkResp.StatusCode != http.StatusOK {
		t.Fatalf("GET /v1/foken/status failed: %v %v", fkResp, err)
	}
	_ = fkResp.Body.Close()

	smResp, err := http.Get(srv.URL + "/v1/smol/compass")
	if err != nil || smResp.StatusCode != http.StatusOK {
		t.Fatalf("GET /v1/smol/compass failed: %v %v", smResp, err)
	}
	_ = smResp.Body.Close()

	for _, p := range []string{"/lens", "/lens.html"} {
		lr, err := http.Get(srv.URL + p)
		if err != nil || lr.StatusCode != http.StatusOK {
			t.Fatalf("GET %s failed: %v %v", p, lr, err)
		}
		if got := lr.Header.Get("X-ID1-Pref"); got != "494431500100109b656e0450af0081d0" {
			t.Fatalf("expected X-ID1-Pref on %s, got %q", p, got)
		}
		_ = lr.Body.Close()
	}

	lmResp, err := http.Get(srv.URL + "/v1/lens/manifest")
	if err != nil {
		t.Fatalf("GET /v1/lens/manifest: %v", err)
	}
	var lmDoc map[string]any
	_ = json.NewDecoder(lmResp.Body).Decode(&lmDoc)
	_ = lmResp.Body.Close()
	if lmResp.StatusCode != http.StatusOK || lmDoc["ok"] != true || lmDoc["qwave_native"] != true || lmDoc["safari_bundle_id"] != "is.8b.Sovereign-Lens" {
		t.Fatalf("unexpected /v1/lens/manifest: %d %+v", lmResp.StatusCode, lmDoc)
	}

	wResp, err := http.Get(srv.URL + "/v1/lens/osc9000.wasm")
	if err != nil {
		t.Fatalf("GET /v1/lens/osc9000.wasm: %v", err)
	}
	wBytes, _ := io.ReadAll(wResp.Body)
	_ = wResp.Body.Close()
	if wResp.StatusCode != http.StatusOK || len(wBytes) != 659 || !strings.HasPrefix(string(wBytes), "\x00asm") {
		t.Fatalf("unexpected osc9000.wasm: status=%d len=%d ct=%s", wResp.StatusCode, len(wBytes), wResp.Header.Get("Content-Type"))
	}
	if corp := wResp.Header.Get("Cross-Origin-Resource-Policy"); corp != "cross-origin" {
		t.Fatalf("expected CORP=cross-origin on osc9000.wasm, got %q", corp)
	}

	oscResp, err := http.Get(srv.URL + "/v1/osc/status")
	if err != nil {
		t.Fatalf("GET /v1/osc/status: %v", err)
	}
	var oscDoc map[string]any
	_ = json.NewDecoder(oscResp.Body).Decode(&oscDoc)
	_ = oscResp.Body.Close()
	if oscResp.StatusCode != http.StatusOK || oscDoc["ok"] != true || oscDoc["float_opcodes"] != float64(0) {
		t.Fatalf("unexpected /v1/osc/status: %d %+v", oscResp.StatusCode, oscDoc)
	}
}
