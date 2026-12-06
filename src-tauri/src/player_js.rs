/// Initialization script injected into the player WebView so links that attempt
/// to open in a new tab/window (`target="_blank"` or `window.open`) navigate in
/// the same overlay player window instead of spawning unmanaged windows.
pub const PLAYER_INIT_SCRIPT: &str = r##"
(function() {
  if (window.__GVP_INIT__) return;
  window.__GVP_INIT__ = true;

  const originalOpen = window.open;
  window.open = function(url) {
    if (url && typeof url === 'string') {
      try {
        window.location.href = new URL(url, window.location.href).href;
        return window;
      } catch (_) {}
    }
    return originalOpen ? originalOpen.apply(window, arguments) : null;
  };

  document.addEventListener('click', function(e) {
    if (Date.now() < (window.__GVP_SUPPRESS_CLICK_UNTIL__ || 0)) {
      e.preventDefault();
      e.stopImmediatePropagation();
      return;
    }
    const anchor = e.target && e.target.closest ? e.target.closest('a[href]') : null;
    if (!anchor) return;
    const target = anchor.getAttribute('target');
    if (target && target.toLowerCase() === '_blank') {
      const href = anchor.getAttribute('href');
      if (href && !href.startsWith('javascript:')) {
        e.preventDefault();
        window.location.href = anchor.href;
      }
    }
  }, true);

  let dragStart = null;
  const isDragExcluded = (target) => {
    if (!target || !target.closest) return false;
    return !!target.closest(
      'input, textarea, select, option, [contenteditable="true"], .bpx-player-progress, .bpx-player-ctrl-volume, .bpx-player-ctrl-time-seek, .bpx-player-dm-input, .bpx-player-sending-bar, .live-player-control-bar'
    );
  };

  const triggerNativeDrag = () => {
    try {
      if (window.chrome && window.chrome.webview) {
        window.chrome.webview.postMessage('__GVP_START_DRAG__');
      }
    } catch (_) {}
  };

  window.__gvpSetBorderlessDrag = function(enabled) {
    window.__GVP_DRAG_ENABLED__ = !!enabled;
    let bar = document.getElementById('__gvp_drag_bar__');
    if (enabled) {
      if (!bar && (document.body || document.documentElement)) {
        bar = document.createElement('div');
        bar.id = '__gvp_drag_bar__';
        bar.textContent = '⋮⋮ 拖动窗口';
        Object.assign(bar.style, {
          position: 'fixed',
          top: (window.__GVP_BORDERLESS_STYLE__ && window.__GVP_BORDERLESS_STYLE__.feather > 0
            ? Math.max(6, Math.min(28, Math.round(window.__GVP_BORDERLESS_STYLE__.feather * 0.45)))
            : 6) + 'px',
          left: '50%',
          transform: 'translateX(-50%)',
          zIndex: '2147483646',
          padding: '3px 12px',
          borderRadius: '999px',
          background: 'rgba(28, 28, 32, 0.78)',
          backdropFilter: 'blur(14px)',
          border: '1px solid rgba(255, 255, 255, 0.22)',
          color: 'rgba(255, 255, 255, 0.9)',
          fontSize: '11px',
          fontWeight: '600',
          fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif',
          cursor: 'grab',
          userSelect: 'none',
          opacity: '0.28',
          transition: 'opacity 0.18s ease, background 0.18s ease',
          boxShadow: '0 4px 14px rgba(0, 0, 0, 0.35)',
        });
        bar.addEventListener('mouseenter', () => {
          bar.style.opacity = '0.96';
          bar.style.background = 'rgba(32, 32, 38, 0.92)';
        });
        bar.addEventListener('mouseleave', () => {
          bar.style.opacity = '0.28';
          bar.style.background = 'rgba(28, 28, 32, 0.78)';
        });
        bar.addEventListener('mousedown', (e) => {
          if (e.button === 0 && window.__GVP_DRAG_ENABLED__) {
            e.preventDefault();
            e.stopPropagation();
            triggerNativeDrag();
          }
        });
        (document.body || document.documentElement).appendChild(bar);
      } else if (bar) {
        bar.style.display = 'block';
      }
    } else if (bar) {
      bar.style.display = 'none';
    }
  };

  window.__GVP_BORDERLESS_STYLE__ = { radius: 0, feather: 0, opacity: 1 };

  const syncBorderlessRootCss = (active) => {
    const id = '__gvp_borderless_css__';
    let st = document.getElementById(id);
    if (active) {
      if (!st) {
        st = document.createElement('style');
        st.id = id;
        st.textContent =
          'html { background: transparent !important; background-color: transparent !important; background-image: linear-gradient(transparent, transparent) !important; overflow: hidden !important; width: 100% !important; height: 100% !important; }' +
          'body { position: fixed !important; inset: 0 !important; margin: 0 !important; width: 100% !important; height: 100% !important; min-width: 0 !important; max-width: 100% !important; min-height: 0 !important; max-height: 100% !important; box-sizing: border-box !important; overflow-x: hidden !important; overflow-y: auto !important; transform: translateZ(0) !important; }' +
          'html::-webkit-scrollbar, body::-webkit-scrollbar { width: 0 !important; height: 0 !important; display: none !important; }' +
          'html, body { scrollbar-width: none !important; }';
        (document.head || document.documentElement).appendChild(st);
      }
    } else if (st) {
      st.remove();
    }
  };

  const renderBorderlessStyle = () => {
    const root = document.documentElement;
    const body = document.body;
    if (!root) return;
    const st = window.__GVP_BORDERLESS_STYLE__ || { radius: 0, feather: 0, opacity: 1 };
    const w = window.innerWidth || root.clientWidth || 640;
    const h = window.innerHeight || root.clientHeight || 360;
    const maxDim = Math.floor(Math.min(w, h) / 2);
    const r = Math.max(0, Math.min(Math.round(Number(st.radius) || 0), maxDim));
    const f = Math.max(0, Math.min(Math.round(Number(st.feather) || 0), maxDim));
    const op = Math.max(0, Math.min(1, Number.isFinite(Number(st.opacity)) ? Number(st.opacity) : 1));

    const bar = document.getElementById('__gvp_drag_bar__');
    if (bar) {
      bar.style.top = (f > 0 ? Math.max(6, Math.min(28, Math.round(f * 0.45))) : 6) + 'px';
    }

    if (r === 0 && f === 0) {
      syncBorderlessRootCss(false);
      if (body) {
        if (window.__GVP_SAVED_BODY_BG__ !== undefined) {
          body.style.backgroundColor = window.__GVP_SAVED_BODY_BG__;
          delete window.__GVP_SAVED_BODY_BG__;
        }
        body.style.opacity = '';
        body.style.clipPath = '';
        body.style.webkitClipPath = '';
        body.style.maskImage = '';
        body.style.maskComposite = '';
        body.style.maskSize = '';
        body.style.maskPosition = '';
        body.style.maskRepeat = '';
      }
      return;
    }

    if (!body) return;

    if (window.__GVP_SAVED_BODY_BG__ === undefined) {
      const bodyBg = window.getComputedStyle(body).backgroundColor;
      const htmlBg = window.getComputedStyle(root).backgroundColor;
      window.__GVP_SAVED_BODY_BG__ = body.style.backgroundColor;
      if (
        (!bodyBg || bodyBg === 'rgba(0, 0, 0, 0)' || bodyBg === 'transparent') &&
        htmlBg &&
        htmlBg !== 'rgba(0, 0, 0, 0)' &&
        htmlBg !== 'transparent'
      ) {
        body.style.backgroundColor = htmlBg;
      }
    }

    syncBorderlessRootCss(true);
    body.style.opacity = op < 0.999 ? String(op) : '';

    if (r > 0) {
      const clip = `inset(0px round ${r}px)`;
      body.style.clipPath = clip;
      body.style.webkitClipPath = clip;
    } else {
      body.style.clipPath = '';
      body.style.webkitClipPath = '';
    }

    if (f > 0) {
      const f1 = (f * 0.25).toFixed(1);
      const f2 = (f * 0.5).toFixed(1);
      const f3 = (f * 0.75).toFixed(1);
      const hGrad =
        `linear-gradient(to right, ` +
        `rgba(0,0,0,0) 0px, rgba(0,0,0,0.16) ${f1}px, rgba(0,0,0,0.5) ${f2}px, rgba(0,0,0,0.84) ${f3}px, ` +
        `rgba(0,0,0,1) ${f}px, rgba(0,0,0,1) calc(100% - ${f}px), ` +
        `rgba(0,0,0,0.84) calc(100% - ${f3}px), rgba(0,0,0,0.5) calc(100% - ${f2}px), ` +
        `rgba(0,0,0,0.16) calc(100% - ${f1}px), rgba(0,0,0,0) 100%)`;
      const vGrad =
        `linear-gradient(to bottom, ` +
        `rgba(0,0,0,0) 0px, rgba(0,0,0,0.16) ${f1}px, rgba(0,0,0,0.5) ${f2}px, rgba(0,0,0,0.84) ${f3}px, ` +
        `rgba(0,0,0,1) ${f}px, rgba(0,0,0,1) calc(100% - ${f}px), ` +
        `rgba(0,0,0,0.84) calc(100% - ${f3}px), rgba(0,0,0,0.5) calc(100% - ${f2}px), ` +
        `rgba(0,0,0,0.16) calc(100% - ${f1}px), rgba(0,0,0,0) 100%)`;

      body.style.maskImage = `${hGrad}, ${vGrad}`;
      body.style.maskComposite = 'intersect';
      body.style.maskSize = '100% 100%';
      body.style.maskPosition = '0px 0px';
      body.style.maskRepeat = 'no-repeat';
    } else {
      body.style.maskImage = '';
      body.style.maskComposite = '';
      body.style.maskSize = '';
      body.style.maskPosition = '';
      body.style.maskRepeat = '';
    }
  };

  window.__gvpApplyBorderlessStyle = function(radius, feather, opacity) {
    window.__GVP_BORDERLESS_STYLE__ = {
      radius: Math.max(0, Number(radius) || 0),
      feather: Math.max(0, Number(feather) || 0),
      opacity: opacity === undefined ? 1 : Math.max(0, Math.min(1, Number(opacity))),
    };
    renderBorderlessStyle();
  };

  let borderlessRaf = 0;
  const scheduleBorderlessRender = () => {
    const st = window.__GVP_BORDERLESS_STYLE__;
    if (!st || (st.radius === 0 && st.feather === 0)) return;
    if (borderlessRaf) return;
    borderlessRaf = window.requestAnimationFrame(() => {
      borderlessRaf = 0;
      renderBorderlessStyle();
    });
  };
  window.addEventListener('resize', scheduleBorderlessRender);
  window.addEventListener('scroll', scheduleBorderlessRender, { passive: true });
  if (typeof ResizeObserver === 'function' && document.documentElement) {
    try {
      new ResizeObserver(scheduleBorderlessRender).observe(document.documentElement);
    } catch (_) {}
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', renderBorderlessStyle);
  }

  // Prevent Chromium/WebView2 native HTML5 link/image drag-and-drop in borderless mode
  // so dragging over Bilibili video cards or links moves the window instead of dragging a URL ghost.
  document.addEventListener('dragstart', function(e) {
    if (!window.__GVP_DRAG_ENABLED__) return;
    if (isDragExcluded(e.target)) return;
    e.preventDefault();
  }, true);

  document.addEventListener('mousedown', function(e) {
    if (!window.__GVP_DRAG_ENABLED__ || e.button !== 0) {
      dragStart = null;
      return;
    }
    if (e.altKey) {
      e.preventDefault();
      dragStart = null;
      window.__GVP_SUPPRESS_CLICK_UNTIL__ = Date.now() + 260;
      triggerNativeDrag();
      return;
    }
    if (e.target && e.target.closest && e.target.closest('#__gvp_drag_bar__')) return;
    if (isDragExcluded(e.target)) {
      dragStart = null;
      return;
    }
    dragStart = { x: e.clientX, y: e.clientY };
  }, true);

  document.addEventListener('mousemove', function(e) {
    if (!dragStart || !window.__GVP_DRAG_ENABLED__) return;
    if ((e.buttons & 1) !== 1) {
      dragStart = null;
      return;
    }
    const dx = e.clientX - dragStart.x;
    const dy = e.clientY - dragStart.y;
    if (dx * dx + dy * dy >= 36) {
      dragStart = null;
      window.__GVP_SUPPRESS_CLICK_UNTIL__ = Date.now() + 280;
      triggerNativeDrag();
    }
  }, true);

  document.addEventListener('mouseup', function() {
    dragStart = null;
  }, true);

  // Lightweight event-driven playback & SPA-URL sync (zero layout reflow)
  const pickVideoFast = () => {
    const videos = document.querySelectorAll('video');
    if (!videos.length) return null;
    let best = videos[0];
    let bestScore = -1;
    for (let i = 0; i < videos.length; i++) {
      const v = videos[i];
      const w = v.videoWidth || v.offsetWidth || 0;
      const h = v.videoHeight || v.offsetHeight || 0;
      const score = w * h + (v.readyState > 0 ? 1000000 : 0);
      if (score > bestScore) {
        bestScore = score;
        best = v;
      }
    }
    return best;
  };

  let lastSyncUrl = '';
  let lastSyncKey = '';
  let lastEpisodesSig = '';
  let lastSyncSentAt = 0;

  // Extensible per-site episode adapter registry (Bilibili enabled; other sites can be plugged in here)
  const cleanText = (s) => (s || '').replace(/\s+/g, ' ').trim();

  const scanBilibiliEpisodes = () => {
    const groups = [
      () => Array.from(document.querySelectorAll('.video-pod .video-pod__list .video-pod__item'))
        .filter((el) => !el.parentElement || !el.parentElement.closest('.video-pod__item')),
      () => Array.from(document.querySelectorAll('#multi_page .list-box li, .multi-page-v1 .list-box li')),
      () => Array.from(document.querySelectorAll('.video-sections-v1 .video-episode-card, .base-video-sections-v1 .video-episode-card')),
      () => Array.from(document.querySelectorAll('[class*="ep-list"] [class*="ep-item"], [class*="EpList"] [class*="epItem"], .ep-list-wrapper .ep-item')),
    ];

    let matched = [];
    for (const getter of groups) {
      const list = getter();
      if (list.length > 1) {
        matched = list;
        break;
      }
    }

    if (matched.length <= 1) {
      window.__GVP_LAST_EPISODE_ELEMENTS__ = [];
      return {
        sig: 'bilibili|0|-1',
        payload: { site: 'bilibili', hasEpisodes: false, currentIndex: -1, items: [] },
      };
    }

    const curHref = window.location.href || '';
    const curBvMatch = curHref.match(/\/video\/(BV[0-9A-Za-z]+)/i);
    const curBv = curBvMatch ? curBvMatch[1] : '';
    const curP = new URLSearchParams(window.location.search).get('p');

    const dataKeys = matched.map((el) => el.getAttribute('data-key') || '');
    const distinctBvKeys = new Set(dataKeys.filter((k) => /^BV/i.test(k)));
    const hasUniqueBvPerItem = distinctBvKeys.size > 1;

    let currentIndex = -1;
    const items = matched.map((el, idx) => {
      const durEl = el.querySelector('.stat-item.duration, .duration, .video-episode-card__info-duration');
      let duration = cleanText(durEl ? durEl.textContent : '');
      if (duration && !/^\d{1,2}:\d{2}(?::\d{2})?$/.test(duration)) {
        duration = '';
      }

      const titleEl = el.querySelector('.title-txt, .part, .video-episode-card__info-title, .ep-title, .title, a');
      let title = cleanText(titleEl ? titleEl.textContent : '');
      if (!title) {
        title = cleanText(el.textContent);
        if (duration && title.endsWith(duration)) {
          title = cleanText(title.slice(0, -duration.length));
        }
      }
      if (!title) {
        title = `P${idx + 1}`;
      }

      let isActive =
        el.classList.contains('active') ||
        el.classList.contains('on') ||
        el.classList.contains('cur') ||
        el.classList.contains('video-episode-card__active') ||
        el.getAttribute('aria-current') === 'true' ||
        !!el.querySelector('.simple-base-item.active, .title.active, .part.active');

      if (!isActive) {
        const iconEl = el.querySelector('.active-icon, .playing-gif, img[src*="playing"]');
        if (iconEl && (iconEl.offsetWidth > 0 || iconEl.offsetHeight > 0)) {
          isActive = true;
        }
      }

      if (!isActive && curBv && hasUniqueBvPerItem) {
        const key = dataKeys[idx];
        const anchor = el.tagName === 'A' ? el : el.querySelector('a[href]');
        const href = anchor ? (anchor.getAttribute('href') || '') : '';
        if (key && key === curBv && (!curP || href.includes(`p=${curP}`))) {
          isActive = true;
        }
      }

      if (isActive && currentIndex === -1) {
        currentIndex = idx;
      }

      return { index: idx, title, duration, active: false };
    });

    if (currentIndex === -1 && curP) {
      const pNum = parseInt(curP, 10);
      if (Number.isFinite(pNum) && pNum >= 1 && pNum <= items.length) {
        currentIndex = pNum - 1;
      }
    }
    if (currentIndex === -1 && curBv && !hasUniqueBvPerItem) {
      currentIndex = 0;
    }
    if (currentIndex >= 0 && currentIndex < items.length) {
      items[currentIndex].active = true;
    }

    window.__GVP_LAST_EPISODE_ELEMENTS__ = matched;
    const firstTitle = items[0] ? items[0].title : '';
    const lastTitle = items[items.length - 1] ? items[items.length - 1].title : '';
    const sig = `bilibili|${items.length}|${currentIndex}|${firstTitle}|${lastTitle}`;
    return {
      sig,
      payload: {
        site: 'bilibili',
        hasEpisodes: true,
        currentIndex,
        items,
      },
    };
  };

  const SITE_EPISODE_ADAPTERS = [
    {
      site: 'bilibili',
      match: (host) => /(^|\.)bilibili\.com$/i.test(host),
      scan: scanBilibiliEpisodes,
    },
    // Reserved for future video sites:
    // { site: 'youtube', match: (host) => /(^|\.)youtube\.com$/i.test(host), scan: scanYoutubePlaylist },
  ];

  const scanEpisodesState = () => {
    try {
      const host = window.location.hostname || '';
      for (const adapter of SITE_EPISODE_ADAPTERS) {
        if (adapter.match(host, window.location.href || '')) {
          return adapter.scan();
        }
      }
    } catch (_) {}
    window.__GVP_LAST_EPISODE_ELEMENTS__ = [];
    return {
      sig: 'none|0|-1',
      payload: { site: '', hasEpisodes: false, currentIndex: -1, items: [] },
    };
  };

  window.__gvpSelectEpisode = (targetIndex) => {
    try {
      const res = scanEpisodesState();
      const els = window.__GVP_LAST_EPISODE_ELEMENTS__ || [];
      if (!els.length || targetIndex < 0 || targetIndex >= els.length) {
        return false;
      }
      const el = els[targetIndex];
      const clickTarget =
        el.querySelector('a[href], .click-area, .simple-base-item, .info, .title-txt, .part') || el;
      clickTarget.click();
      setTimeout(() => emitSync(true), 220);
      setTimeout(() => emitSync(true), 750);
      return res.payload.items[targetIndex] ? res.payload.items[targetIndex].title : true;
    } catch (_) {
      return false;
    }
  };

  window.__gvpStepEpisode = (delta) => {
    try {
      const res = scanEpisodesState();
      const p = res.payload;
      if (!p.hasEpisodes || !p.items.length) return false;
      const cur = p.currentIndex >= 0 ? p.currentIndex : 0;
      const nextIdx = cur + delta;
      if (nextIdx < 0 || nextIdx >= p.items.length) {
        return 'BOUNDARY';
      }
      return window.__gvpSelectEpisode(nextIdx);
    } catch (_) {
      return false;
    }
  };

  const detectWebFullscreen = (v) => {
    const container = document.querySelector('.bpx-player-container');
    if (container) {
      const screen = container.getAttribute('data-screen');
      if (screen) return screen === 'web';
      return container.classList.contains('bpx-state-web');
    }
    if (document.querySelector('.bpx-state-web, .bilibili-player-mode-webfullscreen')) {
      return true;
    }
    if (v) {
      const vw = window.innerWidth || 0;
      const vh = window.innerHeight || 0;
      const rect = v.getBoundingClientRect();
      if (
        vw > 0 &&
        vh > 0 &&
        rect.top <= 4 &&
        rect.left <= 4 &&
        rect.width >= vw * 0.96 &&
        rect.height >= vh * 0.96
      ) {
        return true;
      }
    }
    return false;
  };

  const detectDanmakuEnabled = () => {
    const inp = document.querySelector('.bpx-player-dm-switch input[type="checkbox"], .bilibili-player-video-danmaku-switch input[type="checkbox"]');
    if (inp) return !!inp.checked;
    const sw = document.querySelector('.bpx-player-dm-switch, .bilibili-player-video-danmaku-switch');
    if (sw) return !sw.classList.contains('bpx-state-closed') && !sw.classList.contains('closed');
    return false;
  };

  const emitSync = (force) => {
    try {
      if (!window.chrome || !window.chrome.webview) return;
      if (!force && Date.now() < (window.__GVP_SUPPRESS_SYNC_UNTIL__ || 0)) return;
      const now = Date.now();
      const curUrl = window.location.href || '';
      const v = pickVideoFast();
      const isPlaying = !!(v && !v.paused && !v.ended);
      const isMuted = v ? !!v.muted : false;
      const webFull = detectWebFullscreen(v);
      const dmOn = detectDanmakuEnabled();
      const stateKey = `${isPlaying}|${isMuted}|${webFull}|${dmOn}`;
      const epState = scanEpisodesState();
      const includeEpisodes = force || epState.sig !== lastEpisodesSig;

      if (
        !force &&
        curUrl === lastSyncUrl &&
        stateKey === lastSyncKey &&
        epState.sig === lastEpisodesSig &&
        now - lastSyncSentAt < 900
      ) {
        return;
      }

      const rawTitle = (document.title || '').replace(/_哔哩哔哩_bilibili$/i, '').trim();
      lastSyncUrl = curUrl;
      lastSyncKey = stateKey;
      lastEpisodesSig = epState.sig;
      lastSyncSentAt = now;

      window.chrome.webview.postMessage(JSON.stringify({
        type: '__GVP_SYNC__',
        url: curUrl,
        title: rawTitle,
        hasVideo: !!v,
        isPlaying: isPlaying,
        currentTime: v && Number.isFinite(v.currentTime) ? v.currentTime : 0,
        duration: v && Number.isFinite(v.duration) ? v.duration : 0,
        volume: v && Number.isFinite(v.volume) ? v.volume : 1,
        muted: isMuted,
        webFullscreen: webFull,
        danmakuEnabled: dmOn,
        episodes: includeEpisodes ? epState.payload : null
      }));
    } catch (_) {}
  };

  window.__gvpEmitSyncNow = () => {
    setTimeout(() => emitSync(true), 80);
    setTimeout(() => emitSync(true), 260);
  };

  const wrapHistory = (method) => {
    const orig = history[method];
    if (typeof orig !== 'function') return;
    history[method] = function() {
      const ret = orig.apply(this, arguments);
      setTimeout(() => emitSync(true), 120);
      setTimeout(() => emitSync(true), 800);
      return ret;
    };
  };
  wrapHistory('pushState');
  wrapHistory('replaceState');
  window.addEventListener('popstate', () => setTimeout(() => emitSync(true), 120));
  window.addEventListener('hashchange', () => setTimeout(() => emitSync(true), 120));

  for (const evt of ['play', 'playing', 'pause', 'seeked', 'volumechange', 'loadedmetadata', 'ended']) {
    document.addEventListener(evt, (e) => {
      if (e.target && e.target.tagName === 'VIDEO') {
        emitSync(true);
      }
    }, true);
  }

  document.addEventListener('click', () => {
    setTimeout(() => emitSync(true), 140);
  }, true);

  const scheduleInitialSyncs = () => {
    setTimeout(() => emitSync(true), 450);
    setTimeout(() => emitSync(true), 1200);
    setTimeout(() => emitSync(true), 2500);
  };
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', scheduleInitialSyncs, { once: true });
  } else {
    scheduleInitialSyncs();
  }
  window.addEventListener('load', () => {
    setTimeout(() => emitSync(true), 300);
  }, { once: true });

  setInterval(() => emitSync(false), 1000);
})();
"##;

