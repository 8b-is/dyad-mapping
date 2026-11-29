package ultrawire

import (
	"encoding/binary"
	"errors"
)

const (
	M8AFrameBytes = 64
	M8AMagic      = "M8A1"
	M8AVersion    = 1

	M8AFlagBonobo      uint16 = 1 << 0
	M8AFlagRecalTrance uint16 = 1 << 1
	M8AFlagCollapseOK  uint16 = 1 << 2
	M8AFlagParityOK    uint16 = 1 << 3
)

// M8AFrame mirrors Rust's 64-byte binary MEMNET capsule (`src/research_unifier.rs`) byte-for-byte.
type M8AFrame struct {
	Version        uint16 `json:"version"`
	Flags          uint16 `json:"flags"`
	Epoch          uint64 `json:"epoch"`
	KappaNum       int64  `json:"kappa_num"`
	KappaDen       int64  `json:"kappa_den"`
	Mem8EnergyQ16  uint64 `json:"mem8_energy_q16"`
	WaveRootHash   uint64 `json:"wave_root_hash"`
	UltraRecalcPPM uint64 `json:"ultra_recalc_ppm"`
	SealHash       uint64 `json:"seal_hash"`
}

func sealM8AHeader56(hdr56 []byte) uint64 {
	h := ZenoBasis
	for i := 0; i < 56; i++ {
		h = (h ^ uint64(hdr56[i])) * FnvPrime
	}
	for i := 0; i < len(LoveSeal); i++ {
		h = (h ^ uint64(LoveSeal[i])) * FnvPrime
	}
	return h
}

// EncodeM8A packs an M8AFrame into 64 little-endian bytes sealed with `{<3,<3,<3}+1`.
func EncodeM8A(f M8AFrame) [M8AFrameBytes]byte {
	var buf [M8AFrameBytes]byte
	copy(buf[0:4], M8AMagic)
	binary.LittleEndian.PutUint16(buf[4:6], f.Version)
	binary.LittleEndian.PutUint16(buf[6:8], f.Flags)
	binary.LittleEndian.PutUint64(buf[8:16], f.Epoch)
	binary.LittleEndian.PutUint64(buf[16:24], uint64(f.KappaNum))
	binary.LittleEndian.PutUint64(buf[24:32], uint64(f.KappaDen))
	binary.LittleEndian.PutUint64(buf[32:40], f.Mem8EnergyQ16)
	binary.LittleEndian.PutUint64(buf[40:48], f.WaveRootHash)
	binary.LittleEndian.PutUint64(buf[48:56], f.UltraRecalcPPM)
	seal := sealM8AHeader56(buf[0:56])
	binary.LittleEndian.PutUint64(buf[56:64], seal)
	return buf
}

// CollapseAllowed enforces `κ = KappaNum/KappaDen <= 2` and M8AFlagCollapseOK.
func (f M8AFrame) CollapseAllowed() bool {
	if (f.Flags&M8AFlagCollapseOK) == 0 || f.KappaDen <= 0 {
		return false
	}
	// Exact integer cross-check avoiding overflow when denominator is bounded: Num <= 2*Den.
	return f.KappaNum <= f.KappaDen*2
}

// DecodeAndVerifyM8A validates magic, version, kappa denominator, and 64-bit `{<3,<3,<3}+1` seal
// with zero heap allocations.
func DecodeAndVerifyM8A(raw []byte) (M8AFrame, error) {
	var zero M8AFrame
	if len(raw) != M8AFrameBytes {
		return zero, errors.New("m8a frame must be exactly 64 bytes")
	}
	if raw[0] != 'M' || raw[1] != '8' || raw[2] != 'A' || raw[3] != '1' {
		return zero, errors.New("invalid m8a magic")
	}
	ver := binary.LittleEndian.Uint16(raw[4:6])
	if ver != M8AVersion {
		return zero, errors.New("unsupported m8a version")
	}
	sealGot := binary.LittleEndian.Uint64(raw[56:64])
	if sealGot != sealM8AHeader56(raw[0:56]) {
		return zero, errors.New("m8a {<3,<3,<3}+1 seal mismatch")
	}
	kDen := int64(binary.LittleEndian.Uint64(raw[24:32]))
	if kDen <= 0 {
		return zero, errors.New("invalid m8a kappa denominator")
	}
	return M8AFrame{
		Version:        ver,
		Flags:          binary.LittleEndian.Uint16(raw[6:8]),
		Epoch:          binary.LittleEndian.Uint64(raw[8:16]),
		KappaNum:       int64(binary.LittleEndian.Uint64(raw[16:24])),
		KappaDen:       kDen,
		Mem8EnergyQ16:  binary.LittleEndian.Uint64(raw[32:40]),
		WaveRootHash:   binary.LittleEndian.Uint64(raw[40:48]),
		UltraRecalcPPM: binary.LittleEndian.Uint64(raw[48:56]),
		SealHash:       sealGot,
	}, nil
}
