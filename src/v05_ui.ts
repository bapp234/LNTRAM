import { invoke } from "@tauri-apps/api/core";
import { isEn } from "./i18n";
import type { DiskMapResult, UwpAppItem, UwpRemoveResult } from "./types";
import { escapeHtml } from "./views";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export interface V05Hooks {
  onNotify: (msg: string, kind?: "info" | "ok" | "err") => void;
  onProgress: (active: boolean, label?: string) => void;
}

let lastDiskMap: DiskMapResult | null = null;
let uwpList: UwpAppItem[] = [];

function formatSize(mb: number): string {
  return mb >= 1024 ? `${(mb / 1024).toFixed(2)} GB` : `${mb.toFixed(1)} MB`;
}

export async function loadAutostart(): Promise<void> {
  try {
    const on = await invoke<boolean>("get_autostart");
    $<HTMLInputElement>("opt-autostart").checked = on;
  } catch {
    // Ignore when non-elevated
  }
}

function renderDiskMap(res: DiskMapResult, hooks: V05Hooks): void {
  lastDiskMap = res;
  $("diskmap-path").textContent = `${res.root_path} (${res.total_gb.toFixed(2)} GB)`;
  const upBtn = $<HTMLButtonElement>("btn-diskmap-up");
  upBtn.disabled = !res.parent_path;
  upBtn.dataset.parent = res.parent_path ?? "";

  const tbody = $("diskmap-tbody");
  if (res.entries.length === 0) {
    tbody.innerHTML = `<tr><td colspan="4" class="empty-row">${
      isEn() ? "Empty folder or access denied." : "Thư mục trống hoặc không có quyền đọc."
    }</td></tr>`;
    return;
  }

  tbody.innerHTML = res.entries
    .map((e) => {
      const icon = e.is_dir ? "📁" : "📄";
      const nameHtml = e.is_dir
        ? `<button type="button" class="link-btn btn-dm-drill" data-path="${escapeHtml(e.path)}">${icon} ${escapeHtml(e.name)}</button>`
        : `<span>${icon} ${escapeHtml(e.name)}</span>`;
      const barW = Math.max(2, Math.min(100, e.pct)).toFixed(1);
      return `
        <tr title="${escapeHtml(e.path)}">
          <td>
            <div class="dm-name">${nameHtml}</div>
            <div class="dm-bar"><div class="dm-bar-fill" style="width:${barW}%"></div></div>
          </td>
          <td class="num tabular">${e.files.toLocaleString()}</td>
          <td class="num tabular">${formatSize(e.size_mb)} <span class="muted-label">(${e.pct.toFixed(1)}%)</span></td>
          <td class="num"><button type="button" class="btn subtle sm btn-dm-open" data-path="${escapeHtml(e.path)}">${
            isEn() ? "Open" : "Mở"
          }</button></td>
        </tr>`;
    })
    .join("");

  document.querySelectorAll<HTMLButtonElement>(".btn-dm-drill").forEach((b) => {
    b.addEventListener("click", () => void runDiskMapScan(b.dataset.path ?? "C:\\", hooks));
  });
  document.querySelectorAll<HTMLButtonElement>(".btn-dm-open").forEach((b) => {
    b.addEventListener("click", async () => {
      try {
        await invoke("open_in_explorer", { path: b.dataset.path ?? "" });
      } catch (err) {
        hooks.onNotify(String(err), "err");
      }
    });
  });
}

async function runDiskMapScan(path: string, hooks: V05Hooks): Promise<void> {
  hooks.onProgress(true, isEn() ? `Scanning ${path}...` : `Đang phân tích dung lượng ${path}...`);
  try {
    const res = await invoke<DiskMapResult>("scan_disk_map", { path });
    renderDiskMap(res, hooks);
  } catch (err) {
    hooks.onNotify(String(err), "err");
  } finally {
    hooks.onProgress(false);
  }
}

function renderUwpList(): void {
  $("uwp-count").textContent = `${uwpList.length}`;
  const tbody = $("uwp-tbody");
  if (uwpList.length === 0) {
    tbody.innerHTML = `<tr><td colspan="3" class="empty-row">${
      isEn()
        ? 'Click "Scan Bloatware" to list removable preinstalled Windows apps.'
        : 'Bấm "Quét app rác" để kiểm tra các ứng dụng cài sẵn có thể gỡ an toàn.'
    }</td></tr>`;
    return;
  }
  tbody.innerHTML = uwpList
    .map(
      (app) => `
      <tr>
        <td style="width:36px"><input type="checkbox" class="uwp-chk" data-pkg="${escapeHtml(app.package)}" /></td>
        <td>
          <div>${escapeHtml(isEn() ? app.label_en : app.label_vi)}</div>
          <div class="muted-label">${escapeHtml(isEn() ? app.note_en : app.note_vi)}</div>
        </td>
        <td class="num"><span class="chip">${escapeHtml(app.package)}</span></td>
      </tr>`
    )
    .join("");
}

