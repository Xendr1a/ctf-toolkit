'use strict';
/* CTF Toolkit — Modern Security Workbench frontend (single classic script, no build step). */

/* ───────────── Icons (uniform inline linear SVG, no external libs) ───────────── */
const ICON_PATHS = {
  target: '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="2"/><path d="M12 2v2M12 20v2M2 12h2M20 12h2"/>',
  globe: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/>',
  activity: '<path d="M3 12h4l2-6 4 12 2-6h6"/>',
  network: '<rect x="9" y="3" width="6" height="5" rx="1"/><rect x="3" y="16" width="6" height="5" rx="1"/><rect x="15" y="16" width="6" height="5" rx="1"/><path d="M12 8v4M6 16v-4h12v4"/>',
  layers: '<path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5"/>',
  server: '<rect x="4" y="4" width="16" height="7" rx="1.5"/><rect x="4" y="13" width="16" height="7" rx="1.5"/><path d="M8 7.5h.01M8 16.5h.01"/>',
  shield: '<path d="M12 3l7 3v5c0 4.2-2.9 7.2-7 9-4.1-1.8-7-4.8-7-9V6z"/>',
  sliders: '<path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/>',
  list: '<path d="M8 6h12M8 12h12M8 18h12"/><circle cx="4" cy="6" r="1"/><circle cx="4" cy="12" r="1"/><circle cx="4" cy="18" r="1"/>',
  folder: '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  database: '<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v7c0 1.7 3.6 3 8 3s8-1.3 8-3V5"/><path d="M4 12v7c0 1.7 3.6 3 8 3s8-1.3 8-3v-7"/>',
  crosshair: '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="2"/><path d="M12 2v4M12 18v4M2 12h4M18 12h4"/>',
  code: '<path d="M8 8l-4 4 4 4M16 8l4 4-4 4M14 5l-4 14"/>',
  key: '<circle cx="8" cy="15" r="4"/><path d="M11 12l9-9M17 6l3 3M14 9l2 2"/>',
  box: '<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>',
  link: '<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>',
  package: '<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M8 5.5l8 4.5M12 12v9"/>',
  terminal: '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 9l3 3-3 3M13 15h4"/>',
  radio: '<circle cx="12" cy="12" r="2"/><path d="M7.8 7.8a6 6 0 0 0 0 8.4M16.2 7.8a6 6 0 0 1 0 8.4M4.9 4.9a10 10 0 0 0 0 14.2M19.1 4.9a10 10 0 0 1 0 14.2"/>',
  plus: '<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M12 8v8M8 12h8"/>',
  check: '<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M8 12l3 3 5-6"/>',
  beaker: '<path d="M9 3h6M10 3v6l-5 9a2 2 0 0 0 1.8 3h10.4a2 2 0 0 0 1.8-3l-5-9V3"/><path d="M7 15h10"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  star: '<path d="M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9-4.3-4.1 5.9-.8z"/>',
  history: '<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 4v4h4"/><path d="M12 7v5l3 2"/>',
  alert: '<path d="M12 4l9 16H3z"/><path d="M12 10v4M12 17h.01"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7.5h.01"/>',
  checkCircle: '<circle cx="12" cy="12" r="9"/><path d="M8 12l3 3 5-6"/>',
  x: '<path d="M6 6l12 12M18 6L6 18"/>',
  chevronRight: '<path d="M9 6l6 6-6 6"/>',
  chevronDown: '<path d="M6 9l6 6 6-6"/>',
};
const svg = (name, cls) => `<svg${cls ? ' class="' + cls + '"' : ''} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICON_PATHS[name] || ICON_PATHS.terminal}</svg>`;
const CAT_ICONS = { recon: 'crosshair', brute: 'key', vuln: 'shield', local: 'terminal' };
const TOOL_ICONS = {
  curl: 'globe', whatweb: 'search', httpx: 'activity', nmap: 'network',
  ffuf: 'list', dirsearch: 'folder', gobuster: 'folder', feroxbuster: 'folder',
  sqlmap: 'database', nuclei: 'crosshair', dalfox: 'code', fenjing: 'code',
  jwt: 'key', phpggc: 'box', filterchain: 'link', ysoserial: 'package',
  httpserver: 'server', nc: 'radio', shell: 'terminal',
  'new-challenge': 'plus', 'test-challenge': 'check', cyberchef: 'beaker',
  katana: 'link', waybackurls: 'clock', subfinder: 'layers', dnsx: 'layers',
  amass: 'network', wafw00f: 'shield', arjun: 'sliders',
};
const toolIconName = (t) => (t && (TOOL_ICONS[t.id] || CAT_ICONS[t.category])) || 'terminal';

/* ───────────── Preferences (localStorage) ───────────── */
const PREF_KEY = 'ctf-toolkit.prefs.v1';
const DEFAULT_PREFS = {
  density: 'compact',          // compact | comfortable
  sidebarCollapsed: false,
  collapsedCats: {},           // { categoryId: true }
  favorites: [],               // tool ids
  recents: [],                 // tool ids (max 6)
  termFontSize: 12,
  termLineHeight: 1.78,
  termFont: 'jetbrains',       // jetbrains | system
  wrap: true,
  follow: true,
  lineNumbers: true,
  rememberCwd: false,
  lastCwd: '',
  rememberTool: true,
  lastTool: '',
  reduceMotion: false,
};
const cloneDefaults = () => JSON.parse(JSON.stringify(DEFAULT_PREFS));
function loadPrefs() {
  const base = cloneDefaults();
  try {
    const raw = localStorage.getItem(PREF_KEY);
    if (!raw) return base;
    const v = JSON.parse(raw);
    if (!v || typeof v !== 'object') return base;
    const out = Object.assign(base, v);
    if (out.density !== 'comfortable') out.density = 'compact';
    if (out.termFont !== 'system') out.termFont = 'jetbrains';
    if (!Array.isArray(out.favorites)) out.favorites = [];
    if (!Array.isArray(out.recents)) out.recents = [];
    if (!out.collapsedCats || typeof out.collapsedCats !== 'object') out.collapsedCats = {};
    out.termFontSize = Number(out.termFontSize);
    if (!isFinite(out.termFontSize)) out.termFontSize = 12;
    out.termFontSize = Math.max(11, Math.min(18, out.termFontSize));
    out.termLineHeight = Number(out.termLineHeight);
    if (!isFinite(out.termLineHeight)) out.termLineHeight = 1.78;
    out.termLineHeight = Math.max(1.3, Math.min(2, out.termLineHeight));
    out.wrap = out.wrap !== false;
    out.follow = out.follow !== false;
    out.lineNumbers = out.lineNumbers !== false;
    out.sidebarCollapsed = !!out.sidebarCollapsed;
    out.reduceMotion = !!out.reduceMotion;
    out.rememberCwd = !!out.rememberCwd;
    out.rememberTool = out.rememberTool !== false;
    if (typeof out.lastCwd !== 'string') out.lastCwd = '';
    if (typeof out.lastTool !== 'string') out.lastTool = '';
    return out;
  } catch (e) {
    return base;
  }
}
function savePrefs() {
  try { localStorage.setItem(PREF_KEY, JSON.stringify(S.prefs)); } catch (e) { /* storage unavailable: keep session-only */ }
}

/* ───────────── State ───────────── */
const S = {
  tools: [], cats: {}, wordlists: [], sel: null, filter: '',
  target: '', hist: [], chefFrame: null, chefToken: 0, worddir: '', root: '',
  app: {}, cwdDefault: '', stateCwd: '', bootPerf: 0,
  runs: new Map(),
  active: null,
  find: '', findIdx: 0, findOpen: false,
  histShow: 0, histBusy: false,
  prefs: loadPrefs(),
  smallOverride: null,   // null = auto-collapse on small windows
  userScrolledUp: false,
  settingsGroup: 'appearance',
};
const $ = (id) => document.getElementById(id);
const el = (tag, cls, txt) => { const e = document.createElement(tag); if (cls) e.className = cls; if (txt != null) e.textContent = txt; return e; };
const escapeHtml = (s) => String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const escapeRegExp = (s) => String(s).replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const STATUS_LABEL = { running: '运行中', done: '完成', failed: '失败', killed: '已停止', error: '错误' };
const statusLabel = (s) => STATUS_LABEL[s] || s || '未知';

async function api(path, opts = {}) {
  const r = await fetch(path, { headers: { 'X-Requested-By': 'toolkit', 'Content-Type': 'application/json' }, ...opts });
  const j = await r.json().catch(() => ({}));
  if (!r.ok) throw new Error(j.error || ('HTTP ' + r.status));
  return j;
}

/* ───────────── Toasts / Tooltip / Confirm ───────────── */
function toast(msg, kind = 'info', ms = 3200) {
  const box = $('toasts');
  if (!box) return;
  const t = el('div', 'toast ' + kind);
  const ic = kind === 'success' ? 'checkCircle' : (kind === 'info' ? 'info' : 'alert');
  t.innerHTML = svg(ic);
  t.appendChild(el('span', '', msg));
  box.appendChild(t);
  while (box.children.length > 4) box.firstChild.remove();
  setTimeout(() => { t.classList.add('out'); setTimeout(() => t.remove(), 200); }, ms);
}

