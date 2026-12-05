import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { Button } from "rain-ui";
import { AgentIcon } from "../pages/conversation/pickers";
import { balanceLabel, usageProviders, type Usage, type UsageEndpoints, type UsageProviderId, type UsageWindow } from "./usagePreferences";
import "./agent-usage.css";

const refreshEvery = 5 * 60_000;
const previewUsage: Usage[] = [
  { id: "codex", mode: "account", error: null, windows: [
    { label: "5 小时", usedPercent: 32, resetsAt: Date.UTC(2026, 11, 5, 10, 0) },
    { label: "7 天", usedPercent: 65, resetsAt: Date.UTC(2026, 11, 8, 10, 0) },
  ] },
  { id: "claude", mode: "account", error: null, windows: [
    { label: "5 小时", usedPercent: 18, resetsAt: null },
    { label: "7 天", usedPercent: 43, resetsAt: null },
    { label: "Sonnet · 7 天", usedPercent: 51, resetsAt: null },
  ] },
  { id: "deepseek", mode: "api", error: null, windows: [], balances: [{ currency: "CNY", amount: "26.80" }] },
];

function resetLabel(value: UsageWindow["resetsAt"]) {
  if (value === null || value === "") return null;
  const number = Number(value);
  const date = new Date(Number.isFinite(number) ? (number < 1e10 ? number * 1000 : number) : value);
  return Number.isNaN(date.getTime()) ? null : date.toLocaleString("zh-CN", {
    month: "numeric", day: "numeric", hour: "2-digit", minute: "2-digit",
  });
}

