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
const btnShield = document.getElementById("btn-shield");
const btnProfile = document.getElementById("btn-profile");
const profileDot = document.getElementById("profile-dot");
const profileLabel = document.getElementById("profile-label");
const btnBookmark = document.getElementById("btn-bookmark");
const btnPalette = document.getElementById("btn-palette");
const btnSettings = document.getElementById("btn-settings");

const paletteBackdrop = document.getElementById("palette-backdrop");
const paletteInput = document.getElementById("palette-input");
const paletteResults = document.getElementById("palette-results");

const profileBackdrop = document.getElementById("profile-backdrop");
const profileList = document.getElementById("profile-list");
const newProfileForm = document.getElementById("new-profile-form");
const newProfileInput = document.getElementById("new-profile-input");

const shieldBackdrop = document.getElementById("shield-backdrop");
const shieldProfileInfo = document.getElementById("shield-profile-info");

const settingsBackdrop = document.getElementById("settings-backdrop");
const btnCloseSettings = document.getElementById("btn-close-settings");
const settingsVersionLabel = document.getElementById("settings-version-label");
const updateStatus = document.getElementById("update-status");
const btnCheckUpdates = document.getElementById("btn-check-updates");
const updateNotesWrap = document.getElementById("update-notes-wrap");
const updateNotesTitle = document.getElementById("update-notes-title");
const updateNotesBody = document.getElementById("update-notes-body");
const updateProgressWrap = document.getElementById("update-progress-wrap");
const updateProgressBar = document.getElementById("update-progress-bar");
const updateProgressText = document.getElementById("update-progress-text");
const updateActionRow = document.getElementById("update-action-row");
const btnInstallUpdate = document.getElementById("btn-install-update");

let pendingDownloadUrl = null;
let pendingAssetName = null;

let state = {
  tabs: [],
  activeTabId: null,
  activeProfileId: "personal",
  profiles: [],
  bookmarks: [],
};

let paletteItems = [];
let paletteSelected = 0;

function getActiveTab() {
  return state.tabs.find((t) => t.id === state.activeTabId) || null;
}

function getActiveProfile() {
  return (
    state.profiles.find((p) => p.id === state.activeProfileId) ||
    state.profiles[0] || { id: "personal", name: "Personal", color: "#ff9f43", ephemeral: false }
  );
}