const OSD_JS_PRELUDE: &str = r#"
const __gvpToast = (text) => {
  if (!text) return;
  try {
    let el = document.getElementById('__gvp_osd__');
    if (!el) {
      el = document.createElement('div');
      el.id = '__gvp_osd__';
      Object.assign(el.style, {
        position: 'fixed',
        top: '16px',
        left: '50%',
        transform: 'translateX(-50%)',
        zIndex: '2147483647',
        padding: '7px 14px',
        borderRadius: '999px',
        background: 'rgba(17, 17, 27, 0.86)',
        color: '#f8fafc',
        border: '1px solid rgba(251, 114, 153, 0.55)',
        fontSize: '13px',
        fontWeight: '600',
        fontFamily: 'system-ui, -apple-system, "Segoe UI", sans-serif',
        boxShadow: '0 6px 20px rgba(0, 0, 0, 0.4)',
        pointerEvents: 'none',
        userSelect: 'none',
        transition: 'opacity 0.2s ease',
        opacity: '0',
        whiteSpace: 'nowrap',
      });
      (document.body || document.documentElement).appendChild(el);
    }
    el.textContent = text;
    el.style.opacity = '1';
    clearTimeout(window.__gvpOsdTimer);
    window.__gvpOsdTimer = setTimeout(() => {
      el.style.opacity = '0';
    }, 1400);
  } catch (_) {}
};

