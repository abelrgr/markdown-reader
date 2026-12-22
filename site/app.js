// Markdown Reader — project page. Small enhancements only: the page reads fine without them.
(function () {
  'use strict';

  var root = document.documentElement;
  // Only now does the page rely on scripts (the days of the journey share one place, and so on).
  root.classList.remove('no-js');
  root.classList.add('js');
  var status = document.getElementById('live-status');

  // Interface strings, chosen by the page's language (<html lang="en|es">).
  var STRINGS = {
    en: {
      toDark: 'Switch to the dark page',
      toLight: 'Switch to the light page',
      copy: 'Copy',
      copied: 'Copied',
      copyFailed: 'Copying did not work. Select the command and copy it by hand.'
    },
    es: {
      toDark: 'Cambiar a la página oscura',
      toLight: 'Cambiar a la página clara',
      copy: 'Copiar',
      copied: 'Copiado',
      copyFailed: 'No se pudo copiar. Selecciona el comando y cópialo a mano.'
    }
  };
  var t = STRINGS[(root.lang || 'en').slice(0, 2).toLowerCase()] || STRINGS.en;

  // Tell screen readers about a change (cleared first so a repeat is announced again).
  function announce(message) {
    if (!status) return;
    status.textContent = '';
    setTimeout(function () { status.textContent = message; }, 60);
  }

  // ---------- Theme: the system's by default; the header button overrides it and is remembered ----------

  var THEME_KEY = 'mdr-theme';
  var toggle = document.getElementById('theme-toggle');
  var system = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;

  function savedTheme() {
    try {
      var t = localStorage.getItem(THEME_KEY);
      return t === 'light' || t === 'dark' ? t : null;
    } catch (e) {
      return null;
    }
  }

  function applyTheme(theme) {
    root.setAttribute('data-theme', theme);
    if (toggle) {
      toggle.setAttribute('aria-label', theme === 'dark' ? t.toLight : t.toDark);
    }
  }

  applyTheme(savedTheme() || (system && system.matches ? 'dark' : 'light'));

  if (toggle) {
    toggle.addEventListener('click', function () {
      var next = root.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
      applyTheme(next);
      try { localStorage.setItem(THEME_KEY, next); } catch (e) { /* not remembered */ }
    });
  }
  if (system && system.addEventListener) {
    system.addEventListener('change', function (e) {
      if (!savedTheme()) applyTheme(e.matches ? 'dark' : 'light');
    });
  }

  // ---------- The journey: the days become tabs ----------

  var tablist = document.querySelector('[data-steps]');
  if (tablist) {
    var tabs = Array.prototype.slice.call(tablist.querySelectorAll('.stp'));
    var panels = tabs.map(function (tab) { return document.getElementById(tab.getAttribute('href').slice(1)); });
    var fill = tablist.querySelector('.steps-fill');
    var scroller = tablist.parentElement;
    var current = 0;

    tablist.setAttribute('role', 'tablist');
    tabs.forEach(function (tab, i) {
      var panel = panels[i];
      tab.setAttribute('role', 'tab');
      tab.setAttribute('aria-controls', panel.id);
      panel.setAttribute('role', 'tabpanel');
      panel.setAttribute('aria-labelledby', tab.id);

      tab.addEventListener('click', function (e) {
        e.preventDefault();
        select(i);
      });
      tab.addEventListener('keydown', function (e) {
        var to = null;
        if (e.key === 'ArrowRight' || e.key === 'ArrowDown') to = (i + 1) % tabs.length;
        else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') to = (i - 1 + tabs.length) % tabs.length;
        else if (e.key === 'Home') to = 0;
        else if (e.key === 'End') to = tabs.length - 1;
        else if (e.key === ' ') to = i;
        if (to === null) return;
        e.preventDefault();
        select(to);
        tabs[to].focus();
      });

      var prev = panel.querySelector('[data-day-prev]');
      var next = panel.querySelector('[data-day-next]');
      if (prev) prev.addEventListener('click', function () { step(-1, '[data-day-prev]'); });
      if (next) next.addEventListener('click', function () { step(1, '[data-day-next]'); });
    });

    // Previous / next day: keep the focus on the same button in the new panel.
    function step(delta, selector) {
      var to = current + delta;
      if (to < 0 || to >= tabs.length) return;
      select(to);
      var same = panels[to].querySelector(selector);
      if (same) same.focus();
      var title = panels[to].querySelector('.jtitle');
      if (title) announce(title.textContent);
    }

    function select(index) {
      current = index;
      tabs.forEach(function (tab, j) {
        var on = j === index;
        tab.setAttribute('aria-selected', on ? 'true' : 'false');
        if (on) tab.setAttribute('aria-current', 'step');
        else tab.removeAttribute('aria-current');
        tab.tabIndex = on ? 0 : -1;
        tab.classList.toggle('is-past', j < index);
        panels[j].hidden = !on;
        var prev = panels[j].querySelector('[data-day-prev]');
        var next = panels[j].querySelector('[data-day-next]');
        if (prev) prev.setAttribute('aria-disabled', j === 0 ? 'true' : 'false');
        if (next) next.setAttribute('aria-disabled', j === tabs.length - 1 ? 'true' : 'false');
      });
      if (fill) fill.style.width = (index * 100 / (tabs.length - 1)) + '%';
      // On narrow screens the days scroll sideways: bring the chosen one into view.
      if (scroller && scroller.scrollWidth > scroller.clientWidth) {
        var tab = tabs[index];
        var left = tab.offsetLeft - scroller.clientWidth / 2 + tab.offsetWidth / 2;
        scroller.scrollTo({ left: Math.max(0, left), behavior: 'auto' });
      }
    }

    // A link to a day (#day-3-panel) opens that day.
    function fromHash() {
      var id = location.hash.slice(1);
      for (var k = 0; k < panels.length; k++) {
        if (panels[k].id === id) { select(k); return true; }
      }
      return false;
    }
    if (!fromHash()) select(0);
    window.addEventListener('hashchange', fromHash);
  }

  // ---------- Copy buttons ----------

  function copyWithSelection(text) {
    var area = document.createElement('textarea');
    area.value = text;
    area.setAttribute('readonly', '');
    area.style.position = 'fixed';
    area.style.top = '0';
    area.style.opacity = '0';
    document.body.appendChild(area);
    area.select();
    var ok = false;
    try { ok = document.execCommand('copy'); } catch (e) { ok = false; }
    document.body.removeChild(area);
    return ok;
  }

  Array.prototype.forEach.call(document.querySelectorAll('[data-copy]'), function (button) {
    var label = button.querySelector('.copy-label');
    var timer = null;

    function done(ok) {
      clearTimeout(timer);
      if (!ok) {
        announce(t.copyFailed);
        return;
      }
      button.classList.add('is-copied');
      if (label) label.textContent = t.copied;
      announce(button.getAttribute('data-copied-msg') || t.copied);
      timer = setTimeout(function () {
        button.classList.remove('is-copied');
        if (label) label.textContent = t.copy;
      }, 1800);
    }

    button.addEventListener('click', function () {
      var text = button.getAttribute('data-copy');
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(text).then(
          function () { done(true); },
          function () { done(copyWithSelection(text)); button.focus(); }
        );
      } else {
        done(copyWithSelection(text));
        button.focus();
      }
    });
  });
})();
