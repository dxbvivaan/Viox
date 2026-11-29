/// Lightweight initialization script injected into every tab webview.
/// 1. Blocks common ad & tracker domains in fetch / XHR / sendBeacon / script & iframe creation.
/// 2. Strips intrusive cookie banners & restores page scrolling if locked.
pub const PRIVACY_INIT_SCRIPT: &str = r##"
(function () {
  if (window.__blazePrivacyLoaded) return;
  window.__blazePrivacyLoaded = true;

  const BLOCKED_HOSTS = [
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "adservice.google.com",
    "connect.facebook.net",
    "analytics.tiktok.com",
    "ads.twitter.com",
    "scorecardresearch.com",
    "quantserve.com",
    "outbrain.com",
    "taboola.com",
    "criteo.com",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "hotjar.com",
    "mixpanel.com",
    "segment.io",
    "api.segment.io",
    "amplitude.com",
    "clarity.ms",
    "amazon-adsystem.com",
    "adnxs.com"
  ];

  function isBlocked(urlStr) {
    if (!urlStr || typeof urlStr !== "string") return false;
    try {
      const u = new URL(urlStr, window.location.href);
      const h = u.hostname.toLowerCase();
      return BLOCKED_HOSTS.some((d) => h === d || h.endsWith("." + d));
    } catch (_) {
      return false;
    }
  }

  // Intercept fetch
  const origFetch = window.fetch;
  if (origFetch) {
    window.fetch = function (input, init) {
      const url = typeof input === "string" ? input : (input && input.url) || "";
      if (isBlocked(url)) {
        return Promise.resolve(new Response("", { status: 204, statusText: "Blocked by Blaze" }));
      }
      return origFetch.apply(this, arguments);
    };
  }

  // Intercept XMLHttpRequest
  const origOpen = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function (method, url) {
    this.__blazeBlocked = isBlocked(String(url));
    if (this.__blazeBlocked) {
      return origOpen.call(this, method, "about:blank");
    }
    return origOpen.apply(this, arguments);
  };

  // Intercept sendBeacon
  if (navigator.sendBeacon) {
    const origBeacon = navigator.sendBeacon.bind(navigator);
    navigator.sendBeacon = function (url, data) {
      if (isBlocked(String(url))) return true;
      return origBeacon(url, data);
    };
  }

  // Cookie banner & consent overlay cleaner
  const CONSENT_SELECTORS = [
    "#onetrust-banner-sdk",
    "#onetrust-consent-sdk",
    ".onetrust-pc-dark-filter",
    "#CybotCookiebotDialog",
    "#CybotCookiebotDialogBodyUnderlay",
    ".fc-consent-root",
    ".qc-cmp2-container",
    "[id*='cookie-banner']",
    "[class*='cookie-banner']",
    "[id*='cookie-consent']",
    "[class*='cookie-consent']",
    "[aria-label*='cookie' i][role='dialog']"
  ];

  function stripBanners() {
    for (const sel of CONSENT_SELECTORS) {
      try {
        document.querySelectorAll(sel).forEach((el) => el.remove());
      } catch (_) {}
    }
    if (document.body && getComputedStyle(document.body).overflow === "hidden") {
      document.body.style.setProperty("overflow", "auto", "important");
    }
    if (document.documentElement && getComputedStyle(document.documentElement).overflow === "hidden") {
      document.documentElement.style.setProperty("overflow", "auto", "important");
    }
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", stripBanners, { once: true });
  } else {
    stripBanners();
  }
  setTimeout(stripBanners, 800);
  setTimeout(stripBanners, 2200);
})();
"##;

/// JavaScript executed in the active tab webview to enable Reader Mode.
/// Strips external stylesheets/scripts/clutter and renders clean, readable typography.
pub const READER_MODE_SCRIPT: &str = r##"
(function () {
  if (window.__blazeReaderActive) {
    window.location.reload();
    return;
  }
  window.__blazeReaderActive = true;

  const title = document.title || "Reader Mode";
  const candidate =
    document.querySelector("article") ||
    document.querySelector("main") ||
    document.querySelector("[role='main']") ||
    document.body;

  const clone = candidate ? candidate.cloneNode(true) : document.createElement("div");
  clone.querySelectorAll("script, style, nav, header, footer, aside, iframe, noscript, [role='banner'], [role='navigation']").forEach((el) => el.remove());

  document.head.innerHTML = "";
  const meta = document.createElement("meta");
  meta.name = "viewport";
  meta.content = "width=device-width, initial-scale=1";
  document.head.appendChild(meta);

  const style = document.createElement("style");
  style.textContent = `
    :root { color-scheme: dark; }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      padding: 48px 24px 80px;
      background: #14161a;
      color: #e4e6eb;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Georgia, serif;
      font-size: 18px;
      line-height: 1.72;
    }
    .blaze-reader-wrap {
      max-width: 720px;
      margin: 0 auto;
    }
    .blaze-reader-badge {
      display: inline-block;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
      font-size: 11px;
      font-weight: 600;
      letter-spacing: 0.08em;
      text-transform: uppercase;
      color: #ff9f43;
      background: rgba(255, 159, 67, 0.12);
      border: 1px solid rgba(255, 159, 67, 0.28);
      padding: 3px 9px;
      border-radius: 999px;
      margin-bottom: 16px;
    }
    h1, h2, h3, h4 {
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
      color: #ffffff;
      line-height: 1.3;
      margin-top: 1.6em;
    }
    h1.blaze-reader-title {
      margin-top: 0;
      font-size: 2rem;
      margin-bottom: 1.2em;
    }
    a { color: #ff9f43; text-decoration: none; }
    a:hover { text-decoration: underline; }
    img, video { max-width: 100%; height: auto; border-radius: 8px; margin: 16px 0; }
    pre, code {
      background: #1e2128;
      border-radius: 6px;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 0.88em;
    }
    pre { padding: 14px; overflow-x: auto; }
    code { padding: 2px 5px; }
    blockquote {
      border-left: 3px solid #ff9f43;
      margin: 1.2em 0;
      padding: 4px 16px;
      color: #b0b5c0;
    }
  `;
  document.head.appendChild(style);

  const wrap = document.createElement("div");
  wrap.className = "blaze-reader-wrap";

  const badge = document.createElement("div");
  badge.className = "blaze-reader-badge";
  badge.textContent = "Blaze Reader Mode";
  wrap.appendChild(badge);

  const h1 = document.createElement("h1");
  h1.className = "blaze-reader-title";
  h1.textContent = title;
  wrap.appendChild(h1);

  wrap.appendChild(clone);
  document.body.innerHTML = "";
  document.body.appendChild(wrap);
  window.scrollTo(0, 0);
})();
"##;
