(function () {
  var GA_ID = 'G-46MS6G0S4M';
  var CONSENT_KEY = 'codeterm_cookie_consent';
  var gaLoaded = false;

  function safeGet(key) {
    try {
      return window.localStorage.getItem(key);
    } catch (_) {
      return null;
    }
  }

  function safeSet(key, value) {
    try {
      window.localStorage.setItem(key, value);
    } catch (_) {
      // storage indisponível
    }
  }

  function loadGA4() {
    if (gaLoaded || !GA_ID) return;
    gaLoaded = true;
    window.dataLayer = window.dataLayer || [];
    window.gtag = function () {
      window.dataLayer.push(arguments);
    };
    window.gtag('js', new Date());
    window.gtag('config', GA_ID, { anonymize_ip: true });

    var script = document.createElement('script');
    script.async = true;
    script.src = 'https://www.googletagmanager.com/gtag/js?id=' + encodeURIComponent(GA_ID);
    document.head.appendChild(script);
  }

  function trackEvent(name, params) {
    if (typeof window.gtag === 'function') {
      window.gtag('event', name, params || {});
    }
  }

  function initConsentBanner() {
    var saved = safeGet(CONSENT_KEY);
    if (saved === 'accepted') {
      loadGA4();
      return;
    }
    if (saved === 'rejected') {
      return;
    }

    var banner = document.getElementById('cookie-banner');
    if (!banner) return;
    banner.hidden = false;

    var acceptBtn = document.getElementById('cookie-accept');
    var rejectBtn = document.getElementById('cookie-reject');

    if (acceptBtn) {
      acceptBtn.addEventListener('click', function () {
        safeSet(CONSENT_KEY, 'accepted');
        banner.hidden = true;
        loadGA4();
      });
    }
    if (rejectBtn) {
      rejectBtn.addEventListener('click', function () {
        safeSet(CONSENT_KEY, 'rejected');
        banner.hidden = true;
      });
    }
  }

  function initTrackingClicks() {
    document.querySelectorAll('[data-download-platform]').forEach(function (el) {
      el.addEventListener('click', function () {
        var platform = el.getAttribute('data-download-platform') || 'unknown';
        var version = el.getAttribute('data-download-version') || '0.1.2';
        trackEvent('code_terminal_download', {
          platform: platform,
          version: version,
          link_url: el.getAttribute('href') || '',
        });
        trackEvent('file_download', {
          file_name: platform,
          file_extension: platform === 'macos_arm64' ? 'dmg' : platform === 'windows_x64' ? 'exe' : platform === 'linux_deb' ? 'deb' : 'tar.gz',
          link_url: el.getAttribute('href') || '',
        });
      });
    });

    document.querySelectorAll('[data-track-cta]').forEach(function (el) {
      el.addEventListener('click', function () {
        trackEvent('cta_click', {
          cta: el.getAttribute('data-track-cta') || '',
          destination: el.getAttribute('href') || '',
        });
      });
    });
  }

  function initGitHubMetrics() {
    var starsEl = document.getElementById('gh-stars');
    var downloadsEl = document.getElementById('gh-downloads');
    if (!starsEl && !downloadsEl) return;

    if (typeof window.fetch !== 'function') return;

    window
      .fetch('https://api.github.com/repos/codigocentral/code-terminal', {
        headers: { Accept: 'application/vnd.github+json' },
      })
      .then(function (r) {
        return r.ok ? r.json() : null;
      })
      .then(function (repo) {
        if (repo && typeof repo.stargazers_count === 'number' && starsEl) {
          var n = repo.stargazers_count;
          starsEl.textContent = n === 1 ? '1 estrela no GitHub' : n + ' estrelas no GitHub';
        }
      })
      .catch(function () {});

    window
      .fetch('https://api.github.com/repos/codigocentral/code-terminal/releases', {
        headers: { Accept: 'application/vnd.github+json' },
      })
      .then(function (r) {
        return r.ok ? r.json() : null;
      })
      .then(function (releases) {
        if (!Array.isArray(releases) || !downloadsEl) return;
        var total = 0;
        releases.forEach(function (rel) {
          if (Array.isArray(rel.assets)) {
            rel.assets.forEach(function (asset) {
              if (typeof asset.download_count === 'number') total += asset.download_count;
            });
          }
        });
        if (total > 0) {
          downloadsEl.textContent = total + ' downloads nas releases';
        }
      })
      .catch(function () {});
  }

  function initDemoTabs() {
    var tabs = document.querySelectorAll('[data-demo-tab]');
    var panels = document.querySelectorAll('[data-demo-panel]');
    if (!tabs.length) return;

    tabs.forEach(function (tab) {
      tab.addEventListener('click', function () {
        var target = tab.getAttribute('data-demo-tab');
        tabs.forEach(function (btn) {
          var active = btn.getAttribute('data-demo-tab') === target;
          btn.setAttribute('aria-selected', active ? 'true' : 'false');
          btn.classList.toggle('is-active', active);
        });
        panels.forEach(function (panel) {
          panel.hidden = panel.getAttribute('data-demo-panel') !== target;
        });
      });
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', function () {
      initConsentBanner();
      initTrackingClicks();
      initGitHubMetrics();
      initDemoTabs();
    });
  } else {
    initConsentBanner();
    initTrackingClicks();
    initGitHubMetrics();
    initDemoTabs();
  }
})();
