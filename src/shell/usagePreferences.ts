export const usageProviders = [
  { id: "codex", label: "Codex" },
  { id: "claude", label: "Claude" },
  { id: "deepseek", label: "DeepSeek" },
] as const;

export type UsageProviderId = (typeof usageProviders)[number]["id"];
const usageKey = "firstlight.usageProviders";

export function normalizeUsageProviders(value: unknown): UsageProviderId[] {
  if (!Array.isArray(value)) return ["codex", "claude"];
  return usageProviders.map(({ id }) => id).filter((id) => value.includes(id));
}

export function loadUsageProviders(): UsageProviderId[] {
  try {
    return normalizeUsageProviders(JSON.parse(localStorage.getItem(usageKey) ?? "null"));
  } catch {
    return normalizeUsageProviders(null);
  }
}

export function saveUsageProviders(ids: UsageProviderId[]) {
  localStorage.setItem(usageKey, JSON.stringify(ids));
}

export type UsageEndpoint = { url: string; balancePointer: string; currency: string; tokenEnv: string };
export type UsageEndpoints = Partial<Record<UsageProviderId, UsageEndpoint>>;
export type UsageMode = "account" | "api" | "signedOut" | "unknown";
export type UsageBalance = { currency: string; amount: string };
export type UsageWindow = { label: string; usedPercent: number; resetsAt: number | string | null };
export type Usage = { id: UsageProviderId; mode?: UsageMode; windows: UsageWindow[]; balances?: UsageBalance[]; error: string | null };

export function loadUsageEndpoints(): UsageEndpoints {
  try {
    const raw = JSON.parse(localStorage.getItem("firstlight.usageEndpoints") ?? "{}");
    return Object.fromEntries(usageProviders.flatMap(({ id }) => {
      const entry = raw?.[id];
      return entry && ["url", "balancePointer", "currency", "tokenEnv"].every((key) => typeof entry[key] === "string")
        ? [[id, entry]] : [];
    }));
  } catch { return {}; }
}

export function saveUsageEndpoints(value: UsageEndpoints) {
  localStorage.setItem("firstlight.usageEndpoints", JSON.stringify(value));
}

export function balanceLabel({ currency, amount }: UsageBalance) {
  return currency === "CNY" ? `¥${amount}` : currency === "USD" ? `$${amount}` : `${currency} ${amount}`;
}

export function validateUsageEndpoint(value: UsageEndpoint) {
  try {
    const url = new URL(value.url);
    const local = ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname);
    if ((!local || url.protocol !== "http:") && url.protocol !== "https:") return "接口必须使用 HTTPS，本机地址可使用 HTTP";
    if (url.username || url.password || url.hash) return "地址不能包含账号凭据或片段";
  } catch { return "请输入有效的接口地址"; }
  if (value.balancePointer && !/^\/(?:[^~]|~[01])*$/u.test(value.balancePointer)) return "余额路径必须是 JSON Pointer，例如 /data/balance";
  if (!/^[A-Z]{3}$/.test(value.currency)) return "请输入三个字母的币种代码";
  if (value.tokenEnv && !/^FIRSTLIGHT_USAGE_[A-Z0-9_]+$/.test(value.tokenEnv)) return "查询令牌变量名必须以 FIRSTLIGHT_USAGE_ 开头";
  return null;
}