function render() {
  tabsEl.innerHTML = "";
  for (const tab of state.tabs) {
    const el = document.createElement("div");
    el.className = "tab" + (tab.id === state.activeTabId ? " active" : "");
    el.title = `${tab.profileName} · ${tab.url}`;
    el.addEventListener("click", () => invoke("switch_tab", { tabId: tab.id }));

    const dot = document.createElement("span");
    dot.className = "tab-dot";
    dot.style.background = tab.profileColor || "#ff9f43";
    dot.title = `${tab.profileName} profile`;
    el.appendChild(dot);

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

  const prof = getActiveProfile();
  profileDot.style.background = prof.color || "#ff9f43";
  profileLabel.textContent = prof.name || "Personal";

  const isBookmarked =
    active && state.bookmarks.some((b) => b.url === active.url);
  btnBookmark.classList.toggle("bookmarked", Boolean(isBookmarked));
}

function closeAllOverlays() {
  const wasOpen =
    !paletteBackdrop.classList.contains("hidden") ||
    !profileBackdrop.classList.contains("hidden") ||
    !shieldBackdrop.classList.contains("hidden") ||
    !settingsBackdrop.classList.contains("hidden");
  paletteBackdrop.classList.add("hidden");
  profileBackdrop.classList.add("hidden");
  shieldBackdrop.classList.add("hidden");
  settingsBackdrop.classList.add("hidden");
  if (wasOpen) {
    invoke("set_palette_open", { open: false });
  }
}

function focusUrlBar() {
  closeAllOverlays();
  urlInput.focus();
  urlInput.select();
}

function openPalette() {
  profileBackdrop.classList.add("hidden");
  shieldBackdrop.classList.add("hidden");
  paletteBackdrop.classList.remove("hidden");
  invoke("set_palette_open", { open: true });
  paletteInput.value = "";
  renderPalette();
  setTimeout(() => paletteInput.focus(), 20);
}

function togglePalette() {
  if (paletteBackdrop.classList.contains("hidden")) {
    openPalette();
  } else {
    closeAllOverlays();
  }
}

function openProfileModal() {
  paletteBackdrop.classList.add("hidden");
  shieldBackdrop.classList.add("hidden");
  profileBackdrop.classList.remove("hidden");
  invoke("set_palette_open", { open: true });
  renderProfiles();
}

function toggleProfileModal() {
  if (profileBackdrop.classList.contains("hidden")) {
    openProfileModal();
  } else {
    closeAllOverlays();
  }
}

function openSettingsModal() {
  paletteBackdrop.classList.add("hidden");
  profileBackdrop.classList.add("hidden");
  shieldBackdrop.classList.add("hidden");
  settingsBackdrop.classList.remove("hidden");
  invoke("set_palette_open", { open: true });
}

function toggleSettingsModal() {
  if (settingsBackdrop.classList.contains("hidden")) {
    openSettingsModal();
  } else {
    closeAllOverlays();
  }
}

function toggleShieldModal() {
  if (shieldBackdrop.classList.contains("hidden")) {
    paletteBackdrop.classList.add("hidden");
    profileBackdrop.classList.add("hidden");
    settingsBackdrop.classList.add("hidden");
    const prof = getActiveProfile();
    shieldProfileInfo.textContent = prof.ephemeral
      ? `Active profile: ${prof.name} (Incognito — no cookies, cache, or history saved).`
      : `Active profile: ${prof.name} (Persistent — cookies & logins isolated per profile).`;
    shieldBackdrop.classList.remove("hidden");
    invoke("set_palette_open", { open: true });
  } else {
    closeAllOverlays();
  }
}

function renderProfiles() {
  profileList.innerHTML = "";
  for (const prof of state.profiles) {
    const row = document.createElement("div");
    row.className = "palette-item";
    row.addEventListener("click", () => {
      closeAllOverlays();
      invoke("switch_profile", { profileId: prof.id });
    });

    const left = document.createElement("div");
    left.className = "palette-item-left";

    const dot = document.createElement("span");
    dot.className = "profile-dot";
    dot.style.background = prof.color || "#ff9f43";
    left.appendChild(dot);

    const textWrap = document.createElement("div");
    const title = document.createElement("div");
    title.className = "palette-item-title";
    title.textContent = prof.name;
    const sub = document.createElement("div");
    sub.className = "palette-item-sub";
    sub.textContent = prof.ephemeral
      ? "Incognito · No cookies, cache, or history"
      : "Persistent · Gmail & logins stay signed in";
    textWrap.appendChild(title);
    textWrap.appendChild(sub);
    left.appendChild(textWrap);

    const badge = document.createElement("span");
    const isCurrent = prof.id === state.activeProfileId;
    badge.className = "palette-meta" + (isCurrent ? " is-active" : "");
    badge.textContent = isCurrent ? "Active" : prof.ephemeral ? "Incognito" : "Saved";

    row.appendChild(left);
    row.appendChild(badge);
    profileList.appendChild(row);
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
        type: tab.profileName || "tab",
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
      type: "viox",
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
      closeAllOverlays();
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
    badge.className = "palette-meta";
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
btnShield.addEventListener("click", toggleShieldModal);
btnProfile.addEventListener("click", toggleProfileModal);
btnPalette.addEventListener("click", togglePalette);
btnSettings.addEventListener("click", toggleSettingsModal);
btnCloseSettings.addEventListener("click", closeAllOverlays);

btnBookmark.addEventListener("click", () => {
  const active = getActiveTab();
  if (!active) return;
  invoke("toggle_bookmark", { url: active.url, title: active.title });
});

paletteBackdrop.addEventListener("click", (e) => {
  if (e.target === paletteBackdrop) closeAllOverlays();
});

profileBackdrop.addEventListener("click", (e) => {
  if (e.target === profileBackdrop) closeAllOverlays();
});

shieldBackdrop.addEventListener("click", (e) => {
  if (e.target === shieldBackdrop) closeAllOverlays();
});

settingsBackdrop.addEventListener("click", (e) => {
  if (e.target === settingsBackdrop) closeAllOverlays();
});

btnCheckUpdates.addEventListener("click", async () => {
  btnCheckUpdates.disabled = true;
  updateStatus.textContent = "Checking GitHub releases...";
  updateNotesWrap.classList.add("hidden");
  updateActionRow.classList.add("hidden");
  updateProgressWrap.classList.add("hidden");
  pendingDownloadUrl = null;
  pendingAssetName = null;
  try {
    const res = await invoke("check_for_updates");
    settingsVersionLabel.textContent = `Viox v${res.currentVersion}`;
    if (res.releaseNotes) {
      updateNotesTitle.textContent = `Release ${res.latestVersion}`;
      updateNotesBody.textContent = res.releaseNotes;
      updateNotesWrap.classList.remove("hidden");
    }
    if (res.updateAvailable && res.downloadUrl) {
      pendingDownloadUrl = res.downloadUrl;
      pendingAssetName = res.assetName;
      updateStatus.textContent = `Update available: ${res.latestVersion}`;
      updateActionRow.classList.remove("hidden");
    } else if (res.updateAvailable) {
      updateStatus.textContent = `Update ${res.latestVersion} available (no matching platform asset found).`;
    } else {
      updateStatus.textContent = `You are on the latest version (Viox v${res.currentVersion}).`;
    }
  } catch (err) {
    updateStatus.textContent = `Update check failed: ${err}`;
  } finally {
    btnCheckUpdates.disabled = false;
  }
});

btnInstallUpdate.addEventListener("click", async () => {
  if (!pendingDownloadUrl) return;
  btnInstallUpdate.disabled = true;
  updateProgressWrap.classList.remove("hidden");
  updateProgressBar.style.width = "0%";
  updateProgressText.textContent = "0%";
  updateStatus.textContent = `Downloading ${pendingAssetName || "update"}...`;
  try {
    await invoke("download_and_apply_update", {
      downloadUrl: pendingDownloadUrl,
      assetName: pendingAssetName || "viox-update",
    });
    updateStatus.textContent = "Update downloaded and launched. Restarting Viox...";
  } catch (err) {
    updateStatus.textContent = `Update failed: ${err}`;
    btnInstallUpdate.disabled = false;
  }
});

newProfileForm.addEventListener("submit", (e) => {
  e.preventDefault();
  const name = newProfileInput.value.trim();
  if (!name) return;
  newProfileInput.value = "";
  closeAllOverlays();
  invoke("create_profile", { name });
});

paletteInput.addEventListener("input", () => {
  paletteSelected = 0;
  renderPalette();
});

paletteInput.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    e.preventDefault();
    closeAllOverlays();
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
      closeAllOverlays();
      item.action();
    }
  }
});

window.addEventListener("keydown", (e) => {
  const mod = e.metaKey || e.ctrlKey;
  if (mod && e.key.toLowerCase() === "k") {
    e.preventDefault();
    togglePalette();
  } else if (mod && e.key.toLowerCase() === "l") {
    e.preventDefault();
    focusUrlBar();
  } else if (e.key === "Escape") {
    e.preventDefault();
    closeAllOverlays();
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
  } else if (event.payload === "open-settings") {
    openSettingsModal();
  }
});

listen("update-progress", (event) => {
  const { percent, status } = event.payload;
  updateProgressBar.style.width = `${percent}%`;
  updateProgressText.textContent = `${percent}%`;
  if (status) {
    updateStatus.textContent = status;
  }
});

invoke("init_browser").then((snapshot) => {
  state = snapshot;
  render();
});
