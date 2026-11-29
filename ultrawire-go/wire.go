package ultrawire

import (
	"encoding/json"
	"errors"
	"net"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"time"
)

const (
	// LoveSeal anchors BeeHive / kompress-super-ultra frames across Rust, ARM64 ASM, and Go.
	LoveSeal = "{<3,<3,<3}+1"
	// AndroidTarget locks mobile wire traffic to Android arm64-v8a ONLY.
	AndroidTarget = "aarch64-linux-android"
	// ZenoBasis and FnvPrime match `src/asm_aarch64.rs` bit-for-bit.
	ZenoBasis uint64 = 0x5F745302BDDBB7DE
	FnvPrime  uint64 = 0x00000100000001B3

	envelopePrefix = "<~~0o0|ANDROID_AGY:" + LoveSeal + "|b3:"
	envelopeSuffix = "|0o0~~>"
)

var allowedMaleVoices = map[string]bool{
	"am_michael": true,
	"am_adam":    true,
	"bm_george":  true,
	"bm_lewis":   true,
}

// IsAllowedMaleVoice reports whether `v` is one of the 4 kokoro-tiny male presets.
func IsAllowedMaleVoice(v string) bool {
	return allowedMaleVoices[strings.TrimSpace(v)]
}

func isValidKind(kind string) bool {
	if len(kind) == 0 {
		return false
	}
	for i := 0; i < len(kind); i++ {
		c := kind[i]
		isAZ := (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z')
		isNum := c >= '0' && c <= '9'
		if !isAZ && !isNum && c != '_' && c != '-' {
			return false
		}
	}
	return true
}

func sanitizeKind(kind string) string {
	if isValidKind(kind) {
		return kind
	}
	var b strings.Builder
	b.Grow(len(kind) + 5)
	for i := 0; i < len(kind); i++ {
		c := kind[i]
		isAZ := (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z')
		isNum := c >= '0' && c <= '9'
		if isAZ || isNum || c == '_' || c == '-' {
			b.WriteByte(c)
		} else {
			b.WriteByte('_')
		}
	}
	if b.Len() == 0 {
		return "pulse"
	}
	return b.String()
}

func sanitizePayload(payload string) string {
	if !strings.Contains(payload, envelopeSuffix) && !strings.ContainsAny(payload, "\r\n") {
		return payload
	}
	s := strings.ReplaceAll(payload, envelopeSuffix, "|0o0_esc>")
	s = strings.ReplaceAll(s, "\r", " ")
	return strings.ReplaceAll(s, "\n", " ")
}

func isValidB3(b3 string) bool {
	if len(b3) != 9 {
		return false
	}
	for i := 0; i < 9; i++ {
		switch b3[i] {
		case '0', '1', 'T':
		default:
			return false
		}
	}
	return true
}

func isValidPTrn(ptrn string) bool {
	if len(ptrn) != 24 {
		return false
	}
	for i := 0; i < 24; i++ {
		switch ptrn[i] {
		case '-', '0', '+':
		default:
			return false
		}
	}
	return true
}

func extract9TritsArray(folded uint64) [9]byte {
	var out [9]byte
	for i := 0; i < 9; i++ {
		switch folded % 3 {
		case 0:
			out[i] = '0'
		case 1:
			out[i] = '1'
		default:
			out[i] = 'T'
		}
		folded /= 3
	}
	return out
}

func foldB3SealStringPartsArray(parts ...string) (uint64, [9]byte) {
	h := ZenoBasis
	for _, part := range parts {
		for i := 0; i < len(part); i++ {
			h = (h ^ uint64(part[i])) * FnvPrime
		}
	}
	return h, extract9TritsArray(h ^ (h >> 32))
}

// FoldB3SealParts computes the 64-bit hash + 9-trit seal directly across string slices
// without intermediate string concatenation.
func FoldB3SealParts(parts ...string) (uint64, string) {
	h, arr := foldB3SealStringPartsArray(parts...)
	return h, string(arr[:])
}

// FoldB3Seal computes the exact same 64-bit hash + 9-trit balanced-ternary (`0`,`1`,`T`)
// seal as `fold_b3_seal_asm` in Rust/ARM64 assembly.
func FoldB3Seal(data []byte) (uint64, string) {
	h := ZenoBasis
	for _, b := range data {
		h = (h ^ uint64(b)) * FnvPrime
	}
	arr := extract9TritsArray(h ^ (h >> 32))
	return h, string(arr[:])
}

// PackGoEnvelope wraps kind + payload in a `{<3,<3,<3}+1` ANDROID_AGY wire envelope
// using a single exact-capacity builder allocation.
func PackGoEnvelope(kind, payload string) string {
	cleanKind := sanitizeKind(kind)
	cleanPayload := sanitizePayload(payload)
	_, b3 := foldB3SealStringPartsArray("ANDROID_AGY:", LoveSeal, "|kind:", cleanKind, "|", cleanPayload)
	var sb strings.Builder
	sb.Grow(len(envelopePrefix) + 9 + 6 + len(cleanKind) + 1 + len(cleanPayload) + len(envelopeSuffix))
	sb.WriteString(envelopePrefix)
	sb.Write(b3[:])
	sb.WriteString("|kind:")
	sb.WriteString(cleanKind)
	sb.WriteByte('|')
	sb.WriteString(cleanPayload)
	sb.WriteString(envelopeSuffix)
	return sb.String()
}

// VerifyGoEnvelope checks delimiters, kind/trit alphabets, and recomputes the `b3` 9-trit seal
// with zero heap allocations.
func VerifyGoEnvelope(frame string) (kind string, payload string, err error) {
	if !strings.HasPrefix(frame, envelopePrefix) {
		return "", "", errors.New("missing ANDROID_AGY {<3,<3,<3}+1 prefix")
	}
	if !strings.HasSuffix(frame, envelopeSuffix) {
		return "", "", errors.New("missing |0o0~~> suffix")
	}
	inner := frame[len(envelopePrefix) : len(frame)-len(envelopeSuffix)]
	b3Got, afterB3, ok := strings.Cut(inner, "|")
	if !ok || !isValidB3(b3Got) {
		return "", "", errors.New("invalid b3 seal format or trit alphabet")
	}
	afterPtrn := afterB3
	if strings.HasPrefix(afterB3, "pTrn:") {
		ptrnWithTag, rest, found := strings.Cut(afterB3, "|")
		if !found || !isValidPTrn(ptrnWithTag[len("pTrn:"):]) {
			return "", "", errors.New("invalid pTrn signature format or width")
		}
		afterPtrn = rest
	}
	if !strings.HasPrefix(afterPtrn, "kind:") {
		return "", "", errors.New("missing kind field")
	}
	afterKindTag := afterPtrn[len("kind:"):]
	kind, payload, ok = strings.Cut(afterKindTag, "|")
	if !ok || !isValidKind(kind) {
		return "", "", errors.New("invalid kind identifier")
	}
	if strings.Contains(payload, envelopeSuffix) || strings.ContainsAny(payload, "\r\n") {
		return "", "", errors.New("payload contains forbidden terminator or newline")
	}
	_, expected := foldB3SealStringPartsArray("ANDROID_AGY:", LoveSeal, "|kind:", kind, "|", payload)
	for i := 0; i < 9; i++ {
		if b3Got[i] != expected[i] {
			return "", "", errors.New("b3 seal mismatch")
		}
	}
	return kind, payload, nil
}

type HermesStatus struct {
	HomeExists    bool   `json:"home_exists"`
	GatewayState  string `json:"gateway_state"`
	CodeVersion   string `json:"code_version"`
	PID           string `json:"pid"`
	SocketExists  bool   `json:"socket_exists"`
	StateDBExists bool   `json:"state_db_exists"`
	Port9119Open  bool   `json:"port_9119_open"`
}

type MemPalaceStatus struct {
	HomeExists    bool   `json:"home_exists"`
	Identity      string `json:"identity"`
	SQLiteMiB     int64  `json:"sqlite_mib"`
	Port56708Open bool   `json:"port_56708_open"`
}

type WaStreamStatus struct {
	Port8797Open bool `json:"port_8797_open"`
}

type ProbeSnapshot struct {
	Hermes    HermesStatus
	MemPalace MemPalaceStatus
	WaStream  WaStreamStatus
}

func tcpOpen(addr string) bool {
	c, err := net.DialTimeout("tcp", addr, 150*time.Millisecond)
	if err != nil {
		return false
	}
	_ = c.Close()
	return true
}

func homeDir() string {
	if h, err := os.UserHomeDir(); err == nil && h != "" {
		return h
	}
	return "."
}

func fileExists(path string) bool {
	_, err := os.Stat(path)
	return err == nil
}

type hermesGatewayDoc struct {
	GatewayState string          `json:"gateway_state"`
	CodeVersion  string          `json:"code_version"`
	PID          json.RawMessage `json:"pid"`
}

func ProbeHermes() HermesStatus {
	hermesHome := filepath.Join(homeDir(), ".hermes")
	state := "unknown"
	ver := "unknown"
	pid := "none"
	if rawBytes, err := os.ReadFile(filepath.Join(hermesHome, "gateway_state.json")); err == nil {
		var doc hermesGatewayDoc
		if json.Unmarshal(rawBytes, &doc) == nil {
			if doc.GatewayState != "" {
				state = doc.GatewayState
			}
			if doc.CodeVersion != "" {
				ver = doc.CodeVersion
			}
			if len(doc.PID) > 0 {
				p := strings.Trim(string(doc.PID), `" `)
				if p != "" && p != "null" {
					pid = p
				}
			}
		}
	}
	return HermesStatus{
		HomeExists:    fileExists(hermesHome),
		GatewayState:  state,
		CodeVersion:   ver,
		PID:           pid,
		SocketExists:  fileExists(filepath.Join(hermesHome, "gateway.sock")),
		StateDBExists: fileExists(filepath.Join(hermesHome, "state.db")),
		Port9119Open:  tcpOpen("127.0.0.1:9119"),
	}
}

func ProbeMemPalace() MemPalaceStatus {
	home := homeDir()
	mpHome := filepath.Join(home, ".mempalace")
	idBytes, _ := os.ReadFile(filepath.Join(mpHome, "identity.txt"))
	idLine := strings.TrimSpace(strings.SplitN(string(idBytes), "\n", 2)[0])
	sqlitePath := filepath.Join(home, ".config", "mempalace", "palace", "chroma.sqlite3")
	var mib int64
	if info, err := os.Stat(sqlitePath); err == nil {
		mib = info.Size() / (1024 * 1024)
	}
	return MemPalaceStatus{
		HomeExists:    fileExists(mpHome),
		Identity:      idLine,
		SQLiteMiB:     mib,
		Port56708Open: tcpOpen("127.0.0.1:56708"),
	}
}

func ProbeWaStream() WaStreamStatus {
	return WaStreamStatus{
		Port8797Open: tcpOpen("127.0.0.1:8797"),
	}
}

// ProbeSnapshotAll runs Hermes, MemPalace, and wa-stream probes in parallel.
func ProbeSnapshotAll() ProbeSnapshot {
	var snap ProbeSnapshot
	var wg sync.WaitGroup
	wg.Add(3)
	go func() {
		defer wg.Done()
		snap.Hermes = ProbeHermes()
	}()
	go func() {
		defer wg.Done()
		snap.MemPalace = ProbeMemPalace()
	}()
	go func() {
		defer wg.Done()
		snap.WaStream = ProbeWaStream()
	}()
	wg.Wait()
	return snap
}
