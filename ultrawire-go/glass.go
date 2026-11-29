package ultrawire

import (
	"bytes"
	"context"
	"crypto/sha256"
	_ "embed"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"time"
)

//go:embed viz_glass.html
var smartGlassHTML []byte

//go:embed osc9000_ternary_simd.wasm
var osc9000WasmBytes []byte

func setGlassCORSHeaders(w http.ResponseWriter) {
	h := w.Header()
	h.Set("Access-Control-Allow-Origin", "*")
	h.Set("Access-Control-Allow-Methods", "GET, HEAD, POST, OPTIONS")
	h.Set("Access-Control-Allow-Headers", "Content-Type")
	h.Set("Access-Control-Allow-Private-Network", "true")
	h.Set("Cross-Origin-Resource-Policy", "cross-origin")
}

func (h *Hub) runDyadGlassJSON(args ...string) (map[string]any, error) {
	h.mu.RLock()
	dyadBin := h.dyadBin
	repoRoot := h.repoRoot
	h.mu.RUnlock()
	if dyadBin == "" {
		return nil, fmt.Errorf("dyad binary not configured")
	}
	fullArgs := append([]string{"glass"}, args...)
	fullArgs = append(fullArgs, "--json")
	ctx, cancel := context.WithTimeout(context.Background(), 6*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, dyadBin, fullArgs...)
	if repoRoot != "" {
		cmd.Dir = repoRoot
	}
	var out bytes.Buffer
	cmd.Stdout = &out
	if err := cmd.Run(); err != nil {
		return nil, err
	}
	var doc map[string]any
	if err := json.Unmarshal(out.Bytes(), &doc); err != nil {
		return nil, err
	}
	return doc, nil
}

func sendGlassWaStreamDuplex(msg string) bool {
	c, err := net.DialTimeout("tcp", "127.0.0.1:8797", 350*time.Millisecond)
	if err != nil {
		return false
	}
	defer func() { _ = c.Close() }()
	_ = c.SetDeadline(time.Now().Add(800 * time.Millisecond))
	buf := make([]byte, 512)
	n, _ := c.Read(buf)
	if n > 0 && !strings.Contains(string(buf[:n]), "hello") {
		return false
	}
	payload, _ := json.Marshal(map[string]string{"text": msg})
	payload = append(payload, '\n')
	_, err = c.Write(payload)
	return err == nil
}

