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
    'mod+-', 'mod+0', 'mod+r', 'f5', 'mod+q', 'f1', 'mod+shift+l', 'mod+shift+n', 'mod+shift+s', 'mod+shift+enter', 'mod+shift+h', 'mod+shift+m', 'mod+shift+u', 'mod+shift+r', 'mod+shift+t', 'f3', 'shift+f3', 'mod+g', 'mod+shift+g',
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
    if (document.body.classList.contains('picking')) return;
    if (e.target.closest('.link-preview')) { e.preventDefault(); return; }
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
    // Images and diagrams open large, with every other one of the document to go through.
    const pic = e.target.closest('.markdown-body img, .markdown-body figure.diagram pre.mermaid[data-processed] svg');
    if (pic && !pic.closest('a')) {
      const items = galleryOf(pic.closest('.markdown-body'));
      const index = Math.max(0, items.findIndex((x) => x.el === pic));
      const at = items[index];
      send({ type: 'image', src: at ? at.src : '', items: items.map(({ src, caption }) => ({ src, caption })), index });
      return;
    }
    const a = e.target.closest('.markdown-body a[href]');
    if (!a) return;
    e.preventDefault();
    const href = a.getAttribute('href') || '';
    if (a.closest('.side-scroller')) { send({ type: 'link', href, side: true }); return; }
    if ((e.ctrlKey || e.metaKey) && e.altKey) { send({ type: 'link', href, beside: true }); return; }
    if (href.startsWith('#^')) { send({ type: 'link', href, new_tab: false }); return; }
    if (href.startsWith('#')) { scrollToId(decodeURIComponent(href.slice(1))); return; }
    send({ type: 'link', href, new_tab: e.ctrlKey || e.metaKey });
  }, true);

  // A diagram as a picture of its drawing.
  const svgSrc = (svg) => {
    const r = svg.getBoundingClientRect();
    const copy = svg.cloneNode(true);
    copy.setAttribute('width', Math.round(r.width * 2));
    copy.setAttribute('height', Math.round(r.height * 2));
    copy.style.maxWidth = '';
    if (!copy.getAttribute('xmlns')) copy.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
    return 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(new XMLSerializer().serializeToString(copy));
  };
  // The images and drawn diagrams of a document, in order (images inside links are links).
  const galleryOf = (root) => {
    if (!root) return [];
    const out = [];
    for (const el of root.querySelectorAll('img, figure.diagram pre.mermaid[data-processed] svg')) {
      if (el.closest('a')) continue;
      if (el.tagName.toLowerCase() === 'img') {
        out.push({ el, src: el.getAttribute('src') || '', caption: el.getAttribute('alt') || '' });
      } else {
        const fig = el.closest('figure');
        const cap = fig && fig.querySelector('figcaption');
        out.push({ el, src: svgSrc(el), caption: cap ? cap.firstChild.textContent.replace(/[·\s]+$/, '') : '' });
      }
    }
    return out;
  };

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
  // WebKitGTK does not repaint text whose highlight was removed, so earlier matches stay painted
  // while typing. Changing the article's opacity for one frame repaints it.
  const repaintFind = () => {
    const art = article();
    if (!art) return;
    art.style.opacity = '0.999';
    requestAnimationFrame(() => { art.style.opacity = ''; });
  };
  const clearFind = () => {
    findRanges = [];
    findIndex = -1;
    if (window.CSS && CSS.highlights) { CSS.highlights.delete('mdr-find'); CSS.highlights.delete('mdr-find-current'); }
    repaintFind();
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
          if (n.parentElement && n.parentElement.closest('.copy-code, figcaption, .chg-box, .chg-removed, .tbl-tools')) continue;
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
      repaintFind();
    }
    if (findIndex >= 0) {
      const el = findRanges[findIndex].startContainer.parentElement;
      el && el.scrollIntoView({ block: 'center' });
    }
    send({ type: 'find', current: findIndex + 1, total: findRanges.length });
  };

  // Sticky notes. Rust renders the notes column in document order; this places each note next to
  // its block, numbers the blocks (pins), highlights quoted text and runs the controls that add or
  // move notes. Blocks are the elements whose data-sourcepos Rust listed.
  let blockSet = new Set();
  const COLORS = ['yellow', 'pink', 'green', 'blue'];
  const docWrap = () => document.querySelector('.scroller .doc-wrap');
  const blockEl = (pos) => {
    const a = article();
    return pos && a ? a.querySelector('[data-sourcepos="' + CSS.escape(pos) + '"]') : null;
  };
  const blockAt = (node) => {
    const a = article();
    let el = node && (node.nodeType === 1 ? node : node.parentElement);
    while (el && el !== a) {
      if (el.dataset && blockSet.has(el.dataset.sourcepos)) return el;
      el = el.parentElement;
    }
    return null;
  };
  const norm = (t) => t.replace(/\s+/g, ' ');
  // The range of `exact` inside a block, choosing the occurrence that follows `prefix`.
  const quoteRange = (block, exact, prefix) => {
    const nodes = [];
    let text = '';
    const walker = document.createTreeWalker(block, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      if (n.parentElement && n.parentElement.closest('.copy-code')) continue;
      nodes.push([n, text.length]);
      text += n.nodeValue;
    }
    // Compare with white space collapsed, keeping a map back to the raw offsets.
    let flat = '', map = [];
    for (let i = 0; i < text.length; i++) {
      const ws = /\s/.test(text[i]);
      if (ws && flat.endsWith(' ')) continue;
      flat += ws ? ' ' : text[i];
      map.push(i);
    }
    let at = -1;
    const p = norm(prefix || '').trimEnd();
    for (let i = flat.indexOf(exact); i !== -1; i = flat.indexOf(exact, i + 1)) {
      if (at === -1) at = i;
      if (p && flat.slice(0, i).trimEnd().endsWith(p)) { at = i; break; }
    }
    if (at === -1) return null;
    const point = (offset) => {
      for (let k = nodes.length - 1; k >= 0; k--) {
        if (nodes[k][1] <= offset) return [nodes[k][0], offset - nodes[k][1]];
      }
      return null;
    };
    const start = point(map[at]);
    const end = point(map[at + exact.length - 1] + 1);
    if (!start || !end) return null;
    const r = new Range();
    r.setStart(start[0], start[1]);
    r.setEnd(end[0], end[1]);
    return r;
  };
  let layoutQueued = false;
  const layoutNotes = () => {
    layoutQueued = false;
    const wrap = docWrap();
    const pins = wrap && wrap.querySelector('.note-pins');
    const margin = wrap && wrap.querySelector('.notes-margin');
    const ranges = { yellow: [], pink: [], green: [], blue: [] };
    let html = '';
    const art = article();
    if (art) for (const el of art.querySelectorAll('[data-noted]')) delete el.dataset.noted;
    if (wrap && margin) {
      const w = wrap.getBoundingClientRect();
      const base = margin.getBoundingClientRect().top;
      const seen = new Map();
      let y = 0;
      for (const n of margin.querySelectorAll(':scope > .anote')) {
        const b = blockEl(n.dataset.pos);
        let top = b ? b.getBoundingClientRect().top - base : y;
        top = Math.max(top, y);
        n.style.top = top + 'px';
        y = top + n.offsetHeight + 14;
        if (!b) continue;
        b.dataset.noted = '1';
        const r = b.getBoundingClientRect();
        const key = n.dataset.pos;
        const pin = seen.get(key) || { top: r.top - w.top, left: r.left - w.left, nums: [], color: n.dataset.color, id: n.dataset.note };
        pin.nums.push(n.dataset.num);
        seen.set(key, pin);
        if (n.dataset.exact && COLORS.includes(n.dataset.color)) {
          const q = quoteRange(b, n.dataset.exact, n.dataset.prefix);
          if (q) ranges[n.dataset.color].push(q);
        }
      }
      const lost = margin.querySelector(':scope > .notes-lost');
      if (lost) { lost.style.top = y + 'px'; y += lost.offsetHeight; }
      margin.style.minHeight = y + 'px';
      for (const pin of seen.values()) {
        html += '<span class="pin note-' + pin.color + '" data-note="' + pin.id + '" style="top:' +
          Math.round(pin.top + 4) + 'px;left:' + Math.round(pin.left - 32) + 'px">' + pin.nums.join('·') + '</span>';
      }
    }
    if (pins && pins.innerHTML !== html) pins.innerHTML = html;
    if (window.CSS && CSS.highlights && window.Highlight) {
      for (const c of COLORS) {
        if (ranges[c].length) CSS.highlights.set('note-' + c, new Highlight(...ranges[c]));
        else CSS.highlights.delete('note-' + c);
      }
      repaintFind();
    }
  };
  const queueLayout = () => {
    if (layoutQueued) return;
    layoutQueued = true;
    requestAnimationFrame(layoutNotes);
  };
  // Heights change with images, diagrams, fonts, typing and the window size.
  const resized = new ResizeObserver(queueLayout);
  let observed = [];
  const observeLayout = () => {
    for (const el of observed) resized.unobserve(el);
    observed = [article(), document.querySelector('.scroller .notes-margin')].filter(Boolean);
    for (const el of observed) resized.observe(el);
    queueLayout();
  };
  new MutationObserver((records) => {
    for (const r of records) {
      const t = r.target.nodeType === 1 ? r.target : r.target.parentElement;
      if (!t || t.closest('.note-pins')) continue;
      if (t.closest('.notes-margin') || t.classList.contains('doc-wrap') || t.classList.contains('scroller')) {
        observeLayout();
        return;
      }
    }
  }).observe(document.body, { childList: true, subtree: true });
  document.addEventListener('input', (e) => { if (e.target.closest && e.target.closest('.notes-margin')) queueLayout(); }, true);

  // A note's block lights up while the pointer is on the note; a pin opens its note.
  let lit = null;
  const light = (el) => {
    if (lit === el) return;
    if (lit) lit.classList.remove('note-target');
    lit = el;
    if (lit) lit.classList.add('note-target');
  };
  document.addEventListener('mouseover', (e) => {
    const n = e.target.closest && e.target.closest('.notes-margin .anote');
    light(n ? blockEl(n.dataset.pos) : null);
  });
  const showNote = (id) => {
    const n = document.querySelector('.notes-margin .anote[data-note="' + CSS.escape(String(id)) + '"]');
    if (!n) return false;
    n.scrollIntoView({ block: 'center' });
    n.classList.add('flash');
    setTimeout(() => n.classList.remove('flash'), 1200);
    return true;
  };
  document.addEventListener('click', (e) => {
    const pin = e.target.closest && e.target.closest('.note-pins .pin');
    if (!pin) return;
    if (showNote(pin.dataset.note)) {
      const t = document.querySelector('.notes-margin .anote[data-note="' + CSS.escape(pin.dataset.note) + '"] textarea');
      t && t.focus({ preventScroll: true });
    }
  });
  const showBlock = (pos) => {
    const b = blockEl(pos);
    if (!b) return;
    b.scrollIntoView({ block: 'center' });
    b.classList.add('note-flash');
    setTimeout(() => b.classList.remove('note-flash'), 1400);
  };

  // Adding notes: a "+" beside the block under the pointer, and a bar over selected text.
  let hoverPos = null;
  let picking = false;
  const addBtn = () => document.querySelector('.scroller .block-add');
  const selBar = () => document.querySelector('.scroller .sel-bar');
  document.addEventListener('mousemove', (e) => {
    const btn = addBtn();
    const wrap = docWrap();
    if (!btn || !wrap) return;
    if (e.target.closest && e.target.closest('.block-add')) return;
    const b = !picking && e.target.closest && e.target.closest('.scroller .markdown-body') ? blockAt(e.target) : null;
    if (picking) {
      const t = e.target.closest && e.target.closest('.scroller .markdown-body') ? blockAt(e.target) : null;
      document.querySelectorAll('.pick-target').forEach((el) => el !== t && el.classList.remove('pick-target'));
      if (t) t.classList.add('pick-target');
    }
    if (!b) {
      if (!(e.target.closest && e.target.closest('.scroller .doc-wrap'))) btn.hidden = true;
      return;
    }
    const w = wrap.getBoundingClientRect();
    const a = article().getBoundingClientRect();
    const r = b.getBoundingClientRect();
    hoverPos = b.dataset.sourcepos;
    btn.style.top = Math.round(r.top - w.top) + 'px';
    btn.style.left = Math.round(a.right - w.left - 66) + 'px';
    btn.hidden = false;
  });
  document.addEventListener('click', (e) => {
    if (picking) {
      const inDoc = e.target.closest && e.target.closest('.scroller .markdown-body');
      const b = inDoc ? blockAt(e.target) : null;
      if (b) {
        e.preventDefault();
        e.stopPropagation();
        send({ type: 'pick', pos: b.dataset.sourcepos });
      }
      return;
    }
    const btn = e.target.closest && e.target.closest('.scroller .block-add');
    if (btn && hoverPos) {
      if (e.target.closest('.ba-link')) {
        const r = btn.getBoundingClientRect();
        send({ type: 'blockLink', pos: hoverPos, x: r.left, y: r.bottom });
      } else {
        send({ type: 'addNote', pos: hoverPos });
      }
      btn.hidden = true;
    }
  }, true);

  let selection = null;
  const readSelection = () => {
    const sel = document.getSelection();
    if (!sel || sel.isCollapsed || !sel.rangeCount) return null;
    const range = sel.getRangeAt(0);
    const a = article();
    if (!a || !a.contains(range.commonAncestorContainer)) return null;
    const b = blockAt(range.startContainer);
    if (!b || b !== blockAt(range.endContainer)) return null;
    const exact = norm(sel.toString()).trim();
    if (!exact) return null;
    const before = new Range();
    before.setStart(b, 0);
    before.setEnd(range.startContainer, range.startOffset);
    return { pos: b.dataset.sourcepos, exact, prefix: norm(before.toString()).slice(-40), rect: range.getBoundingClientRect() };
  };
  let selTimer = 0;
  document.addEventListener('selectionchange', () => {
    clearTimeout(selTimer);
    selTimer = setTimeout(() => {
      const bar = selBar();
      const wrap = docWrap();
      if (!bar || !wrap) return;
      selection = readSelection();
      if (!selection) { bar.hidden = true; return; }
      const w = wrap.getBoundingClientRect();
      bar.hidden = false;
      const top = selection.rect.top - w.top - bar.offsetHeight - 8;
      bar.style.top = Math.round(top < 0 ? selection.rect.bottom - w.top + 8 : top) + 'px';
      bar.style.left = Math.round(Math.max(0, selection.rect.left - w.left)) + 'px';
    }, 120);
  });
  // Clicking the bar must not drop the selection before the click arrives.
  document.addEventListener('mousedown', (e) => {
    if (e.target.closest && e.target.closest('.sel-bar')) e.preventDefault();
  }, true);
  document.addEventListener('click', (e) => {
    const act = e.target.closest && e.target.closest('.sel-bar [data-act]');
    if (!act || !selection) return;
    if (act.dataset.act === 'note') {
      send({ type: 'addNote', pos: selection.pos, exact: selection.exact, prefix: selection.prefix });
    } else if (act.dataset.act === 'hl') {
      send({ type: 'highlight', pos: selection.pos, exact: selection.exact, prefix: selection.prefix, color: act.dataset.color });
    } else {
      send({ type: 'copy', text: document.getSelection().toString() });
    }
    document.getSelection().removeAllRanges();
    selBar().hidden = true;
  });
  // Ctrl+Shift+N: the selected text, or else the first block in view.
  const noteHere = () => {
    const sel = readSelection();
    if (sel) {
      send({ type: 'addNote', pos: sel.pos, exact: sel.exact, prefix: sel.prefix });
      document.getSelection().removeAllRanges();
      return;
    }
    const s = scroller();
    const a = article();
    if (!s || !a) return;
    const limit = s.getBoundingClientRect().top + 48;
    for (const el of a.querySelectorAll('[data-sourcepos]')) {
      if (!blockSet.has(el.dataset.sourcepos)) continue;
      if (el.getBoundingClientRect().bottom > limit) { send({ type: 'addNote', pos: el.dataset.sourcepos }); return; }
    }
  };
  const setPicking = (on) => {
    picking = on;
    document.body.classList.toggle('picking', on);
    if (!on) document.querySelectorAll('.pick-target').forEach((el) => el.classList.remove('pick-target'));
    const btn = addBtn();
    if (btn) btn.hidden = true;
  };

  // Changes since the last read (or since a version from history). Rust sends the changed blocks;
  // this marks them, writes what changed blocks said before, shows removed blocks on request and
  // draws the marks beside the scroll bar.
  let changeMarks = [];
  let changeIdx = -1;
  const el = (tag, cls, text) => {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  };
  const clearChanges = () => {
    const art = article();
    if (art) {
      art.querySelectorAll('.chg-box, .chg-removed').forEach((e) => e.remove());
      art.querySelectorAll('.chg, .chg-dim').forEach((e) => {
        e.classList.remove('chg', 'chg-added', 'chg-changed', 'chg-dim', 'chg-flash');
        delete e.dataset.chgLabel;
      });
      art.classList.remove('only-changes');
    }
    const rail = document.querySelector('.chg-rail');
    if (rail) rail.textContent = '';
    changeMarks = [];
    changeIdx = -1;
  };
  // A box placed after (or before) a block; inside lists it is a list item.
  const boxFor = (block, cls) => (block && block.tagName === 'LI' ? el('li', cls) : el('div', cls));
  const applyChanges = (items, labels, only) => {
    clearChanges();
    const art = article();
    if (!art || !items || !items.length) { drawRail(); return; }
    for (const ch of items) {
      const block = ch.pos ? blockEl(ch.pos) : null;
      if (ch.kind === 'removed') {
        const box = boxFor(block, 'chg-removed');
        const head = el('button', 'chg-head');
        head.type = 'button';
        head.append(el('span', 'chg-pill', labels.removed.replace('{n}', ch.removed.length)), el('span', 'chg-toggle', labels.show));
        const body = el('div', 'chg-old');
        body.hidden = true;
        for (const t of ch.removed) body.append(el('p', '', t));
        head.addEventListener('click', () => {
          body.hidden = !body.hidden;
          head.querySelector('.chg-toggle').textContent = body.hidden ? labels.show : labels.hide;
        });
        box.append(head, body);
        if (block) block.before(box); else art.append(box);
        changeMarks.push(box);
        continue;
      }
      if (!block) continue;
      block.classList.add('chg', ch.kind === 'added' ? 'chg-added' : 'chg-changed');
      block.dataset.chgLabel = ch.kind === 'added' ? labels.added : labels.changed;
      if (ch.kind === 'changed' && ch.segs && ch.segs.length) {
        const box = boxFor(block, 'chg-box');
        const head = el('button', 'chg-head');
        head.type = 'button';
        head.append(el('span', 'chg-pill', labels.changed), el('span', 'chg-toggle', labels.before));
        const body = el('p', 'chg-diff');
        body.hidden = true;
        ch.segs.forEach((s, i) => {
          if (i) body.append(' ');
          body.append(s.op === 'same' ? document.createTextNode(s.text) : el(s.op === 'del' ? 'del' : 'ins', '', s.text));
        });
        head.addEventListener('click', () => { body.hidden = !body.hidden; });
        box.append(head, body);
        block.after(box);
      }
      changeMarks.push(block);
    }
    if (only) {
      art.classList.add('only-changes');
      for (const pos of blockSet) {
        const b = blockEl(pos);
        if (b && !b.classList.contains('chg') && !b.querySelector('.chg')) b.classList.add('chg-dim');
      }
    }
    changeMarks.sort((a, b) => (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1));
    drawRail();
  };
  const drawRail = () => {
    const rail = document.querySelector('.chg-rail');
    const s = scroller();
    if (!rail || !s) return;
    rail.textContent = '';
    const total = s.scrollHeight || 1;
    const base = s.getBoundingClientRect().top - s.scrollTop;
    changeMarks.forEach((m, i) => {
      const r = m.getBoundingClientRect();
      const tick = el('span', 'tick ' + (m.classList.contains('chg-added') ? 'added' : m.classList.contains('chg-changed') ? 'changed' : 'removed'));
      tick.style.top = ((r.top - base) / total * 100).toFixed(2) + '%';
      tick.dataset.i = i;
      rail.append(tick);
    });
  };
  const goChange = (i) => {
    if (!changeMarks.length) return;
    changeIdx = (i + changeMarks.length) % changeMarks.length;
    const m = changeMarks[changeIdx];
    m.scrollIntoView({ block: 'center' });
    m.classList.add('chg-flash');
    setTimeout(() => m.classList.remove('chg-flash'), 1200);
    send({ type: 'change', current: changeIdx + 1 });
  };
  document.addEventListener('click', (e) => {
    const t = e.target.closest && e.target.closest('.chg-rail .tick');
    if (t) goChange(Number(t.dataset.i));
  });
  new ResizeObserver(() => drawRail()).observe(document.body);

  // Previews of linked documents (Rust renders them) and footnotes (copied from the page).
  let pvTimer = 0;
  let pvHref = null;
  const isDocLink = (href) => {
    if (!href || href.startsWith('#') || /^[a-z][a-z0-9+.-]*:/i.test(href)) return false;
    let path = href.split('#')[0].split('?')[0];
    try { path = decodeURIComponent(path); } catch (_) { /* keep it encoded */ }
    return /\.(md|markdown|mdown|mkd)$/i.test(path);
  };
  const hidePreview = () => {
    clearTimeout(pvTimer);
    if (pvHref !== null) { pvHref = null; send({ type: 'preview', href: null }); }
  };
  let fnPop = null;
  const hideFootnote = () => { if (fnPop) { fnPop.remove(); fnPop = null; } };
  const showFootnote = (a) => {
    const id = decodeURIComponent((a.getAttribute('href') || '').slice(1));
    const li = id && document.getElementById(id);
    if (!li) return;
    hideFootnote();
    fnPop = el('div', 'fn-pop markdown-body');
    const copy = li.cloneNode(true);
    copy.querySelectorAll('[data-footnote-backref], .footnote-backref').forEach((b) => b.remove());
    copy.removeAttribute('id');
    copy.querySelectorAll('[id]').forEach((n) => n.removeAttribute('id'));
    fnPop.append(...copy.childNodes);
    // Inside the app, where the colour variables are defined.
    (document.querySelector('.app') || document.body).append(fnPop);
    const r = a.getBoundingClientRect();
    const w = fnPop.offsetWidth;
    fnPop.style.left = Math.max(8, Math.min(r.left - 20, innerWidth - w - 16)) + 'px';
    const below = r.bottom + 8 + fnPop.offsetHeight < innerHeight;
    fnPop.style.top = (below ? r.bottom + 8 : r.top - fnPop.offsetHeight - 8) + 'px';
  };
  document.addEventListener('mouseover', (e) => {
    if (!e.target.closest) return;
    if (e.target.closest('.link-preview, .fn-pop')) { clearTimeout(pvTimer); return; }
    const a = e.target.closest('.scroller .markdown-body a[href]');
    const href = a ? a.getAttribute('href') : null;
    clearTimeout(pvTimer);
    if (a && a.closest('.footnote-ref, sup') && href && href.startsWith('#')) {
      pvTimer = setTimeout(() => showFootnote(a), 250);
      return;
    }
    if (a && isDocLink(href) && !document.body.classList.contains('picking')) {
      if (href === pvHref) return;
      pvTimer = setTimeout(() => {
        hideFootnote();
        pvHref = href;
        const r = a.getBoundingClientRect();
        const above = r.bottom > innerHeight * 0.62;
        send({ type: 'preview', href, x: r.left, y: above ? r.top : r.bottom, above });
      }, 380);
      return;
    }
    if (pvHref !== null || fnPop) {
      pvTimer = setTimeout(() => { hidePreview(); hideFootnote(); }, 280);
    }
  });
  document.addEventListener('scroll', () => { hidePreview(); hideFootnote(); }, true);
  document.addEventListener('mousedown', (e) => {
    if (!(e.target.closest && e.target.closest('.fn-pop'))) hideFootnote();
    if (e.target.closest && e.target.closest('.link-preview')) {
      const href = pvHref;
      hidePreview();
      if (href) send({ type: 'link', href, new_tab: e.ctrlKey || e.metaKey });
      e.preventDefault();
    } else {
      hidePreview();
    }
  }, true);

  // Task list items: Rust writes the tick to the file and the document reloads.
  const setupTasks = (on) => {
    const art = article();
    if (!art) return;
    art.querySelectorAll('li input[type="checkbox"]').forEach((i) => {
      i.disabled = !on;
      i.classList.toggle('task-live', on);
    });
  };
  document.addEventListener('change', (e) => {
    const i = e.target;
    if (!i.classList || !i.classList.contains('task-live')) return;
    const li = i.closest('li[data-sourcepos]');
    if (li) send({ type: 'task', pos: li.dataset.sourcepos, checked: i.checked });
  }, true);

  // Tables: sorting by a column and filtering rows change only what is shown, never the file.
  const cellValue = (td) => {
    const t = (td ? td.textContent : '').trim();
    if (/^\d{4}-\d{2}-\d{2}/.test(t)) return { n: Date.parse(t.slice(0, 10)) };
    const time = t.match(/^(\d{1,2}):(\d{2})(?::(\d{2}))?$/);
    if (time) return { n: time[3] ? +time[1] * 3600 + +time[2] * 60 + +time[3] : +time[1] * 60 + +time[2] };
    const m = t.replace(/[\s\u00a0]/g, '').replace(/,(?=\d{3}(?!\d))/g, '').match(/^[^\d\-+.]{0,2}([-+]?\d+(?:[.,]\d+)?)/);
    if (m) return { n: parseFloat(m[1].replace(',', '.')) };
    return { s: t.toLocaleLowerCase() };
  };
  const compare = (a, b) => {
    if (a.n !== undefined && b.n !== undefined) return a.n - b.n;
    if (a.n !== undefined) return -1;
    if (b.n !== undefined) return 1;
    return a.s.localeCompare(b.s);
  };
  const setupTables = (labels) => {
    const art = article();
    if (!art || !labels) return;
    for (const table of art.querySelectorAll('table')) {
      const body = table.tBodies[0];
      const rows = body ? [...body.rows] : [];
      if (rows.length < 2 || table.dataset.tools) continue;
      table.dataset.tools = '1';
      rows.forEach((r, i) => { r.dataset.order = i; });
      const heads = table.tHead ? [...table.tHead.rows[0].cells] : [];
      heads.forEach((th, col) => {
        th.classList.add('sortable');
        th.tabIndex = 0;
        th.title = labels.sort;
        th.setAttribute('aria-sort', 'none');
        const sort = () => {
          const next = { none: 'ascending', ascending: 'descending', descending: 'none' }[th.getAttribute('aria-sort')] || 'ascending';
          heads.forEach((h) => h.setAttribute('aria-sort', 'none'));
          th.setAttribute('aria-sort', next);
          const list = [...body.rows];
          if (next === 'none') list.sort((a, b) => a.dataset.order - b.dataset.order);
          else {
            const dir = next === 'ascending' ? 1 : -1;
            list.sort((a, b) => dir * compare(cellValue(a.cells[col]), cellValue(b.cells[col])) || a.dataset.order - b.dataset.order);
          }
          body.append(...list);
        };
        th.addEventListener('click', sort);
        th.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); sort(); } });
      });
      if (rows.length < 8) continue;
      const tools = el('div', 'tbl-tools');
      const input = el('input');
      input.type = 'search';
      input.placeholder = labels.filter;
      input.setAttribute('aria-label', labels.filter);
      input.spellcheck = false;
      const count = el('span', 'tbl-count');
      const update = () => {
        const q = input.value.trim().toLocaleLowerCase();
        let shown = 0;
        for (const r of body.rows) {
          const hit = !q || r.textContent.toLocaleLowerCase().includes(q);
          r.hidden = !hit;
          if (hit) shown++;
        }
        count.textContent = q ? labels.rows.replace('{n}', shown).replace('{total}', body.rows.length) : '';
      };
      input.addEventListener('input', update);
      tools.append(input, count);
      table.before(tools);
    }
  };

  // Reading ruler: follows the pointer over the document.
  document.addEventListener('mousemove', (e) => {
    const layer = document.querySelector('.main .ruler-layer');
    if (!layer) return;
    const s = scroller();
    if (!s || !e.target.closest || !e.target.closest('.scroller')) return;
    const clip = layer.parentElement;
    clip.style.top = s.offsetTop + 'px';
    const box = clip.getBoundingClientRect();
    layer.style.setProperty('--ruler-y', Math.round(e.clientY - box.top) + 'px');
    layer.classList.add('on');
  });

  // Reading aloud: the document as sentences, each a range on the page.
  let speakRanges = [];
  const sentenceRanges = () => {
    const art = article();
    const out = [];
    let start = -1;
    if (!art) return { out, start };
    const s = scroller();
    const top = s ? s.getBoundingClientRect().top + 24 : 0;
    const seg = window.Intl && Intl.Segmenter ? new Intl.Segmenter(document.documentElement.lang || undefined, { granularity: 'sentence' }) : null;
    const blocks = [...art.querySelectorAll('h1, h2, h3, h4, h5, h6, p, li, dt, dd')]
      .filter((b) => !b.closest('pre, table, figure, .meta-card, .chg-box, .chg-removed, .tbl-tools, .footnotes, .print-note'));
    for (const b of blocks) {
      // The block's own text: nested lists and paragraphs are blocks of their own.
      const nodes = [];
      let text = '';
      const walker = document.createTreeWalker(b, NodeFilter.SHOW_TEXT, {
        acceptNode: (n) => {
          const p = n.parentElement;
          if (!p) return NodeFilter.FILTER_REJECT;
          const inner = p.closest('ul, ol, p, li, pre, .copy-code, math, .katex, sup.footnote-ref');
          if (inner && inner !== b && b.contains(inner)) return NodeFilter.FILTER_REJECT;
          if (p.closest('math')) return NodeFilter.FILTER_REJECT;
          return NodeFilter.FILTER_ACCEPT;
        },
      });
      for (let n = walker.nextNode(); n; n = walker.nextNode()) { nodes.push([n, text.length]); text += n.nodeValue; }
      if (!/\p{L}/u.test(text)) continue;
      const point = (offset) => {
        for (let k = nodes.length - 1; k >= 0; k--) if (nodes[k][1] <= offset) return [nodes[k][0], Math.min(offset - nodes[k][1], nodes[k][0].nodeValue.length)];
        return null;
      };
      const parts = seg ? [...seg.segment(text)].map((x) => [x.index, x.segment]) : (text.match(/[^.!?]+[.!?]*\s*/g) || [text]).reduce((acc, p) => { acc.push([acc.length ? acc[acc.length - 1][0] + acc[acc.length - 1][1].length : 0, p]); return acc; }, []);
      for (const [i, part] of parts) {
        const t = part.trim();
        if (!/\p{L}/u.test(t)) continue;
        const lead = part.length - part.trimStart().length;
        const a = point(i + lead);
        const z = point(i + lead + t.length);
        if (!a || !z) continue;
        const r = new Range();
        r.setStart(a[0], a[1]);
        r.setEnd(z[0], z[1]);
        if (start < 0 && b.getBoundingClientRect().bottom > top) start = out.length;
        out.push({ range: r, text: t.replace(/\s+/g, ' ').replace(/^[-–—•*]+\s*/, '') });
      }
    }
    return { out, start: Math.max(0, start) };
  };
  const speakAt = (i) => {
    if (!(window.CSS && CSS.highlights && window.Highlight)) return;
    const r = speakRanges[i];
    if (!r) { CSS.highlights.delete('mdr-speak'); repaintFind(); return; }
    CSS.highlights.set('mdr-speak', new Highlight(r));
    repaintFind();
    const rect = r.getBoundingClientRect();
    const s = scroller();
    if (s) {
      const box = s.getBoundingClientRect();
      if (rect.top < box.top + 40 || rect.bottom > box.bottom - 120) {
        s.scrollBy({ top: rect.top - box.top - box.height * 0.35, behavior: 'smooth' });
      }
    }
  };

  // Presentation: the article's top-level elements are grouped into slides at each top-level
  // `---` (or, without any, before each level-1 or level-2 heading), one shown at a time.
  let presenting = false;
  let slideAt = 0;
  let overview = false;
  const slides = () => [...document.querySelectorAll('.scroller .markdown-body > section.slide')];
  const reportSlide = () => send({ type: 'slide', at: slideAt, count: slides().length, overview });
  const showSlide = (i) => {
    const all = slides();
    if (!all.length) return;
    slideAt = Math.max(0, Math.min(all.length - 1, i));
    all.forEach((s, k) => s.classList.toggle('cur', k === slideAt));
    const s = scroller();
    if (s && !overview) s.scrollTop = 0;
    if (overview) all[slideAt].scrollIntoView({ block: 'nearest' });
    reportSlide();
  };
  const enterPresent = (at) => {
    const art = article();
    if (!art) return;
    leavePresent(false);
    const kids = [...art.children];
    const hasRule = kids.some((k) => k.tagName === 'HR');
    const groups = [[]];
    for (const k of kids) {
      if (hasRule && k.tagName === 'HR') { groups.push([]); continue; }
      if (!hasRule && /^H[12]$/.test(k.tagName) && groups[groups.length - 1].some((x) => !x.classList.contains('meta-card'))) groups.push([]);
      groups[groups.length - 1].push(k);
    }
    for (const g of groups) {
      if (!g.length || g.every((k) => k.tagName === 'SECTION' && k.classList.contains('footnotes'))) {
        const made = art.querySelectorAll(':scope > section.slide');
        if (g.length && made.length) made[made.length - 1].append(...g);
        continue;
      }
      const sec = el('section', 'slide');
      g[0].before(sec);
      sec.append(...g);
      sec.addEventListener('click', () => { if (overview) { overview = false; document.body.classList.remove('slide-overview'); showSlide(slides().indexOf(sec)); } });
    }
    art.querySelectorAll(':scope > hr').forEach((h) => { h.hidden = true; });
    presenting = true;
    document.body.classList.add('presenting');
    showSlide(at || 0);
  };
  const leavePresent = (report) => {
    const art = article();
    if (art) {
      for (const sec of art.querySelectorAll(':scope > section.slide')) sec.replaceWith(...sec.childNodes);
      art.querySelectorAll(':scope > hr[hidden]').forEach((h) => { h.hidden = false; });
    }
    presenting = false;
    overview = false;
    document.body.classList.remove('presenting', 'slide-overview');
    if (report) queueLayout();
  };
  const setOverview = (on) => {
    overview = on;
    document.body.classList.toggle('slide-overview', on);
    showSlide(slideAt);
  };
  document.addEventListener('keydown', (e) => {
    if (!presenting || e.ctrlKey || e.metaKey || e.altKey) return;
    const k = e.key;
    let step = 0;
    if (k === 'ArrowRight' || k === 'ArrowDown' || k === 'PageDown' || k === ' ' || k === 'Enter') step = 1;
    else if (k === 'ArrowLeft' || k === 'ArrowUp' || k === 'PageUp' || k === 'Backspace') step = -1;
    else if (k === 'Home') { e.preventDefault(); showSlide(0); return; }
    else if (k === 'End') { e.preventDefault(); showSlide(slides().length - 1); return; }
    else if (k === 'o' || k === 'O') { e.preventDefault(); setOverview(!overview); return; }
    if (!step) return;
    e.preventDefault();
    e.stopPropagation();
    showSlide(slideAt + step);
  }, true);

  // Printing with notes: a copy of each note floats in the margin beside its block.
  const printNotesDone = () => {
    document.querySelectorAll('.print-note').forEach((e) => e.remove());
    document.body.classList.remove('print-notes');
  };
  const printNotes = () => {
    printNotesDone();
    const art = article();
    const margin = document.querySelector('.scroller .notes-margin');
    if (art && margin) {
      for (const n of margin.querySelectorAll('.anote')) {
        const box = el('aside', 'print-note note-' + (n.dataset.color || 'yellow'));
        const label = n.querySelector('.anote-label');
        const num = n.dataset.num && n.dataset.num !== '0' ? n.dataset.num + ' · ' : '';
        box.append(el('b', '', num + (label ? label.textContent : '')));
        const text = n.querySelector('textarea');
        box.append(el('p', '', text ? text.value : ''));
        const b = blockEl(n.dataset.pos);
        if (b && b.tagName !== 'LI') b.before(box);
        else if (b) b.prepend(box);
        else art.append(box);
      }
    }
    document.body.classList.add('print-notes');
  };
  addEventListener('afterprint', printNotesDone);

  // Embedded notes (![[Note]]): fold them, and let long ones show everything.
  const setupEmbeds = () => {
    const art = article();
    if (!art) return;
    for (const f of art.querySelectorAll('figure.embed')) {
      const body = f.querySelector('.embed-body');
      f.classList.toggle('long', !!body && body.scrollHeight > body.clientHeight + 8);
    }
  };
  document.addEventListener('click', (e) => {
    const t = e.target.closest && e.target.closest('figure.embed .embed-toggle, figure.embed .embed-more');
    if (!t) return;
    const f = t.closest('figure.embed');
    if (t.classList.contains('embed-toggle')) f.classList.toggle('folded');
    else f.classList.add('expanded');
    queueLayout();
  });

  // Colour highlights: Rust sends them; each is drawn with the CSS Custom Highlight API, and a click
  // on highlighted text opens its popover.
  let hlItems = [];
  let hlRanges = [];
  const drawHighlights = () => {
    hlRanges = [];
    const byColor = { yellow: [], pink: [], green: [], blue: [] };
    for (const h of hlItems) {
      const b = blockEl(h.pos);
      const r = b && quoteRange(b, h.exact, h.prefix);
      if (!r) continue;
      hlRanges.push([h.id, r]);
      (byColor[h.color] || byColor.yellow).push(r);
    }
    if (window.CSS && CSS.highlights && window.Highlight) {
      for (const c of COLORS) {
        if (byColor[c].length) CSS.highlights.set('hl-' + c, new Highlight(...byColor[c]));
        else CSS.highlights.delete('hl-' + c);
      }
      repaintFind();
    }
  };
  document.addEventListener('click', (e) => {
    if (!hlRanges.length || picking || e.target.closest('a, button, input, .sel-bar')) return;
    if (!document.getSelection().isCollapsed) return;
    const art = article();
    if (!art || !art.contains(e.target)) return;
    const caret = document.caretRangeFromPoint && document.caretRangeFromPoint(e.clientX, e.clientY);
    if (!caret) return;
    for (const [id, r] of hlRanges) {
      if (r.comparePoint(caret.startContainer, caret.startOffset) === 0) {
        send({ type: 'hlClick', id, x: e.clientX, y: e.clientY });
        return;
      }
    }
  });
  const highlightHere = () => {
    const sel = readSelection();
    if (!sel) return;
    send({ type: 'highlight', pos: sel.pos, exact: sel.exact, prefix: sel.prefix, color: 'yellow' });
    document.getSelection().removeAllRanges();
  };

  // A second document beside the main one; with sync on, it follows the main one heading by heading.
  let sideSync = false;
  const sideScroller = () => document.querySelector('.side-scroller');
  const headsOf = (root) => (root ? [...root.querySelectorAll('h1, h2, h3, h4, h5, h6')] : []);
  let syncing = false;
  const syncSide = () => {
    const s = scroller();
    const side = sideScroller();
    if (!sideSync || !s || !side || syncing) return;
    const mainHeads = headsOf(article());
    const sideHeads = headsOf(side.querySelector('.markdown-body'));
    if (!mainHeads.length || !sideHeads.length) return;
    const top = s.getBoundingClientRect().top + 24;
    let i = -1;
    for (let k = 0; k < mainHeads.length; k++) { if (mainHeads[k].getBoundingClientRect().top <= top) i = k; else break; }
    const pos = (el, box) => el.getBoundingClientRect().top - box.getBoundingClientRect().top + box.scrollTop;
    let target;
    if (i < 0) {
      target = s.scrollTop / Math.max(1, pos(mainHeads[0], s)) * pos(sideHeads[0], side);
    } else {
      const a0 = pos(mainHeads[i], s);
      const a1 = i + 1 < mainHeads.length ? pos(mainHeads[i + 1], s) : s.scrollHeight;
      const frac = Math.min(1, Math.max(0, (s.scrollTop + 24 - a0) / Math.max(1, a1 - a0)));
      const j = Math.min(i, sideHeads.length - 1);
      const b0 = pos(sideHeads[j], side);
      const b1 = j + 1 < sideHeads.length ? pos(sideHeads[j + 1], side) : side.scrollHeight;
      target = b0 + frac * (b1 - b0) - 24;
    }
    syncing = true;
    side.scrollTop = Math.max(0, target);
    requestAnimationFrame(() => { syncing = false; });
  };
  document.addEventListener('scroll', (e) => {
    if (e.target.classList && e.target.classList.contains('scroller')) requestAnimationFrame(syncSide);
  }, true);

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
        blockSet = new Set(msg.blocks || []);
        setupTasks(!!msg.tasks);
        setupTables(msg.table_labels);
        setupEmbeds();
        if (presenting) enterPresent(slideAt);
        observeLayout();
        break;
      }
      case 'notes': await afterPaint(); observeLayout(); break;
      case 'noteHere': noteHere(); break;
      case 'pick': setPicking(!!msg.on); break;
      case 'scrollToBlock': showBlock(msg.pos); break;
      case 'scrollToLine': {
        const a = article();
        const el = a && [...a.querySelectorAll('[data-sourcepos]')].find((e) => e.dataset.sourcepos.split(':')[0] === String(msg.line) && e.tagName === 'LI')
          || a && a.querySelector('[data-sourcepos^="' + msg.line + ':"]');
        if (el) showBlock(el.dataset.sourcepos);
        break;
      }
      case 'scrollToNote': await afterPaint(); showNote(msg.id); break;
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
        // Without the marks notes leave on the page.
        const copy = art ? art.cloneNode(true) : null;
        if (copy) {
          copy.querySelectorAll('[data-noted]').forEach((el) => el.removeAttribute('data-noted'));
          copy.querySelectorAll('.chg-box, .chg-removed, .tbl-tools').forEach((el) => el.remove());
          copy.querySelectorAll(':scope > section.slide').forEach((s) => s.replaceWith(...s.childNodes));
          copy.querySelectorAll('tr[hidden]').forEach((el) => el.removeAttribute('hidden'));
          copy.querySelectorAll('[data-chg-label]').forEach((el) => el.removeAttribute('data-chg-label'));
          copy.querySelectorAll('.chg, .chg-dim').forEach((el) => el.classList.remove('chg', 'chg-added', 'chg-changed', 'chg-dim', 'chg-flash'));
          copy.classList.remove('only-changes');
          copy.querySelectorAll('.note-target, .note-flash, .pick-target').forEach((el) => el.classList.remove('note-target', 'note-flash', 'pick-target'));
        }
        send({ type: 'html', html: copy ? copy.innerHTML : '' });
        break;
      }
      case 'changes': {
        await afterPaint();
        applyChanges(msg.items || [], msg.labels || {}, !!msg.only);
        queueLayout();
        break;
      }
      case 'present':
        await afterPaint();
        if (msg.on) enterPresent(0); else leavePresent(true);
        break;
      case 'slide': if (presenting) showSlide(msg.to != null ? msg.to : slideAt + msg.step); break;
      case 'overview': if (presenting) setOverview(!!msg.on); break;
      case 'speechCollect': {
        const { out, start } = sentenceRanges();
        speakRanges = out.map((x) => x.range);
        send({ type: 'sentences', texts: out.map((x) => x.text), start });
        break;
      }
      case 'speak': speakAt(msg.index); break;
      case 'side': sideSync = !!msg.on && !!msg.sync; await afterPaint(); syncSide(); break;
      case 'sideRendered': await afterPaint(); if (msg.mermaid) runMermaid(isDark()); syncSide(); break;
      case 'highlights': await afterPaint(); hlItems = msg.items || []; drawHighlights(); break;
      case 'highlightHere': highlightHere(); break;
      case 'printNotes':
        await afterPaint();
        await afterPaint();
        printNotes();
        await afterPaint();
        send({ type: 'printReady' });
        break;
      case 'printDone': printNotesDone(); break;
      case 'changeStep': goChange(changeIdx < 0 ? (msg.step > 0 ? 0 : -1) : changeIdx + msg.step); break;
      case 'print': window.print(); break;
      default: break;
    }
  }
})();
