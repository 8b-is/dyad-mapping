(() => {
  'use strict';

  const DEFAULT_ID1P_HEX = '494431500100109b656e0450af0081d0';
  const FLAG_VETO_PURPLE = 1 << 2;

  const LENS_PROFILES = {
    EN: { code: 'EN', name: 'English', glyph: 'E', note: 'linear clarity' },
    FI: { code: 'FI', name: 'Finnish', glyph: 'F', note: 'spatial cases' },
    LA: { code: 'LA', name: 'Latin', glyph: 'L', note: 'axiomatic proof' },
    HU: { code: 'HU', name: 'Hungarian', glyph: 'H', note: 'root gyok' },
    SA: { code: 'SA', name: 'Sanskrit', glyph: 'S', note: 'karaka sutra' },
    MYA: { code: 'MYA', name: 'Mayan', glyph: 'M', note: 'shell zero mih' },
    JA: { code: 'JA', name: 'Japanese Shodo', glyph: '一', note: 'ma negative space' }
  };

  function extApi() {
    if (typeof globalThis.browser !== 'undefined' && globalThis.browser) return globalThis.browser;
    if (typeof globalThis.chrome !== 'undefined' && globalThis.chrome) return globalThis.chrome;
    return null;
  }

  function detectBrowserEngine() {
    if (typeof window !== 'undefined' && window.__qwaveBridgeInstalled) return 'Qwave WebKit';
    const ua = typeof navigator !== 'undefined' ? (navigator.userAgent || '') : '';
    if (/Qwave/i.test(ua)) return 'Qwave WebKit';
    if (/^((?!chrome|chromium|crios|android|edg).)*safari/i.test(ua)) return 'Safari WebKit';
    if (/Chrome\//i.test(ua)) return 'Chrome Blink';
    return 'WebExtension';
  }

  function storageGet(keys) {
    const api = extApi();
    if (!api || !api.storage || !api.storage.local) return Promise.resolve({});
    try {
      const res = api.storage.local.get(keys);
      if (res && typeof res.then === 'function') return res;
    } catch (_) {}
    return new Promise((resolve) => {
      try {
        api.storage.local.get(keys, (out) => resolve(out || {}));
      } catch (_) {
        resolve({});
      }
    });
  }

  function storageSet(items) {
    const api = extApi();
    if (!api || !api.storage || !api.storage.local) return Promise.resolve();
    try {
      const res = api.storage.local.set(items);
      if (res && typeof res.then === 'function') return res;
    } catch (_) {}
    return new Promise((resolve) => {
      try {
        api.storage.local.set(items, () => resolve());
      } catch (_) {
        resolve();
      }
    });
  }

  function tabsQuery(info) {
    const api = extApi();
    if (!api || !api.tabs || !api.tabs.query) return Promise.resolve([]);
    try {
      const res = api.tabs.query(info || { active: true, currentWindow: true });
      if (res && typeof res.then === 'function') return res;
    } catch (_) {}
    return new Promise((resolve) => {
      try {
        api.tabs.query(info || { active: true, currentWindow: true }, (tabs) => resolve(tabs || []));
      } catch (_) {
        resolve([]);
      }
    });
  }

  function tabsCreate(props) {
    const api = extApi();
    if (!api || !api.tabs || !api.tabs.create) return Promise.resolve(null);
    try {
      const res = api.tabs.create(props);
      if (res && typeof res.then === 'function') return res;
    } catch (_) {}
    return new Promise((resolve) => {
      try {
        api.tabs.create(props, (tab) => resolve(tab || null));
      } catch (_) {
        resolve(null);
      }
    });
  }

  function runtimeSendMessage(payload) {
    const api = extApi();
    if (!api || !api.runtime || !api.runtime.sendMessage) return Promise.resolve(null);
    try {
      const res = api.runtime.sendMessage(payload);
      if (res && typeof res.then === 'function') return res.catch(() => null);
    } catch (_) {}
    return new Promise((resolve) => {
      try {
        api.runtime.sendMessage(payload, (resp) => resolve(resp || null));
      } catch (_) {
        resolve(null);
      }
    });
  }

  function tabsSendMessage(tabId, payload) {
    const api = extApi();
    if (!api || !api.tabs || typeof api.tabs.sendMessage !== 'function') {
      return runtimeSendMessage(payload);
    }
    try {
      const res = api.tabs.sendMessage(tabId, payload);
      if (res && typeof res.then === 'function') return res.catch(() => null);
    } catch (_) {}
    return new Promise((resolve) => {
      try {
        api.tabs.sendMessage(tabId, payload, (resp) => resolve(resp || null));
      } catch (_) {
        resolve(null);
      }
    });
  }

  // Exact integer CRC-16/CCITT-FALSE matching src/pqtrn_sky_clock.rs (0x1021, init 0xFFFF)
  function crc16CcittFalse(bytes, len) {
    let crc = 0xFFFF;
    for (let i = 0; i < len; i++) {
      crc ^= (bytes[i] & 0xFF) << 8;
      for (let b = 0; b < 8; b++) {
        crc = (crc & 0x8000) !== 0 ? ((crc << 1) ^ 0x1021) & 0xFFFF : (crc << 1) & 0xFFFF;
      }
    }
    return crc & 0xFFFF;
  }

  function clampInt(val, lo, hi) {
    const n = val | 0;
    return n < lo ? lo : n > hi ? hi : n;
  }

  // Pack 16-byte ID1P packet (FP_OPS = 0, exact LE CRC-16/CCITT-FALSE at bytes 14..15)
  function encodeId1p(opts) {
    const fontPx = clampInt((opts && opts.fontPx) || 16, 12, 32);
    const linePct = clampInt((opts && opts.linePct) || 155, 100, 250);
    const colCh = clampInt((opts && opts.colCh) || 80, 40, 140);
    const wpm = clampInt((opts && opts.wpm) || 175, 60, 1200);
    const vetoPurple = opts && opts.vetoPurple === false ? 0 : FLAG_VETO_PURPLE;
    const langA = ((opts && opts.lang) || 'en').charCodeAt(0) & 0xFF;
    const langB = ((opts && opts.lang) || 'en').charCodeAt(1) & 0xFF;

    const buf = new Uint8Array(16);
    buf[0] = 0x49; buf[1] = 0x44; buf[2] = 0x31; buf[3] = 0x50; // "ID1P"
    buf[4] = 1; // version
    buf[5] = 0; // theme: deep obsidian
    buf[6] = fontPx & 0xFF;
    buf[7] = linePct & 0xFF;
    buf[8] = langA;
    buf[9] = langB;
    buf[10] = vetoPurple & 0xFF;
    buf[11] = colCh & 0xFF;
    buf[12] = wpm & 0xFF;
    buf[13] = (wpm >> 8) & 0xFF;
    const crc = crc16CcittFalse(buf, 14);
    buf[14] = crc & 0xFF;
    buf[15] = (crc >> 8) & 0xFF;
    return buf;
  }

  function bytesToHex(bytes) {
    let out = '';
    for (let i = 0; i < bytes.length; i++) {
      out += bytes[i].toString(16).padStart(2, '0');
    }
    return out;
  }

  function hexToBytes16(hex) {
    if (typeof hex !== 'string' || hex.length !== 32) return null;
    const buf = new Uint8Array(16);
    for (let i = 0; i < 16; i++) {
      const v = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
      if (Number.isNaN(v)) return null;
      buf[i] = v;
    }
    return buf;
  }

  function verifyId1pHex(hex) {
    const buf = hexToBytes16(hex);
    if (!buf || buf[0] !== 0x49 || buf[1] !== 0x44 || buf[2] !== 0x31 || buf[3] !== 0x50) {
      return { valid: false, crcHex: '0x0000' };
    }
    const want = crc16CcittFalse(buf, 14);
    const got = buf[14] | (buf[15] << 8);
    return {
      valid: want === got,
      crcHex: '0x' + got.toString(16).padStart(4, '0'),
      fontPx: buf[6],
      linePct: buf[7],
      lang: String.fromCharCode(buf[8], buf[9]),
      vetoPurple: (buf[10] & FLAG_VETO_PURPLE) !== 0,
      colCh: buf[11],
      wpm: buf[12] | (buf[13] << 8)
    };
  }

  // Exact integer FNV-1a 64-bit -> Gate-0x62 continuity seal (byte[63] === 0x62)
  function gate0x62Seal(text, lensCode) {
    const s = (lensCode || 'EN') + '|' + (text || '');
    let h = 0xcbf29ce484222325n;
    const prime = 0x100000001b3n;
    const mask = 0xffffffffffffffffn;
    for (let i = 0; i < s.length; i++) {
      h ^= BigInt(s.charCodeAt(i) & 0xff);
      h = (h * prime) & mask;
    }
    // Pin MSB byte (byte[63] in wire trailer) to Gate-0x62
    const sealed = (0x62n << 56n) | (h & 0x00ffffffffffffffn);
    return '0x' + sealed.toString(16).padStart(16, '0');
  }

  function isPurpleRgb(r, g, b, a) {
    if (a === 0) return false;
    const m = r < b ? r : b;
    return r > 105 && b > 135 && g < m - 24;
  }

  const OSC9000_FASM_WASM_B64 = 'AGFzbQEAAAABlQADYAN/f38AYAR/f39/AX5gAn9/AX8DhAADAAECBYMAAQABB8wABAZtZW1vcnkCABNvc2M5MDAwX3NpbWRfbmFuZDY0AAAVb3NjOTAwMF9jc3NfbG9vcF9zdGVwAAERb3NjOTAwMF9mcmVxX3pjNjQAAgqUBAPaAAAgAiAA/QAAACAB/QAAAP12/WH9CwAAIAIgAP0AABAgAf0AABD9dv1h/QsAECACIAD9AAAgIAH9AAAg/Xb9Yf0LACAgAiAA/QAAMCAB/QAAMP12/WH9CwAwC+cCAgZ/An4gAEHsAG9B7ABqQewAbyEFQQAhBANAIAMgBGogBEEFbCAFQQdsaiAEQQJ2akEDcEEBazoAACADIARqIARBA2pBC2wgBUEEbGogBEEBdmpBA3BBAWs6AEAgBEEBaiIEQcAASQ0ACyADIANBwABqIANBgAFqEABCpcaIocicp/lLIQpBACEEA0AgAyAEaiwAgAEhBiAGQcAAbCADIARqLAAAQSBsaiABbEEIdSIHQf8ASgRAQf8AIQcLIAdBgX9IBEBBgX8hBwsgAyAEaiAHOgDAASAHIAJOIQkgBEEBaiAGQQFqQQdsaiAFQQNxakE/cSAJQQZ0ciEIIAMgBGogCDoAgAIgBkH/AXEgB0H/AXFBCHRzIAhB/wFxQRB0c60hCyAKIAuFQrODgICAIH4hCiAEQQFqIgRBwABJDQALIApC//////////8Ag0KAgICAgICAgOIAhCEKIAMgCjcAwAIgCgvMAAEEfyAALAAAIQNBACEFQQEhAgNAIAAgAmosAAAiBEEATiADQQBIcQRAIAVBAWohBQsgBCEDIAJBAWoiAkHAAEkNAAsgBSABbEE/bgs=';
  let osc9000WasmPromise = null;
  let osc9000WasmInstance = null;

  function decodeBase64Bytes(b64) {
    if (typeof atob === 'function') {
      const bin = atob(b64);
      const out = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
      return out;
    }
    if (typeof Buffer !== 'undefined') {
      return new Uint8Array(Buffer.from(b64, 'base64'));
    }
    return new Uint8Array(0);
  }

  function initOsc9000Wasm() {
    if (osc9000WasmInstance) return Promise.resolve(osc9000WasmInstance);
    if (osc9000WasmPromise) return osc9000WasmPromise;
    if (typeof WebAssembly === 'undefined') return Promise.resolve(null);
    osc9000WasmPromise = (async () => {
      try {
        const bytes = decodeBase64Bytes(OSC9000_FASM_WASM_B64);
        const compiled = await WebAssembly.instantiate(bytes);
        osc9000WasmInstance = compiled.instance;
        return osc9000WasmInstance;
      } catch (_) {
        return null;
      }
    })();
    return osc9000WasmPromise;
  }

  function stepOsc9000(malaIdx, gainQ8 = 96, trigQ8 = 8) {
    const m = ((malaIdx | 0) % 108 + 108) % 108;
    const g = gainQ8 | 0;
    const t = trigQ8 | 0;
    if (osc9000WasmInstance && osc9000WasmInstance.exports) {
      try {
        const ex = osc9000WasmInstance.exports;
        const seal = BigInt.asUintN(64, ex.osc9000_css_loop_step(m, g, t, 512));
        const freqHz = ex.osc9000_freq_zc64(512 + 192, 44100) | 0;
        const mem = new Int8Array(ex.memory.buffer);
        const umem = new Uint8Array(ex.memory.buffer);
        return {
          left: mem.slice(512, 576),
          right: mem.slice(576, 640),
          nand: mem.slice(640, 704),
          wave: mem.slice(704, 768),
          edges: umem.slice(768, 832),
          sealHex: '0x' + seal.toString(16).padStart(16, '0'),
          freqHz,
          mala: m,
          via: 'FASM-v128'
        };
      } catch (_) {}
    }

    const left = new Int8Array(64);
    const right = new Int8Array(64);
    const nand = new Int8Array(64);
    const wave = new Int8Array(64);
    const edges = new Uint8Array(64);
    let h = 0xCBF29CE484222325n;
    for (let i = 0; i < 64; i++) {
      left[i] = ((i * 5 + m * 7 + (i >>> 2)) % 3) - 1;
      right[i] = (((i + 3) * 11 + m * 4 + (i >>> 1)) % 3) - 1;
      nand[i] = -Math.min(left[i], right[i]);
      wave[i] = Math.max(-127, Math.min(127, ((nand[i] * 64 + left[i] * 32) * g) >> 8));
      const trig = wave[i] >= t ? 1 : 0;
      edges[i] = ((i + 1 + (nand[i] + 1) * 7 + (m & 3)) & 63) | (trig << 6);
      const mix = BigInt(((nand[i] & 0xff) ^ ((wave[i] & 0xff) << 8) ^ ((edges[i] & 0xff) << 16)) >>> 0);
      h = ((h ^ mix) * 0x00000100000001B3n) & 0xFFFFFFFFFFFFFFFFn;
    }
    let zc = 0;
    for (let i = 1; i < 64; i++) if (wave[i - 1] < 0 && wave[i] >= 0) zc++;
    return {
      left, right, nand, wave, edges,
      sealHex: '0x' + ((h & 0x00FFFFFFFFFFFFFFn) | 0x6200000000000000n).toString(16).padStart(16, '0'),
      freqHz: ((zc * 44100) / 63) | 0,
      mala: m,
      via: 'INT-FALLBACK'
    };
  }

  const SovereignLensCore = {
    DEFAULT_ID1P_HEX,
    FLAG_VETO_PURPLE,
    OSC9000_FASM_WASM_B64,
    LENS_PROFILES,
    extApi,
    detectBrowserEngine,
    storageGet,
    storageSet,
    tabsQuery,
    tabsCreate,
    runtimeSendMessage,
    tabsSendMessage,
    crc16CcittFalse,
    encodeId1pHex: (opts) => bytesToHex(encodeId1p(opts)),
    verifyId1pHex,
    gate0x62Seal,
    isPurpleRgb,
    initOsc9000Wasm,
    stepOsc9000
  };

  globalThis.SovereignLensCore = SovereignLensCore;
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = SovereignLensCore;
  }
})();