const __gvpFindVideo = () => {
  const videos = document.querySelectorAll('video');
  if (!videos.length) return null;
  let best = videos[0];
  let bestArea = -1;
  for (let i = 0; i < videos.length; i++) {
    const v = videos[i];
    const w = v.videoWidth || v.offsetWidth || 0;
    const h = v.videoHeight || v.offsetHeight || 0;
    const score = w * h + (v.readyState > 0 ? 1000000 : 0);
    if (score > bestArea) {
      bestArea = score;
      best = v;
    }
  }
  return best;
};
"#;

pub fn show_osd_script(message: &str) -> String {
    let escaped = serde_json::to_string(message).unwrap_or_else(|_| "\"\"".to_string());
    format!("(() => {{ {OSD_JS_PRELUDE} __gvpToast({escaped}); }})();")
}

pub fn set_borderless_drag_script(enabled: bool) -> String {
    format!(
        "(() => {{ if (window.__gvpSetBorderlessDrag) window.__gvpSetBorderlessDrag({enabled}); }})();"
    )
}

pub fn set_borderless_style_script(radius: u32, feather: u32, opacity: f64) -> String {
    let clamped = opacity.clamp(0.0, 1.0);
    format!(
        "(() => {{ if (window.__gvpApplyBorderlessStyle) window.__gvpApplyBorderlessStyle({radius}, {feather}, {clamped:.4}); }})();"
    )
}