let tipTimer = null;
function showTip(target) {
  const tip = $('tooltip');
  const txt = target.getAttribute('data-tip');
  if (!tip || !txt) return;
  tip.textContent = txt;
  tip.classList.add('show');
  const r = target.getBoundingClientRect();
  const tw = tip.offsetWidth, th = tip.offsetHeight;
  let left, top;
  const inCollapsedSidebar = target.closest('#sidebar') && $('app').classList.contains('sidebar-collapsed');
  if (inCollapsedSidebar) {
    left = r.right + 8;
    top = r.top + r.height / 2 - th / 2;
  } else {
    left = r.left + r.width / 2 - tw / 2;
    top = r.bottom + 6;
    if (top + th > window.innerHeight - 8) top = r.top - th - 6;
  }
  left = Math.max(8, Math.min(left, window.innerWidth - tw - 8));
  top = Math.max(4, Math.min(top, window.innerHeight - th - 4));
  tip.style.left = left + 'px';
  tip.style.top = top + 'px';
}
function hideTip() {
  const tip = $('tooltip');
  if (tip) tip.classList.remove('show');
}
function bindTooltip() {
  document.addEventListener('mouseover', e => {
    const t = e.target.closest && e.target.closest('[data-tip]');
    if (!t) return;
    clearTimeout(tipTimer);
    tipTimer = setTimeout(() => showTip(t), 140);
  });
  document.addEventListener('mouseout', e => {
    const t = e.target.closest && e.target.closest('[data-tip]');
    if (!t) return;
    clearTimeout(tipTimer);
    hideTip();
  });
  document.addEventListener('focusin', e => {
    const t = e.target.closest && e.target.closest('[data-tip]');
    if (t) { clearTimeout(tipTimer); showTip(t); }
  });
  document.addEventListener('focusout', hideTip);
  document.addEventListener('mousedown', hideTip);
  window.addEventListener('scroll', hideTip, true);
}

let confirmResolve = null;
function confirmAction(title, msg, okLabel = '确认', danger = true) {
  return new Promise(resolve => {
    if (confirmResolve) { const prev = confirmResolve; confirmResolve = null; prev(false); }
    confirmResolve = resolve;
    $('confirmTitle').textContent = title;
    $('confirmMsg').textContent = msg;
    const ok = $('confirmOk');
    ok.textContent = okLabel;
    ok.classList.toggle('safe', !danger);
    $('confirmOverlay').classList.remove('hidden');
    $('confirmModal').classList.remove('hidden');
    $('confirmCancel').focus();
  });
}
function resolveConfirm(v) {
  const r = confirmResolve;
  confirmResolve = null;
  $('confirmOverlay').classList.add('hidden');
  $('confirmModal').classList.add('hidden');
  if (r) r(v);
}

/* ───────────── Prefs application ───────────── */
function applyPrefs() {
  const p = S.prefs;
  document.body.dataset.density = p.density === 'comfortable' ? 'comfortable' : 'compact';
  document.body.dataset.termFont = p.termFont === 'system' ? 'system' : 'jetbrains';
  document.documentElement.style.setProperty('--term-font-size', Number(p.termFontSize) + 'px');
  document.documentElement.style.setProperty('--term-line-height', String(Number(p.termLineHeight)));
  document.body.classList.toggle('reduce-motion', !!p.reduceMotion);
  const f = $('follow'); if (f) f.checked = !!p.follow;
  const w = $('wrap'); if (w) w.checked = !!p.wrap;
  const out = $('out'); if (out) out.classList.toggle('nowrap', !p.wrap);
  document.body.classList.toggle('no-line-numbers', p.lineNumbers === false);
}
const sidebarCollapsed = () => {
  if (window.innerWidth < 1100) return S.smallOverride === null ? true : S.smallOverride;
  return !!S.prefs.sidebarCollapsed;
};
function applySidebar() {
  const c = sidebarCollapsed();
  $('app').classList.toggle('sidebar-collapsed', c);
  const btn = $('sidebarToggle');
  const tip = c ? '展开侧栏' : '折叠侧栏';
  btn.dataset.tip = tip;
  btn.setAttribute('aria-label', tip);
  renderNav();
}
function toggleSidebar() {
  if (window.innerWidth < 1100) S.smallOverride = !sidebarCollapsed();
  else { S.prefs.sidebarCollapsed = !S.prefs.sidebarCollapsed; savePrefs(); }
  applySidebar();
  if (!$('settingsModal').classList.contains('hidden')) syncSettingsUI();
}
function expandSidebar() {
  if (window.innerWidth < 1100) S.smallOverride = false;
  else { S.prefs.sidebarCollapsed = false; savePrefs(); }
  applySidebar();
}

/* ───────────── Init ───────────── */
async function init() {
  applyPrefs();
  applySidebar();
  bindTooltip();
  bindEvents();

  const st = await api('/api/state');
  S.tools = st.tools || [];
  S.cats = st.categories || {};
  S.wordlists = st.wordlists || [];
  S.hist = st.history || [];
  S.worddir = st.wordlists_dir || '';
  S.app = st.app || {};
  S.root = S.app.root || '';
  S.cwdDefault = st.workdir_default || '';
  S.stateCwd = st.workdir_cwd || '';
  S.bootPerf = performance.now();

  const title = S.app.title || 'CTF Toolkit';
  $('title').textContent = title;
  document.title = title;
  $('cwd').value = (S.prefs.rememberCwd && S.prefs.lastCwd) ? S.prefs.lastCwd : S.cwdDefault;
  updateHistBadges();

  const saved = S.prefs.rememberTool && S.prefs.lastTool ? S.tools.find(t => t.id === S.prefs.lastTool) : null;
  const first = saved || S.tools.find(t => t.view !== 'iframe') || S.tools[0];
  if (first) selectTool(first.id, { user: false });
  else renderNav();

  setInterval(() => {
    if (!$('settingsModal').classList.contains('hidden')) updateAbout();
  }, 1000);
}

/* ───────────── Event bindings ───────────── */
function bindEvents() {
  $('sidebarToggle').addEventListener('click', toggleSidebar);
  $('searchBox').addEventListener('click', () => {
    if (sidebarCollapsed()) { expandSidebar(); $('search').focus(); }
  });
  $('search').addEventListener('input', e => { S.filter = e.target.value.trim().toLowerCase(); renderNav(); });
  $('search').addEventListener('keydown', e => {
    if (e.key === 'Escape') {
      e.stopPropagation();
      e.target.value = ''; S.filter = ''; renderNav(); e.target.blur();
    }
  });

  $('target').addEventListener('input', e => { S.target = e.target.value.trim(); applyTarget(); preview(); });
  $('extra').addEventListener('input', preview);
  $('cwd').addEventListener('change', () => {
    if (S.prefs.rememberCwd) { S.prefs.lastCwd = $('cwd').value.trim(); savePrefs(); }
  });

  $('runBtn').onclick = run;
  $('stopBtn').onclick = stop;
  $('stopAllBtn').onclick = stopAll;
  $('copyBtn').onclick = () => copy($('cmdline').dataset.cmd || '');
  $('cmdline').onclick = () => copy($('cmdline').dataset.cmd || '');
  $('copyOutBtn').onclick = () => {
    const r = activeRun();
    if (!r) { toast('当前没有可复制的输出', 'info', 1800); return; }
    copy(outText(r));
  };
  $('clearOutBtn').onclick = clearOut;
  $('exportBtn').onclick = exportLog;
  $('favBtn').onclick = toggleFavorite;
  $('wrap').addEventListener('change', e => {
    S.prefs.wrap = !!e.target.checked;
    savePrefs();
    applyPrefs();
    $('outwrap').scrollLeft = 0;
    if (!$('settingsModal').classList.contains('hidden')) syncSettingsUI();
  });
  $('follow').addEventListener('change', e => {
    S.prefs.follow = !!e.target.checked;
    savePrefs();
    if (e.target.checked) {
      S.userScrolledUp = false;
      updateJumpBtn();
      maybeScroll(true);
    }
    if (!$('settingsModal').classList.contains('hidden')) syncSettingsUI();
  });

  $('findToggle').onclick = () => { if ($('findbar').classList.contains('hidden')) openFind(); else closeFind(); };
  $('find').addEventListener('input', e => {
    S.find = e.target.value; S.findIdx = 0;
    const r = activeRun();
    if (r) renderOut(r);
    else $('findCount').textContent = S.find ? '无输出' : '';
  });
  $('find').addEventListener('keydown', e => {
    if (e.key === 'Enter') { e.preventDefault(); gotoMatch(e.shiftKey ? -1 : 1); }
    else if (e.key === 'Escape') { e.stopPropagation(); closeFind(); }
  });
  $('findNext').onclick = () => gotoMatch(1);
  $('findPrev').onclick = () => gotoMatch(-1);
  $('findClear').onclick = () => clearFindOnly();

  const outwrap = $('outwrap');
  outwrap.addEventListener('scroll', () => {
    const dist = outwrap.scrollHeight - outwrap.scrollTop - outwrap.clientHeight;
    if (dist > 24) {
      if (!S.userScrolledUp) { S.userScrolledUp = true; updateJumpBtn(); }
    } else if (S.userScrolledUp) {
      S.userScrolledUp = false; updateJumpBtn();
    }
  });
  $('jumpBottom').onclick = () => {
    S.userScrolledUp = false; updateJumpBtn();
    outwrap.scrollTop = outwrap.scrollHeight;
  };

  $('histBtn').onclick = toggleHistory;
  $('histClose').onclick = closeHistory;
  $('historyOverlay').onclick = closeHistory;
  $('histSearch').addEventListener('input', () => { S.histShow = 0; renderHist(); });

  $('settingsBtn').onclick = openSettings;
  $('settingsBtnSide').onclick = openSettings;
  $('settingsClose').onclick = closeSettings;
  $('settingsOverlay').onclick = closeSettings;
  $('settingsNav').addEventListener('click', e => {
    const b = e.target.closest('button[data-group]');
    if (b) showSettingsGroup(b.dataset.group);
  });

  $('confirmOk').onclick = () => resolveConfirm(true);
  $('confirmCancel').onclick = () => resolveConfirm(false);
  $('confirmOverlay').onclick = () => resolveConfirm(false);

  bindSettingsControls();

  document.addEventListener('keydown', e => {
    const mod = e.ctrlKey || e.metaKey;
    if (mod && e.key === 'Enter') { e.preventDefault(); if (!isModalOpen()) run(); return; }
    if (mod && (e.key === 'k' || e.key === 'K')) {
      e.preventDefault();
      if (isModalOpen()) return;
      if (sidebarCollapsed()) expandSidebar();
      $('search').focus(); $('search').select(); return;
    }
    if (mod && (e.key === 'f' || e.key === 'F')) {
      if (!isModalOpen() && !isChef()) { e.preventDefault(); openFind(); }
      return;
    }
    if (e.key === 'Escape') {
      if (!$('confirmModal').classList.contains('hidden')) { resolveConfirm(false); return; }
      if (!$('settingsModal').classList.contains('hidden')) { closeSettings(); return; }
      if (!$('history').classList.contains('hidden')) { closeHistory(); return; }
      if (!$('findbar').classList.contains('hidden')) { closeFind(); return; }
    }
  });

  let lastSmall = window.innerWidth < 1100;
  window.addEventListener('resize', () => {
    const small = window.innerWidth < 1100;
    if (small !== lastSmall) { lastSmall = small; S.smallOverride = null; }
    const c = sidebarCollapsed();
    if (c !== $('app').classList.contains('sidebar-collapsed')) applySidebar();
    requestAnimationFrame(scrollActiveTab);
  });
}
const isModalOpen = () => !$('confirmModal').classList.contains('hidden') || !$('settingsModal').classList.contains('hidden');

