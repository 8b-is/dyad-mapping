package ultrawire

import (
	"encoding/binary"
	"encoding/hex"
	"fmt"
	"math/bits"
	"strconv"
	"strings"
)

const (
	phxSealByte  byte   = 0x62
	phxSealInit  uint64 = 0x6262626262626262
	phxGoldenMul uint64 = 0x9E3779B97F4A7C15
)

func gcdU8(a, b uint8) uint8 {
	for b != 0 {
		a, b = b, a%b
	}
	if a == 0 {
		return 1
	}
	return a
}

func mandalaPageIndex(slug string) uint8 {
	switch strings.TrimSpace(slug) {
	case "chladni_64":
		return 1
	case "bolyai_64":
		return 2
	case "wind_wheel_64":
		return 3
	default:
		return 0
	}
}

func parseMaskHex64(raw string) uint64 {
	s := strings.TrimSpace(raw)
	s = strings.TrimPrefix(strings.TrimPrefix(s, "0x"), "0X")
	if s == "" {
		return 0
	}
	v, err := strconv.ParseUint(s, 16, 64)
	if err != nil {
		return 0
	}
	return v
}

// ComputePhxSeal0x62 matches `phx-core::compute_seal_0x62` & `m4nd4l0r4::phx64_compute_seal_0x62` bit-for-bit.
func ComputePhxSeal0x62(prefix56 [56]byte) uint64 {
	acc := phxSealInit
	for i := 0; i < 7; i++ {
		w := binary.LittleEndian.Uint64(prefix56[i*8 : (i+1)*8])
		acc = (acc ^ w) * phxGoldenMul
		acc = bits.RotateLeft64(acc, 13) ^ (acc >> 7)
	}
	return (acc & 0x00FFFFFFFFFFFFFF) | (uint64(phxSealByte) << 56)
}

// EncodeMandalaPhxFrame64 packs 64-petal M4ND4L0R4 optical-LoRA masks into a bit-exact 64B PHX v1.0 Gate-0x62 frame.
func EncodeMandalaPhxFrame64(posMask, negMask uint64, pageSlug string) ([64]byte, uint64, uint64) {
	cleanPos := posMask & ^negMask
	cleanNeg := negMask & ^posMask
	posCnt := uint64(bits.OnesCount64(cleanPos))
	negCnt := uint64(bits.OnesCount64(cleanNeg))
	active := posCnt + negCnt
	signedSum := int64(posCnt) - int64(negCnt)
	netBiased := uint64(signedSum + 64)
	sig := (cleanPos * phxGoldenMul) ^ bits.RotateLeft64(cleanNeg*0xBF58476D1CE4E5B9, 17)
	sig28 := (sig ^ (sig >> 28)) & 0x0FFFFFFF
	packedPQ := ((netBiased & 0x3FF) << 10) | 64
	fpq64 := (sig28 << 36) | ((active & 0xFFFF) << 20) | packedPQ

	rp, rq := uint8(0), uint8(1)
	if active > 0 {
		a8 := uint8(active)
		g := gcdU8(a8, 64)
		rp = a8 / g
		rq = 64 / g
	}

	var prefix [56]byte
	prefix[0], prefix[1], prefix[2], prefix[3] = 'P', 'H', 'X', 0x62
	prefix[4] = (1 << 5) | 2 // PHX v1 | PhxOp::Pack (2)
	prefix[5] = mandalaPageIndex(pageSlug) & 0x0F
	prefix[6] = rp
	prefix[7] = rq
	binary.LittleEndian.PutUint32(prefix[8:12], uint32(fpq64&0xFFFFFFFF))
	binary.LittleEndian.PutUint32(prefix[12:16], uint32(fpq64>>32))

	var trits [200]int8
	for i := 0; i < 64; i++ {
		bit := uint64(1) << uint(i)
		if (cleanPos & bit) != 0 {
			trits[i] = 1
		} else if (cleanNeg & bit) != 0 {
			trits[i] = -1
		}
	}
	for b := 0; b < 40; b++ {
		base := b * 5
		d0 := uint8(trits[base] + 1)
		d1 := uint8(trits[base+1] + 1)
		d2 := uint8(trits[base+2] + 1)
		d3 := uint8(trits[base+3] + 1)
		d4 := uint8(trits[base+4] + 1)
		prefix[16+b] = d0 + 3*d1 + 9*d2 + 27*d3 + 81*d4
	}

	seal := ComputePhxSeal0x62(prefix)
	var out [64]byte
	copy(out[0:56], prefix[:])
	binary.LittleEndian.PutUint64(out[56:64], seal)
	return out, seal, fpq64
}

// VerifyMandalaPhxFrame64 validates magic, version, q>=1, Base-243 bytes, Gate-0x62 byte, and seal.
func VerifyMandalaPhxFrame64(frame [64]byte) bool {
	if frame[0] != 'P' || frame[1] != 'H' || frame[2] != 'X' || frame[3] != 0x62 {
		return false
	}
	if (frame[4]>>5) != 1 || frame[7] == 0 || frame[63] != phxSealByte {
		return false
	}
	for i := 16; i < 56; i++ {
		if frame[i] >= 243 {
			return false
		}
	}
	var prefix [56]byte
	copy(prefix[:], frame[0:56])
	expected := ComputePhxSeal0x62(prefix)
	got := binary.LittleEndian.Uint64(frame[56:64])
	return got == expected
}

func FormatPhxFrame64(frame [64]byte, seal uint64) (string, string) {
	return hex.EncodeToString(frame[:]), fmt.Sprintf("0x%016x", seal)
}