export function AgentUsage({ providers, endpoints, preview, onDismissPreview }: {
  providers: UsageProviderId[]; endpoints: UsageEndpoints; preview: boolean; onDismissPreview: () => void;
}) {
  const id = useId();
  const capsuleRef = useRef<HTMLDivElement>(null);
  const flyoutRef = useRef<HTMLDivElement>(null);
  const [usage, setUsage] = useState<Usage[] | null>(null);
  const [hovered, setHovered] = useState<UsageProviderId | null>(null);
  const [focused, setFocused] = useState<UsageProviderId | null>(null);
  const [pinned, setPinned] = useState<UsageProviderId | null>(null);
  const [dismissed, setDismissed] = useState(false);
  const visibleProviders = preview
    ? usageProviders.filter(({ id }) => id !== "deepseek" || providers.includes(id))
    : usageProviders.filter(({ id }) => providers.includes(id));
  const activeId = dismissed ? null : hovered ?? focused ?? pinned ?? (preview ? visibleProviders[0]?.id : null);

  useEffect(() => {
    if (!isTauri() || !providers.length) return;
    let disposed = false;
    let timer: number;
    async function refresh() {
      try {
        const result = await invoke<Usage[]>("load_agent_usage", { providers, endpoints });
        if (!disposed) setUsage(result);
      } catch {
        if (!disposed) setUsage([]);
      } finally {
        if (!disposed) timer = window.setTimeout(refresh, refreshEvery);
      }
    }
    void refresh();
    return () => { disposed = true; window.clearTimeout(timer); };
  }, [providers, endpoints]);

  useEffect(() => {
    if (!activeId) return;
    function dismiss(event: KeyboardEvent) {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      setDismissed(true);
      setPinned(null);
      if (preview) onDismissPreview();
    }
    window.addEventListener("keydown", dismiss);
    return () => window.removeEventListener("keydown", dismiss);
  }, [activeId, preview, onDismissPreview]);

  useLayoutEffect(() => {
    const capsule = capsuleRef.current;
    const flyout = flyoutRef.current;
    const trigger = activeId && capsule?.querySelector<HTMLElement>('[data-usage-provider="' + activeId + '"]');
    if (!capsule || !flyout || !trigger) return;

    function align() {
      if (!capsule || !flyout || !trigger) return;
      const anchor = trigger.getBoundingClientRect();
      const height = flyout.getBoundingClientRect().height;
      const center = anchor.top + (anchor.height - height) / 2;
      const top = Math.max(8, Math.min(center, window.innerHeight - height - 8));
      flyout.style.top = (top - capsule.getBoundingClientRect().top - capsule.clientTop) + "px";
    }

    align();
    const observer = new ResizeObserver(align);
    observer.observe(capsule);
    observer.observe(flyout);
    window.addEventListener("resize", align);
    return () => { observer.disconnect(); window.removeEventListener("resize", align); };
  }, [activeId, providers, preview]);

  if (!preview && !providers.length) return null;
  const rows = visibleProviders.map((provider) => {
    const entry = (preview ? previewUsage : usage)?.find((item) => item.id === provider.id);
    const windows = entry?.mode === "account" ? entry.windows : [];
    const balances = entry?.mode === "api" ? entry.balances ?? [] : [];
    const summary = windows.find((item) => item.label === "5 小时") ?? windows[0];
    const balance = balances[0];
    const status = entry?.error ?? (!isTauri() ? "无法查询" : usage?.length === 0 ? "无法查询" : "查询中");
    return { ...provider, windows, balances, summary, balance, status };
  });
  const summaryText = (row: typeof rows[number]) => row.summary ? `${Math.round(row.summary.usedPercent)}%`
    : row.balance ? balanceLabel(row.balance) : row.status;
  const row = rows.find(({ id }) => id === activeId);
  return (
    <div className="agent-usage" ref={capsuleRef} onPointerLeave={() => { setHovered(null); if (preview) onDismissPreview(); }}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) { setFocused(null); setPinned(null); }
      }}>
      {rows.map((item) => (
        <div className="agent-usage-slot" key={item.id}>
          <Button type="button" variant="ghost" className="agent-usage-mini" data-usage-provider={item.id} aria-label={item.label + " 额度"}
            aria-description={summaryText(item)} aria-expanded={row?.id === item.id} aria-controls={row?.id === item.id ? id : undefined}
            onPointerEnter={(event) => {
              if (event.pointerType !== "mouse" && event.pointerType !== "pen") return;
              setHovered(item.id); setPinned(null); setDismissed(false);
            }}
            onFocus={(event) => {
              if (event.currentTarget.matches(":focus-visible")) {
                setFocused(item.id); setPinned(null); setDismissed(false);
              }
            }}
            onClick={() => {
              if (hovered === item.id) return;
              const close = row?.id === item.id && (pinned === item.id || focused === item.id);
              setDismissed(close);
              setPinned(close ? null : item.id);
            }}>
            <AgentIcon id={item.id} size={12} />
            {item.summary ? <span aria-hidden>{summaryText(item)}</span>
              : item.balance ? <span aria-hidden className="agent-usage-mini-balance">{summaryText(item)}</span>
              : <span aria-hidden className="agent-usage-mini-status">{item.status === "账号未登录" ? <>账号<br />未登录</> : item.status === "无法查询" ? <>无法<br />查询</> : item.status}</span>}
          </Button>
        </div>
      ))}
      {row && (
        <div className="agent-usage-flyout" id={id} ref={flyoutRef}>
          <section className="agent-usage-panel" aria-label={row.label + (preview ? " 额度详情预览" : " 额度详情")} tabIndex={0}>
            <h3 className="agent-usage-heading"><AgentIcon id={row.id} size={16} />{row.label} 额度</h3>
            <div className="agent-usage-provider">
              {row.windows.length ? row.windows.map((item, index) => {
                const reset = resetLabel(item.resetsAt);
                return <div className="agent-usage-window" key={`${item.label}-${index}`}>
                  <span>{item.label}</span><strong>{Math.round(item.usedPercent)}%</strong>
                  <meter min={0} max={100} value={item.usedPercent} aria-label={`${row.label} ${item.label}已用比例`} />
                  {reset && <small>{reset} 重置</small>}
                </div>;
              }) : row.balances.length ? row.balances.map((balance) => (
                <div className="agent-usage-window" key={balance.currency}>
                  <span>{balance.currency} 余额</span><strong>{balanceLabel(balance)}</strong>
                </div>
              )) : <p>{row.status}</p>}
            </div>
          </section>
        </div>
      )}
    </div>
  );
}