/* ───────────── Sidebar nav ───────────── */
function pushRecent(id) {
  S.prefs.recents = [id, ...S.prefs.recents.filter(x => x !== id)].slice(0, 6);
  savePrefs();
}
function toggleFavorite() {
  if (!S.sel) return;
  const t = S.tools.find(x => x.id === S.sel);
  const idx = S.prefs.favorites.indexOf(S.sel);
  let added;
  if (idx >= 0) { S.prefs.favorites.splice(idx, 1); added = false; }
  else { S.prefs.favorites.unshift(S.sel); added = true; }
  savePrefs();
  renderNav();
  updateFavBtn();
  if (!$('settingsModal').classList.contains('hidden')) syncSettingsUI();
  toast((added ? '已收藏：' : '已取消收藏：') + ((t && t.name) || S.sel), 'success', 1800);
}
function updateFavBtn() {
  const t = S.tools.find(x => x.id === S.sel);
  const btn = $('favBtn');
  const fav = !!t && S.prefs.favorites.includes(t.id);
  btn.classList.toggle('active', fav);
  btn.dataset.tip = fav ? '取消收藏' : '收藏工具';
  btn.setAttribute('aria-label', fav ? '取消收藏' : '收藏工具');
  btn.setAttribute('aria-pressed', fav ? 'true' : 'false');
  btn.disabled = !t;
}

function navSection(title, iconName, items, collapseKey) {
  const sec = el('div', 'nav-section');
  const collapsed = !S.filter && !!S.prefs.collapsedCats[collapseKey];
  const hd = el('button', 'cat-hd');
  hd.type = 'button';
  hd.setAttribute('aria-expanded', collapsed ? 'false' : 'true');
  hd.innerHTML = `<span class="cat-ic">${svg(iconName)}</span><span class="cat-label">${escapeHtml(title)}</span><span class="count">${items.length}</span><span class="chev">${svg('chevronDown')}</span>`;
  hd.onclick = () => {
    if (S.filter) return;
    S.prefs.collapsedCats[collapseKey] = !S.prefs.collapsedCats[collapseKey];
    savePrefs();
    renderNav();
  };
  sec.appendChild(hd);
  if (!collapsed) {
    const box = el('div', 'cat-items');
    items.forEach(t => box.appendChild(navTool(t)));
    sec.appendChild(box);
  }
  return sec;
}
function navTool(t) {
  const b = el('button', 'tool' + (S.sel === t.id ? ' active' : ''));
  b.type = 'button';
  b.dataset.id = t.id;
  if (sidebarCollapsed()) b.dataset.tip = t.name;
  b.innerHTML = `<span class="tic">${svg(toolIconName(t))}</span><span class="nm">${escapeHtml(t.name)}</span>`;
  b.onclick = () => selectTool(t.id, { user: true });
  return b;
}
function renderNav() {
  const nav = $('nav');
  if (!nav) return;
  nav.innerHTML = '';
  const q = S.filter;
  const match = (t) => !q || ((t.name || '') + ' ' + (t.desc || '') + ' ' + (t.id || '')).toLowerCase().includes(q);

  if (!q) {
    const favTools = S.prefs.favorites.map(id => S.tools.find(t => t.id === id)).filter(Boolean);
    if (favTools.length) nav.appendChild(navSection('收藏', 'star', favTools, '__fav'));
    const recentTools = S.prefs.recents.map(id => S.tools.find(t => t.id === id)).filter(Boolean);
    if (recentTools.length) nav.appendChild(navSection('最近使用', 'clock', recentTools, '__recent'));
  }

  for (const [cid, label] of Object.entries(S.cats)) {
    const items = S.tools.filter(t => t.category === cid && match(t));
    if (!items.length) continue;
    const sec = el('div', 'nav-section');
    const collapsed = !q && !!S.prefs.collapsedCats[cid];
    const hd = el('button', 'cat-hd');
    hd.type = 'button';
    hd.setAttribute('aria-expanded', collapsed ? 'false' : 'true');
    hd.innerHTML = `<span class="cat-ic">${svg(CAT_ICONS[cid] || 'terminal')}</span><span class="cat-label">${escapeHtml(label)}</span><span class="count">${items.length}</span><span class="chev">${svg('chevronDown')}</span>`;
    hd.onclick = () => {
      if (q) return;
      S.prefs.collapsedCats[cid] = !S.prefs.collapsedCats[cid];
      savePrefs();
      renderNav();
    };
    sec.appendChild(hd);
    if (!collapsed) {
      const box = el('div', 'cat-items');
      items.forEach(t => box.appendChild(navTool(t)));
      sec.appendChild(box);
    }
    nav.appendChild(sec);
  }

  if (!nav.children.length) {
    const empty = el('div', 'empty-state');
    empty.innerHTML = svg('search');
    empty.appendChild(el('span', '', q ? '没有匹配的工具' : '还没有可用的工具'));
    nav.appendChild(empty);
  }
}