pub fn toggle_play_pause_script() -> String {
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  const v = __gvpFindVideo();
  if (!v) {{
    __gvpToast('未检测到视频播放器');
    return;
  }}
  if (v.paused) {{
    v.play().catch(() => {{}});
    __gvpToast('▶ 继续播放');
  }} else {{
    v.pause();
    __gvpToast('⏸ 已暂停');
  }}
  if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();
}})();"#
    )
}

pub fn seek_script(delta_seconds: f64) -> String {
    let label = if delta_seconds >= 0.0 {
        format!("⏩ 快进 +{}s", delta_seconds as i64)
    } else {
        format!("⏪ 快退 {}s", delta_seconds as i64)
    };
    let label_json = serde_json::to_string(&label).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  const v = __gvpFindVideo();
  if (!v) {{
    __gvpToast('未检测到视频播放器');
    return;
  }}
  const dur = Number.isFinite(v.duration) ? v.duration : Infinity;
  v.currentTime = Math.max(0, Math.min(dur, v.currentTime + ({delta_seconds})));
  __gvpToast({label_json});
  if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();
}})();"#
    )
}

pub fn seek_to_script(position_seconds: f64) -> String {
    let total = if position_seconds.is_finite() && position_seconds >= 0.0 {
        position_seconds.floor() as u64
    } else {
        0
    };
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    let ts = if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    };
    let toast_json = serde_json::to_string(&format!("⏱ 定位至 {ts}"))
        .unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  const v = __gvpFindVideo();
  if (!v) {{
    __gvpToast('未检测到视频播放器');
    return;
  }}
  const dur = Number.isFinite(v.duration) ? v.duration : Infinity;
  v.currentTime = Math.max(0, Math.min(dur, {position_seconds}));
  __gvpToast({toast_json});
  if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();
}})();"#
    )
}

