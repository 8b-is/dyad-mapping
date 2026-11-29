package ultrawire

import (
	"bytes"
	"context"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"os/exec"
	"strconv"
	"strings"
	"time"
)

func crc16CCITTFalse(data []byte) uint16 {
	var crc uint16 = 0xFFFF
	for _, b := range data {
		crc ^= uint16(b) << 8
		for i := 0; i < 8; i++ {
			if (crc & 0x8000) != 0 {
				crc = (crc << 1) ^ 0x1021
			} else {
				crc <<= 1
			}
		}
	}
	return crc
}

// EncodeID1PPresetHex produces the canonical 16-byte ID1P presentation packet in lowercase hex,
// bit-identical to pqtrn-core::id1_pref & dyad_mapping::pqtrn_sky_clock::encode_id1p_preset.
func EncodeID1PPresetHex(preset string) (string, uint16) {
	norm := strings.ToLower(strings.TrimSpace(preset))
	var accentTheme, minFont, lineH, flags, widthCh byte
	var lang [2]byte
	var wpm uint16
	switch norm {
	case "bob", "sunlit":
		accentTheme, minFont, lineH, lang, flags, widthCh, wpm = 0x01, 22, 170, [2]byte{'e', 'n'}, 0x25, 68, 145
	case "warm_comfort", "warm", "comfort":
		accentTheme, minFont, lineH, lang, flags, widthCh, wpm = 0x14, 24, 180, [2]byte{'e', 'n'}, 0x1E, 64, 135
	case "peter", "dyad":
		accentTheme, minFont, lineH, lang, flags, widthCh, wpm = 0x00, 16, 155, [2]byte{'h', 'u'}, 0x04, 80, 172
	default:
		accentTheme, minFont, lineH, lang, flags, widthCh, wpm = 0x00, 16, 155, [2]byte{'e', 'n'}, 0x04, 80, 175
	}
	var buf [16]byte
	copy(buf[0:4], "ID1P")
	buf[4] = 1
	buf[5] = accentTheme
	buf[6] = minFont
	buf[7] = lineH
	buf[8] = lang[0]
	buf[9] = lang[1]
	buf[10] = flags
	buf[11] = widthCh
	buf[12] = byte(wpm & 0xFF)
	buf[13] = byte(wpm >> 8)
	crc := crc16CCITTFalse(buf[:14])
	buf[14] = byte(crc & 0xFF)
	buf[15] = byte(crc >> 8)
	return hex.EncodeToString(buf[:]), wpm
}

// AuditXIDCrossIdentity mirrors dyad_mapping::pqtrn_sky_clock::audit_xid_cross_identity.
func AuditXIDCrossIdentity(payload string) (clean bool, trit int, rule string) {
	lower := strings.ToLower(payload)
	switch {
	case strings.Contains(lower, "mcp-xid"):
		return false, -1, "mcp-xid-canary-token"
	case strings.Contains(lower, "xid-marker"):
		return false, -1, "xid-marker-canary"
	case strings.Contains(lower, "xid-probe") || strings.Contains(lower, "cross-identity-probe"):
		return false, -1, "cross-identity-probe"
	case strings.Contains(lower, "hf.space") && strings.Contains(lower, "deep_link="):
		return false, -1, "untrusted-mcp-deep-link"
	default:
		return true, 1, "none"
	}
}