/* ───────────── Tool selection / form ───────────── */
function selectTool(id, opts = {}) {
  const t = S.tools.find(x => x.id === id);
  if (!t) return;
  S.sel = id;
  if (opts.user) {
    pushRecent(id);
    if (S.prefs.rememberTool) { S.prefs.lastTool = id; savePrefs(); }
  }
  renderNav();
  const catLabel = S.cats[t.category] || t.category || '';
  $('toolIcon').innerHTML = svg(toolIconName(t));
  $('tName').textContent = t.name;
  $('tDesc').textContent = t.desc || '';
  $('crumbTool').innerHTML = catLabel
    ? `<span class="crumb-cat">${escapeHtml(catLabel)}</span><span class="sep">/</span><span class="crumb-tool">${escapeHtml(t.name)}</span>`
    : `<span class="crumb-tool">${escapeHtml(t.name)}</span>`;
  document.title = `${t.name} · ${S.app.title || 'CTF Toolkit'}`;
  updateFavBtn();

  const wrap = $('formWrap');
  wrap.innerHTML = '';
  wrap.className = '';
  $('workspace').classList.toggle('chef', t.view === 'iframe');

  if (t.view === 'iframe') {
    $('runbar').classList.add('hidden');
    $('cmdline').classList.add('hidden');
    $('outwrap').classList.add('hidden');
    $('extraWrap').classList.add('hidden');
    $('tabs').classList.add('hidden');
    $('findbar').classList.add('hidden');
    wrap.className = 'chef-mode';
    renderChef(t, wrap);
    return;
  }

  $('runbar').classList.remove('hidden');
  $('cmdline').classList.remove('hidden');
  $('outwrap').classList.remove('hidden');
  $('extraWrap').classList.remove('hidden');
  $('tabs').classList.toggle('hidden', S.runs.size === 0);
  $('findbar').classList.toggle('hidden', !S.findOpen);
  $('extra').value = '';

  if (t.presets && t.presets.length) {
    const ps = el('div', 'presets');
    ps.appendChild(el('div', 'presets-label', '预设'));
    const row = el('div', 'presets-row');
    t.presets.forEach(p => {
      const c = el('button', 'chip', p.label);
      c.type = 'button';
      c.onclick = () => applyPreset(t, p);
      row.appendChild(c);
    });
    ps.appendChild(row);
    wrap.appendChild(ps);
  }

  if (t.fields && t.fields.length) {
    const primaryIdx = [];
    const advancedIdx = [];
    t.fields.forEach((f, i) => {
      if (f.req || f.tgt || i < 5) primaryIdx.push(i);
      else advancedIdx.push(i);
    });
    const grid = el('div', 'grid');
    primaryIdx.forEach(i => grid.appendChild(fieldEl(t, t.fields[i], i)));
    wrap.appendChild(grid);
    if (advancedIdx.length) {
      const det = el('details', 'adv');
      const summary = el('summary');
      summary.innerHTML = `<span class="chev">${svg('chevronRight')}</span><span>高级参数</span><span class="adv-count">${advancedIdx.length} 项</span>`;
      det.appendChild(summary);
      const body = el('div', 'adv-body');
      const ag = el('div', 'grid');
      advancedIdx.forEach(i => ag.appendChild(fieldEl(t, t.fields[i], i)));
      body.appendChild(ag);
      det.appendChild(body);
      wrap.appendChild(det);
    }
  }
  if (t.notes) wrap.appendChild(el('div', 'notes', t.notes));
  applyTarget();
  preview();
}

function renderChef(t, wrap) {
  const token = ++S.chefToken;
  const content = el('div', 'chef-host');
  wrap.appendChild(content);
  if (t.notes) wrap.appendChild(el('div', 'notes', t.notes));
  const showLoading = () => {
    content.replaceChildren();
    const st = el('div', 'chef-state');
    const row = el('div', 'chef-loading');
    row.appendChild(el('span', 'spinner'));
    row.appendChild(el('span', '', '正在加载离线 CyberChef…'));
    st.appendChild(row);
    content.appendChild(st);
  };
  const showMissing = (reason) => {
    content.replaceChildren();
    const st = el('div', 'chef-state');
    const ic = el('div', 'big-ic');
    ic.innerHTML = svg('alert');
    st.appendChild(ic);
    st.appendChild(el('div', 'chef-title', '离线 CyberChef 资源未就绪'));
    st.appendChild(el('p', '', `未找到 ${t.url}${reason ? '（' + reason + '）' : ''}。CyberChef 与字典按需由本地脚本拉取，不随仓库分发；其余工具不受影响。`));
    st.appendChild(el('code', '', 'bash scripts/fetch-vendor.sh'));
    const acts = el('div', 'chef-actions');
    const retry = el('button', 'btn sm', '重试加载');
    retry.type = 'button';
    retry.onclick = () => { if (S.sel === t.id) selectTool(t.id, { user: false }); };
    acts.appendChild(retry);
    st.appendChild(acts);
    content.appendChild(st);
  };
  showLoading();
  (async () => {
    let ok = false;
    let reason = '';
    try {
      const res = await fetch(t.url, { method: 'HEAD', headers: { 'X-Requested-By': 'toolkit' }, cache: 'no-store' });
      ok = res.ok;
      if (!ok) reason = 'HTTP ' + res.status;
    } catch (e) {
      reason = e.message || '网络错误';
    }
    if (S.sel !== t.id || token !== S.chefToken) return;
    if (!ok) { showMissing(reason); return; }
    if (!S.chefFrame) {
      S.chefFrame = el('iframe', 'chef');
      S.chefFrame.setAttribute('title', t.name);
      S.chefFrame.addEventListener('error', () => {
        if (S.sel === t.id && token === S.chefToken) showMissing('加载失败');
      });
    }
    S.chefFrame.src = t.url;
    content.replaceChildren(S.chefFrame);
  })();
}

function applyPreset(t, p) {
  t.fields.forEach((f, i) => {
    const inp = $('formWrap').querySelector('[data-idx="' + i + '"]');
    if (!inp) return;
    if (inp.type === 'checkbox') inp.checked = !!f.default;
    else inp.value = f.default || '';
    inp.dataset.auto = '';
  });
  const touched = [];
  Object.entries(p.set || {}).forEach(([k, v]) => {
    let idx = /^\d+$/.test(k) ? parseInt(k, 10) : t.fields.findIndex(f => f.flag === k);
    if (idx < 0) idx = t.fields.findIndex(f => f.label === k);
    if (idx < 0) return;
    const inp = $('formWrap').querySelector('[data-idx="' + idx + '"]');
    if (!inp) return;
    if (inp.type === 'checkbox') inp.checked = ['1', 'true', 'on'].includes(String(v));
    else inp.value = v;
    inp.dataset.auto = '0';
    touched.push(idx);
  });
  if (touched.length) {
    $('formWrap').querySelectorAll('details.adv').forEach(d => {
      if (touched.some(i => d.querySelector('[data-idx="' + i + '"]'))) d.open = true;
    });
  }
  $('extra').value = p.args || '';
  applyTarget();
  preview();
}

function applyTarget() {
  const t = S.tools.find(x => x.id === S.sel);
  if (!t || t.view === 'iframe') return;
  const tgs = targetsList();
  t.fields.forEach((f, i) => {
    if (!f.tgt) return;
    const inp = $('formWrap').querySelector('[data-idx="' + i + '"]');
    if (!inp || inp.type === 'checkbox') return;
    if (tgs.length !== 1) {
      inp.value = ''; inp.dataset.auto = '';
      return;
    }
    const auto = inp.dataset.auto === '1';
    if (!auto && inp.value !== '') return;
    const tg = tgs[0];
    const ph = f.ph || '{{TARGET}}';
    if (ph.includes('{{TARGET}}')) inp.value = ph.replaceAll('{{TARGET}}', tg);
    else {
      try { inp.value = new URL(tg.includes('//') ? tg : '//' + tg).hostname; }
      catch { inp.value = tg; }
    }
    inp.dataset.auto = '1';
  });
}

function fieldEl(tool, f, i) {
  const d = el('div', 'fld');
  if (f.kind === 'bool') {
    const box = el('label', 'chk');
    const input = el('input');
    input.type = 'checkbox';
    input.checked = !!f.default;
    input.dataset.idx = i;
    box.appendChild(input);
    if (f.flag) box.appendChild(el('span', 'fl', f.flag));
    box.appendChild(el('span', 'chk-label', f.label));
    box.appendChild(el('span', f.req ? 'badge-req' : 'badge-opt', f.req ? '必填' : '可选'));
    d.appendChild(box);
    if (f.hint) d.appendChild(el('span', 'hint', f.hint));
    input.addEventListener('change', preview);
    return d;
  }

  const lab = el('label');
  const hintInline = !!f.hint && f.kind !== 'bool' && f.hint.length <= 12;
  if (f.flag) lab.appendChild(el('span', 'fl', f.flag));
  lab.appendChild(el('span', '', f.label));
  if (hintInline) lab.appendChild(el('span', 'hint hint-inline', f.hint));
  lab.appendChild(el('span', f.req ? 'badge-req' : 'badge-opt', f.req ? '必填' : '可选'));
  d.appendChild(lab);

  let input;
  if (f.kind === 'textarea') {
    input = el('textarea');
    input.rows = f.repeat ? 3 : 2;
  } else if (f.kind === 'select') {
    input = el('select');
    (f.options || []).forEach(o => {
      const op = el('option', '', o === '' ? '—' : o);
      op.value = o;
      input.appendChild(op);
    });
  } else if (f.kind === 'combo') {
    input = el('input');
    const dl = el('datalist');
    dl.id = 'dl_' + tool.id + '_' + i;
    (S.wordlists || []).forEach(w => { const o = el('option'); o.value = w.path; o.label = w.label; dl.appendChild(o); });
    d.appendChild(dl);
    input.setAttribute('list', dl.id);
  } else {
    input = el('input');
    input.type = 'text';
    input.autocomplete = 'off';
    input.spellcheck = false;
  }
  input.placeholder = String(f.ph || '').replaceAll('{{TARGET}}', 'http://target:8080').replaceAll('{{ROOT}}', '仓库根目录');
  input.value = f.default || '';
  input.dataset.idx = i;
  input.addEventListener('input', (e) => {
    if (e.isTrusted) input.dataset.auto = '0';
    preview();
  });
  input.addEventListener('change', preview);
  d.appendChild(input);
  if (f.hint && !hintInline) d.appendChild(el('span', 'hint', f.hint));
  return d;
}