pub fn adjust_volume_script(delta: f64) -> String {
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  const v = __gvpFindVideo();
  if (!v) {{
    __gvpToast('未检测到视频播放器');
    return;
  }}
  v.muted = false;
  v.volume = Math.max(0, Math.min(1, Math.round((v.volume + ({delta})) * 100) / 100));
  __gvpToast('🔊 音量 ' + Math.round(v.volume * 100) + '%');
}})();"#
    )
}

pub fn toggle_mute_script() -> String {
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  const v = __gvpFindVideo();
  if (!v) {{
    __gvpToast('未检测到视频播放器');
    return;
  }}
  v.muted = !v.muted;
  __gvpToast(v.muted ? '🔇 已静音' : '🔊 取消静音 (' + Math.round(v.volume * 100) + '%)');
  if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();
}})();"#
    )
}

pub fn toggle_web_fullscreen_script() -> String {
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  const selectors = [
    '.bpx-player-ctrl-web',
    '.squirtle-pagefullscreen-wrap .squirtle-svg-icon',
    '.bilibili-player-video-web-fullscreen',
    '[aria-label*="网页全屏"]'
  ];
  for (const sel of selectors) {{
    const btn = document.querySelector(sel);
    if (btn) {{
      btn.click();
      __gvpToast('⛶ 切换窗口全屏');
      if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();
      return;
    }}
  }}
  document.dispatchEvent(new KeyboardEvent('keydown', {{ key: 't', code: 'KeyT', keyCode: 84, bubbles: true }}));
  __gvpToast('⛶ 切换窗口全屏');
  if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();
}})();"#
    )
}

