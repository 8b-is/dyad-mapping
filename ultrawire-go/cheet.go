package ultrawire

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"strconv"
	"strings"
	"time"
)

const (
	cheetDefaultBaseURL = "http://127.0.0.1:8888"
	cheetSafeCyanHex    = "#00e5ff"
)

func (h *Hub) resolveCheetBaseURL() string {
	h.mu.RLock()
	custom := strings.TrimSpace(h.cheetURL)
	h.mu.RUnlock()
	if custom != "" {
		return strings.TrimRight(custom, "/")
	}
	if envURL := strings.TrimSpace(os.Getenv("CHEET_API_URL")); envURL != "" {
		return strings.TrimRight(envURL, "/")
	}
	return cheetDefaultBaseURL
}

func isValidCheetCSSVarName(name string) bool {
	if !strings.HasPrefix(name, "--") || len(name) < 3 || len(name) > 64 {
		return false
	}
	for i := 2; i < len(name); i++ {
		c := name[i]
		isAlnum := (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
		if !isAlnum && c != '-' && c != '_' {
			return false
		}
	}
	return true
}

func parseCheetHexRGB(raw string) (r, g, b uint64, ok bool) {
	s := strings.TrimPrefix(strings.TrimSpace(raw), "#")
	if len(s) == 3 {
		s = string([]byte{s[0], s[0], s[1], s[1], s[2], s[2]})
	}
	if len(s) != 6 {
		return 0, 0, 0, false
	}
	val, err := strconv.ParseUint(s, 16, 32)
	if err != nil {
		return 0, 0, 0, false
	}
	return (val >> 16) & 0xFF, (val >> 8) & 0xFF, val & 0xFF, true
}

func isPurpleCSSToken(lowerVal string) bool {
	for _, w := range []string{"purple", "violet", "magenta", "fuchsia", "lavender", "plum"} {
		if strings.Contains(lowerVal, w) {
			return true
		}
	}
	if r, g, b, ok := parseCheetHexRGB(lowerVal); ok {
		if r >= 96 && b >= 96 && g*3 < (r+b) {
			return true
		}
	}
	return false
}

func isSafeCheetCSSValue(val string) bool {
	v := strings.TrimSpace(val)
	if v == "" || len(v) > 260 {
		return false
	}
	lower := strings.ToLower(v)
	for _, bad := range []string{"url(", "expression", "javascript:", "@import", "</", "{", "}", ";"} {
		if strings.Contains(lower, bad) {
			return false
		}
	}
	for i := 0; i < len(v); i++ {
		c := v[i]
		isAlnum := (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
		if !isAlnum && !strings.ContainsRune(" #,.%()-_/'\"", rune(c)) {
			return false
		}
	}
	return true
}

// SanitizeCheetStylesZeroPurple mirrors cheet-api's CSS custom-property guard
// while remapping any purple color token onto ENTHEA #00e5ff.
func SanitizeCheetStylesZeroPurple(in map[string]string) map[string]string {
	if len(in) == 0 {
		return nil
	}
	out := make(map[string]string, len(in))
	for k, v := range in {
		if !isValidCheetCSSVarName(k) || !isSafeCheetCSSValue(v) {
			continue
		}
		trimmed := strings.TrimSpace(v)
		if isPurpleCSSToken(strings.ToLower(trimmed)) {
			out[k] = cheetSafeCyanHex
		} else {
			out[k] = trimmed
		}
	}
	if len(out) == 0 {
		return nil
	}
	return out
}

func (h *Hub) cheetHTTPDo(ctx context.Context, method, fullURL string, body io.Reader, timeout time.Duration) (int, []byte, error) {
	reqCtx, cancel := context.WithTimeout(ctx, timeout)
	defer cancel()
	req, err := http.NewRequestWithContext(reqCtx, method, fullURL, body)
	if err != nil {
		return 0, nil, err
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Origin", "http://127.0.0.1:9120")
	client := &http.Client{Timeout: timeout}
	resp, err := client.Do(req)
	if err != nil {
		return 0, nil, err
	}
	defer resp.Body.Close()
	raw, err := io.ReadAll(io.LimitReader(resp.Body, 512*1024))
	return resp.StatusCode, raw, err
}

func (h *Hub) handleCheetStatus(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "GET required")
		return
	}
	base := h.resolveCheetBaseURL()
	h.mu.RLock()
	ollamaURL := strings.TrimRight(h.ollamaURL, "/")
	llmModel := h.llmModel
	h.mu.RUnlock()

	var healthDoc map[string]any
	cheetHealthy := false
	if code, raw, err := h.cheetHTTPDo(r.Context(), http.MethodGet, base+"/health", nil, 5*time.Second); err == nil && code == http.StatusOK {
		if json.Unmarshal(raw, &healthDoc) == nil {
			if st, _ := healthDoc["status"].(string); st == "healthy" {
				cheetHealthy = true
			}
		}
	}

	var mem8Doc map[string]any
	if code, raw, err := h.cheetHTTPDo(r.Context(), http.MethodGet, base+"/mem8/stats", nil, 5*time.Second); err == nil && code == http.StatusOK {
		var tmp map[string]any
		if json.Unmarshal(raw, &tmp) == nil {
			if inner, ok := tmp["mem8"].(map[string]any); ok {
				mem8Doc = inner
			} else {
				mem8Doc = tmp
			}
		}
	}

	qwenReady := false
	if ollamaURL != "" {
		if code, raw, err := h.cheetHTTPDo(r.Context(), http.MethodGet, ollamaURL+"/api/tags", nil, 5*time.Second); err == nil && code == http.StatusOK {
			s := string(raw)
			if strings.Contains(s, `"name":"gemma4:12b-nvfp4"`) || strings.Contains(s, `"name":"qwen3.6:35b-a3b-coding-mtp-q4_K_M"`) || strings.Contains(s, `"name":"qwen3.6:latest"`) {
				qwenReady = true
			}
		}
	}

	env := PackGoEnvelope("cheet_status", fmt.Sprintf("cheet=%t|qwen3.6=%t|base=%s", cheetHealthy, qwenReady, base))
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":            cheetHealthy,
		"cheet_url":     base,
		"cheet_healthy": cheetHealthy,
		"ollama_url":    ollamaURL,
		"qwen36_ready":  qwenReady,
		"voice_model":   llmModel,
		"health":        healthDoc,
		"mem8":          mem8Doc,
		"envelope":      env,
		"seal":          LoveSeal,
	})
}