function values() {
  const t = S.tools.find(x => x.id === S.sel);
  const out = [];
  if (!t) return out;
  for (let i = 0; i < t.fields.length; i++) {
    const e = $('formWrap').querySelector('[data-idx="' + i + '"]');
    if (!e) { out.push(''); continue; }
    if (e.type === 'checkbox') out.push(e.checked ? '1' : '');
    else out.push(e.value);
  }
  return out;
}

/* 与后端 build() 等价的本地预览 */
function targetsList() {
  return [...new Set((S.target || '').split(/[\n,]+/).map(s => s.trim()).filter(Boolean))];
}
function subst(s) {
  const tg = targetsList()[0];          // 多目标时预览只看第一个
  const out = String(s).replaceAll('{{ROOT}}', S.root);
  if (!tg) return out;
  return out.replaceAll('{{TARGET}}', tg);
}
function quote(a) { return /[^\w@%+=:,./\u4e00-\u9fa5-]/.test(a) ? "'" + a.replaceAll("'", "'\\''") + "'" : a; }
/* 注意：preview() 是后端 build() 的本地镜像，改拼装逻辑时两处要同步改 */
function preview() {
  const t = S.tools.find(x => x.id === S.sel);
  if (!t || t.view === 'iframe') return;
  const vals = values();
  const first = targetsList()[0] || '';
  // tgt 字段在多目标时是空的，本地预览按第一个目标补齐，和后端 tgt_value 一致
  t.fields.forEach((f, i) => {
    if (!f.tgt || !first || (vals[i] || '').trim()) return;
    const ph = f.ph || '{{TARGET}}';
    if (ph.includes('{{TARGET}}')) vals[i] = ph.replaceAll('{{TARGET}}', first);
    else {
      try { vals[i] = new URL(first.includes('//') ? first : '//' + first).hostname; }
      catch { vals[i] = first; }
    }
  });
  const args = [];
  t.fields.forEach((f, i) => {
    const raw = vals[i] ?? '';
    if (f.kind === 'bool') { if (raw === '1' && f.flag) args.push(f.flag); return; }
    const v = subst(raw).replace(/\n$/, '');
    if (!v.trim()) return;
    if (f.repeat) {
      v.split('\n').map(x => x.trim()).filter(Boolean).forEach(x => { f.flag ? args.push(f.flag, x) : args.push(x); });
      return;
    }
    f.flag ? args.push(f.flag, v) : args.push(v);
  });
  const extra = ($('extra') && $('extra').value || '').trim();
  if (extra) args.push(...splitArgs(subst(extra)));

  const wd = S.worddir;
  const fix = (a) => (wd && a.startsWith('wordlists/')) ? wd + '/' + a.slice('wordlists/'.length) : a;
  const cmdTokens = (t.cmd || []).map(subst);
  let cmd;
  if (t.mode === 'shell') cmd = cmdTokens.concat([args.map(fix).join(' ')]).map(quote).join(' ');
  else cmd = cmdTokens.concat(args.map(fix)).map(quote).join(' ');
  $('cmdline').textContent = cmd;
  $('cmdline').dataset.cmd = cmd;
}
function splitArgs(s) {
  const out = []; const re = /"([^"]*)"|'([^']*)'|(\S+)/g; let m;
  while ((m = re.exec(s))) out.push(m[1] ?? m[2] ?? m[3]);
  return out;
}

/* ───────────── 运行（多任务标签，各自独立轮询/缓冲） ───────────── */
const OUT_KEEP = 4000;   // 每个任务在页面里最多保留多少行（超出只丢渲染，不影响磁盘日志）
const MAX_TABS = 12;     // 标签软上限：超出先关最旧的已结束标签；全在跑就暂超，不强杀
const view = { id: null, rendered: 0, dropped: 0 };   // <pre> 当前渲染的是哪个 run、已渲染几行

const activeRun = () => S.runs.get(S.active) || null;
const isChef = () => { const t = S.tools.find(x => x.id === S.sel); return !!t && t.view === 'iframe'; };

async function run() {
  const t = S.tools.find(x => x.id === S.sel);
  if (!t || t.view === 'iframe') return;
  if ($('runBtn').disabled) return;
  const tgs = targetsList();
  const targets = tgs.length ? tgs : [''];   // 没填目标也允许空跑一次
  const cwd = $('cwd').value.trim();
  const extra = $('extra') ? $('extra').value : '';
  const vals = values();                       // tgt 字段在多目标时为空，由后端按每个目标填
  if (S.prefs.rememberCwd) {
    if (S.prefs.lastCwd !== cwd) { S.prefs.lastCwd = cwd; savePrefs(); }
  }
  $('runBtn').disabled = true;
  let started = 0;
  for (const tg of targets) {
    try {
      const resp = await api('/api/run', { method: 'POST', body: JSON.stringify({ tool: S.sel, values: vals, extra, target: tg, cwd }) });
      const r = { id: resp.id, toolId: t.id, icon: t.icon || '🧰', name: t.name, cmdline: resp.cmdline,
                  target: tg || '', lines: [], dropped: 0, next: 0, idle: 0, status: 'running', rc: null, elapsed: 0, replay: false };
      addTab(r);
      poll(r);
      started++;
    } catch (e) {
      const msg = (tg ? tg + '：' : '') + e.message;
      $('stat').textContent = '✗ ' + msg;
      $('stat').className = 'stat stat-err';
      toast('启动失败：' + msg, 'error');
    }
  }
  $('runBtn').disabled = false;
  if (started > 1) {
    $('stat').textContent = `已启动 ${started} 个任务`;
    $('stat').className = 'stat';
    toast(`已启动 ${started} 个任务`, 'info', 2000);
  }
}

function addTab(r) {
  S.runs.set(r.id, r);
  if (S.runs.size > MAX_TABS) {
    for (const [id, old] of S.runs) {
      if (old.status !== 'running') { S.runs.delete(id); break; }
    }
  }
  activate(r.id);
}

function activate(id) {
  const r = S.runs.get(id);
  if (!r) return;
  S.active = id;
  $('cmdline').textContent = r.cmdline;
  $('cmdline').dataset.cmd = r.cmdline;
  S.userScrolledUp = false;
  updateJumpBtn();
  renderOut(r);
  syncRunbar(r);
  renderTabs();
  scrollActiveTab();
}
function scrollActiveTab() {
  const at = $('tabs').querySelector('.tab.active');
  if (at && at.scrollIntoView) at.scrollIntoView({ block: 'nearest', inline: 'nearest' });
}

const elapsedText = (r) => (r.status === 'running' || (r.elapsed || 0) > 0) ? `${Number(r.elapsed || 0).toFixed(1)} 秒` : '';
function tabIconHtml(r) {
  const t = S.tools.find(x => x.id === r.toolId);
  return svg(toolIconName(t || { category: undefined, id: r.toolId }));
}
function renderTabs() {
  const bar = $('tabs');
  bar.innerHTML = '';
  const hide = S.runs.size === 0 || isChef();
  bar.classList.toggle('hidden', hide);
  if (hide) { updatePill(); return; }
  for (const r of S.runs.values()) {
    const tab = el('div', 'tab' + (r.id === S.active ? ' active' : ''));
    tab.dataset.run = r.id;
    tab.title = r.cmdline || r.name;
    tab.appendChild(el('span', 'tdot ' + r.status));
    const ic = el('span', 'ticon');
    ic.innerHTML = tabIconHtml(r);
    tab.appendChild(ic);
    tab.appendChild(el('span', 'tname', r.name));
    tab.appendChild(el('span', 'tid', '#' + r.id.slice(0, 4)));
    tab.appendChild(el('span', 'tstate', statusLabel(r.status)));
    const metaText = elapsedText(r);
    const meta = el('span', 'tmeta' + (metaText ? '' : ' hidden'), metaText);
    tab.appendChild(meta);
    const x = el('button', 'tx');
    x.type = 'button';
    x.innerHTML = svg('x');
    x.dataset.tip = r.status === 'running' ? '停止并关闭' : '关闭';
    x.setAttribute('aria-label', r.status === 'running' ? '停止并关闭' : '关闭');
    x.onclick = (e) => { e.stopPropagation(); closeTab(r.id); };
    tab.appendChild(x);
    tab.onclick = () => activate(r.id);
    bar.appendChild(tab);
  }
  updatePill();
}
function updateTabElapsed(r) {
  const bar = $('tabs');
  if (!bar) return;
  for (const tab of bar.children) {
    if (tab.dataset && tab.dataset.run === r.id) {
      const m = tab.querySelector('.tmeta');
      if (m) {
        const txt = elapsedText(r);
        m.textContent = txt;
        m.classList.toggle('hidden', !txt);
      }
      const d = tab.querySelector('.tdot');
      if (d) d.className = 'tdot ' + r.status;
      const st = tab.querySelector('.tstate');
      if (st) st.textContent = statusLabel(r.status);
      return;
    }
  }
}