/// Used when entering OS fullscreen so the video automatically fills the viewport
/// if it isn't already covering the viewport.
pub fn ensure_web_fullscreen_script() -> String {
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  const v = __gvpFindVideo();
  if (v) {{
    const r = v.getBoundingClientRect();
    if (r.width >= window.innerWidth * 0.9 && r.height >= window.innerHeight * 0.85) {{
      return;
    }}
  }}
  const selectors = [
    '.bpx-player-ctrl-web',
    '.squirtle-pagefullscreen-wrap .squirtle-svg-icon',
    '.bilibili-player-video-web-fullscreen',
    '[aria-label*="网页全屏"]'
  ];
  for (const sel of selectors) {{
    const btn = document.querySelector(sel);
    if (btn) {{
      btn.click();
      return;
    }}
  }}
}})();"#
    )
}

pub fn toggle_danmaku_script() -> String {
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  const selectors = [
    '.bpx-player-dm-switch input[type="checkbox"]',
    '.bpx-player-dm-switch',
    '.bilibili-player-video-danmaku-switch input[type="checkbox"]',
    '.bilibili-player-video-danmaku-switch'
  ];
  for (const sel of selectors) {{
    const el = document.querySelector(sel);
    if (el) {{
      el.click();
      __gvpToast('💬 切换弹幕');
      if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();
      return;
    }}
  }}
  document.dispatchEvent(new KeyboardEvent('keydown', {{ key: 'd', code: 'KeyD', keyCode: 68, bubbles: true }}));
  __gvpToast('💬 切换弹幕');
  if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();
}})();"#
    )
}