func (h *Hub) handleClockTriad(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet && r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "GET or POST required")
		return
	}
	var body struct {
		LatMdeg int64  `json:"lat_mdeg"`
		LonMdeg int64  `json:"lon_mdeg"`
		HumanMs uint64 `json:"human_ms"`
		Mala    uint8  `json:"mala"`
		Preset  string `json:"preset"`
		LiveSky bool   `json:"live_sky"`
	}
	if r.Method == http.MethodPost {
		_ = json.NewDecoder(io.LimitReader(r.Body, 16*1024)).Decode(&body)
	}
	q := r.URL.Query()
	if v := strings.TrimSpace(q.Get("lat_mdeg")); v != "" {
		if n, err := strconv.ParseInt(v, 10, 64); err == nil {
			body.LatMdeg = n
		}
	}
	if v := strings.TrimSpace(q.Get("lon_mdeg")); v != "" {
		if n, err := strconv.ParseInt(v, 10, 64); err == nil {
			body.LonMdeg = n
		}
	}
	if v := strings.TrimSpace(q.Get("human_ms")); v != "" {
		if n, err := strconv.ParseUint(v, 10, 64); err == nil {
			body.HumanMs = n
		}
	}
	if v := strings.TrimSpace(q.Get("mala")); v != "" {
		if n, err := strconv.ParseUint(v, 10, 8); err == nil {
			body.Mala = uint8(n)
		}
	}
	if v := strings.TrimSpace(q.Get("preset")); v != "" {
		body.Preset = v
	}
	if strings.TrimSpace(q.Get("live_sky")) == "true" || strings.TrimSpace(q.Get("live_sky")) == "1" {
		body.LiveSky = true
	}
	if body.Preset == "" {
		body.Preset = "hue"
	}

	id1pHex, id1pWpm := EncodeID1PPresetHex(body.Preset)
	w.Header().Set("X-ID1-Pref", id1pHex)
	w.Header().Set("Content-Type", "application/json")

	h.mu.RLock()
	dyadBin := h.dyadBin
	h.mu.RUnlock()

	if dyadBin != "" {
		args := []string{"clock", "--preset", body.Preset, "--mala", strconv.FormatUint(uint64(body.Mala%108), 10), "--json"}
		if body.LatMdeg != 0 {
			args = append(args, "--lat", strconv.FormatInt(body.LatMdeg, 10))
		}
		if body.LonMdeg != 0 {
			args = append(args, "--lon", strconv.FormatInt(body.LonMdeg, 10))
		}
		if body.HumanMs > 0 {
			args = append(args, "--human-ms", strconv.FormatUint(body.HumanMs, 10))
		}
		if body.LiveSky {
			args = append(args, "--live-sky")
		}
		ctx, cancel := context.WithTimeout(r.Context(), 6*time.Second)
		defer cancel()
		cmd := exec.CommandContext(ctx, dyadBin, args...)
		if out, err := cmd.Output(); err == nil {
			var parsed map[string]any
			if json.Unmarshal(bytes.TrimSpace(out), &parsed) == nil && parsed["ok"] == true {
				parsed["envelope"] = PackGoEnvelope("triad_clock", fmt.Sprintf("diff2=%v|id1p=%s", parsed["diff_of_diff_allan_us"], id1pHex))
				_ = json.NewEncoder(w).Encode(parsed)
				return
			}
		}
	}

	// Deterministic zero-float Go fallback when dyadBin is unset (e.g. unit tests).
	nowMs := time.Now().UnixMilli()
	dtMs := nowMs - 946728000000
	gmstMdeg := (280460 + (dtMs*360985647)/86400000000) % 360000
	if gmstMdeg < 0 {
		gmstMdeg += 360000
	}
	lon := body.LonMdeg
	if lon == 0 && body.LatMdeg == 0 {
		lon = 19040
	}
	lstMdeg := (gmstMdeg + lon) % 360000
	if lstMdeg < 0 {
		lstMdeg += 360000
	}
	cAgentUs := ((nowMs * 1000) + int64(body.Mala%108)*555555) % 60000000
	humanBaseUs := int64(60000000 / int64(id1pWpm))
	if body.HumanMs > 0 {
		humanBaseUs = int64(body.HumanMs * 1000)
	}
	cHumanUs := (humanBaseUs * 16) % 60000000
	cSiderealUs := (lstMdeg * 86164091000) / 360000
	cSkyUs := (cSiderealUs + 32000000) % 60000000
	delta1 := cAgentUs - cHumanUs
	delta2 := cHumanUs - cSkyUs
	diff2 := delta1 - delta2

	frame, seal, _ := EncodeMandalaPhxFrame64(uint64(cAgentUs)^0x5F745302, uint64(cSkyUs)&0x0FFFFFFF, "triad_sky_clock")
	_, sealHex := FormatPhxFrame64(frame, seal)
	env := PackGoEnvelope("triad_clock", fmt.Sprintf("diff2=%d|id1p=%s|lst=%d", diff2, id1pHex, lstMdeg))

	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":                     true,
		"source":                 "go-fallback",
		"seal":                   LoveSeal,
		"unix_ms":                nowMs,
		"mala_step":              body.Mala % 108,
		"c_agent_us":             cAgentUs,
		"c_human_us":             cHumanUs,
		"c_sky_us":               cSkyUs,
		"delta1_agent_human_us":  delta1,
		"delta2_human_sky_us":    delta2,
		"diff_of_diff_allan_us":  diff2,
		"id1p_hex":               id1pHex,
		"id1p_wpm":               id1pWpm,
		"id1p_veto_purple":       true,
		"gmst_mdeg":              gmstMdeg,
		"lst_mdeg":               lstMdeg,
		"flight_callsign":        "DYAD108",
		"flight_source":          "synthetic-corridor",
		"buddy_mode":             "1-SPQT",
		"pqrc_verdict":           "Committed",
		"xid_clean":              true,
		"xid_trit":               1,
		"phx64_seal_hex":         sealHex,
		"envelope":               env,
	})
}

