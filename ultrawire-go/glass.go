package ultrawire

import (
	"bytes"
	"context"
	_ "embed"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"os/exec"
	"strings"
	"time"
)

//go:embed viz_glass.html
var smartGlassHTML []byte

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

func (h *Hub) handleSmartGlassPage(w http.ResponseWriter, r *http.Request) {
	if r.URL.Path != "/" && r.URL.Path != "/viz" && r.URL.Path != "/glass" {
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
	if r.Method == http.MethodHead {
		w.WriteHeader(http.StatusOK)
		return
	}
	_, _ = w.Write(smartGlassHTML)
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
	if err != nil || doc == nil {
		netQ16 := int64(0)
		denom := int64(req.Warm630) + int64(req.Cold445) + 1
		if denom > 0 {
			netQ16 = ((int64(req.Warm630) - int64(req.Cold445)) << 16) / denom
		}
		doc = map[string]any{
			"ok":                true,
			"magic":             "DYADGLS1",
			"target":            target,
			"dichoptic_net_q16": netQ16,
			"azimuth_deg":       az,
			"downdraft_pwm":     req.DowndraftPWM,
			"seal":              LoveSeal,
		}
	}
	env := PackGoEnvelope("smart_glass", fmt.Sprintf("target=%s|warm=%d|cold=%d|az=%d", target, req.Warm630, req.Cold445, az))
	h.broadcast(env)
	doc["envelope"] = env
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(doc)
}
