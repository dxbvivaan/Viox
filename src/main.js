const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const tabsEl = document.getElementById("tabs");
const urlForm = document.getElementById("url-form");
const urlInput = document.getElementById("url-input");
const btnNewTab = document.getElementById("btn-new-tab");
const btnBack = document.getElementById("btn-back");
const btnForward = document.getElementById("btn-forward");
const btnReload = document.getElementById("btn-reload");
const btnReader = document.getElementById("btn-reader");
const btnEphemeral = document.getElementById("btn-ephemeral");
const btnBookmark = document.getElementById("btn-bookmark");
const btnPalette = document.getElementById("btn-palette");

const paletteBackdrop = document.getElementById("palette-backdrop");
const paletteInput = document.getElementById("palette-input");
const paletteResults = document.getElementById("palette-results");

let state = {
  tabs: [],
  activeTabId: null,
  ephemeralDefault: true,
  bookmarks: [],
};

let paletteItems = [];
let paletteSelected = 0;

function getActiveTab() {
  return state.tabs.find((t) => t.id === state.activeTabId) || null;
}

function render() {
  tabsEl.innerHTML = "";
  for (const tab of state.tabs) {
    const el = document.createElement("div");
    el.className = "tab" + (tab.id === state.activeTabId ? " active" : "");
    el.title = tab.url;
    el.addEventListener("click", () => invoke("switch_tab", { tabId: tab.id }));

    if (tab.ephemeral) {
      const dot = document.createElement("span");
      dot.className = "tab-dot";
      dot.title = "Ephemeral tab";
      el.appendChild(dot);
    }

    const title = document.createElement("span");
    title.className = "tab-title";
    title.textContent = tab.title || "New Tab";
    el.appendChild(title);

    const close = document.createElement("button");
    close.className = "tab-close";
    close.textContent = "×";
    close.title = "Close Tab";
    close.addEventListener("click", (e) => {
      e.stopPropagation();
      invoke("close_tab", { tabId: tab.id });
    });
    el.appendChild(close);

    tabsEl.appendChild(el);
  }

  const active = getActiveTab();
  if (active && document.activeElement !== urlInput) {
    urlInput.value = active.url;
  }

  btnReader.classList.toggle("active", Boolean(active && active.readerMode));
  btnEphemeral.classList.toggle("active", Boolean(state.ephemeralDefault));

  const isBookmarked =
    active && state.bookmarks.some((b) => b.url === active.url);
  btnBookmark.classList.toggle("bookmarked", Boolean(isBookmarked));
}

function focusUrlBar() {
  closePalette();
  urlInput.focus();
  urlInput.select();
}

function openPalette() {
  paletteBackdrop.classList.remove("hidden");
  invoke("set_palette_open", { open: true });
  paletteInput.value = "";
  renderPalette();
  setTimeout(() => paletteInput.focus(), 20);
}

function closePalette() {
  if (paletteBackdrop.classList.contains("hidden")) return;
  paletteBackdrop.classList.add("hidden");
  invoke("set_palette_open", { open: false });
}

function togglePalette() {
  if (paletteBackdrop.classList.contains("hidden")) {
    openPalette();
  } else {
    closePalette();
  }
}