pub fn select_episode_script(index: usize) -> String {
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  if (window.__gvpSelectEpisode) {{
    const res = window.__gvpSelectEpisode({index});
    if (typeof res === 'string' && res) {{
      __gvpToast('📺 ' + res);
      return;
    }}
    if (res) {{
      __gvpToast('📺 切换分集');
      return;
    }}
  }}
  __gvpToast('当前页面无可切换分集');
}})();"#
    )
}

pub fn step_episode_script(delta: isize) -> String {
    let boundary_msg = if delta < 0 {
        "已经是第一集了"
    } else {
        "已经是最后一集了"
    };
    let fallback_msg = if delta < 0 {
        "⏮ 上一集"
    } else {
        "⏭ 下一集"
    };
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  if (window.__gvpStepEpisode) {{
    const res = window.__gvpStepEpisode({delta});
    if (res === 'BOUNDARY') {{
      __gvpToast({boundary});
      return;
    }}
    if (typeof res === 'string' && res) {{
      __gvpToast('{prefix} ' + res);
      return;
    }}
    if (res) {{
      __gvpToast({fallback});
      return;
    }}
  }}
  __gvpToast('当前页面无可切换分集');
}})();"#,
        boundary = serde_json::to_string(boundary_msg).unwrap_or_else(|_| "\"\"".to_string()),
        fallback = serde_json::to_string(fallback_msg).unwrap_or_else(|_| "\"\"".to_string()),
        prefix = if delta < 0 { "⏮" } else { "⏭" }
    )
}