export function bindV05Controls(hooks: V05Hooks): void {
  // 1. Auto-Start with Windows (Task Scheduler /RL HIGHEST --minimized)
  $<HTMLInputElement>("opt-autostart").addEventListener("change", async (e) => {
    const chk = e.target as HTMLInputElement;
    const enable = chk.checked;
    hooks.onProgress(
      true,
      enable
        ? isEn()
          ? "Registering Windows logon task..."
          : "Đang đăng ký khởi động cùng Windows..."
        : isEn()
          ? "Removing logon task..."
          : "Đang tắt khởi động cùng Windows..."
    );
    try {
      const state = await invoke<boolean>("set_autostart", { enable });
      chk.checked = state;
      hooks.onNotify(
        state
          ? isEn()
            ? "Enabled auto-start with Windows (boots minimized to ~6 MB tray, no UAC prompt)."
            : "Đã bật Khởi động cùng Windows (tự ẩn xuống khay ~6 MB, không hiện bảng UAC)."
          : isEn()
            ? "Disabled auto-start with Windows."
            : "Đã tắt Khởi động cùng Windows.",
        "ok"
      );
    } catch (err) {
      chk.checked = !enable;
      hooks.onNotify(String(err), "err");
    } finally {
      hooks.onProgress(false);
    }
  });

  // 2. Cleaner Sub-mode: Junk Cleaner vs Mini WizTree Disk Analyzer
  document.querySelectorAll<HTMLButtonElement>("#cleaner-mode .seg-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      const mode = btn.dataset.cmode ?? "junk";
      document.querySelectorAll<HTMLButtonElement>("#cleaner-mode .seg-btn").forEach((b) => {
        b.classList.toggle("active", b === btn);
      });
      $("cleaner-junk-view").classList.toggle("hidden", mode !== "junk");
      $("cleaner-map-view").classList.toggle("hidden", mode !== "map");
      if (mode === "map" && !lastDiskMap) {
        const drv = $<HTMLSelectElement>("diskmap-drive").value || "C:\\";
        void runDiskMapScan(drv, hooks);
      }
    });
  });

  $("btn-diskmap-scan").addEventListener("click", () => {
    const drv = $<HTMLSelectElement>("diskmap-drive").value || "C:\\";
    void runDiskMapScan(drv, hooks);
  });
  $("btn-diskmap-up").addEventListener("click", () => {
    const parent = $("btn-diskmap-up").dataset.parent;
    if (parent) void runDiskMapScan(parent, hooks);
  });

  // 3. UWP Bloatware Scanner & Safe Remover
  $("btn-uwp-scan").addEventListener("click", async () => {
    hooks.onProgress(true, isEn() ? "Scanning preinstalled UWP apps..." : "Đang quét app rác cài sẵn (UWP)...");
    try {
      uwpList = await invoke<UwpAppItem[]>("scan_uwp_bloat");
      renderUwpList();
      hooks.onNotify(
        isEn()
          ? `Found ${uwpList.length} removable preinstalled UWP apps.`
          : `Phát hiện ${uwpList.length} ứng dụng UWP cài sẵn có thể gỡ an toàn.`,
        "ok"
      );
    } catch (err) {
      hooks.onNotify(String(err), "err");
    } finally {
      hooks.onProgress(false);
    }
  });

  $("btn-uwp-remove").addEventListener("click", async () => {
    const pkgs = Array.from(document.querySelectorAll<HTMLInputElement>(".uwp-chk:checked"))
      .map((c) => c.dataset.pkg ?? "")
      .filter(Boolean);
    if (pkgs.length === 0) {
      hooks.onNotify(isEn() ? "Select at least 1 UWP app to remove." : "Chọn ít nhất 1 app UWP để gỡ.", "err");
      return;
    }
    const ok = confirm(
      isEn()
        ? `Uninstall ${pkgs.length} selected Windows apps? You can reinstall any of them anytime from Microsoft Store.`
        : `Gỡ ${pkgs.length} ứng dụng cài sẵn đã chọn? Bạn luôn có thể cài lại từ Microsoft Store.`
    );
    if (!ok) return;
    hooks.onProgress(true, isEn() ? "Uninstalling selected UWP apps..." : "Đang gỡ các ứng dụng UWP đã chọn...");
    try {
      const res = await invoke<UwpRemoveResult>("remove_uwp_packages", { packages: pkgs });
      uwpList = uwpList.filter((a) => !res.removed.includes(a.package));
      renderUwpList();
      hooks.onNotify(
        res.failed.length > 0
          ? isEn()
            ? `Removed ${res.removed.length}, failed ${res.failed.length}: ${res.failed[0]}`
            : `Đã gỡ ${res.removed.length} app, lỗi ${res.failed.length}: ${res.failed[0]}`
          : isEn()
            ? `Successfully uninstalled ${res.removed.length} UWP apps.`
            : `Đã gỡ sạch ${res.removed.length} ứng dụng rác UWP.`,
        res.failed.length > 0 ? "err" : "ok"
      );
    } catch (err) {
      hooks.onNotify(String(err), "err");
    } finally {
      hooks.onProgress(false);
    }
  });
}

export function populateDiskMapDrives(letters: string[]): void {
  const sel = $<HTMLSelectElement>("diskmap-drive");
  if (!sel || letters.length === 0) return;
  const cur = sel.value;
  sel.innerHTML = letters.map((l) => `<option value="${l}\\">${l}\\</option>`).join("");
  if (cur && letters.some((l) => `${l}\\` === cur)) sel.value = cur;
}
