(() => {
  'use strict';

  const Core = globalThis.SovereignLensCore;
  const STATE_KEY = 'sovereignLensState';
  const state = {
    readerOn: false,
    vetoPurple: true,
    hudOpen: false,
    lens: 'HU',
    fontPx: 16,
    linePct: 155,
    colCh: 68,
    wpm: 175
  };

  let activeTabId = null;
  let activeTitle = 'sovereign-lens';
  let activeUrl = 'https://viz.vaked.dev/#lens';
  let oscMala = 27;
  let oscLanes = [];

  const el = (id) => document.getElementById(id);

  function ensureOscGrid() {
    const grid = el('oscGrid');
    if (!grid || oscLanes.length === 64) return;
    grid.textContent = '';
    for (let i = 0; i < 64; i++) {
      const bar = document.createElement('div');
      bar.className = 'q-lane';
      bar.dataset.n = '0';
      grid.appendChild(bar);
      oscLanes.push(bar);
    }
  }

  function renderOscCard() {
    ensureOscGrid();
    const svg = el('oscSvg');
    const meta = el('oscMeta');
    if (!svg || !meta || typeof Core.stepOsc9000 !== 'function') return;
    const snap = Core.stepOsc9000(oscMala, 96, 8);
    for (let i = 0; i < 64; i++) {
      const b = oscLanes[i];
      b.style.setProperty('--trit', String(snap.left[i]));
      b.style.setProperty('--nbr', String(snap.right[i]));
      b.dataset.n = String(snap.nand[i]);
    }
    let edges = '';
    let pts = '';
    for (let i = 0; i < 64; i++) {
      const x1 = (i * 255) / 63;
      const y1 = 27 - (snap.wave[i] * 20) / 48;
      pts += `${x1.toFixed(1)},${y1.toFixed(1)} `;
      if ((i & 3) === 0) {
        const dst = snap.edges[i] & 63;
        const trig = (snap.edges[i] >> 6) & 1;
        const x2 = (dst * 255) / 63;
        const y2 = 27 - (snap.wave[dst] * 20) / 48;
        edges += `<line x1="${x1.toFixed(1)}" y1="${y1.toFixed(1)}" x2="${x2.toFixed(1)}" y2="${y2.toFixed(1)}" stroke="${trig ? '#f39c12' : '#1b5d70'}" stroke-width="0.9" opacity="0.68"/>`;
      }
    }
    svg.innerHTML = `${edges}<polyline fill="none" stroke="#00e5ff" stroke-width="1.5" points="${pts.trim()}"/>`;
    meta.textContent = `${snap.sealHex} · ${snap.freqHz} Hz · ${snap.via} (Mala ${snap.mala}/108)`;
  }

  function render() {
    el('engineBadge').textContent = `${Core.detectBrowserEngine()} · ID1P + Gate-0x62`;
    el('btnReader').classList.toggle('on', state.readerOn);
    el('btnVeto').classList.toggle('on', state.vetoPurple);
    el('btnHud').classList.toggle('on', state.hudOpen);
    el('rngFont').value = String(state.fontPx);
    el('lblFont').textContent = `${state.fontPx}px`;
    el('rngLine').value = String(state.linePct);
    el('lblLine').textContent = `${state.linePct}%`;

    const hex = Core.encodeId1pHex(state);
    const ver = Core.verifyId1pHex(hex);
    el('id1pOut').textContent = `ID1P ${hex} (${ver.valid ? ver.crcHex : 'CRC ERR'})`;
    el('sealOut').textContent = Core.gate0x62Seal(`${activeTitle}|${activeUrl}`, state.lens);

    el('lensGrid').querySelectorAll('button').forEach((btn) => {
      btn.classList.toggle('on', btn.dataset.lens === state.lens);
    });
  }

  async function pushState() {
    render();
    await Core.storageSet({ [STATE_KEY]: state });
    if (activeTabId != null) {
      await Core.tabsSendMessage(activeTabId, { type: 'SET_LENS_STATE', state });
    }
  }

  async function checkLocalBridge() {
    const badge = el('bridgeStatus');
    try {
      const res = await fetch('http://127.0.0.1:9120/v1/lens/manifest');
      if (res.ok) {
        badge.textContent = ':9120 LIVE';
        badge.classList.add('live');
        return true;
      }
    } catch (_) {}
    badge.textContent = ':9120 OFF';
    badge.classList.remove('live');
    return false;
  }

  function buildLensButtons() {
    const grid = el('lensGrid');
    grid.textContent = '';
    Object.values(Core.LENS_PROFILES).forEach((p) => {
      const b = document.createElement('button');
      b.className = 'btn';
      b.textContent = `${p.code}·${p.glyph}`;
      b.title = `${p.name} (${p.note})`;
      b.dataset.lens = p.code;
      b.addEventListener('click', () => {
        state.lens = p.code;
        el('statusMsg').textContent = `Lens ${p.code}: ${p.note}`;
        pushState();
      });
      grid.appendChild(b);
    });
  }

  async function init() {
    buildLensButtons();
    const stored = await Core.storageGet([STATE_KEY]);
    if (stored && stored[STATE_KEY]) Object.assign(state, stored[STATE_KEY]);

    const tabs = await Core.tabsQuery({ active: true, currentWindow: true });
    if (tabs && tabs[0]) {
      activeTabId = tabs[0].id;
      activeTitle = tabs[0].title || activeTitle;
      activeUrl = tabs[0].url || activeUrl;
      if (activeTabId != null) {
        const snap = await Core.tabsSendMessage(activeTabId, { type: 'GET_LENS_SNAPSHOT' });
        if (snap && snap.state) Object.assign(state, snap.state);
      }
    }
    render();
    renderOscCard();
    if (typeof Core.initOsc9000Wasm === 'function') {
      Core.initOsc9000Wasm().then(() => renderOscCard());
    }
    checkLocalBridge();
    el('btnOscMala')?.addEventListener('click', () => {
      oscMala = (oscMala + 1) % 108;
      renderOscCard();
    });

    el('btnReader').addEventListener('click', () => {
      state.readerOn = !state.readerOn;
      pushState();
    });
    el('btnVeto').addEventListener('click', () => {
      state.vetoPurple = !state.vetoPurple;
      pushState();
    });
    el('btnHud').addEventListener('click', () => {
      state.hudOpen = !state.hudOpen;
      pushState();
    });
    el('rngFont').addEventListener('input', (e) => {
      state.fontPx = parseInt(e.target.value, 10) || 16;
      pushState();
    });
    el('rngLine').addEventListener('input', (e) => {
      state.linePct = parseInt(e.target.value, 10) || 155;
      pushState();
    });
    el('btnDistill').addEventListener('click', async () => {
      el('statusMsg').textContent = 'Distilling page -> MEM|8...';
      if (activeTabId != null) {
        await Core.tabsSendMessage(activeTabId, { type: 'DISTILL_ACTIVE_PAGE' });
      }
      const seal = Core.gate0x62Seal(`${activeTitle}|${activeUrl}`, state.lens);
      const r = await Core.runtimeSendMessage({
        type: 'DISTILL_PAGE',
        payload: { url: activeUrl, title: activeTitle, lens: state.lens, seal, snippet: activeTitle }
      });
      el('statusMsg').textContent = r && r.ok ? `Anchored MEM|8 (${r.via}) · ${seal}` : `PHX seal ${seal}`;
    });
    el('btnOpenLens').addEventListener('click', async () => {
      const localOk = await checkLocalBridge();
      const url = localOk ? 'http://127.0.0.1:9120/lens' : 'https://viz.vaked.dev/#lens';
      await Core.tabsCreate({ url });
    });
  }

  init();
})();
