import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useId, useRef, useState } from "react";
import { AppIcon, Button, Input, Select, Switch } from "rain-ui";
import { AgentIcon } from "../conversation/pickers";
import {
  balanceLabel, usageProviders, validateUsageEndpoint,
  type Usage, type UsageEndpoint, type UsageEndpoints, type UsageProviderId,
} from "../../shell/usagePreferences";

const emptyEndpoint: UsageEndpoint = { url: "", balancePointer: "/balance", currency: "USD", tokenEnv: "" };
const example: Usage = { id: "deepseek", mode: "api", windows: [], balances: [{ currency: "CNY", amount: "26.80" }], error: null };
const currencyOptions = [
  { value: "CNY", label: "人民币（CNY）" },
  { value: "USD", label: "美元（USD）" },
];
const fields = [
  { id: "url", label: "查询地址（GET）", placeholder: "https://example.com/api/balance" },
  { id: "balancePointer", label: "余额字段（JSON Pointer）", placeholder: "/data/balance" },
  { id: "currency", label: "币种", placeholder: "选择币种" },
  { id: "tokenEnv", label: "查询令牌环境变量（可选）", placeholder: "FIRSTLIGHT_USAGE_TOKEN" },
] as const;

export type AgentUsageSettingsProps = {
  enabled: UsageProviderId[];
  endpoints: UsageEndpoints;
  onEnabled: (id: UsageProviderId, enabled: boolean) => void;
  onEndpoint: (id: UsageProviderId, endpoint: UsageEndpoint | undefined) => void;
  preview?: boolean;
};

export function AgentUsageSettings({ enabled, endpoints, onEnabled, onEndpoint, preview = false }: AgentUsageSettingsProps) {
  return (
    <section aria-labelledby="agent-usage-settings" className="mt-1">
      <h3 id="agent-usage-settings" className="px-0.5 text-xs font-medium text-muted-foreground">
        智能体额度
      </h3>
      <ul className="mt-2 divide-y divide-border rounded-panel border border-border">
        {usageProviders.map(({ id, label }) => (
          <UsageRow key={id} id={id} label={label} enabled={enabled.includes(id)} endpoint={endpoints[id]}
            preview={preview} onEnabled={(value) => onEnabled(id, value)}
            onEndpoint={(value) => onEndpoint(id, value)} />
        ))}
      </ul>
    </section>
  );
}

