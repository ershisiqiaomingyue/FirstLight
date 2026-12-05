import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { AppIcon, Button, Input, Select, UICard } from "rain-ui";
import { toast } from "sonner";

type SshConnection = {
  id: string;
  name: string;
  host: string;
  port: number;
  username: string;
  privateKeyPath?: string;
  knownHostsPath?: string;
  defaultRoot?: string;
};

const fields = [
  ["name", "名称", "开发机"],
  ["host", "主机", "dev.example.com"],
  ["username", "用户名", "用户名"],
  ["privateKeyPath", "私钥路径", "~/.ssh/id_ed25519"],
  ["knownHostsPath", "已知主机文件", "~/.ssh/known_hosts"],
  ["defaultRoot", "远程工作区", "/home/user/project"],
] as const;

export function SshSettings() {
  const desktop = isTauri();
  const [connections, setConnections] = useState<SshConnection[]>();
  const [selected, setSelected] = useState<string>();
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState<"test" | "save">();
  const [loadFailed, setLoadFailed] = useState(false);
  const connection = connections?.find((item) => item.id === selected);
  const valid = Boolean(connection?.name.trim() && connection.host.trim()
    && connection.username.trim() && connection.port > 0 && connection.port <= 65535);

  useEffect(() => {
    if (!desktop) return;
    let disposed = false;
    void invoke<SshConnection[]>("load_ssh_connections").then((items) => {
      if (disposed) return;
      setConnections(items);
      setSelected(items[0]?.id);
    }).catch((error) => {
      if (disposed) return;
      setLoadFailed(true);
      toast.error("无法读取 SSH 配置", { description: String(error) });
    });
    return () => { disposed = true; };
  }, [desktop]);

  function edit(patch: Partial<SshConnection>) {
    setConnections((items) => items?.map((item) => item.id === selected ? { ...item, ...patch } : item));
  }

  async function run(action: "test" | "save") {
    if (busy || !connections || (action === "test" && (!connection || !valid))) return;
    setBusy(action);
    try {
      if (action === "test") {
        await invoke("test_ssh_connection", { connection, password: password || null });
        setPassword("");
        toast.success("SSH 连接成功");
      } else {
        setConnections(await invoke<SshConnection[]>("save_ssh_connections", { connections }));
        toast.success("SSH 配置已保存");
      }
    } catch (error) {
      toast.error(action === "test" ? "SSH 连接失败" : "保存 SSH 配置失败", { description: String(error) });
    } finally {
      setBusy(undefined);
    }
  }

  return (
    <section aria-labelledby="ssh-settings-heading">
      <h2 id="ssh-settings-heading" className="mb-6 text-xl font-semibold tracking-tight">SSH</h2>
      <UICard variant="outline" className="rounded-panel p-4">
        {!connections ? (
          <p className="text-sm text-muted-foreground">
            {desktop ? (loadFailed ? "无法读取 SSH 配置" : "正在读取 SSH 配置…") : "SSH 配置可在桌面端使用。"}
          </p>
        ) : <form className="space-y-4" onSubmit={(event) => { event.preventDefault(); void run("save"); }}>
          <div className="flex flex-wrap items-center justify-between gap-2">
            {connections.length ? <Select aria-label="SSH 主机" size="sm" className="settings-select max-w-full"
              options={connections.map((item) => ({ value: item.id, label: item.name || item.host || "新主机" }))}
              disabled={!!busy} value={selected} onChange={(id) => { setSelected(id); setPassword(""); }} />
              : <span className="text-sm text-muted-foreground">暂无 SSH 主机</span>}
            <Button type="button" size="sm" variant="secondary" disabled={!!busy} className="settings-action"
              icon={<AppIcon name="plus" size={14} />}
              onClick={() => {
                const item = { id: crypto.randomUUID(), name: "", host: "", port: 22, username: "" };
                setConnections([...connections, item]);
                setSelected(item.id);
                setPassword("");
              }}>添加主机</Button>
          </div>
          {connection && <>
            <div className="grid gap-3 sm:grid-cols-2">
              {fields.map(([key, label, placeholder]) => <label key={key} className="grid gap-1.5 text-xs text-muted-foreground">
                {label}
                <Input value={connection[key] ?? ""} placeholder={placeholder} disabled={!!busy}
                  required={key === "name" || key === "host" || key === "username"}
                  onChange={(event) => edit({ [key]: event.target.value })} />
              </label>)}
              <label className="grid gap-1.5 text-xs text-muted-foreground">端口
                <Input type="number" min={1} max={65535} required disabled={!!busy} value={connection.port || ""}
                  onChange={(event) => edit({ port: Number(event.target.value) })} />
              </label>
              <label className="grid gap-1.5 text-xs text-muted-foreground">密码或私钥口令（仅用于测试）
                <Input type="password" autoComplete="off" disabled={!!busy} value={password}
                  onChange={(event) => setPassword(event.target.value)} />
              </label>
            </div>
            <p className="text-xs text-muted-foreground">测试使用 russh。请先把已核实的主机密钥加入已知主机文件。</p>
          </>}
          <div className="flex flex-wrap justify-end gap-2">
            {connection && <Button type="button" variant="ghost" size="sm" disabled={!!busy} onClick={() => {
              const remaining = connections.filter((item) => item.id !== selected);
              setConnections(remaining);
              setSelected(remaining[0]?.id);
              setPassword("");
            }}>从清单移除</Button>}
            <Button type="button" variant="secondary" size="sm" className="settings-action" disabled={!!busy || !valid}
              aria-busy={busy === "test"} onClick={() => void run("test")}>{busy === "test" ? "测试中…" : "测试连接"}</Button>
            <Button type="submit" variant="secondary" size="sm" className="settings-action" disabled={!!busy || (!!connection && !valid)}
              aria-busy={busy === "save"}>{busy === "save" ? "保存中…" : "保存"}</Button>
          </div>
        </form>}
      </UICard>
    </section>
  );
}