func (h *Hub) handleCheetChat(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "POST required")
		return
	}
	var in struct {
		Message string `json:"message"`
	}
	if err := json.NewDecoder(io.LimitReader(r.Body, 64*1024)).Decode(&in); err != nil {
		writeJSONError(w, http.StatusBadRequest, "bad_json", err.Error())
		return
	}
	msg := strings.TrimSpace(in.Message)
	if msg == "" {
		writeJSONError(w, http.StatusBadRequest, "empty_message", "message cannot be empty")
		return
	}

	base := h.resolveCheetBaseURL()
	reqBytes, _ := json.Marshal(map[string]string{"message": msg})
	code, raw, err := h.cheetHTTPDo(r.Context(), http.MethodPost, base+"/chat", bytes.NewReader(reqBytes), 90*time.Second)
	if err != nil {
		writeJSONError(w, http.StatusBadGateway, "cheet_unreachable", err.Error())
		return
	}
	if code < 200 || code >= 300 {
		writeJSONError(w, http.StatusBadGateway, "cheet_error", fmt.Sprintf("cheet-api HTTP %d: %s", code, strings.TrimSpace(string(raw))))
		return
	}

	var parsed struct {
		Message      string            `json:"message"`
		SessionID    string            `json:"session_id"`
		StyleChanges map[string]string `json:"style_changes"`
		Effect       string            `json:"effect"`
		LayoutMode   string            `json:"layout_mode"`
		Citations    []any             `json:"citations"`
		Page         any               `json:"page"`
	}
	if err := json.Unmarshal(raw, &parsed); err != nil {
		writeJSONError(w, http.StatusBadGateway, "cheet_bad_json", err.Error())
		return
	}

	safeStyles := SanitizeCheetStylesZeroPurple(parsed.StyleChanges)
	hVal, _ := FoldB3Seal([]byte(msg + "|" + parsed.Message))
	posMask := hVal | 1
	negMask := (^hVal) & 0x5555_AAAA_0000_5555
	phxFrame, phxSeal, _ := EncodeMandalaPhxFrame64(posMask, negMask, "cheet_turn")
	_, phxSealHex := FormatPhxFrame64(phxFrame, phxSeal)
	mirrors := RenderPhxFrameAll7Lenses(phxFrame, phxSeal)

	fpqHex := fmt.Sprintf("0x555551%010X", (hVal&0x00FF_FFFF_FFF)|1)
	dfCnt := h.appendTelemetryRecord("cheet_chat", msg, parsed.Message, "cheet-api+qwen3.6", fpqHex, h.voice)
	env := PackGoEnvelope("cheet_chat", fmt.Sprintf("session=%s|phx=%s|df=%d", parsed.SessionID, phxSealHex, dfCnt))
	h.broadcast(env)

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":              true,
		"session_id":      parsed.SessionID,
		"message":         parsed.Message,
		"style_changes":   safeStyles,
		"effect":          parsed.Effect,
		"layout_mode":     parsed.LayoutMode,
		"citations":       parsed.Citations,
		"page":            parsed.Page,
		"phx64_seal":      phxSealHex,
		"phx_mirror_7":    mirrors,
		"fpq64":           fpqHex,
		"telemetry_count": dfCnt,
		"envelope":        env,
		"seal":            LoveSeal,
	})
}

func (h *Hub) handleCheetMem8(w http.ResponseWriter, r *http.Request) {
	base := h.resolveCheetBaseURL()
	switch r.Method {
	case http.MethodGet:
		q := strings.TrimSpace(r.URL.Query().Get("q"))
		sid := strings.TrimSpace(r.URL.Query().Get("session_id"))
		limit := strings.TrimSpace(r.URL.Query().Get("limit"))
		if limit == "" {
			limit = "8"
		}
		target := base + "/mem8/hot"
		if q != "" {
			vals := url.Values{}
			vals.Set("q", q)
			vals.Set("limit", limit)
			if sid != "" {
				vals.Set("session_id", sid)
			}
			target = base + "/mem8/recall?" + vals.Encode()
		}
		code, raw, err := h.cheetHTTPDo(r.Context(), http.MethodGet, target, nil, 10*time.Second)
		if err != nil {
			writeJSONError(w, http.StatusBadGateway, "cheet_unreachable", err.Error())
			return
		}
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(code)
		_, _ = w.Write(raw)
	case http.MethodPost:
		bodyBytes, err := io.ReadAll(io.LimitReader(r.Body, 32*1024))
		if err != nil {
			writeJSONError(w, http.StatusBadRequest, "read_error", err.Error())
			return
		}
		code, raw, err := h.cheetHTTPDo(r.Context(), http.MethodPost, base+"/mem8/remember", bytes.NewReader(bodyBytes), 10*time.Second)
		if err != nil {
			writeJSONError(w, http.StatusBadGateway, "cheet_unreachable", err.Error())
			return
		}
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(code)
		_, _ = w.Write(raw)
	default:
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "GET or POST required")
	}
}