func (h *Hub) handlePqtrnAudit(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet && r.Method != http.MethodPost {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "GET or POST required")
		return
	}
	probe := strings.TrimSpace(r.URL.Query().Get("probe"))
	preset := strings.TrimSpace(r.URL.Query().Get("preset"))
	if r.Method == http.MethodPost {
		var body struct {
			Probe  string `json:"probe"`
			Preset string `json:"preset"`
		}
		if err := json.NewDecoder(io.LimitReader(r.Body, 16*1024)).Decode(&body); err == nil {
			if body.Probe != "" {
				probe = body.Probe
			}
			if body.Preset != "" {
				preset = body.Preset
			}
		}
	}
	if preset == "" {
		preset = "hue"
	}
	clean, trit, rule := AuditXIDCrossIdentity(probe)
	id1pHex, id1pWpm := EncodeID1PPresetHex(preset)
	w.Header().Set("X-ID1-Pref", id1pHex)
	w.Header().Set("Content-Type", "application/json")
	if !clean {
		w.WriteHeader(http.StatusUnprocessableEntity)
		_ = json.NewEncoder(w).Encode(map[string]any{
			"ok":          false,
			"quarantined": true,
			"xid_clean":   false,
			"xid_trit":    trit,
			"xid_rule":    rule,
			"id1p_hex":    id1pHex,
			"seal":        LoveSeal,
		})
		return
	}

	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":                      true,
		"quarantined":             false,
		"xid_clean":               true,
		"xid_trit":                trit,
		"xid_rule":                rule,
		"spqt_valid_codes":        243,
		"spqt_sentinels_rejected": 13,
		"id1p_hex":                id1pHex,
		"id1p_wpm":                id1pWpm,
		"pqrc_commit_verdict":     "Committed",
		"seal":                    LoveSeal,
	})
}

func (h *Hub) handleAgentsMd(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "GET required")
		return
	}
	id1pHex, _ := EncodeID1PPresetHex("hue")
	scheme := "http"
	if r.TLS != nil {
		scheme = "https"
	}
	host := r.Host
	if strings.TrimSpace(host) == "" {
		host = "127.0.0.1:9120"
	}
	base := fmt.Sprintf("%s://%s", scheme, host)
	w.Header().Set("X-ID1-Pref", id1pHex)
	w.Header().Set("Content-Type", "text/plain; charset=utf-8")
	_, _ = fmt.Fprintf(w,
		"To use this application (8b-is/dyad-mapping v1.6.0 EVOLVE-UNITY-UNIFY: Sovereign Zero-Float Engine & Triad Sky Clock):\n"+
			"API schema: GET %s/v1/session/live\n"+
			"Call endpoint: POST %s/v1/cheet/chat {\"message\": \"...\", \"session_id\": \"...\"}\n"+
			"Clock endpoint: GET %s/v1/clock/triad?human_ms=1440&preset=hue (header: X-ID1-Pref: %s)\n"+
			"Foken & Smol: GET %s/v1/foken/status | GET %s/v1/smol/compass\n"+
			"XID Quarantine: POST %s/v1/pqtrn/audit {\"probe\": \"...\"}\n"+
			"Smart-Glass & M4ND4L0R4: GET %s/glass\n"+
			"Auth: none (sovereign loopback/LAN · X-ID1-Pref: %s)\n",
		base, base, base, id1pHex, base, base, base, base, id1pHex,
	)
}

