/**
 * 每个智能体上次用过的模型 / 思考强度 / 交互模式。
 *
 * 引擎给的默认档不一定能用：本机 claude 默认是 `balanced[1m]`，代理侧没有这个模型，
 * 一发消息就报「selected model 不存在」。用户切对一次之后就得记住 —— 换个智能体再
 * 换回来、或者新开一个会话，都该还是上次那套档位，而不是又掉回不好用的默认值。
 *
 * 存 localStorage 而不是后端：档位属于「用户在这台机器上的手感」，丢了只是重选一次，
 * 不值得为它加一张表、加一次迁移。
 */

const storageKey = "firstlight.engine-prefs";

/** 智能体 id → （选项 id → 取值）。 */
export type EnginePrefs = Record<string, Record<string, string>>;

function readAll(): EnginePrefs {
  try {
    const raw = window.localStorage.getItem(storageKey);
    if (!raw) return {};
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return {};
    const out: EnginePrefs = {};
    for (const [engineId, value] of Object.entries(parsed as Record<string, unknown>)) {
      if (!value || typeof value !== "object" || Array.isArray(value)) continue;
      const chosen: Record<string, string> = {};
      for (const [optionId, choice] of Object.entries(value as Record<string, unknown>)) {
        if (typeof choice === "string" && choice) chosen[optionId] = choice;
      }
      if (Object.keys(chosen).length > 0) out[engineId] = chosen;
    }
    return out;
  } catch {
    // 存的东西坏了就当没存过：宁可掉回引擎默认，也不要让页面因为读档失败而白屏。
    return {};
  }
}

/** 记下某个智能体某个选项的新取值。 */
export function rememberChoice(engineId: string, optionId: string, value: string): void {
  if (!engineId || !optionId || !value) return;
  try {
    const all = readAll();
    all[engineId] = { ...all[engineId], [optionId]: value };
    window.localStorage.setItem(storageKey, JSON.stringify(all));
  } catch {
    // 隐私模式 / 配额满：记不住就算了，不能因此打断这轮对话。
  }
}

/** 恢复单个选项的智能体默认值，不把 UI 占位值送回 ACP。 */
export function forgetChoice(engineId: string, optionId: string): void {
  if (!engineId || !optionId) return;
  try {
    const all = readAll();
    const chosen = all[engineId];
    if (!chosen || !(optionId in chosen)) return;
    delete chosen[optionId];
    if (Object.keys(chosen).length === 0) delete all[engineId];
    window.localStorage.setItem(storageKey, JSON.stringify(all));
  } catch {
    // 隐私模式 / 配额满：恢复默认失败不影响当前会话。
  }
}

/** 取某个智能体上次选定的全部档位，用来在新建会话时先套上。 */
export function rememberedChoices(engineId: string): Record<string, string> {
  if (!engineId) return {};
  return readAll()[engineId] ?? {};
}

/** 清掉本机记住的所有档位。Debug 自检要验「重启后还记得」，得先能回到出厂状态。 */
export function clearChoices(): void {
  try {
    window.localStorage.removeItem(storageKey);
  } catch {
    // 删不掉也不影响这轮对话，下次切换会再覆盖一次。
  }
}
