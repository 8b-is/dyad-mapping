(() => {
  'use strict';

  const api = globalThis.browser ?? globalThis.chrome;
  if (!api || !api.runtime) return;

  async function distillToLocalBrain(payload) {
    const text = `[SovereignLens][${payload.lens}][${payload.seal}] ${payload.title} (${payload.url}) :: ${payload.snippet || ''}`.slice(0, 700);
    // Try ultrawire :9120 first (proxies to cheet-api + Ollama + dogfood)
    try {
      const res = await fetch('http://127.0.0.1:9120/v1/cheet/chat', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ prompt: `Remember and distill 1 key insight from: ${text}`, remember: text })
      });
      if (res.ok) {
        return { ok: true, via: ':9120/v1/cheet/chat', seal: payload.seal };
      }
    } catch (_) {}

    // Fallback to direct cheet-api :8888/mem8/remember
    try {
      const res = await fetch('http://127.0.0.1:8888/mem8/remember', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ content: text, category: 'sovereign-lens' })
      });
      if (res.ok) {
        return { ok: true, via: ':8888/mem8/remember', seal: payload.seal };
      }
    } catch (_) {}

    return { ok: false, seal: payload.seal };
  }

  if (api.runtime.onMessage && api.runtime.onMessage.addListener) {
    api.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
      if (!msg || !msg.type) return undefined;
      if (msg.type === 'DISTILL_PAGE' && msg.payload) {
        distillToLocalBrain(msg.payload).then(sendResponse);
        return true;
      }
      if (msg.type === 'OPEN_SMART_LENS') {
        fetch('http://127.0.0.1:9120/v1/lens/manifest')
          .then((r) => (r.ok ? 'http://127.0.0.1:9120/lens' : 'https://viz.vaked.dev/#lens'))
          .catch(() => 'https://viz.vaked.dev/#lens')
          .then((url) => api.tabs && api.tabs.create && api.tabs.create({ url }))
          .then(() => sendResponse({ ok: true }));
        return true;
      }
      return undefined;
    });
  }
})();