function closeTab(id) {
  const r = S.runs.get(id);
  if (!r) return;
  if (r.status === 'running') {
    api('/api/stop', { method: 'POST', body: JSON.stringify({ id }) }).catch(() => {});
  }
  S.runs.delete(id);   // poll 循环发现标签没了会自行退出
  if (S.active === id) {
    const last = [...S.runs.keys()].pop();
    if (last) activate(last);
    else {
      S.active = null;
      $('out').textContent = '';
      $('stat').textContent = '';
      $('stat').className = 'stat muted';
      $('termEnd').classList.add('hidden');
      $('stopBtn').disabled = true;
      $('lines').textContent = '';
      $('findCount').textContent = S.find ? '无输出' : '';
      view.id = null; view.rendered = 0; view.dropped = 0;
      S.userScrolledUp = false;
      updateJumpBtn();
      preview();
    }
  }
  renderTabs();
}

async function poll(r) {
  if (!S.runs.has(r.id)) return;
  try {
    const p = await api('/api/poll?id=' + encodeURIComponent(r.id) + '&from=' + r.next);
    if (!S.runs.has(r.id)) return;
    r.next = p.next;
    pushLines(r, p.lines);
    // 长时间没新输出就退避（sqlmap/nuclei 会静默很久），有输出立刻恢复快轮询
    r.idle = p.lines.length ? 0 : r.idle + 1;
    r.status = p.status; r.rc = p.rc; r.elapsed = p.elapsed;
    updateTabElapsed(r);
    if (p.status === 'running') {
      if (r.id === S.active) { $('stat').textContent = `${statusLabel(p.status)} · ${p.elapsed} 秒`; $('stat').className = 'stat'; }
      setTimeout(() => poll(r), r.idle > 8 ? 1200 : 280);
      return;
    }
    finish(r);
  } catch (e) {
    if (!S.runs.has(r.id)) return;
    pushLines(r, ['✗ 轮询失败: ' + e.message]);
    r.status = 'error';
    if (r.id === S.active) { $('stat').textContent = '✗ ' + e.message; $('stat').className = 'stat stat-err'; }
    finish(r);
    toast('轮询失败：' + e.message, 'error');
  }
}

function finish(r) {
  renderTabs();
  if (r.id === S.active) syncRunbar(r);
}

function syncRunbar(r) {
  $('stopBtn').disabled = !(r && r.status === 'running');
  $('stat').textContent = r ? `${statusLabel(r.status)}${r.rc != null ? ' · 退出码 ' + r.rc : ''} · ${r.elapsed} 秒` : '';
  const cls = ['stat'];
  if (r && r.status === 'done') cls.push('stat-ok');
  else if (r && ['failed', 'error', 'killed'].includes(r.status)) cls.push('stat-err');
  $('stat').className = cls.join(' ');
  $('termEnd').classList.toggle('hidden', !(r && r.status !== 'running'));
}

function updatePill() {
  const n = [...S.runs.values()].filter(r => r.status === 'running').length;
  $('running').textContent = `${n} 个任务运行中`;
  $('running').classList.toggle('hidden', n === 0);
  $('stopAllBtn').disabled = n === 0;
}

function pushLines(r, arr) {
  if (!arr || !arr.length) return;
  const before = r.dropped;
  for (const l of arr) r.lines.push(l);
  if (r.lines.length > OUT_KEEP) {
    r.dropped += r.lines.length - OUT_KEEP;
    r.lines = r.lines.slice(-OUT_KEEP);
  }
  if (r.id !== S.active) return;
  if (r.dropped !== before) renderOut(r);   // 开头被裁剪，整段重画（note 也变了）
  else appendOut(r);
}

function outText(r) {
  return (r.dropped ? `… 前面 ${r.dropped} 行未显示（完整日志见导出文件）…\n` : '') + r.lines.join('\n');
}
function updateLines(r) {
  const n = r ? r.dropped + r.lines.length : 0;
  $('lines').textContent = n ? `${n} 行${r.dropped ? '（+' + r.dropped + ' 未显示）' : ''}` : '';
}
async function clearOut() {
  const r = activeRun();
  if (!r) return;
  if (!r.lines.length && !r.dropped) return;
  const ok = await confirmAction('清空当前输出？', '只清空当前标签页在界面中的显示缓冲；磁盘日志与已导出的文件不受影响，可重新回放或导出。', '清空', true);
  if (!ok) return;
  r.lines = []; r.dropped = 0;
  renderOut(r);
  toast('已清空当前输出', 'info', 1800);
}

function highlightTermLine(line, find) {
  const escaped = escapeHtml(line);
  if (!find) return escaped;
  const re = new RegExp(escapeRegExp(escapeHtml(find)), 'gi');
  return escaped.replace(re, m => '<mark>' + m + '</mark>');
}

/* 轻量柔和语法着色：HTTP 状态/响应头/JSON 字符串与数字；DOM 文本节点构造，安全 */
function appendTermSyntax(txt, line) {
  let m = line.match(/^(HTTP\/\d(?:\.\d)?)(\s+)(\d{3}.*)$/);
  if (m) {
    const proto = document.createElement('span');
    proto.className = 't-muted';
    proto.textContent = m[1];
    const code = document.createElement('span');
    code.className = m[3].startsWith('2') ? 't-green' : (m[3].startsWith('3') ? 't-accent' : 't-rose');
    code.textContent = m[3];
    txt.appendChild(proto);
    txt.appendChild(document.createTextNode(m[2]));
    txt.appendChild(code);
    return;
  }
  m = line.match(/^([A-Za-z][A-Za-z0-9-]*)(:)(\s*)(.*)$/);
  if (m && !line.trimStart().startsWith('"')) {
    const name = document.createElement('span');
    name.className = 't-muted';
    name.textContent = m[1] + m[2];
    txt.appendChild(name);
    if (m[3]) txt.appendChild(document.createTextNode(m[3]));
    txt.appendChild(document.createTextNode(m[4]));
    return;
  }
  const re = /"(?:\\.|[^"\\])*"|\b-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?\b|\b(?:true|false|null)\b/g;
  let last = 0, matched = false;
  while ((m = re.exec(line))) {
    matched = true;
    if (m.index > last) txt.appendChild(document.createTextNode(line.slice(last, m.index)));
    const sp = document.createElement('span');
    const tok = m[0];
    if (tok.startsWith('"')) {
      sp.className = /^\s*:/.test(line.slice(re.lastIndex)) ? 't-key' : 't-rose';
    } else {
      sp.className = 't-accent';
    }
    sp.textContent = tok;
    txt.appendChild(sp);
    last = re.lastIndex;
  }
  if (!matched) { txt.textContent = line; return; }
  if (last < line.length) txt.appendChild(document.createTextNode(line.slice(last)));
}

/* 每个逻辑行一个 .term-line：行号独立于 #out 文本，复制/导出仍走 r.lines，不受行号影响 */
function buildTermRow(line, num, find) {
  const row = document.createElement('div');
  row.className = 'term-line';
  const no = document.createElement('span');
  no.className = 'no';
  no.setAttribute('aria-hidden', 'true');
  if (num != null) no.textContent = String(num).padStart(2, '0');
  row.appendChild(no);
  const txt = document.createElement('span');
  txt.className = 'txt';
  const display = num == null ? line : line.replace(/^\n+/, '');
  if (num != null && display !== line) row.classList.add('term-sep');
  if (num == null) {
    row.classList.add('out-note-line');
    txt.classList.add('out-note');
  } else if (display.startsWith('✗')) {
    txt.classList.add('ln-err');
  } else if (display.startsWith('✓')) {
    txt.classList.add('ln-ok');
  }
  if (find) txt.innerHTML = highlightTermLine(display, find);
  else if (num == null || txt.classList.contains('ln-err') || txt.classList.contains('ln-ok')) txt.textContent = display;
  else appendTermSyntax(txt, display);
  row.appendChild(txt);
  return row;
}

function renderOut(r) {
  const pre = $('out');
  const note = r.dropped ? `… 前面 ${r.dropped} 行未显示（完整日志见导出文件）…` : '';
  const frag = document.createDocumentFragment();
  if (note) frag.appendChild(buildTermRow(note, null, S.find));
  r.lines.forEach((line, i) => frag.appendChild(buildTermRow(line, r.dropped + i + 1, S.find)));
  pre.replaceChildren(frag);
  if (S.find) applyFindHighlight();
  else $('findCount').textContent = '';
  view.id = r.id; view.rendered = r.lines.length; view.dropped = r.dropped;
  updateLines(r);
  maybeScroll();
}

/* 只在尾部追加新行，不重写整段，避免大输出下每 280ms 全量重绘导致卡顿 */
function appendOut(r) {
  if (S.find || view.id !== r.id) return renderOut(r);   // 查找中/切换过标签，退回全量
  const pre = $('out');
  const fresh = r.lines.slice(view.rendered);
  if (!fresh.length) return;
  const frag = document.createDocumentFragment();
  fresh.forEach((line, i) => frag.appendChild(buildTermRow(line, r.dropped + view.rendered + i + 1, '')));
  pre.appendChild(frag);
  view.rendered = r.lines.length;
  updateLines(r);
  maybeScroll();
}

function maybeScroll(force) {
  const follow = $('follow');
  if (!follow || !follow.checked) return;
  if (!force && S.userScrolledUp) return;
  const w = $('outwrap');
  w.scrollTop = w.scrollHeight;
}
function updateJumpBtn() {
  const b = $('jumpBottom');
  if (b) b.classList.toggle('hidden', !S.userScrolledUp);
}

