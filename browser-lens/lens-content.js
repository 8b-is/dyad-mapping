(() => {
  'use strict';

  if (window.__sovereignLensContentLoaded) return;
  window.__sovereignLensContentLoaded = true;

  const Core = globalThis.SovereignLensCore;
  if (!Core) return;

  const STATE_KEY = 'sovereignLensState';
  const DEFAULT_STATE = {
    readerOn: false,
    vetoPurple: true,
    hudOpen: false,
    lens: 'HU',
    fontPx: 16,
    linePct: 155,
    colCh: 68,
    wpm: 175
  };

  let state = { ...DEFAULT_STATE };
  let hudHost = null;
  let hudRefs = null;
  let lastNotice = 'ID1P verified · Gate-0x62 ready';

  function applyRootAttributes() {
    const root = document.documentElement;
    if (!root) return;
    root.dataset.sovereignLens = state.readerOn ? 'on' : 'off';
    root.dataset.sovereignVetoPurple = state.vetoPurple ? '1' : '0';
    root.style.setProperty('--id1-font-px', `${state.fontPx | 0}px`);
    root.style.setProperty('--id1-line-h', `${((state.linePct | 0) / 100).toFixed(2)}`);
    root.style.setProperty('--id1-col-ch', `${state.colCh | 0}ch`);
    if (state.vetoPurple) {
      scrubPurpleNodes();
    }
    updateHudDisplay();
  }

  function parseRgb(str) {
    if (!str || str === 'transparent') return null;
    const m = str.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)/);
    if (!m) return null;
    const a = m[4] === undefined ? 1 : parseFloat(m[4]);
    return [parseInt(m[1], 10), parseInt(m[2], 10), parseInt(m[3], 10), a];
  }

  function scrubPurpleNodes() {
    if (!document.body) return;
    const nodes = document.body.querySelectorAll('a,button,span,h1,h2,h3,div,section,header,nav,code,mark');
    const limit = Math.min(nodes.length, 400);
    for (let i = 0; i < limit; i++) {
      const el = nodes[i];
      if (el.id === 'sovereign-lens-root' || el.dataset.slPurified) continue;
      const cs = getComputedStyle(el);
      const fg = parseRgb(cs.color);
      const bg = parseRgb(cs.backgroundColor);
      if (bg && Core.isPurpleRgb(bg[0], bg[1], bg[2], bg[3])) {
        el.dataset.slPurified = 'bg';
      } else if (fg && Core.isPurpleRgb(fg[0], fg[1], fg[2], fg[3])) {
        el.dataset.slPurified = 'text';
      }
    }
  }

  function pageSummaryText() {
    const sel = String(window.getSelection ? window.getSelection() : '').trim();
    if (sel) return sel.slice(0, 600);
    const title = document.title || location.hostname || 'untitled';
    const main = document.querySelector('main,article') || document.body;
    const text = main ? (main.innerText || '').replace(/\s+/g, ' ').trim().slice(0, 480) : '';
    return `${title} — ${text}`;
  }

  function ensureHud() {
    if (hudHost && document.contains(hudHost)) return;
    hudHost = document.createElement('div');
    hudHost.id = 'sovereign-lens-root';
    const shadow = hudHost.attachShadow({ mode: 'open' });

    const style = document.createElement('style');
    style.textContent = `
      :host { all: initial; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif; }
      .box {
        width: 312px;
        background: rgba(6, 13, 22, 0.94);
        -webkit-backdrop-filter: blur(18px);
        backdrop-filter: blur(18px);
        border: 1px solid rgba(0, 229, 255, 0.36);
        border-radius: 14px;
        padding: 12px;
        color: #e6f4ff;
        box-shadow: 0 20px 56px rgba(0, 0, 0, 0.72);
        contain: layout style;
      }
      .hdr { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 8px; }
      .title { font-family: ui-monospace, monospace; font-size: 11px; letter-spacing: 0.14em; color: #00e5ff; font-weight: 700; }
      .badge { font-family: ui-monospace, monospace; font-size: 9px; padding: 3px 7px; border-radius: 999px; border: 1px solid rgba(46,204,113,0.45); color: #2ecc71; background: rgba(46,204,113,0.12); }
      .meta { font-family: ui-monospace, monospace; font-size: 9.5px; color: #8aa8be; line-height: 1.45; margin-bottom: 8px; word-break: break-all; }
      .row { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin-bottom: 6px; }
      .lenses { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 8px; }
      button {
        font-family: ui-monospace, monospace;
        font-size: 10px;
        padding: 6px 8px;
        border-radius: 8px;
        border: 1px solid rgba(78, 205, 196, 0.34);
        background: #0c1a28;
        color: #e6f4ff;
        cursor: pointer;
        transition: border-color 0.14s ease, background-color 0.14s ease;
      }
      button:hover { border-color: #00e5ff; background: #13283d; }
      button.on { background: #00e5ff; color: #05080f; font-weight: 700; border-color: #00e5ff; }
      button.ok { border-color: #2ecc71; color: #2ecc71; }
      button.amber { border-color: #f39c12; color: #f39c12; }
      .lpill { padding: 3px 6px; font-size: 9px; border-radius: 6px; }
      .notice { font-family: ui-monospace, monospace; font-size: 9.5px; color: #62e6c9; background: #040910; border: 1px solid rgba(78,205,196,0.22); border-radius: 8px; padding: 7px 8px; line-height: 1.4; }
      .osc-hud { margin-top: 6px; padding: 6px 8px; background: #040910; border: 1px solid rgba(0,229,255,0.24); border-radius: 8px; }
      .osc-grid { display: grid; grid-template-columns: repeat(32, minmax(0, 1fr)); gap: 1px; height: 16px; align-items: end; margin-bottom: 4px; }
      .q-lane { --trit: 0; --nbr: 0; --nand: calc(-1 * min(var(--trit), var(--nbr))); height: 100%; background: #00e5ff; border-radius: 1px; transform-origin: bottom center; transform: scaleY(calc((var(--nand) + 2) / 3)); }
      .q-lane[data-n="1"] { background: #2ecc71; }
      .q-lane[data-n="-1"] { background: #f39c12; }
      .osc-svg { display: block; width: 100%; height: 34px; margin-bottom: 4px; }
      .osc-sig { font-family: ui-monospace, monospace; font-size: 8.5px; color: #8aa8be; }
    `;

    const box = document.createElement('div');
    box.className = 'box';
    box.innerHTML = `
      <div class="hdr">
        <span class="title">SOVEREIGN LENS · ID1P</span>
        <span class="badge" id="slEngine">WEB</span>
      </div>
      <div class="meta" id="slMeta"></div>
      <div class="lenses" id="slLenses"></div>
      <div class="row">
        <button id="slReaderBtn">Reader Lens</button>
        <button id="slVetoBtn">Zero-Purple</button>
      </div>
      <div class="row">
        <button id="slDistillBtn" class="ok">Distill to MEM|8</button>
        <button id="slGlassBtn" class="amber">120Hz Smart-Lens</button>
      </div>
      <div class="row">
        <button id="slFontDown">A- (${DEFAULT_STATE.fontPx}px)</button>
        <button id="slFontUp">A+ (${DEFAULT_STATE.fontPx}px)</button>
      </div>
      <div class="notice" id="slNotice"></div>
      <div class="osc-hud">
        <div class="osc-grid" id="slOscGrid"></div>
        <svg class="osc-svg" id="slOscSvg" viewBox="0 0 256 34" preserveAspectRatio="none"></svg>
        <div class="osc-sig" id="slOscSig">Gate-0x62 · init…</div>
      </div>
    `;

    shadow.appendChild(style);
    shadow.appendChild(box);
    (document.body || document.documentElement).appendChild(hudHost);

    const lensRow = shadow.getElementById('slLenses');
    Object.values(Core.LENS_PROFILES).forEach((p) => {
      const btn = document.createElement('button');
      btn.className = 'lpill';
      btn.textContent = `${p.code}·${p.glyph}`;
      btn.title = `${p.name}: ${p.note}`;
      btn.dataset.lens = p.code;
      btn.addEventListener('click', () => {
        state.lens = p.code;
        lastNotice = `Lens ${p.code} (${p.note}) -> ${Core.gate0x62Seal(pageSummaryText(), p.code)}`;
        persistAndApply();
      });
      lensRow.appendChild(btn);
    });

    shadow.getElementById('slReaderBtn').addEventListener('click', () => {
      state.readerOn = !state.readerOn;
      persistAndApply();
    });
    shadow.getElementById('slVetoBtn').addEventListener('click', () => {
      state.vetoPurple = !state.vetoPurple;
      persistAndApply();
    });
    shadow.getElementById('slFontDown').addEventListener('click', () => {
      state.fontPx = Math.max(12, (state.fontPx | 0) - 1);
      persistAndApply();
    });
    shadow.getElementById('slFontUp').addEventListener('click', () => {
      state.fontPx = Math.min(28, (state.fontPx | 0) + 1);
      persistAndApply();
    });
    shadow.getElementById('slDistillBtn').addEventListener('click', distillCurrentPage);
    shadow.getElementById('slGlassBtn').addEventListener('click', () => {
      Core.runtimeSendMessage({ type: 'OPEN_SMART_LENS' });
    });

    const oscGrid = shadow.getElementById('slOscGrid');
    const oscLanes = [];
    for (let i = 0; i < 32; i++) {
      const b = document.createElement('div');
      b.className = 'q-lane';
      b.dataset.n = '0';
      oscGrid.appendChild(b);
      oscLanes.push(b);
    }

    hudRefs = {
      engine: shadow.getElementById('slEngine'),
      meta: shadow.getElementById('slMeta'),
      readerBtn: shadow.getElementById('slReaderBtn'),
      vetoBtn: shadow.getElementById('slVetoBtn'),
      fontDown: shadow.getElementById('slFontDown'),
      fontUp: shadow.getElementById('slFontUp'),
      notice: shadow.getElementById('slNotice'),
      oscLanes,
      oscSvg: shadow.getElementById('slOscSvg'),
      oscSig: shadow.getElementById('slOscSig'),
      lensRow
    };
    if (typeof Core.initOsc9000Wasm === 'function') {
      Core.initOsc9000Wasm().then(() => updateHudDisplay());
    }
  }

  function removeHud() {
    if (hudHost && hudHost.parentNode) hudHost.parentNode.removeChild(hudHost);
    hudHost = null;
    hudRefs = null;
  }

  function updateHudDisplay() {
    if (!state.hudOpen) {
      removeHud();
      return;
    }
    ensureHud();
    if (!hudRefs) return;
    const hex = Core.encodeId1pHex(state);
    const ver = Core.verifyId1pHex(hex);
    const seal = Core.gate0x62Seal(pageSummaryText(), state.lens);
    hudRefs.engine.textContent = Core.detectBrowserEngine();
    hudRefs.meta.textContent = `ID1P ${hex.slice(0, 16)}.. crc=${ver.crcHex} · Gate-0x62 ${seal}`;
    hudRefs.readerBtn.classList.toggle('on', state.readerOn);
    hudRefs.vetoBtn.classList.toggle('on', state.vetoPurple);
    hudRefs.fontDown.textContent = `A- (${state.fontPx}px)`;
    hudRefs.fontUp.textContent = `A+ (${state.fontPx}px)`;
    hudRefs.notice.textContent = lastNotice;
    hudRefs.lensRow.querySelectorAll('button').forEach((btn) => {
      btn.classList.toggle('on', btn.dataset.lens === state.lens);
    });
    if (typeof Core.stepOsc9000 === 'function' && hudRefs.oscLanes) {
      const malaSeed = (state.fontPx + (state.lens ? state.lens.charCodeAt(0) : 0)) % 108;
      const snap = Core.stepOsc9000(malaSeed, 96, 8);
      for (let i = 0; i < 32; i++) {
        const lane = hudRefs.oscLanes[i];
        lane.style.setProperty('--trit', String(snap.left[i * 2]));
        lane.style.setProperty('--nbr', String(snap.right[i * 2]));
        lane.dataset.n = String(snap.nand[i * 2]);
      }
      let lines = '';
      let pts = '';
      for (let i = 0; i < 64; i += 2) {
        const x = (i * 255) / 63;
        const y = 17 - (snap.wave[i] * 12) / 48;
        pts += `${x.toFixed(1)},${y.toFixed(1)} `;
        const dst = snap.edges[i] & 63;
        const x2 = (dst * 255) / 63;
        const y2 = 17 - (snap.wave[dst] * 12) / 48;
        lines += `<line x1="${x.toFixed(1)}" y1="${y.toFixed(1)}" x2="${x2.toFixed(1)}" y2="${y2.toFixed(1)}" stroke="${(snap.edges[i] & 64) ? '#f39c12' : '#1b5d70'}" stroke-width="0.8" opacity="0.6"/>`;
      }
      hudRefs.oscSvg.innerHTML = `${lines}<polyline fill="none" stroke="#00e5ff" stroke-width="1.3" points="${pts.trim()}"/>`;
      hudRefs.oscSig.textContent = `${snap.sealHex} · ${snap.freqHz} Hz · ${snap.via}`;
    }
  }

  async function distillCurrentPage() {
    const snippet = pageSummaryText();
    const seal = Core.gate0x62Seal(snippet, state.lens);
    lastNotice = `Sealing via MEM|8 (:9120)... ${seal}`;
    updateHudDisplay();
    const resp = await Core.runtimeSendMessage({
      type: 'DISTILL_PAGE',
      payload: {
        url: location.href,
        title: document.title || location.hostname,
        lens: state.lens,
        seal,
        snippet
      }
    });
    if (resp && resp.ok) {
      lastNotice = `Anchored MEM|8 (${resp.via}) · ${seal}`;
    } else {
      lastNotice = `Local PHX seal ${seal} (start :9120 for MEM|8 sync)`;
    }
    updateHudDisplay();
  }

  function persistAndApply() {
    applyRootAttributes();
    Core.storageSet({ [STATE_KEY]: state });
  }

  function snapshotPayload() {
    const hex = Core.encodeId1pHex(state);
    const ver = Core.verifyId1pHex(hex);
    return {
      ok: true,
      engine: Core.detectBrowserEngine(),
      url: location.href,
      title: document.title || location.hostname,
      state,
      id1pHex: hex,
      crcHex: ver.crcHex,
      seal: Core.gate0x62Seal(pageSummaryText(), state.lens)
    };
  }

  const api = Core.extApi();
  if (api && api.runtime && api.runtime.onMessage && api.runtime.onMessage.addListener) {
    api.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
      if (!msg || !msg.type) return undefined;
      if (msg.type === 'GET_LENS_SNAPSHOT') {
        sendResponse(snapshotPayload());
        return false;
      }
      if (msg.type === 'SET_LENS_STATE' && msg.state) {
        state = { ...state, ...msg.state };
        persistAndApply();
        sendResponse(snapshotPayload());
        return false;
      }
      if (msg.type === 'DISTILL_ACTIVE_PAGE') {
        distillCurrentPage().then(() => sendResponse(snapshotPayload()));
        return true;
      }
      return undefined;
    });
  }

  window.addEventListener('keydown', (e) => {
    if (e.altKey && e.shiftKey && e.key.toLowerCase() === 'l') {
      e.preventDefault();
      state.hudOpen = !state.hudOpen;
      persistAndApply();
    }
  });

  Core.storageGet([STATE_KEY]).then((stored) => {
    if (stored && stored[STATE_KEY]) {
      state = { ...DEFAULT_STATE, ...stored[STATE_KEY] };
    }
    applyRootAttributes();
  });
})();
