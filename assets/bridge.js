// Bridge between the webview and the Rust app. Rust owns all state and logic;
// this script only does what needs the live DOM: forwarding shortcuts and
// clicks inside the rendered document, reporting the scroll position, in-page
// find highlights and drawing Mermaid diagrams. Runs once per window, inside
// Dioxus' eval: the channel stays open only while this body is still running.
await (async () => {
  // The channel back to Rust is ready only after this script starts.
  await new Promise((r) => setTimeout(r, 0));
  const send = (m) => { try { dioxus.send(m); } catch (_) { /* window closing */ } };
  const log = (text) => send({ type: 'log', text: String(text) });
  window.addEventListener('error', (e) => log('error: ' + e.message));
  window.addEventListener('unhandledrejection', (e) => log('rejection: ' + (e.reason && e.reason.message || e.reason)));
  const HANDLED = new Set([
    'mod+k', 'mod+shift+p', 'mod+o', 'mod+shift+o', 'mod+f', 'mod+shift+f', 'mod+w', 'mod+tab', 'mod+shift+tab',
    'mod+pagedown', 'mod+pageup', 'mod+b', 'f11', 'mod+p', 'mod+e', 'mod+,', 'mod+=', 'mod++',
    'mod+-', 'mod+0', 'mod+r', 'f5', 'mod+q', 'f1', 'mod+shift+l', 'f3', 'shift+f3', 'mod+g', 'mod+shift+g',
  ]);

  const scheme = matchMedia('(prefers-color-scheme: dark)');
  send({ type: 'system', dark: scheme.matches });
  scheme.addEventListener('change', (e) => send({ type: 'system', dark: e.matches }));

  const scroller = () => document.querySelector('.scroller');
  const article = () => document.querySelector('.scroller .markdown-body');

  document.addEventListener('keydown', (e) => {
    const mod = e.ctrlKey || e.metaKey;
    const key = e.key.toLowerCase();
    // Shift counts for letters and named keys, not for symbols that need it ("+").
    const shift = e.shiftKey && (/^[a-z]$/.test(key) || key.length > 1) ? 'shift+' : '';
    // Alt is ignored on function keys (some desktops report it stuck after switching windows).
    const alt = e.altKey && !/^f\d+$/.test(key) ? 'alt+' : '';
    const combo = (mod ? 'mod+' : '') + shift + alt + key;
    if (e.key === 'Escape') { send({ type: 'key', combo: 'escape' }); return; }
    if (!HANDLED.has(combo)) return;
    e.preventDefault();
    e.stopPropagation();
    send({ type: 'key', combo });
  }, true);

  // Nothing in the window is draggable: an image dragged from the document and dropped back would
  // reach the drop handler as a nameless file, which the desktop layer fills in with the last path
  // dropped from outside.
  document.addEventListener('dragstart', (e) => e.preventDefault());

  document.addEventListener('click', (e) => {
    const copy = e.target.closest('.copy-code');
    if (copy) {
      e.preventDefault();
      const code = copy.parentElement.querySelector('code');
      send({ type: 'copy', text: code ? code.innerText : '' });
      const label = copy.textContent;
      copy.textContent = copy.dataset.copied || label;
      copy.classList.add('done');
      setTimeout(() => { copy.textContent = label; copy.classList.remove('done'); }, 1400);
      return;
    }
    const img = e.target.closest('.markdown-body img');
    if (img && !img.closest('a')) { send({ type: 'image', src: img.getAttribute('src') || '' }); return; }
    const a = e.target.closest('.markdown-body a[href]');
    if (!a) return;
    e.preventDefault();
    const href = a.getAttribute('href') || '';
    if (href.startsWith('#')) { scrollToId(decodeURIComponent(href.slice(1))); return; }
    send({ type: 'link', href, new_tab: e.ctrlKey || e.metaKey });
  }, true);

  document.addEventListener('auxclick', (e) => {
    const a = e.target.closest('.markdown-body a[href]');
    if (a && e.button === 1) { e.preventDefault(); send({ type: 'link', href: a.getAttribute('href') || '', new_tab: true }); }
  }, true);

  // Scroll position, reading progress and current heading.
  let headings = [];
  let lastSent = '';
  let ticking = false;
  const collectHeadings = () => {
    const art = article();
    headings = art ? [...art.querySelectorAll('h1[id],h2[id],h3[id],h4[id],h5[id],h6[id]')] : [];
  };
  const report = () => {
    ticking = false;
    const s = scroller();
    if (!s) return;
    const max = s.scrollHeight - s.clientHeight;
    const progress = max > 0 ? Math.min(1, s.scrollTop / max) : 1;
    let active = '';
    const limit = s.getBoundingClientRect().top + 96;
    for (const h of headings) {
      if (h.getBoundingClientRect().top <= limit) active = h.id; else break;
    }
    if (!active && headings.length) active = headings[0].id;
    const key = Math.round(s.scrollTop) + '|' + active;
    if (key === lastSent) return;
    lastSent = key;
    send({ type: 'scroll', top: s.scrollTop, progress, active });
  };
  document.addEventListener('scroll', (e) => {
    if (!e.target.classList || !e.target.classList.contains('scroller') || ticking) return;
    ticking = true;
    setTimeout(() => requestAnimationFrame(report), 60);
  }, true);

  const scrollToId = (id) => {
    const el = document.getElementById(id);
    if (el) el.scrollIntoView({ block: 'start' });
  };

  // Mermaid, loaded only when a document has diagrams.
  let mermaidLoading = null;
  let renderGen = 0;
  const loadMermaid = () => {
    if (!mermaidLoading) {
      mermaidLoading = new Promise((resolve, reject) => {
        const s = document.createElement('script');
        s.src = '/app/mermaid.min.js';
        s.onload = resolve;
        s.onerror = reject;
        document.head.appendChild(s);
      });
    }
    return mermaidLoading;
  };
  const runMermaid = async (dark) => {
    const blocks = [...document.querySelectorAll('.markdown-body pre.mermaid')];
    if (!blocks.length) return;
    const gen = ++renderGen;
    try { await loadMermaid(); } catch (e) { log('mermaid failed to load'); return; }
    // Diagram colours come from the app's own palette.
    const css = getComputedStyle(document.querySelector('.app') || document.body);
    const v = (name) => css.getPropertyValue(name).trim();
    const pies = [v('--accent'), v('--c-num'), v('--c-str'), v('--c-key'), v('--faint'), v('--c-tag'), v('--c-type'), v('--muted')];
    const themeVariables = {
      darkMode: dark, background: v('--paper'), fontFamily: 'Inter, system-ui, sans-serif', fontSize: '14px',
      primaryColor: v('--accent-soft'), primaryTextColor: v('--ink'), primaryBorderColor: v('--accent'),
      secondaryColor: v('--chrome'), tertiaryColor: v('--sunk'), lineColor: v('--faint'), textColor: v('--ink'),
      mainBkg: v('--accent-soft'), nodeBorder: v('--accent'), clusterBkg: v('--chrome'), clusterBorder: v('--line'),
      titleColor: v('--ink'), edgeLabelBackground: v('--paper'), actorBkg: v('--accent-soft'), actorBorder: v('--accent'),
      actorTextColor: v('--ink'), actorLineColor: v('--faint'), signalColor: v('--ink'), signalTextColor: v('--ink'),
      labelBoxBkgColor: v('--chrome'), labelBoxBorderColor: v('--line'), labelTextColor: v('--ink'),
      noteBkgColor: v('--mark'), noteTextColor: v('--ink'), noteBorderColor: v('--line'),
      pieStrokeColor: v('--paper'), pieOuterStrokeColor: v('--line'), pieTitleTextColor: v('--ink'),
      pieSectionTextColor: v('--paper'), pieLegendTextColor: v('--ink'), pieOpacity: '1',
    };
    pies.forEach((c, i) => { themeVariables['pie' + (i + 1)] = c; });
    window.mermaid.initialize({
      startOnLoad: false, securityLevel: 'strict', theme: 'base', themeVariables,
      fontFamily: 'Inter, system-ui, sans-serif',
    });
    for (const [i, el] of blocks.entries()) {
      if (gen !== renderGen || !el.isConnected) return;
      const src = el.dataset.src ?? el.textContent;
      el.dataset.src = src;
      const fig = el.closest('figure');
      const id = 'mdr-mermaid-' + gen + '-' + i;
      try {
        const { svg } = await window.mermaid.render(id, src);
        if (gen !== renderGen) return;
        el.innerHTML = svg;
        el.dataset.processed = 'true';
        fig && fig.classList.remove('failed');
      } catch (err) {
        log('diagram: ' + (err && err.message || err));
        document.getElementById('d' + id)?.remove();
        el.textContent = fig ? fig.dataset.error : '';
        fig && fig.classList.add('failed');
      }
    }
  };
  const isDark = () => {
    const app = document.querySelector('.app');
    if (!app) return false;
    if (app.classList.contains('theme-dark')) return true;
    if (app.classList.contains('theme-light')) return false;
    return matchMedia('(prefers-color-scheme: dark)').matches;
  };

  // In-document find with the CSS Custom Highlight API.
  let findRanges = [];
  let findIndex = -1;
  let findQuery = '';
  const clearFind = () => {
    findRanges = [];
    findIndex = -1;
    if (window.CSS && CSS.highlights) { CSS.highlights.delete('mdr-find'); CSS.highlights.delete('mdr-find-current'); }
  };
  const runFind = (query, step) => {
    const art = article();
    if (query !== findQuery || step === 0) {
      clearFind();
      findQuery = query;
      if (art && query) {
        const q = query.toLocaleLowerCase();
        const walker = document.createTreeWalker(art, NodeFilter.SHOW_TEXT);
        for (let n = walker.nextNode(); n; n = walker.nextNode()) {
          if (n.parentElement && n.parentElement.closest('.copy-code, figcaption')) continue;
          const text = n.nodeValue.toLocaleLowerCase();
          let i = text.indexOf(q);
          while (i !== -1) {
            const r = new Range();
            r.setStart(n, i);
            r.setEnd(n, i + q.length);
            findRanges.push(r);
            i = text.indexOf(q, i + q.length);
          }
        }
      }
      findIndex = findRanges.length ? 0 : -1;
    } else if (findRanges.length) {
      findIndex = (findIndex + step + findRanges.length) % findRanges.length;
    }
    if (window.CSS && CSS.highlights && window.Highlight) {
      CSS.highlights.set('mdr-find', new Highlight(...findRanges));
      if (findIndex >= 0) CSS.highlights.set('mdr-find-current', new Highlight(findRanges[findIndex]));
    }
    if (findIndex >= 0) {
      const el = findRanges[findIndex].startContainer.parentElement;
      el && el.scrollIntoView({ block: 'center' });
    }
    send({ type: 'find', current: findIndex + 1, total: findRanges.length });
  };

  const afterPaint = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));

  for (;;) {
    let msg;
    try { msg = await dioxus.recv(); } catch (_) { break; }
    if (!msg || !msg.cmd) continue;
    switch (msg.cmd) {
      case 'rendered': {
        // Wait until the new HTML is in the page (the DOM update travels separately).
        for (let i = 0; i < 60; i++) {
          await afterPaint();
          const art = article();
          if (art && art.dataset.gen === msg.version) break;
        }
        collectHeadings();
        lastSent = '';
        const s = scroller();
        if (s) s.scrollTop = msg.scroll || 0;
        if (msg.anchor) scrollToId(msg.anchor);
        report();
        if (findQuery) runFind(findQuery, 0);
        if (msg.mermaid) runMermaid(isDark());
        break;
      }
      case 'theme':
        await afterPaint();
        document.querySelectorAll('.markdown-body pre.mermaid').forEach((el) => {
          if (el.dataset.src !== undefined) { el.textContent = el.dataset.src; delete el.dataset.processed; }
        });
        runMermaid(isDark());
        break;
      case 'scrollTo': scrollToId(msg.id); break;
      case 'find': runFind(msg.query || '', msg.step || 0); break;
      case 'findClear': findQuery = ''; clearFind(); break;
      case 'getHtml': {
        const art = article();
        send({ type: 'html', html: art ? art.innerHTML : '' });
        break;
      }
      case 'print': window.print(); break;
      default: break;
    }
  }
})();