function applyFindHighlight() {
  const marks = $('out').querySelectorAll('mark');
  const n = marks.length;
  $('findCount').textContent = S.find ? (n ? `${n} 个匹配` : '无匹配') : '';
  if (!n) return;
  if (S.findIdx < 0 || S.findIdx >= n) S.findIdx = 0;
  marks.forEach((m, i) => m.classList.toggle('cur', i === S.findIdx));
}

function gotoMatch(delta) {
  const marks = $('out').querySelectorAll('mark');
  if (!marks.length) return;
  S.findIdx = (S.findIdx + delta + marks.length) % marks.length;
  marks.forEach((m, i) => m.classList.toggle('cur', i === S.findIdx));
  marks[S.findIdx].scrollIntoView({ block: 'center' });
}
function openFind() {
  if (isChef()) return;
  S.findOpen = true;
  $('findbar').classList.remove('hidden');
  $('findToggle').classList.add('is-on');
  $('find').focus();
  $('find').select();
}
function clearFindOnly() {
  S.find = '';
  S.findIdx = 0;
  $('find').value = '';
  const r = activeRun();
  if (r) renderOut(r);
  else $('findCount').textContent = '';
  $('find').focus();
}
function closeFind() {
  S.findOpen = false;
  $('findbar').classList.add('hidden');
  $('findToggle').classList.remove('is-on');
  clearFindOnly();
  $('find').blur();
}

async function stop() {
  const r = activeRun();
  if (!r || r.status !== 'running') return;
  try { await api('/api/stop', { method: 'POST', body: JSON.stringify({ id: r.id }) }); }
  catch (e) { pushLines(r, ['✗ ' + e.message]); toast('停止失败：' + e.message, 'error'); }
}

async function stopAll() {
  const n = [...S.runs.values()].filter(r => r.status === 'running').length;
  if (!n) return;
  const ok = await confirmAction('停止全部任务？', `将终止 ${n} 个正在运行的任务；已产生的输出与磁盘日志会保留。`, '全部停止', true);
  if (!ok) return;
  try {
    const resp = await api('/api/stop_all', { method: 'POST', body: JSON.stringify({}) });
    $('stat').textContent = `已停止 ${resp.stopped} 个任务`;
    $('stat').className = 'stat stat-ok';
    toast(`已停止 ${resp.stopped} 个任务`, 'success', 2400);
  } catch (e) {
    $('stat').textContent = '✗ ' + e.message;
    $('stat').className = 'stat stat-err';
    toast('停止全部失败：' + e.message, 'error');
  }
}

async function exportLog() {
  const r = activeRun();
  if (!r) {
    $('stat').textContent = '✗ 先跑一次再导出';
    $('stat').className = 'stat stat-err';
    toast('先跑一次再导出', 'warning', 2000);
    return;
  }
  try {
    const resp = await api('/api/export', { method: 'POST', body: JSON.stringify({ id: r.id }) });
    pushLines(r, ['✓ 已保存: ' + resp.path]);
    toast('已导出：' + resp.path, 'success', 4000);
  } catch (e) {
    pushLines(r, ['✗ ' + e.message]);
    toast('导出失败：' + e.message, 'error');
  }
}

function fallbackCopy(text) {
  const ta = document.createElement('textarea');
  ta.value = text;
  ta.setAttribute('readonly', '');
  ta.style.position = 'fixed';
  ta.style.left = '-9999px';
  ta.style.top = '0';
  document.body.appendChild(ta);
  ta.select();
  let ok = false;
  try { ok = document.execCommand('copy'); } catch (e) { ok = false; }
  ta.remove();
  return ok;
}
async function copy(text) {
  if (!text) return;
  let ok = false;
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(text);
      ok = true;
    }
  } catch (e) { ok = false; }
  if (!ok) ok = fallbackCopy(text);
  if (!ok) { toast('复制失败（浏览器未授予剪贴板权限）', 'error'); return; }
  const s = $('stat');
  const old = s.textContent;
  const oldCls = s.className;
  s.textContent = '已复制到剪贴板';
  setTimeout(() => {
    if (s.textContent === '已复制到剪贴板') { s.textContent = old; s.className = oldCls; }
  }, 1200);
  toast('已复制到剪贴板', 'success', 1600);
}

/* ───────────── 历史 ───────────── */
const HIST_PAGE = 50;

