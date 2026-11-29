package ultrawire

import "testing"

func TestEncodeAndVerifyMandalaPhxFrame64(t *testing.T) {
	pos := uint64(0x0000AAAA555500FE)
	neg := uint64(0x55550000AAAA0000)
	frame, seal, fpq := EncodeMandalaPhxFrame64(pos, neg, "lotus_64")
	if fpq == 0 {
		t.Fatalf("expected non-zero fpq64")
	}
	if frame[0] != 'P' || frame[1] != 'H' || frame[2] != 'X' || frame[3] != 0x62 {
		t.Fatalf("bad magic: %x", frame[0:4])
	}
	if frame[63] != 0x62 {
		t.Fatalf("expected Gate-0x62 final byte, got 0x%02x", frame[63])
	}
	if !VerifyMandalaPhxFrame64(frame) {
		t.Fatalf("expected valid PhxFrame64 (seal=0x%016x)", seal)
	}
	gotHex, gotSeal := FormatPhxFrame64(frame, seal)
	const wantHex = "5048586222002740401c71025077c2a6f186793db63c92d497681e5b6f7979797979797979797979797979797979797979797979797979795d8f238ae8fee262"
	if gotHex != wantHex || gotSeal != "0x62e2fee88a238f5d" {
		t.Fatalf("cross-language parity mismatch:\n  got  %s (%s)\n  want %s (0x62e2fee88a238f5d)", gotHex, gotSeal, wantHex)
	}
	for i := 29; i < 56; i++ {
		if frame[i] != 121 {
			t.Fatalf("expected neutral Base-243 (121) at byte %d, got %d", i, frame[i])
		}
	}
	tampered := frame
	tampered[16] ^= 1
	if VerifyMandalaPhxFrame64(tampered) {
		t.Fatalf("tampered frame must fail Gate-0x62 verification")
	}
	_, _, hp, hq, hreg := ComputeTwoHeatsPQ(192, 64)
	if hp != 13 || hq != 5 || hreg != 1 {
		t.Fatalf("unexpected TwoHeats: %d/%d regime=%d", hp, hq, hreg)
	}
	mirrors := RenderPhxFrameAll7Lenses(frame, seal)
	if len(mirrors) != 7 {
		t.Fatalf("expected 7 lenses, got %d", len(mirrors))
	}
}