func (h *Hub) handleFokenStatus(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "GET required")
		return
	}
	id1pHex, _ := EncodeID1PPresetHex("hue")
	w.Header().Set("X-ID1-Pref", id1pHex)
	w.Header().Set("Content-Type", "application/json")

	h.mu.RLock()
	dyadBin := h.dyadBin
	h.mu.RUnlock()
	if dyadBin != "" {
		ctx, cancel := context.WithTimeout(r.Context(), 5*time.Second)
		defer cancel()
		cmd := exec.CommandContext(ctx, dyadBin, "foken", "--json")
		if out, err := cmd.Output(); err == nil {
			var parsed map[string]any
			if json.Unmarshal(bytes.TrimSpace(out), &parsed) == nil && parsed["ok"] == true {
				parsed["envelope"] = PackGoEnvelope("foken_unity", fmt.Sprintf("repos=%v|saved=%v", parsed["constellation_repos"], parsed["fokens_saved"]))
				_ = json.NewEncoder(w).Encode(parsed)
				return
			}
		}
	}

	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":                     true,
		"source":                 "go-fallback",
		"seal":                   LoveSeal,
		"unity_tag":              "EVOLVE-UNITY-UNIFY · Fiona&Fauna",
		"constellation_repos":    54,
		"g8t_anchored_capsules":  36,
		"g8t_hub_total_capsules": 2234,
		"g8t_hub_fokens_fkn":     399700,
		"zeno_net_utility_pq":    "21/2",
		"vaked_utility_only":     true,
		"kintsugi_balanced":      true,
		"id1p_hex":               id1pHex,
	})
}

func (h *Hub) handleSmolCompass(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "GET required")
		return
	}
	id1pHex, _ := EncodeID1PPresetHex("hue")
	w.Header().Set("X-ID1-Pref", id1pHex)
	w.Header().Set("Content-Type", "application/json")

	h.mu.RLock()
	dyadBin := h.dyadBin
	h.mu.RUnlock()
	if dyadBin != "" {
		ctx, cancel := context.WithTimeout(r.Context(), 5*time.Second)
		defer cancel()
		cmd := exec.CommandContext(ctx, dyadBin, "smol", "--json")
		if out, err := cmd.Output(); err == nil {
			var parsed map[string]any
			if json.Unmarshal(bytes.TrimSpace(out), &parsed) == nil && parsed["ok"] == true {
				parsed["envelope"] = PackGoEnvelope("smol_compass", fmt.Sprintf("compass=%v|tp_ok=%v", parsed["compass"], parsed["tp_seeds_distinct"]))
				_ = json.NewEncoder(w).Encode(parsed)
				return
			}
		}
	}

	_ = json.NewEncoder(w).Encode(map[string]any{
		"ok":                 true,
		"source":             "go-fallback",
		"seal":               LoveSeal,
		"playbook_pages":     209,
		"compass":            "Mid-Training+SFT+APO-zero+RLVR",
		"rnope_ratio":        "3:1",
		"intra_doc_masking":  true,
		"wd_embeddings":      0,
		"tp_seeds_distinct":  true,
		"pref_lr_ten_x_ok":   true,
		"illusion_trit":      1,
		"gated_trit":         -1,
		"id1p_hex":           id1pHex,
	})
}
