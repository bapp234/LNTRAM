import { invoke } from "@tauri-apps/api/core";
import { isEn } from "./i18n";

export interface PresetUiHooks {
  onNotify: (msg: string, kind?: "info" | "ok" | "err") => void;
  onProgress: (active: boolean, label?: string) => void;
  onRefreshOverview: () => Promise<void>;
}

const PRESET_DESC_VI: Record<string, string> = {
  office: "Văn phòng / Mát máy (iGPU Balance + Auto-Guard 80% nhẹ + EcoQoS)",
  multitask: "Đa nhiệm (Auto-Guard 75% sâu + Scheduler + Smart Freeze 5 phút)",
  gaming: "Gaming (Hiệu năng + Auto-Guard 88% nhẹ + Boost Game + xả RAM ngay)",
  battery: "Tiết kiệm Pin (Mát máy tắt Boost + EcoQoS + Smart Freeze 3 phút)",
};

const PRESET_DESC_EN: Record<string, string> = {
  office: "Office / Cool (iGPU Balance + Light Auto-Guard 80% + EcoQoS)",
  multitask: "Multitask (Deep Auto-Guard 75% + Scheduler + Smart Freeze 5m)",
  gaming: "Gaming (Performance + Light Guard 88% + Game Boost + instant trim)",
  battery: "Battery Saver (Cool Mode Boost Off + EcoQoS + Smart Freeze 3m)",
};

export function bindPresetBar(hooks: PresetUiHooks): void {
  const btns = document.querySelectorAll<HTMLButtonElement>("#scenario-bar .preset-btn");
  btns.forEach((btn) => {
    btn.addEventListener("click", async () => {
      const preset = btn.dataset.preset ?? "office";
      hooks.onProgress(
        true,
        isEn() ? `Applying ${preset} preset...` : `Đang kích hoạt chế độ ${btn.textContent}...`
      );
      try {
        await invoke<string>("apply_scenario_preset", { preset });
        btns.forEach((b) => b.classList.toggle("active", b === btn));
        const desc = isEn() ? PRESET_DESC_EN[preset] : PRESET_DESC_VI[preset];
        hooks.onNotify(
          isEn() ? `Preset active: ${desc}` : `Đã kích hoạt: ${desc}`,
          "ok"
        );
        await hooks.onRefreshOverview();
      } catch (err) {
        hooks.onNotify(String(err), "err");
      } finally {
        hooks.onProgress(false);
      }
    });
  });
}

export function bindProcQuickActions(hooks: PresetUiHooks): void {
  document.querySelectorAll<HTMLButtonElement>(".btn-proc-act").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const act = btn.dataset.act ?? "";
      const name = btn.dataset.name ?? "";
      if (!name) return;
      btn.disabled = true;
      try {
        if (act === "trim") {
          const freed = await invoke<number>("trim_single_app", { name });
          hooks.onNotify(
            isEn()
              ? `Trimmed "${name}" (-${freed.toFixed(0)} MB RAM).`
              : `Đã xả RAM cho "${name}" (giải phóng -${freed.toFixed(0)} MB).`,
            "ok"
          );
        } else if (act === "eco") {
          const cnt = await invoke<number>("eco_qos_single_app", { name });
          hooks.onNotify(
            isEn()
              ? `Enabled EcoQoS + Low I/O on "${name}" (${cnt} processes).`
              : `Đã bật EcoQoS (lá xanh) + I/O thấp cho "${name}" (${cnt} tiến trình).`,
            "ok"
          );
        } else if (act === "freeze") {
          await invoke("freeze_app", { name });
          hooks.onNotify(
            isEn()
              ? `Froze "${name}" (0% CPU, RAM locked). Click its window to resume in < 1ms.`
              : `Đã đóng băng "${name}" (0% CPU, khóa cứng RAM). Bấm lại cửa sổ để rã đông < 1ms.`,
            "ok"
          );
        }
        await hooks.onRefreshOverview();
      } catch (err) {
        hooks.onNotify(String(err), "err");
      } finally {
        btn.disabled = false;
      }
    });
  });
}