/// Evaluates to a plain JS object containing current URL, cleaned title, and video state.
pub fn query_playback_info_script() -> &'static str {
    r#"(() => {
  const videos = document.querySelectorAll('video');
  let best = null;
  let bestScore = -1;
  for (let i = 0; i < videos.length; i++) {
    const v = videos[i];
    const w = v.videoWidth || v.offsetWidth || 0;
    const h = v.videoHeight || v.offsetHeight || 0;
    const score = w * h + (v.readyState > 0 ? 1000000 : 0);
    if (score > bestScore) {
      bestScore = score;
      best = v;
    }
  }
  const rawTitle = (document.title || '').replace(/_哔哩哔哩_bilibili$/i, '').trim();
  const container = document.querySelector('.bpx-player-container');
  let webFull = false;
  if (container) {
    const screen = container.getAttribute('data-screen');
    webFull = screen ? screen === 'web' : container.classList.contains('bpx-state-web');
  } else if (document.querySelector('.bpx-state-web, .bilibili-player-mode-webfullscreen')) {
    webFull = true;
  } else if (best) {
    const vw = window.innerWidth || 0;
    const vh = window.innerHeight || 0;
    const rect = best.getBoundingClientRect();
    webFull = vw > 0 && vh > 0 && rect.top <= 4 && rect.left <= 4 && rect.width >= vw * 0.96 && rect.height >= vh * 0.96;
  }
  const dmInp = document.querySelector('.bpx-player-dm-switch input[type="checkbox"], .bilibili-player-video-danmaku-switch input[type="checkbox"]');
  const dmSw = document.querySelector('.bpx-player-dm-switch, .bilibili-player-video-danmaku-switch');
  const dmOn = dmInp ? !!dmInp.checked : (dmSw ? (!dmSw.classList.contains('bpx-state-closed') && !dmSw.classList.contains('closed')) : false);
  return {
    url: window.location.href || '',
    title: rawTitle,
    hasVideo: !!best,
    isPlaying: !!(best && !best.paused && !best.ended),
    currentTime: best && Number.isFinite(best.currentTime) ? best.currentTime : 0,
    duration: best && Number.isFinite(best.duration) ? best.duration : 0,
    volume: best && Number.isFinite(best.volume) ? best.volume : 1,
    muted: best ? !!best.muted : false,
    webFullscreen: webFull,
    danmakuEnabled: dmOn
  };
})()"#
}

/// Polls briefly for the `<video>` element to become ready, then applies saved position/volume/muted.
pub fn restore_playback_script(position: f64, volume: f64, muted: bool, toast: &str) -> String {
    let toast_json = serde_json::to_string(toast).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(() => {{
  {OSD_JS_PRELUDE}
  const targetPos = {position};
  const targetVol = {volume};
  const targetMuted = {muted};
  const toastMsg = {toast_json};

  window.__GVP_SUPPRESS_SYNC_UNTIL__ = Date.now() + 2600;
  clearInterval(window.__gvpRestoreTimer);
  let attempts = 0;
  const applySeek = (v) => {{
    v.volume = Math.max(0, Math.min(1, targetVol));
    v.muted = !!targetMuted;
    if (targetPos > 1.5) {{
      const maxPos = Number.isFinite(v.duration) && v.duration > 3 ? v.duration - 1.5 : targetPos;
      v.currentTime = Math.max(0, Math.min(maxPos, targetPos));
    }}
  }};

  const tryApply = () => {{
    attempts += 1;
    window.__GVP_SUPPRESS_SYNC_UNTIL__ = Math.max(window.__GVP_SUPPRESS_SYNC_UNTIL__ || 0, Date.now() + 1400);
    const v = __gvpFindVideo();
    if (v && v.readyState >= 1) {{
      try {{
        applySeek(v);
        if (toastMsg) __gvpToast(toastMsg);
        if (targetPos > 1.5) {{
          window.__GVP_SUPPRESS_SYNC_UNTIL__ = Date.now() + 900;
          setTimeout(() => {{
            const v2 = __gvpFindVideo();
            if (v2 && Math.abs(v2.currentTime - targetPos) > 2.5) {{
              try {{ applySeek(v2); }} catch (_) {{}}
            }}
            window.__GVP_SUPPRESS_SYNC_UNTIL__ = 0;
            if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();
          }}, 550);
        }} else {{
          window.__GVP_SUPPRESS_SYNC_UNTIL__ = Date.now() + 600;
        }}
      }} catch (_) {{}}
      clearInterval(window.__gvpRestoreTimer);
      return true;
    }}
    if (attempts >= 30) {{
      clearInterval(window.__gvpRestoreTimer);
      window.__GVP_SUPPRESS_SYNC_UNTIL__ = 0;
    }}
    return false;
  }};
  if (!tryApply()) {{
    window.__gvpRestoreTimer = setInterval(tryApply, 350);
  }}
}})();"#
    )
}