function updateHistBadges() {
  const n = S.hist.length;
  const badge = $('histBadge');
  if (badge) badge.textContent = String(n);
  const hc = $('histCount');
  if (hc) hc.textContent = String(n);
  const setHist = $('setHistCount');
  if (setHist) setHist.textContent = String(n);
}
function openHistory() {
  $('historyOverlay').classList.remove('hidden');
  $('history').classList.remove('hidden');
  updateHistBadges();
  if (S.histBusy) return;
  S.histBusy = true;
  // 抽屉只在启动时拿过一次历史，跑完新任务后要重新拉，否则看不到本次记录
  api('/api/state').then(st => {
    S.hist = st.history || [];
    S.app = st.app || S.app;
    S.histShow = 0;
    renderHist();
    updateHistBadges();
    if (!$('settingsModal').classList.contains('hidden')) { updateAbout(); syncSettingsUI(); }
  }).catch(e => {
    toast('刷新历史失败：' + e.message, 'error');
  }).finally(() => { S.histBusy = false; });
}
function closeHistory() {
  $('history').classList.add('hidden');
  $('historyOverlay').classList.add('hidden');
}
function toggleHistory() {
  if ($('history').classList.contains('hidden')) openHistory();
  else closeHistory();
}
function renderHist() {
  const list = $('histList');
  list.innerHTML = '';
  updateHistBadges();
  const q = ($('histSearch').value || '').trim().toLowerCase();
  const all = [...S.hist].reverse();
  const items = all.filter(h =>
    !q || ((h.title || '') + ' ' + (h.tool_id || '') + ' ' + (h.cmdline || '') + ' ' + (h.cwd || '')).toLowerCase().includes(q));
  if (!items.length) {
    const empty = el('div', 'empty-state');
    empty.innerHTML = svg('history');
    empty.appendChild(el('div', '', q ? '没有匹配的历史记录' : '还没有历史记录'));
    if (q) empty.appendChild(el('div', '', '试试更短的关键字，或清空搜索'));
    list.appendChild(empty);
    return;
  }
  const shown = items.slice(0, S.histShow || HIST_PAGE);
  shown.forEach(h => {
    const t = S.tools.find(x => x.id === h.tool_id) || {};
    const row = el('div', 'hrow');
    const top = el('div', 'hrow-top');
    const ic = el('span', 'hicon');
    ic.innerHTML = svg(toolIconName(t));
    top.appendChild(ic);
    top.appendChild(el('span', 'hname', h.title || h.tool_id || '任务'));
    const st = el('span', 'status-badge ' + (h.status || ''), (h.rc != null ? '退出码 ' + h.rc + ' · ' : '') + statusLabel(h.status));
    top.appendChild(st);
    const ts = h.started ? new Date(h.started * 1000).toLocaleString('zh-CN', { hour12: false }) : '—';
    top.appendChild(el('span', 'htime', ts));
    row.appendChild(top);
    row.appendChild(el('div', 'hcmd', h.cmdline || '（无命令行）'));
    const meta = el('div', 'hmeta');
    const targetM = (h.cmdline || '').match(/https?:\/\/[^\s'"]+/);
    if (targetM) meta.appendChild(el('span', 'hmeta-item', '目标 ' + targetM[0]));
    if (h.elapsed != null) meta.appendChild(el('span', 'hmeta-item', '耗时 ' + Number(h.elapsed).toFixed(1) + ' 秒'));
    if (h.lines != null) meta.appendChild(el('span', 'hmeta-item', h.lines + ' 行'));
    if (h.cwd) meta.appendChild(el('span', 'hmeta-item', h.cwd));
    row.appendChild(meta);
    row.onclick = () => openReplay(h);
    list.appendChild(row);
  });
  if (items.length > shown.length) {
    const more = el('button', 'btn sm', `加载更多（${shown.length}/${items.length}）`);
    more.type = 'button';
    more.onclick = () => { S.histShow = shown.length + HIST_PAGE; renderHist(); };
    list.appendChild(more);
  }
}

/* 回放也开成标签：不冲掉正在跑的实时视图；同一 id 已有标签就直接切过去 */
async function openReplay(h) {
  if (S.runs.has(h.id)) {
    activate(h.id);
    closeHistory();
    return;
  }
  try {
    const p = await api('/api/replay?id=' + encodeURIComponent(h.id));
    let lines = p.lines || [], dropped = 0;
    if (lines.length > OUT_KEEP) { dropped = lines.length - OUT_KEEP; lines = lines.slice(-OUT_KEEP); }
    const t = S.tools.find(x => x.id === h.tool_id) || {};
    addTab({ id: h.id, toolId: h.tool_id, icon: t.icon || '🕘', name: h.title || t.name || h.tool_id,
             cmdline: h.cmdline || '', target: '', lines, dropped, next: p.next, idle: 0,
             status: 'done', rc: h.rc ?? null, elapsed: h.elapsed || 0, replay: true });
    if (isChef()) {
      const tt = S.tools.find(x => x.id === h.tool_id && x.view !== 'iframe') || S.tools.find(x => x.view !== 'iframe');
      if (tt) selectTool(tt.id, { user: false });
      activate(h.id);
    }
    closeHistory();
  } catch (e) {
    $('stat').textContent = '✗ ' + e.message;
    $('stat').className = 'stat stat-err';
    toast('回放失败：' + e.message, 'error');
  }
}

/* ───────────── Settings ───────────── */
function updateAbout() {
  if (!S.tools) return;
  const set = (id, v) => { const e = $(id); if (e) e.textContent = v; };
  set('aboutTitle', S.app.title || 'CTF Toolkit');
  set('aboutTools', String(S.tools.length));
  set('aboutCats', String(Object.keys(S.cats).length));
  set('aboutPort', S.app.port != null ? String(S.app.port) : '—');
  const up = (Number(S.app.uptime) || 0) + (performance.now() - (S.bootPerf || performance.now())) / 1000;
  set('aboutUptime', formatUptime(up));
  set('aboutRoot', S.root || '—');
  set('aboutWorkdir', S.cwdDefault || '—');
  set('aboutWordlists', S.worddir || '—');
  set('aboutCwd', S.stateCwd || '—');
  set('aboutHistory', String(S.hist.length));
}
function formatUptime(sec) {
  sec = Math.max(0, Math.floor(sec));
  const h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60), s = sec % 60;
  if (h > 0) return `${h} 小时 ${m} 分 ${s} 秒`;
  if (m > 0) return `${m} 分 ${s} 秒`;
  return `${s} 秒`;
}
function syncSettingsUI() {
  const p = S.prefs;
  const set = (id, v) => { const e = $(id); if (e) e.textContent = v; };
  const val = (id, v) => { const e = $(id); if (e) e.value = v; };
  const chk = (id, v) => { const e = $(id); if (e) e.checked = !!v; };
  val('setDensity', p.density);
  chk('setSidebarCollapsed', p.sidebarCollapsed);
  chk('setReduceMotion', p.reduceMotion);
  val('setTermFontSize', String(p.termFontSize));
  set('setTermFontSizeVal', Number(p.termFontSize).toFixed(1) + 'px');
  val('setTermLineHeight', String(p.termLineHeight));
  set('setTermLineHeightVal', Number(p.termLineHeight).toFixed(2));
  val('setTermFont', p.termFont);
  chk('setFollow', p.follow);
  chk('setWrap', p.wrap);
  chk('setLineNumbers', p.lineNumbers !== false);
  chk('setRememberCwd', p.rememberCwd);
  chk('setRememberTool', p.rememberTool);
  const fs = $('setTermFontSize');
  if (fs) fs.style.setProperty('--pct', Math.max(0, Math.min(100, ((Number(p.termFontSize) - 11) / 7) * 100)).toFixed(1) + '%');
  const lh = $('setTermLineHeight');
  if (lh) lh.style.setProperty('--pct', Math.max(0, Math.min(100, ((Number(p.termLineHeight) - 1.3) / 0.7) * 100)).toFixed(1) + '%');
  set('setFavCount', String(p.favorites.length));
  set('setRecentCount', String(p.recents.length));
  set('setHistCount', String(S.hist.length));
  updateAbout();
}
function showSettingsGroup(group) {
  S.settingsGroup = group;
  $('settingsNav').querySelectorAll('button[data-group]').forEach(b => b.classList.toggle('active', b.dataset.group === group));
  document.querySelectorAll('.settings-panel').forEach(sec => sec.classList.toggle('hidden', sec.dataset.group !== group));
}
function openSettings() {
  syncSettingsUI();
  showSettingsGroup(S.settingsGroup || 'appearance');
  $('settingsOverlay').classList.remove('hidden');
  $('settingsModal').classList.remove('hidden');
}
function closeSettings() {
  $('settingsOverlay').classList.add('hidden');
  $('settingsModal').classList.add('hidden');
}
function bindSettingsControls() {
  $('setDensity').addEventListener('change', e => {
    S.prefs.density = e.target.value === 'comfortable' ? 'comfortable' : 'compact';
    applyPrefs(); savePrefs();
  });
  $('setSidebarCollapsed').addEventListener('change', e => {
    S.prefs.sidebarCollapsed = !!e.target.checked;
    if (window.innerWidth < 1100) S.smallOverride = S.prefs.sidebarCollapsed;
    else S.smallOverride = null;
    savePrefs(); applySidebar();
  });
  $('setReduceMotion').addEventListener('change', e => {
    S.prefs.reduceMotion = !!e.target.checked;
    applyPrefs(); savePrefs();
  });
  $('setTermFontSize').addEventListener('input', e => {
    S.prefs.termFontSize = Math.max(11, Math.min(18, parseFloat(e.target.value) || 12));
    applyPrefs(); savePrefs();
    $('setTermFontSizeVal').textContent = Number(S.prefs.termFontSize).toFixed(1) + 'px';
    e.target.style.setProperty('--pct', Math.max(0, Math.min(100, ((S.prefs.termFontSize - 11) / 7) * 100)).toFixed(1) + '%');
  });
  $('setTermLineHeight').addEventListener('input', e => {
    S.prefs.termLineHeight = Math.max(1.3, Math.min(2, parseFloat(e.target.value) || 1.78));
    applyPrefs(); savePrefs();
    $('setTermLineHeightVal').textContent = Number(S.prefs.termLineHeight).toFixed(2);
    e.target.style.setProperty('--pct', Math.max(0, Math.min(100, ((S.prefs.termLineHeight - 1.3) / 0.7) * 100)).toFixed(1) + '%');
  });
  $('setTermFont').addEventListener('change', e => {
    S.prefs.termFont = e.target.value === 'system' ? 'system' : 'jetbrains';
    applyPrefs(); savePrefs();
  });
  $('setFollow').addEventListener('change', e => {
    S.prefs.follow = !!e.target.checked;
    applyPrefs(); savePrefs();
    if (S.prefs.follow) { S.userScrolledUp = false; updateJumpBtn(); maybeScroll(true); }
  });
  $('setWrap').addEventListener('change', e => {
    S.prefs.wrap = !!e.target.checked;
    applyPrefs(); savePrefs();
    $('outwrap').scrollLeft = 0;
  });
  $('setLineNumbers').addEventListener('change', e => {
    S.prefs.lineNumbers = !!e.target.checked;
    applyPrefs(); savePrefs();
  });
  $('setRememberCwd').addEventListener('change', e => {
    S.prefs.rememberCwd = !!e.target.checked;
    if (S.prefs.rememberCwd) {
      const c = $('cwd').value.trim();
      if (c) S.prefs.lastCwd = c;
    }
    savePrefs();
  });
  $('setRememberTool').addEventListener('change', e => {
    S.prefs.rememberTool = !!e.target.checked;
    if (S.prefs.rememberTool && S.sel) S.prefs.lastTool = S.sel;
    savePrefs();
  });
  $('clearFavs').addEventListener('click', () => {
    if (!S.prefs.favorites.length) { toast('没有被收藏的工具', 'info', 1600); return; }
    S.prefs.favorites = [];
    savePrefs(); syncSettingsUI(); renderNav(); updateFavBtn();
    toast('已清除收藏', 'success', 1800);
  });
  $('clearRecents').addEventListener('click', () => {
    if (!S.prefs.recents.length) { toast('没有最近使用记录', 'info', 1600); return; }
    S.prefs.recents = [];
    savePrefs(); syncSettingsUI(); renderNav();
    toast('已清除最近使用记录', 'success', 1800);
  });
  $('resetPrefs').addEventListener('click', async () => {
    const ok = await confirmAction('重置本地偏好？', '将恢复外观、终端、记忆与侧栏/分类折叠状态为默认值；收藏与最近使用也会清空。后端历史与磁盘日志不受影响。', '重置', true);
    if (!ok) return;
    S.prefs = cloneDefaults();
    savePrefs();
    S.smallOverride = null;
    applyPrefs();
    applySidebar();
    syncSettingsUI();
    updateFavBtn();
    if (S.runs.size === 0) preview();
    toast('已重置本地偏好', 'success', 2000);
  });
}

/* ───────────── Fatal error ───────────── */
function renderFatal(e) {
  const wrap = el('div', 'fatal-screen');
  const card = el('div', 'fatal-card');
  const ic = el('div', 'fatal-ic');
  ic.innerHTML = svg('alert');
  card.appendChild(ic);
  card.appendChild(el('h1', '', '无法连接 CTF Toolkit 后端'));
  card.appendChild(el('p', '', (e && e.message) || String(e)));
  card.appendChild(el('p', 'fatal-sub', '请确认本地服务仍在本机回环地址运行，然后重试。'));
  const btn = el('button', 'btn primary', '重新加载');
  btn.type = 'button';
  btn.onclick = () => location.reload();
  card.appendChild(btn);
  wrap.appendChild(card);
  document.body.replaceChildren(wrap);
}

init().catch(renderFatal);
