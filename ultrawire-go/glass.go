package ultrawire

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"os/exec"
	"strings"
	"time"
)

const smartGlassHTML = `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no" />
<title>8b-is Smart-Glass Optical LoRA &amp; Forest Nomad SLM (120Hz DLP-Link)</title>
<style>
  :root { --bg: #05060a; --panel: #0b1018; --cyan: #00f0ff; --amber: #ff9f1c; --blue: #0066ff; --mint: #2ecc71; --ink: #e6f4ff; }
  * { box-sizing: border-box; user-select: none; -webkit-user-select: none; }
  body { margin: 0; background: var(--bg); color: var(--ink); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; overflow-x: hidden; }
  #syncBar { width: 100%; height: 48px; background: #ffffff; border-bottom: 2px solid var(--cyan); display: flex; align-items: center; justify-content: space-between; padding: 0 14px; font-weight: 700; color: #05060a; letter-spacing: 0.04em; }
  .wrap { display: grid; grid-template-columns: 1fr 340px; gap: 12px; padding: 12px; max-width: 1280px; margin: 0 auto; }
  @media (max-width: 900px) { .wrap { grid-template-columns: 1fr; } }
  .panel { background: var(--panel); border: 1px solid #163042; border-radius: 10px; padding: 12px; }
  h2 { margin: 0 0 8px 0; font-size: 13px; color: var(--cyan); text-transform: uppercase; letter-spacing: 0.08em; }
  canvas#slm { width: 100%; aspect-ratio: 1 / 1; max-height: 68vh; display: block; border-radius: 8px; border: 1px solid #1e4258; background: #000; cursor: crosshair; }
  .row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; margin-bottom: 8px; font-size: 12px; }
  button { background: #102030; color: var(--ink); border: 1px solid var(--cyan); padding: 6px 10px; border-radius: 6px; font: inherit; font-size: 12px; cursor: pointer; }
  button.active { background: var(--cyan); color: #05060a; font-weight: 700; }
  input[type=range] { width: 100%; accent-color: var(--cyan); }
  select { background: #09131d; color: var(--ink); border: 1px solid #1e4258; padding: 5px; border-radius: 5px; font: inherit; font-size: 12px; }
  video { width: 100%; max-height: 130px; border-radius: 6px; border: 1px solid #1e4258; background: #000; object-fit: cover; }
  pre { margin: 8px 0 0 0; font-size: 11px; color: #8fd9ff; white-space: pre-wrap; word-break: break-word; }
</style>
</head>
<body>
  <div id="syncBar">
    <span>DLP-LINK OPTICAL SYNC STROBE (96-144Hz / VBUS +5V POWER)</span>
    <span id="fpsLabel">PHASE: t+</span>
  </div>
  <div class="wrap">
    <div class="panel">
      <h2>8x8 Spatial Light Modulator (63 Essences + Refuge Trit 0 · Chromostereopsis L=Blue / R=Amber)</h2>
      <canvas id="slm" width="640" height="640"></canvas>
      <div class="row" style="margin-top:8px;">
        <button id="modeLab" class="active">Mode: Indoor DLP / OLED SLM</button>
        <button id="modeNomad">Mode: Forest Canopy Nomad</button>
        <button id="phaseFlip">Phase T/2 Invert (-1 &lt;-&gt; +1)</button>
        <button id="polarCal">Polarizer Calibration (Rotate 90&deg;)</button>
      </div>
    </div>
    <div class="panel">
      <h2>Optical LoRA + 5-Axis Wind Control</h2>
      <div class="row">
        <label style="width:100%">Stereo Disparity (&Delta;x): <span id="dispVal">6</span> px
          <input id="dispRange" type="range" min="-24" max="24" value="6" />
        </label>
        <label style="width:100%">5-Axis Wind Azimuth: <span id="azVal">45</span>&deg; (N/E/S/W PWM)
          <input id="azRange" type="range" min="0" max="359" value="45" />
        </label>
        <label style="width:100%">Top -Z Downdraft (Weight Decay): <span id="topVal">48</span>/255
          <input id="topRange" type="range" min="0" max="255" value="48" />
        </label>
      </div>
      <div class="row">
        <span>Target Essence:</span>
        <select id="targetSel">
          <option value="al-Biruni">al-Biruni</option>
          <option value="Erdos">Erdos</option>
          <option value="Cseh Tamas">Cseh Tamas (ultra-core)</option>
          <option value="Ada Lovelace">Ada Lovelace</option>
          <option value="Bolyai Janos">Bolyai Janos</option>
        </select>
      </div>
      <div class="row">
        <button id="camBtn">Start Camera Differential Sensor</button>
        <button id="stepBtn">Commit Optical Step -&gt; .dw64</button>
      </div>
      <video id="cam" playsinline muted></video>
      <canvas id="camSample" width="64" height="32" style="display:none;"></canvas>
      <pre id="telemetry">Probing :9120/v1/glass/status ...</pre>
    </div>
  </div>
<script>
const syncBar = document.getElementById('syncBar');
const fpsLabel = document.getElementById('fpsLabel');
const canvas = document.getElementById('slm');
const ctx = canvas.getContext('2d');
const tele = document.getElementById('telemetry');
let grid = Array.from({length: 64}, (_, i) => ((i * 7 + 1) % 3) - 1);
let syncTick = false, phaseInvert = false, nomadMode = false, polarMode = false;
let disparityPx = 6, azDeg = 45, topPwm = 48, frameCount = 0, lastFpsAt = performance.now(), estHz = 120;
let camStream = null, warmFlux = 3900, coldFlux = 1450, uvFlux = 960;

document.getElementById('dispRange').oninput = e => { disparityPx = +e.target.value; document.getElementById('dispVal').textContent = disparityPx; };
document.getElementById('azRange').oninput = e => { azDeg = +e.target.value; document.getElementById('azVal').textContent = azDeg; };
document.getElementById('topRange').oninput = e => { topPwm = +e.target.value; document.getElementById('topVal').textContent = topPwm; };
document.getElementById('phaseFlip').onclick = () => { phaseInvert = !phaseInvert; };
document.getElementById('polarCal').onclick = () => { polarMode = !polarMode; };
document.getElementById('modeLab').onclick = () => { nomadMode = false; document.getElementById('modeLab').classList.add('active'); document.getElementById('modeNomad').classList.remove('active'); };
document.getElementById('modeNomad').onclick = () => { nomadMode = true; document.getElementById('modeNomad').classList.add('active'); document.getElementById('modeLab').classList.remove('active'); };

canvas.onclick = ev => {
  const rect = canvas.getBoundingClientRect();
  const col = Math.floor(((ev.clientX - rect.left) / rect.width) * 8);
  const row = Math.floor(((ev.clientY - rect.top) / rect.height) * 8);
  const idx = Math.max(0, Math.min(63, row * 8 + col));
  grid[idx] = grid[idx] === 1 ? -1 : (grid[idx] === -1 ? 0 : 1);
};

document.getElementById('camBtn').onclick = async () => {
  try {
    camStream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' } });
    document.getElementById('cam').srcObject = camStream;
    await document.getElementById('cam').play();
  } catch (e) {
    tele.textContent = 'Camera fallback active (synthetic optical bench): ' + e.message;
  }
};

function sampleCamera() {
  const v = document.getElementById('cam');
  if (!camStream || v.readyState < 2) return;
  const sc = document.getElementById('camSample');
  const sctx = sc.getContext('2d');
  sctx.drawImage(v, 0, 0, 64, 32);
  const px = sctx.getImageData(0, 0, 64, 32).data;
  let lBlue = 0, rAmber = 0;
  for (let y = 0; y < 32; y++) {
    for (let x = 0; x < 64; x++) {
      const k = (y * 64 + x) * 4;
      if (x < 32) lBlue += px[k + 2];
      else rAmber += px[k] + (px[k + 1] >> 1);
    }
  }
  warmFlux = rAmber;
  coldFlux = lBlue;
}

async function commitStep() {
  sampleCamera();
  const target = document.getElementById('targetSel').value;
  try {
    const r = await fetch('/v1/glass/step', {
      method: 'POST',
      headers: {'Content-Type': 'application/json'},
      body: JSON.stringify({ target, warm_630: warmFlux, cold_445: coldFlux, uv_515: uvFlux, azimuth_deg: azDeg, downdraft_pwm: topPwm, airborne: true })
    });
    const j = await r.json();
    tele.textContent = JSON.stringify(j, null, 2);
  } catch (e) {
    tele.textContent = 'Step error: ' + e.message;
  }
}
document.getElementById('stepBtn').onclick = commitStep;

function render() {
  syncTick = !syncTick;
  frameCount++;
  const now = performance.now();
  if (now - lastFpsAt >= 500) {
    estHz = Math.round((frameCount * 1000) / (now - lastFpsAt));
    frameCount = 0;
    lastFpsAt = now;
  }
  const activePhase = phaseInvert ? !syncTick : syncTick;
  syncBar.style.background = activePhase ? '#ffffff' : '#05060a';
  syncBar.style.color = activePhase ? '#05060a' : '#00f0ff';
  fpsLabel.textContent = estHz + 'Hz | ' + (activePhase ? 't+ (+1 Rail)' : 't- (-1 Rail)');

  ctx.fillStyle = '#05060a';
  ctx.fillRect(0, 0, 640, 640);
  const w = 80, h = 80;
  for (let i = 0; i < 64; i++) {
    let val = grid[i];
    if (phaseInvert && val !== 0) val = -val;
    const x = (i % 8) * w;
    const y = Math.floor(i / 8) * h;
    if (polarMode) {
      ctx.fillStyle = ((i + (syncTick ? 1 : 0)) % 2 === 0) ? '#ffffff' : '#00f0ff';
      ctx.fillRect(x + 2, y + 2, w - 4, h - 4);
      continue;
    }
    if (nomadMode && ((i + frameCount) % 5 === 0)) {
      ctx.fillStyle = '#ffbf47';
      ctx.fillRect(x + 4, y + 4, w - 8, h - 8);
    } else if (val > 0) {
      ctx.fillStyle = '#ff9f1c';
      ctx.fillRect(x + 3 + disparityPx, y + 3, w - 6, h - 6);
    } else if (val < 0) {
      ctx.fillStyle = '#0066ff';
      ctx.fillRect(x + 3 - disparityPx, y + 3, w - 6, h - 6);
    } else {
      ctx.strokeStyle = '#00f0ff';
      ctx.strokeRect(x + 8, y + 8, w - 16, h - 16);
    }
  }
  requestAnimationFrame(render);
}
requestAnimationFrame(render);
fetch('/v1/glass/status').then(r => r.json()).then(j => { tele.textContent = JSON.stringify(j, null, 2); }).catch(() => {});
</script>
</body>
</html>
`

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
	if r.Method != http.MethodGet {
		writeJSONError(w, http.StatusMethodNotAllowed, "method_not_allowed", "method not allowed")
		return
	}
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	w.Header().Set("Cache-Control", "no-store")
	_, _ = w.Write([]byte(smartGlassHTML))
}

func (h *Hub) handleGlassStatus(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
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
	_ = json.NewEncoder(w).Encode(doc)
}

func (h *Hub) handleGlassStep(w http.ResponseWriter, r *http.Request) {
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
