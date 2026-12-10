import { invoke } from "@tauri-apps/api/core";
import { isEn } from "./i18n";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export interface HwUiHooks {
  onNotify: (msg: string, kind?: "info" | "ok" | "err") => void;
  onProgress: (active: boolean, label?: string) => void;
  onRefresh: () => Promise<void>;
}

export function bindHardwareControls(hooks: HwUiHooks): void {
  const powerSel = $<HTMLSelectElement>("hw-power-mode");
  powerSel.addEventListener("change", async () => {
    const mode = powerSel.value;
    hooks.onProgress(
      true,
      isEn() ? "Applying CPU/iGPU power profile..." : "Đang áp dụng chế độ xung CPU & iGPU..."
    );
    try {
      const applied = await invoke<string>("set_power_profile", { mode });
      powerSel.value = applied;
      const labelsVi: Record<string, string> = {
        default: "Mặc định Windows",
        igpu_balance: "Cân bằng iGPU (Efficient Boost + EPP)",
        performance: "Hiệu năng cao (Phản xạ nhanh)",
        cool: "Mát máy (Tắt Turbo Boost)",
      };
      const labelsEn: Record<string, string> = {
        default: "Windows Default",
        igpu_balance: "iGPU Balance (Efficient Boost + EPP)",
        performance: "High Performance (Low Latency)",
        cool: "Cool Mode (Turbo Boost Off)",
      };
      const name = isEn() ? (labelsEn[applied] ?? applied) : (labelsVi[applied] ?? applied);
      hooks.onNotify(
        isEn() ? `Power profile applied: ${name}` : `Đã chuyển chế độ CPU/Nhiệt: ${name}`,
        "ok"
      );
    } catch (err) {
      hooks.onNotify(String(err), "err");
    } finally {
      hooks.onProgress(false);
    }
  });

  const trimBtn = $<HTMLButtonElement>("btn-ssd-trim");
  trimBtn.addEventListener("click", async () => {
    trimBtn.disabled = true;
    hooks.onProgress(true, isEn() ? "Running SSD TRIM on C:..." : "Đang chạy tối ưu SSD TRIM ổ C:...");
    try {
      const msg = await invoke<string>("run_ssd_trim");
      hooks.onNotify(isEn() ? "SSD TRIM on drive C: completed." : msg, "ok");
    } catch (err) {
      hooks.onNotify(String(err), "err");
    } finally {
      trimBtn.disabled = false;
      hooks.onProgress(false);
    }
  });

  const winsxsBtn = $<HTMLButtonElement>("btn-winsxs");
  winsxsBtn.addEventListener("click", async () => {
    const ok = confirm(
      isEn()
        ? "Run DISM WinSxS cleanup? This safely removes superseded Windows Update components and may take 1–3 minutes."
        : "Chạy dọn gọn WinSxS (DISM)? Quá trình này xóa an toàn các gói Windows Update cũ và mất khoảng 1–3 phút."
    );
    if (!ok) return;
    winsxsBtn.disabled = true;
    hooks.onProgress(
      true,
      isEn() ? "Cleaning WinSxS via DISM (1–3 min)..." : "Đang dọn WinSxS bằng DISM (mất 1–3 phút)..."
    );
    try {
      const msg = await invoke<string>("run_winsxs_cleanup");
      hooks.onNotify(isEn() ? "WinSxS component store cleanup completed." : msg, "ok");
      await hooks.onRefresh();
    } catch (err) {
      hooks.onNotify(String(err), "err");
    } finally {
      winsxsBtn.disabled = false;
      hooks.onProgress(false);
    }
  });
}