function renderPalette() {
  const q = paletteInput.value.trim().toLowerCase();
  paletteItems = [];

  for (const tab of state.tabs) {
    if (
      !q ||
      tab.title.toLowerCase().includes(q) ||
      tab.url.toLowerCase().includes(q)
    ) {
      paletteItems.push({
        type: "tab",
        label: tab.title || "New Tab",
        sub: tab.url,
        action: () => invoke("switch_tab", { tabId: tab.id }),
      });
    }
  }

  for (const bm of state.bookmarks) {
    if (
      !q ||
      bm.title.toLowerCase().includes(q) ||
      bm.url.toLowerCase().includes(q)
    ) {
      paletteItems.push({
        type: "bookmark",
        label: bm.title || bm.url,
        sub: bm.url,
        action: () => invoke("create_tab", { url: bm.url }),
      });
    }
  }

  if (q) {
    paletteItems.push({
      type: "search",
      label: `Search or open "${paletteInput.value.trim()}"`,
      sub: "Open in current tab",
      action: () => invoke("navigate", { input: paletteInput.value.trim() }),
    });
  }

  paletteSelected = Math.min(paletteSelected, Math.max(0, paletteItems.length - 1));
  paletteResults.innerHTML = "";

  paletteItems.forEach((item, idx) => {
    const row = document.createElement("div");
    row.className = "palette-item" + (idx === paletteSelected ? " selected" : "");
    row.addEventListener("click", () => {
      closePalette();
      item.action();
    });

    const left = document.createElement("div");
    left.style.overflow = "hidden";
    const title = document.createElement("div");
    title.className = "palette-item-title";
    title.textContent = item.label;
    const sub = document.createElement("div");
    sub.className = "palette-item-sub";
    sub.textContent = item.sub;
    left.appendChild(title);
    left.appendChild(sub);

    const badge = document.createElement("span");
    badge.className = "palette-badge";
    badge.textContent = item.type;

    row.appendChild(left);
    row.appendChild(badge);
    paletteResults.appendChild(row);
  });
}

// Event listeners
urlForm.addEventListener("submit", (e) => {
  e.preventDefault();
  const val = urlInput.value.trim();
  if (!val) return;
  urlInput.blur();
  invoke("navigate", { input: val });
});

urlInput.addEventListener("focus", () => urlInput.select());

btnNewTab.addEventListener("click", () => {
  invoke("create_tab", { url: null }).then(focusUrlBar);
});
btnBack.addEventListener("click", () => invoke("go_back"));
btnForward.addEventListener("click", () => invoke("go_forward"));
btnReload.addEventListener("click", () => invoke("reload_tab"));
btnReader.addEventListener("click", () => invoke("toggle_reader_mode"));
btnEphemeral.addEventListener("click", () => invoke("toggle_ephemeral_mode"));
btnPalette.addEventListener("click", togglePalette);

btnBookmark.addEventListener("click", () => {
  const active = getActiveTab();
  if (!active) return;
  invoke("toggle_bookmark", { url: active.url, title: active.title });
});

paletteBackdrop.addEventListener("click", (e) => {
  if (e.target === paletteBackdrop) closePalette();
});

paletteInput.addEventListener("input", () => {
  paletteSelected = 0;
  renderPalette();
});

paletteInput.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    e.preventDefault();
    closePalette();
  } else if (e.key === "ArrowDown") {
    e.preventDefault();
    if (paletteItems.length > 0) {
      paletteSelected = (paletteSelected + 1) % paletteItems.length;
      renderPalette();
    }
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    if (paletteItems.length > 0) {
      paletteSelected =
        (paletteSelected - 1 + paletteItems.length) % paletteItems.length;
      renderPalette();
    }
  } else if (e.key === "Enter") {
    e.preventDefault();
    const item = paletteItems[paletteSelected];
    if (item) {
      closePalette();
      item.action();
    }
  }
});

// Fallback keyboard shortcuts when chrome webview has focus
window.addEventListener("keydown", (e) => {
  const mod = e.metaKey || e.ctrlKey;
  if (mod && e.key.toLowerCase() === "k") {
    e.preventDefault();
    togglePalette();
  } else if (mod && e.key.toLowerCase() === "l") {
    e.preventDefault();
    focusUrlBar();
  } else if (e.key === "Escape" && !paletteBackdrop.classList.contains("hidden")) {
    e.preventDefault();
    closePalette();
  }
});

listen("browser-state", (event) => {
  state = event.payload;
  render();
});

listen("shortcut-action", (event) => {
  if (event.payload === "focus-url") {
    focusUrlBar();
  } else if (event.payload === "toggle-palette") {
    togglePalette();
  }
});

invoke("init_browser").then((snapshot) => {
  state = snapshot;
  render();
});
