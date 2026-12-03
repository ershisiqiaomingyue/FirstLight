import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Button, Input, Switch, UICard } from "rain-ui";
import { toast } from "sonner";
import { Spokes } from "./Spokes";

type ProxySettings = { enabled: boolean; proxyUrl: string };
type ProxyCandidate = { url: string; label: string };

export function NetworkSettings() {
  const [settings, setSettings] = useState<ProxySettings>();
  const [saving, setSaving] = useState(false);
  const [loadFailed, setLoadFailed] = useState(false);
  const [detecting, setDetecting] = useState(false);
  const [candidates, setCandidates] = useState<ProxyCandidate[] | null>(null);
  const desktop = isTauri();

  useEffect(() => {
    if (!desktop) return;
    let cancelled = false;
    void invoke<ProxySettings>("load_network_settings").then((value) => {
      if (!cancelled) setSettings(value);
    }).catch((reason: unknown) => {
      if (cancelled) return;
      setLoadFailed(true);
      toast.error("无法读取代理配置", { description: String(reason) });
    });
    return () => { cancelled = true; };
  }, [desktop]);

  async function save() {
    if (!settings || saving || detecting) return;
    setSaving(true);
    try {
      setSettings(await invoke<ProxySettings>("save_network_settings", { settings }));
      toast.success("代理配置已保存");
    } catch (reason) {
      toast.error("保存代理配置失败", { description: String(reason) });
    } finally {
      setSaving(false);
    }
  }

  async function detect() {
    setDetecting(true);
    setCandidates(null);
    try {
      setCandidates(await invoke<ProxyCandidate[]>("detect_network_proxies"));
    } catch (reason) {
      toast.error("代理检测失败", { description: String(reason) });
    } finally {
      setDetecting(false);
    }
  }

  return (
    <section aria-labelledby="settings-network-heading">
      <h2 id="settings-network-heading" className="mb-6 text-xl font-semibold tracking-tight">网络</h2>
      <UICard variant="outline" className="space-y-4 rounded-panel p-4">
        {settings ? (
          <form className="space-y-4" onSubmit={(event) => { event.preventDefault(); void save(); }}>
            <div className="flex items-center justify-between gap-3">
              <div>
                <h3 className="text-sm font-medium">自定义代理</h3>
                <p className="mt-1 text-xs text-muted-foreground">用于 npm 和新启动的智能体。关闭时，npm 版本查询跟随环境变量和系统代理。WinGet 使用 Windows 的网络配置。</p>
              </div>
              <Switch aria-label="自定义代理" checked={settings.enabled} disabled={saving}
                onCheckedChange={(enabled) => setSettings({ ...settings, enabled })} />
            </div>
            <div className="space-y-2">
              <label htmlFor="network-proxy-url" className="text-xs text-muted-foreground">代理地址</label>
              <Input id="network-proxy-url" type="url" placeholder="http://127.0.0.1:7890"
                disabled={saving || !settings.enabled} required={settings.enabled}
                value={settings.proxyUrl} onChange={(event) => setSettings({ ...settings, proxyUrl: event.target.value })} />
            </div>
            <div className="flex items-center justify-end gap-3">
              <Button type="button" size="sm" variant="secondary" className="settings-action" disabled={detecting || saving} aria-busy={detecting}
                icon={detecting ? <Spokes className="size-4" aria-hidden /> : undefined}
                onClick={() => void detect()}>{detecting ? "检测中…" : "自动检测"}</Button>
              <Button type="submit" size="sm" variant="secondary" className="settings-action" disabled={saving || detecting} aria-busy={saving}
                icon={saving ? <Spokes className="size-4" aria-hidden /> : undefined}>{saving ? "保存中…" : "保存"}</Button>
            </div>
            {candidates && (
              <fieldset className="space-y-2 rounded-lg border border-border p-3">
                <legend className="px-1 text-xs text-muted-foreground">检测结果</legend>
                {candidates.length === 0 ? <p role="status" className="text-xs text-muted-foreground">未找到可用的 HTTP 代理，可手动填写地址。</p> : (
                  candidates.map((candidate) => (
                    <label key={candidate.url} className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-1.5 text-sm hover:bg-muted/30">
                      <input type="radio" name="detected-proxy" value={candidate.url} className="accent-primary"
                        disabled={saving} checked={settings.enabled && settings.proxyUrl === candidate.url}
                        onChange={() => setSettings({ enabled: true, proxyUrl: candidate.url })} />
                      <span>{candidate.label}{" "}<span className="ml-2 break-all text-xs text-muted-foreground">{candidate.url}</span></span>
                    </label>
                  ))
                )}
              </fieldset>
            )}
          </form>
        ) : <p className="text-xs text-muted-foreground">{desktop ? (loadFailed ? "无法读取代理配置" : "正在读取代理配置…") : "代理配置可在桌面端使用。"}</p>}
      </UICard>
    </section>
  );
}