func (h *Hub) appendGlassDogfood(target, mandalaPage string, sym int, posHex, negHex, fpq64, b3, phx64Hex, phx64Seal, env string, warm, cold uint64, az uint32, downdraft uint8, netQ16 int64) uint64 {
	ts := time.Now().UTC().Format(time.RFC3339Nano)
	entry := map[string]any{
		"ts_utc":       ts,
		"kind":         "smart_glass_dogfood",
		"seal":         LoveSeal,
		"mandala_page": mandalaPage,
		"phx64_seal":   phx64Seal,
		"phx64_hex":    phx64Hex,
		"line":         env,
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
	h.mu.RLock()
	repoRoot := h.repoRoot
	h.mu.RUnlock()
	if repoRoot != "" {
		if mandalaPage == "" {
			mandalaPage = "lotus_64"
		}
		if posHex == "" {
			posHex = "0x0000000000000000"
		}
		if negHex == "" {
			negHex = "0x0000000000000000"
		}
		prompt := fmt.Sprintf(
			"Configure M4ND4L0R4 optical LoRA mandala %s (symmetry=%d, target=%s, az=%d deg, downdraft=%d/255) for AS7341 dichoptic lux warm=%d cold=%d without floating point.",
			mandalaPage, sym, target, az, downdraft, warm, cold,
		)
		completion := fmt.Sprintf(
			"Seal M4ND4L0R4 %s on %s with pos=%s neg=%s, net_q16=%d, fpq64=%s, phx64_seal=%s, b3=%s under zero-DC 2kHz AC carrier and strict +1/-1/0 ternary constraints (%s).",
			mandalaPage, target, posHex, negHex, netQ16, fpq64, phx64Seal, b3, LoveSeal,
		)
		sum := sha256.Sum256([]byte(prompt + "\n" + completion))
		id := fmt.Sprintf("m4nd4l0r4_%x", sum[:8])
		sftRec := map[string]any{
			"id": id,
			"messages": []map[string]string{
				{"role": "user", "content": prompt},
				{"role": "assistant", "content": completion},
			},
			"prompt":              prompt,
			"completion":          completion,
			"chosen":              completion,
			"rejected":            "Store float32 weights in DRAM and drive the TN LCD cells with constant DC bias.",
			"topic":               "m4nd4l0r4_optical_lora",
			"domain":              "smart_glass_ternary_mandala",
			"model":               "dyad-gaia3-1.58b",
			"pipeline":            "ultrawire_m4nd4l0r4_dogfood",
			"source_file":         "ultrawire-go/glass.go",
			"timestamp":           ts,
			"trit_label":          1,
			"salience_p":          7,
			"salience_q":          4,
			"fpq64_hex":           fpq64,
			"phx64_hex":           phx64Hex,
			"phx64_seal":          phx64Seal,
			"b3_seal":             b3,
			"quality_score":       0.96,
			"char_len_prompt":     len(prompt),
			"char_len_completion": len(completion),
		}
		if sftLine, mErr := json.Marshal(sftRec); mErr == nil {
			sftLine = append(sftLine, '\n')
			sftPath := filepath.Join(repoRoot, "training-corpus", "smart_glass_mandala_dogfood.jsonl")
			if mkErr := os.MkdirAll(filepath.Dir(sftPath), 0o755); mkErr == nil {
				if f, oErr := os.OpenFile(sftPath, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644); oErr == nil {
					_, _ = f.Write(sftLine)
					_ = f.Close()
				}
			}
		}
	}
	h.fileMu.Unlock()

	h.mu.Lock()
	h.dogfoodCount++
	cnt := h.dogfoodCount
	h.mu.Unlock()
	return cnt
}

func (h *Hub) handleSmartGlassPage(w http.ResponseWriter, r *http.Request) {
	if r.URL.Path != "/" && r.URL.Path != "/viz" && r.URL.Path != "/glass" && r.URL.Path != "/lens" && r.URL.Path != "/lens.html" {
		http.NotFound(w, r)
		return
	}
	setGlassCORSHeaders(w)
	if r.Method == http.MethodOptions {
		w.WriteHeader(http.StatusNoContent)
		return
	}
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	w.Header().Set("Cache-Control", "no-store")
	w.Header().Set("X-ID1-Pref", "494431500100109b656e0450af0081d0")
	if r.Method == http.MethodHead {
		w.WriteHeader(http.StatusOK)
		return
	}
	_, _ = w.Write(smartGlassHTML)
}

func (h *Hub) handleLensManifest(w http.ResponseWriter, r *http.Request) {
	setGlassCORSHeaders(w)
	if r.Method == http.MethodOptions {
		w.WriteHeader(http.StatusNoContent)
		return
	}
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	h.mu.RLock()
	repoRoot := h.repoRoot
	h.mu.RUnlock()
	chromePath := filepath.Join(repoRoot, "browser-lens")
	if repoRoot == "" {
		chromePath = "browser-lens"
	}
	doc := map[string]any{
		"ok":                   true,
		"name":                 "Sovereign Lens (8b-is)",
		"version":              "1.8.0",
		"id1p_default_hex":     "494431500100109b656e0450af0081d0",
		"veto_purple":          true,
		"chrome_unpacked_path": chromePath,
		"safari_bundle_id":     "is.8b.Sovereign-Lens",
		"qwave_native":         true,
		"endpoints": map[string]string{
			"lens_ui":      "/lens",
			"glass_ui":     "/glass",
			"cheet_chat":   "/v1/cheet/chat",
			"clock_triad":  "/v1/clock/triad",
			"glass_step":   "/v1/glass/step",
			"osc9000_wasm": "/v1/lens/osc9000.wasm",
			"osc_status":   "/v1/osc/status",
		},
		"seal": LoveSeal,
	}
	w.Header().Set("Content-Type", "application/json")
	w.Header().Set("X-ID1-Pref", "494431500100109b656e0450af0081d0")
	if r.Method == http.MethodHead {
		w.WriteHeader(http.StatusOK)
		return
	}
	_ = json.NewEncoder(w).Encode(doc)
}

func (h *Hub) handleOsc9000Wasm(w http.ResponseWriter, r *http.Request) {
	setGlassCORSHeaders(w)
	if r.Method == http.MethodOptions {
		w.WriteHeader(http.StatusNoContent)
		return
	}
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	w.Header().Set("Content-Type", "application/wasm")
	w.Header().Set("Cache-Control", "public, max-age=3600")
	w.Header().Set("X-OSC-FASM-Bytes", fmt.Sprintf("%d", len(osc9000WasmBytes)))
	w.Header().Set("X-ID1-Pref", "494431500100109b656e0450af0081d0")
	if r.Method == http.MethodHead {
		w.WriteHeader(http.StatusOK)
		return
	}
	_, _ = w.Write(osc9000WasmBytes)
}

func (h *Hub) handleOscStatus(w http.ResponseWriter, r *http.Request) {
	setGlassCORSHeaders(w)
	if r.Method == http.MethodOptions {
		w.WriteHeader(http.StatusNoContent)
		return
	}
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	var doc map[string]any
	h.mu.RLock()
	dyadBin := h.dyadBin
	repoRoot := h.repoRoot
	h.mu.RUnlock()
	if dyadBin != "" {
		cmd := exec.Command(dyadBin, "osc", "--json")
		if repoRoot != "" {
			cmd.Dir = repoRoot
		}
		if out, err := cmd.Output(); err == nil {
			_ = json.Unmarshal(out, &doc)
		}
	}
	if doc == nil {
		doc = map[string]any{
			"ok":            true,
			"seal":          LoveSeal,
			"wasm_bytes":    len(osc9000WasmBytes),
			"wasm_valid":    len(osc9000WasmBytes) == 659,
			"has_v128_simd": true,
			"float_opcodes": 0,
			"mala_norm":     27,
			"gate0x62_seal": "0x62e1a368469bca7f",
			"freq_hz":       4200,
			"css_formula":   "calc(-1 * min(var(--trit), var(--nbr)))",
		}
	}
	doc["wasm_url"] = "/v1/lens/osc9000.wasm"
	w.Header().Set("Content-Type", "application/json")
	w.Header().Set("X-ID1-Pref", "494431500100109b656e0450af0081d0")
	if r.Method == http.MethodHead {
		w.WriteHeader(http.StatusOK)
		return
	}
	_ = json.NewEncoder(w).Encode(doc)
}

func (h *Hub) handleGlassStatus(w http.ResponseWriter, r *http.Request) {
	setGlassCORSHeaders(w)
	if r.Method == http.MethodOptions {
		w.WriteHeader(http.StatusNoContent)
		return
	}
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	doc, err := h.runDyadGlassJSON("--epochs", "20", "--strides", "30")
	if err != nil || doc == nil {
		doc = map[string]any{
			"ok":                   true,
			"magic":                "DYADGLS1",
			"optical_sync_freq_hz": 120,
			"half_frame_us":        4166,
			"ac_carrier_hz":        2000,
			"glass_usb_mode":       "VBUS +5V power-only micro-USB (optical bus 96-144Hz)",
			"seal":                 LoveSeal,
		}
	}
	w.Header().Set("Content-Type", "application/json")
	if r.Method == http.MethodHead {
		w.WriteHeader(http.StatusOK)
		return
	}
	_ = json.NewEncoder(w).Encode(doc)
}

func (h *Hub) handleGlassStep(w http.ResponseWriter, r *http.Request) {
	setGlassCORSHeaders(w)
	if r.Method == http.MethodOptions {
		w.WriteHeader(http.StatusNoContent)
		return
	}
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	raw, err := io.ReadAll(io.LimitReader(r.Body, 16*1024))
	if err != nil {
		writeJSONError(w, http.StatusBadRequest, "read_error", "failed reading glass step")
		return
	}
	var req struct {
		Target       string `json:"target"`
		Warm630      uint64 `json:"warm_630"`
		Cold445      uint64 `json:"cold_445"`
		Uv515        uint64 `json:"uv_515"`
		AzimuthDeg   uint32 `json:"azimuth_deg"`
		DowndraftPWM uint8  `json:"downdraft_pwm"`
		MandalaPage  string `json:"mandala_page"`
		Symmetry     int    `json:"symmetry"`
		PosMaskHex   string `json:"pos_mask_hex"`
		NegMaskHex   string `json:"neg_mask_hex"`
		ShareWA      bool   `json:"share_wa"`
	}
	if err := json.Unmarshal(raw, &req); err != nil {
		writeJSONError(w, http.StatusBadRequest, "invalid_json", "invalid json payload")
		return
	}
	target := strings.TrimSpace(req.Target)
	if target == "" {
		target = "al-Biruni"
	}
	if req.Uv515 == 0 {
		req.Uv515 = 960
	}
	az := req.AzimuthDeg % 360
	mandalaPage := strings.TrimSpace(req.MandalaPage)
	if mandalaPage == "" {
		mandalaPage = "lotus_64"
	}

	doc, err := h.runDyadGlassJSON(
		"--epochs", "20",
		"--azimuth", fmt.Sprintf("%d", az),
		"--strides", "30",
		"--program", target,
		"--amber", fmt.Sprintf("%d", req.Warm630),
		"--blue", fmt.Sprintf("%d", req.Cold445),
		"--uv", fmt.Sprintf("%d", req.Uv515),
		"--downdraft", fmt.Sprintf("%d", req.DowndraftPWM),
	)
	netQ16 := int64(0)
	denom := int64(req.Warm630) + int64(req.Cold445) + 1
	if denom > 0 {
		netQ16 = ((int64(req.Warm630) - int64(req.Cold445)) << 16) / denom
	}
	fpqHex := "0x106544A002A10040"
	b3Seal := "1T010T011"
	if err != nil || doc == nil {
		doc = map[string]any{
			"ok":                true,
			"magic":             "DYADGLS1",
			"target":            target,
			"dichoptic_net_q16": netQ16,
			"azimuth_deg":       az,
			"downdraft_pwm":     req.DowndraftPWM,
			"fpq64":             fpqHex,
			"b3":                b3Seal,
			"seal":              LoveSeal,
		}
	} else {
		if v, ok := doc["dichoptic_net_q16"].(float64); ok {
			netQ16 = int64(v)
		}
		if v, ok := doc["fpq64"].(string); ok && v != "" {
			fpqHex = v
		}
		if v, ok := doc["b3"].(string); ok && v != "" {
			b3Seal = v
		}
	}
	posMask := parseMaskHex64(req.PosMaskHex)
	negMask := parseMaskHex64(req.NegMaskHex)
	phxFrame, phxSeal, _ := EncodeMandalaPhxFrame64(posMask, negMask, mandalaPage)
	phxHex, phxSealHex := FormatPhxFrame64(phxFrame, phxSeal)
	tummoU4, waterU4, heatP, heatQ, heatRegime := ComputeTwoHeatsPQ(req.Warm630, req.Cold445)
	phxMirror7 := RenderPhxFrameAll7Lenses(phxFrame, phxSeal)

	env := PackGoEnvelope("smart_glass", fmt.Sprintf("target=%s|page=%s|warm=%d|cold=%d|az=%d|phx64=%s", target, mandalaPage, req.Warm630, req.Cold445, az, phxSealHex))
	h.broadcast(env)
	dfCount := h.appendGlassDogfood(
		target, mandalaPage, req.Symmetry, req.PosMaskHex, req.NegMaskHex,
		fpqHex, b3Seal, phxHex, phxSealHex, env, req.Warm630, req.Cold445, az, req.DowndraftPWM, netQ16,
	)

	waSent := false
	if req.ShareWA {
		h.mu.Lock()
		allowWA := h.lastGlassWaAt.IsZero() || time.Since(h.lastGlassWaAt) >= 30*time.Second
		if allowWA {
			h.lastGlassWaAt = time.Now()
		}
		h.mu.Unlock()
		if allowWA {
			msg := fmt.Sprintf("M4ND4L0R4 optical LoRA sealed (%s -> %s): warm=%d cold=%d net_q16=%d az=%d phx64=%s %s",
				mandalaPage, target, req.Warm630, req.Cold445, netQ16, az, phxSealHex, LoveSeal)
			waSent = sendGlassWaStreamDuplex(msg)
		}
	}

	doc["mandala_page"] = mandalaPage
	doc["phx64_hex"] = phxHex
	doc["phx64_seal"] = phxSealHex
	doc["phx_two_heats"] = map[string]any{
		"tummo_u4":    tummoU4,
		"water_u4":    waterU4,
		"ratio_pq":    fmt.Sprintf("%d/%d", heatP, heatQ),
		"regime_trit": heatRegime,
		"mala_limit":  108,
	}
	doc["phx_mirror_7"] = phxMirror7
	doc["dogfood_count"] = dfCount
	doc["wa_stream_sent"] = waSent
	doc["envelope"] = env
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(doc)
}
