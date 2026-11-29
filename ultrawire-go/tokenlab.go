package ultrawire

import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"time"
)

const tokenLabDefaultBaseURL = "https://api.tokenlab.amd.com/v1"

type tokenLabDecideReq struct {
	Model     string `json:"model"`
	Situation string `json:"situation"`
	Page      string `json:"mandala_page"`
	PosHex    string `json:"pos_mask_hex"`
	NegHex    string `json:"neg_mask_hex"`
	Warm630   uint64 `json:"warm_630"`
	Cold445   uint64 `json:"cold_445"`
}

func readTokenLabAPIKey() string {
	if k := strings.TrimSpace(os.Getenv("AMD_TOKENLAB_API_KEY")); k != "" {
		return k
	}
	home, err := os.UserHomeDir()
	if err != nil {
		return ""
	}
	raw, err := os.ReadFile(filepath.Join(home, ".config", "amd-tokenlab", "api_key"))
	if err != nil {
		return ""
	}
	return strings.TrimSpace(string(raw))
}

func (h *Hub) handleTokenLabModels(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "GET required")
		return
	}
	key := readTokenLabAPIKey()
	if key == "" {
		w.Header().Set("Content-Type", "application/json")
		_ = json.NewEncoder(w).Encode(map[string]any{
			"ok":     true,
			"source": "static_catalog",
			"models": []string{"Clef", "d3", "d3-flash", "DeepSeek-V4.1-Flash", "DeepSeek-V4-Flash", "Gemma-4-31B-IT", "MiniCPM5-2B", "MiniCPM-V-4.7-1B", "MiniCPM-V-4.7-35B-A3B", "Qwen3.8-27B"},
			"seal":   LoveSeal,
		})
		return
	}
	req, _ := http.NewRequestWithContext(r.Context(), http.MethodGet, tokenLabDefaultBaseURL+"/models", nil)
	req.Header.Set("Authorization", "Bearer "+key)
	client := &http.Client{Timeout: 12 * time.Second}
	resp, err := client.Do(req)
	if err != nil {
		writeJSONError(w, http.StatusBadGateway, "tokenlab_unreachable", err.Error())
		return
	}
	defer resp.Body.Close()
	body, _ := io.ReadAll(io.LimitReader(resp.Body, 256*1024))
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(resp.StatusCode)
	_, _ = w.Write(body)
}

func (h *Hub) handleTokenLabDecide(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "POST required")
		return
	}
	var in tokenLabDecideReq
	if err := json.NewDecoder(io.LimitReader(r.Body, 64*1024)).Decode(&in); err != nil {
		writeJSONError(w, http.StatusBadRequest, "bad_json", err.Error())
		return
	}
	model := strings.TrimSpace(in.Model)
	if model == "" {
		model = "d3-flash"
	}
	sit := strings.TrimSpace(in.Situation)
	if sit == "" {
		sit = fmt.Sprintf("M4ND4L0R4 %s optical LoRA pos=%s neg=%s warm=%d cold=%d", in.Page, in.PosHex, in.NegHex, in.Warm630, in.Cold445)
	}

	posMask := parseMaskHex64(in.PosHex)
	negMask := parseMaskHex64(in.NegHex)
	phxFrame, phxSeal, _ := EncodeMandalaPhxFrame64(posMask, negMask, in.Page)
	phxHex, phxSealHex := FormatPhxFrame64(phxFrame, phxSeal)
	tU4, wU4, hp, hq, hReg := ComputeTwoHeatsPQ(in.Warm630, in.Cold445)
	mirrors := RenderPhxFrameAll7Lenses(phxFrame, phxSeal)

	key := readTokenLabAPIKey()
	var sysResp map[string]any
	liveUsed := false
	if key != "" {
		payload := map[string]any{
			"model": model,
			"state": map[string]any{
				"situation":  sit,
				"phx64_seal": phxSealHex,
				"two_heats":  fmt.Sprintf("%d/%d", hp, hq),
			},
			"questions": map[string]any{
				"tier": map[string]any{
					"type":         "choice",
					"instructions": "Which 8b-is covenant tier owns this M4ND4L0R4 / PHX operation?",
					"criteria": map[string]string{
						"Privacy":  "PII scrubbing and 0600 keys",
						"Hardware": "local ternary RL, Pi, ESP32, or DLP-Link optical LoRA",
						"Research": "open benchmarks and formal PHX proofs",
					},
				},
				"printable": map[string]any{
					"type":         "noul",
					"instructions": "Does the operation keep HELD && READ constitutional grounding?",
				},
				"salience": map[string]any{
					"type":         "score",
					"instructions": "Rate zero-float sovereign significance",
					"criteria":     []string{"Low", "Medium", "High"},
				},
			},
		}
		rawReq, _ := json.Marshal(payload)
		req, _ := http.NewRequestWithContext(r.Context(), http.MethodPost, tokenLabDefaultBaseURL+"/systemone", bytes.NewReader(rawReq))
		req.Header.Set("Authorization", "Bearer "+key)
		req.Header.Set("Content-Type", "application/json")
		client := &http.Client{Timeout: 18 * time.Second}
		if resp, err := client.Do(req); err == nil {
			defer resp.Body.Close()
			if resp.StatusCode == http.StatusOK {
				if err := json.NewDecoder(io.LimitReader(resp.Body, 128*1024)).Decode(&sysResp); err == nil {
					liveUsed = true
				}
			}
		}
	}

	out := map[string]any{
		"ok":           true,
		"model":        model,
		"live":         liveUsed,
		"situation":    sit,
		"phx64_seal":   phxSealHex,
		"phx64_hex":    phxHex,
		"phx_mirror_7": mirrors,
		"phx_two_heats": map[string]any{
			"tummo_u4":    tU4,
			"water_u4":    wU4,
			"ratio_pq":    fmt.Sprintf("%d/%d", hp, hq),
			"regime_trit": hReg,
			"mala_limit":  108,
		},
		"seal": LoveSeal,
	}
	if sysResp != nil {
		out["systemone"] = sysResp
	}
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(out)
}