function UsageRow({ id, label, enabled, endpoint, preview, onEnabled, onEndpoint }: {
  id: UsageProviderId; label: string; enabled: boolean; endpoint?: UsageEndpoint; preview: boolean;
  onEnabled: (value: boolean) => void; onEndpoint: (value: UsageEndpoint | undefined) => void;
}) {
  const panelId = useId();
  const rowRef = useRef<HTMLLIElement>(null);
  const [expanded, setExpanded] = useState<boolean | null>(null);
  const [result, setResult] = useState<Usage | null>(null);
  const [draft, setDraft] = useState(endpoint ?? emptyEndpoint);
  const [formError, setFormError] = useState<string | null>(null);
  const open = expanded ?? (preview && id === "deepseek");

  useEffect(() => {
    if (!preview || id !== "deepseek") return;
    const frame = requestAnimationFrame(() => rowRef.current?.scrollIntoView({ block: "nearest" }));
    return () => cancelAnimationFrame(frame);
  }, [preview, id]);

  useEffect(() => {
    if (!open || preview) return;
    let disposed = false;
    if (!isTauri()) return;
    void invoke<Usage[]>("load_agent_usage", { providers: [id], endpoints: endpoint ? { [id]: endpoint } : {} })
      .then(([entry]) => { if (!disposed) setResult(entry ?? null); })
      .catch(() => { if (!disposed) setResult({ id, mode: "unknown", windows: [], error: "无法查询" }); });
    return () => { disposed = true; };
  }, [open, id, endpoint, preview]);

  const data = preview ? (id === "deepseek" ? example : null) : result;
  const mode = data?.mode;
  const status = mode === "api" ? "API 接入" : mode === "account" ? "账号接入"
    : mode === "signedOut" ? "账号未登录" : data || !isTauri() ? "无法识别接入方式" : "正在识别接入方式…";

  function restore(value: UsageEndpoint | undefined) {
    setResult(null);
    setDraft(value ?? emptyEndpoint);
    setFormError(null);
    onEndpoint(value);
  }

  return (
    <li ref={rowRef} className="px-4 py-3.5" onKeyDown={(event) => {
      if (event.key !== "Escape" || !open || event.defaultPrevented) return;
      event.stopPropagation();
      setExpanded(false);
      const trigger = event.currentTarget.querySelector<HTMLButtonElement>(".settings-row");
      if (document.activeElement?.matches(":focus-visible")) trigger?.focus();
    }}>
      <div className="settings-usage-row relative -mx-2 -my-1 flex min-h-9 items-center justify-between gap-4 rounded-lg px-2 py-1">
        <button type="button"
          className="settings-row absolute inset-0 z-0 rounded-lg transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          aria-label={label} aria-expanded={open} aria-controls={open ? panelId : undefined}
          onClick={() => setExpanded(!open)}
        />
        <span className="pointer-events-none relative z-10 flex min-w-0 flex-1 items-center gap-2 text-sm">
          <AgentIcon id={id} />
          {label}
        </span>
        <div className="relative z-10 flex shrink-0 items-center gap-2">
          <Switch aria-label={"显示 " + label + " 额度"} checked={enabled} disabled={preview} onCheckedChange={onEnabled} />
          <span className="pointer-events-none inline-flex w-4 justify-center" aria-hidden>
            <AppIcon name={open ? "chevron-down" : "chevron-right"} size={15} />
          </span>
        </div>
      </div>
      {open && (
        <div id={panelId} className="space-y-2 pt-3 text-xs text-muted-foreground">
          <p role="status">{status}{mode !== "signedOut" && data?.error ? ` · ${data.error}` : ""}</p>
          {mode === "account" && data?.windows.map((window, index) => (
            <p key={`${window.label}-${index}`}>{window.label}已用 {Math.round(window.usedPercent)}%</p>
          ))}
          {mode === "api" && data?.balances?.map((balance) => <p key={balance.currency}>{balance.currency} 余额：{balanceLabel(balance)}</p>)}
          {mode === "api" && (
            <form className="space-y-2" onSubmit={(event) => {
              event.preventDefault();
              if (preview) return;
              const normalized = { url: draft.url.trim(), balancePointer: draft.balancePointer.trim(),
                currency: draft.currency.trim().toUpperCase(), tokenEnv: draft.tokenEnv.trim() };
              const error = !currencyOptions.some(({ value }) => value === normalized.currency)
                ? "请选择人民币或美元" : validateUsageEndpoint(normalized);
              if (error) { setFormError(error); return; }
              restore(normalized);
            }}>
              <p>{id === "deepseek" ? "未配置自定义接口时使用 DeepSeek 官方余额接口。" : "填写独立的余额接口。"}不会发送智能体的原 API 密钥。</p>
              <div className="grid gap-2 sm:grid-cols-2">
                {fields.map(({ id: field, label: name, placeholder }) => (
                  <label key={field} className="grid gap-1">
                    {name}
                    {field === "currency" ? (
                      <Select aria-label="币种" value={preview ? example.balances?.[0]?.currency : draft.currency}
                        options={currencyOptions}
                        placeholder={placeholder} disabled={preview} size="sm"
                        className="settings-select max-w-full"
                        onChange={(currency) => { setFormError(null); setDraft({ ...draft, currency }); }} />
                    ) : (
                      <Input value={preview ? "" : draft[field]} placeholder={placeholder} disabled={preview}
                        autoComplete="off" onChange={(event) => { setFormError(null); setDraft({ ...draft, [field]: event.target.value }); }} />
                    )}
                  </label>
                ))}
              </div>
              {formError && <p role="alert" className="text-destructive-ink">{formError}</p>}
              <div className="flex flex-wrap gap-2">
                <Button type="submit" variant="secondary" size="sm" className="settings-action" disabled={preview}>保存并查询</Button>
                <Button type="button" variant="ghost" size="sm" disabled={preview || !endpoint} onClick={() => restore(undefined)}>清除自定义接口</Button>
              </div>
            </form>
          )}
        </div>
      )}
    </li>
  );
}
