import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useId, useState } from "react";
import { Button } from "rain-ui";
import { AgentIcon } from "../pages/conversation/pickers";
import "./agent-usage.css";

type UsageWindow = { label: string; usedPercent: number; resetsAt: number | string | null };
type Usage = { id: string; windows: UsageWindow[]; error: string | null };

const providers = [{ id: "codex", label: "Codex" }, { id: "claude", label: "Claude" }];
const refreshEvery = 5 * 60_000;
const previewUsage: Usage[] = [
  { id: "codex", error: null, windows: [
    { label: "5 小时", usedPercent: 32, resetsAt: Date.UTC(2026, 11, 5, 10, 0) },
    { label: "7 天", usedPercent: 65, resetsAt: Date.UTC(2026, 11, 8, 10, 0) },
  ] },
  { id: "claude", error: null, windows: [
    { label: "5 小时", usedPercent: 18, resetsAt: null },
    { label: "7 天", usedPercent: 43, resetsAt: null },
    { label: "Sonnet · 7 天", usedPercent: 51, resetsAt: null },
  ] },
];

function resetLabel(value: UsageWindow["resetsAt"]) {
  if (value === null || value === "") return null;
  const number = Number(value);
  const date = new Date(Number.isFinite(number) ? (number < 1e10 ? number * 1000 : number) : value);
  return Number.isNaN(date.getTime()) ? null : date.toLocaleString("zh-CN", {
    month: "numeric", day: "numeric", hour: "2-digit", minute: "2-digit",
  });
}

export function AgentUsage({ preview, onDismissPreview }: { preview: boolean; onDismissPreview: () => void }) {
  const id = useId();
  const [usage, setUsage] = useState<Usage[] | null>(null);
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const [pinned, setPinned] = useState(false);
  const [dismissed, setDismissed] = useState(false);
  const open = preview || (!dismissed && (hovered || focused || pinned));

  useEffect(() => {
    if (!isTauri()) return;
    let disposed = false;
    let timer: number;
    async function refresh() {
      try {
        const result = await invoke<Usage[]>("load_agent_usage");
        if (!disposed) setUsage(result);
      } catch {
        if (!disposed) setUsage([]);
      } finally {
        if (!disposed) timer = window.setTimeout(refresh, refreshEvery);
      }
    }
    void refresh();
    return () => { disposed = true; window.clearTimeout(timer); };
  }, []);

  useEffect(() => {
    if (!open) return;
    function dismiss(event: KeyboardEvent) {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      setDismissed(true);
      setPinned(false);
      if (preview) onDismissPreview();
    }
    window.addEventListener("keydown", dismiss);
    return () => window.removeEventListener("keydown", dismiss);
  }, [open, preview, onDismissPreview]);

  const data = preview ? previewUsage : usage;
  const rows = providers.map((provider) => ({ ...provider, usage: data?.find((entry) => entry.id === provider.id) }));
  return (
    <div className="agent-usage" onPointerEnter={(event) => {
      if (event.pointerType === "mouse" || event.pointerType === "pen") { setDismissed(false); setHovered(true); }
    }} onBlur={(event) => { if (!event.currentTarget.contains(event.relatedTarget)) { setFocused(false); setPinned(false); } }} onPointerLeave={() => { setHovered(false); setPinned(false); if (preview) onDismissPreview(); }}>
      <Button type="button" variant="ghost" className="agent-usage-trigger" aria-label="智能体额度"
        aria-expanded={open} aria-controls={id}
        onFocus={(event) => { if (event.currentTarget.matches(":focus-visible")) { setDismissed(false); setFocused(true); } }}
        onClick={() => { if (preview) onDismissPreview(); setDismissed(open && (pinned || focused)); setPinned(!open || (!pinned && !focused)); }}>
        {rows.map((row) => {
          const windows = row.usage?.windows;
          const summary = windows?.find((item) => item.label === "5 小时") ?? windows?.[0];
          return <span className="agent-usage-mini" key={row.id} aria-hidden="true">
            <AgentIcon id={row.id} size={12} />
            <span>{summary ? `${Math.round(summary.usedPercent)}%` : "—"}</span>
          </span>;
        })}
      </Button>
      <div className="agent-usage-flyout" id={id} hidden={!open}>
        <section className="agent-usage-panel" aria-label="智能体额度详情" tabIndex={0}>
          <header className="agent-usage-heading">
            <strong>智能体额度</strong><span>{preview ? "示例数据" : "已用比例"}</span>
          </header>
          {rows.map((row) => (
            <div className="agent-usage-provider" key={row.id}>
              <h3><AgentIcon id={row.id} size={16} />{row.label}</h3>
              {row.usage?.windows.length ? row.usage.windows.map((item, index) => {
                const reset = resetLabel(item.resetsAt);
                return <div className="agent-usage-window" key={`${item.label}-${index}`}>
                  <span>{item.label}</span><strong>{Math.round(item.usedPercent)}%</strong>
                  <meter min={0} max={100} value={item.usedPercent} aria-label={`${row.label} ${item.label}已用比例`} />
                  {reset && <small>{reset} 重置</small>}
                </div>;
              }) : <p>{row.usage?.error ?? (!isTauri() ? "额度查询仅在桌面端可用" : data ? "暂时无法读取额度" : "正在读取额度…")}</p>}
            </div>
          ))}
        </section>
      </div>
    </div>
  );
}
