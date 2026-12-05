import { useEffect, useRef, useState } from "react";
import { AppIcon, Button, Input, Select, UICard } from "rain-ui";
import { AgentSettings } from "./AgentSettings";
import { NetworkSettings } from "./NetworkSettings";
import { SshSettings } from "./SshSettings";
import type { AgentUsageSettingsProps } from "./AgentUsageSettings";
import "./settings.css";

const groups = [
  { label: "个人", items: [
    { id: "appearance", label: "外观", icon: "sun", keywords: "颜色 主题 浅色 深色" },
  ] },
  { label: "开发环境", items: [
    { id: "agents", label: "智能体", icon: "bot", keywords: "Agent CLI 模型 DeepSeek Claude Codex 思考强度 交互模式 额度 用量 余额 胶囊" },
      { id: "network", label: "网络", icon: "settings", keywords: "代理 proxy HTTP HTTPS 网络" },
    { id: "ssh", label: "SSH", icon: "terminal", keywords: "远程 主机 russh 连接 密钥 工作区" },
  ] },
] as const;
type SettingsSection = (typeof groups)[number]["items"][number]["id"];

const themes = [
  { value: "system", label: "跟随系统", leading: <AppIcon name="monitor" size={15} /> },
  { value: "light", label: "浅色", leading: <AppIcon name="sun" size={15} /> },
  { value: "dark", label: "深色", leading: <AppIcon name="moon" size={15} /> },
];

const themeKey = "firstlight.appearance";
export function SettingsPage({ active, usage, onDismissUsagePreview }: {
  active: boolean;
  usage: AgentUsageSettingsProps;
  onDismissUsagePreview: () => void;
}) {
  const heading = useRef<HTMLHeadingElement>(null);
  const content = useRef<HTMLDivElement>(null);
  const [section, setSection] = useState<SettingsSection>("appearance");
  const [search, setSearch] = useState("");
  const [theme, setTheme] = useState(() => {
    const saved = localStorage.getItem(themeKey);
    return themes.some((option) => option.value === saved) ? saved! : "dark";
  });

  useEffect(() => {
    const preferred = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const effective = theme === "system" ? (preferred.matches ? "dark" : "light") : theme;
      document.documentElement.dataset.theme = effective;
      document.documentElement.style.colorScheme = effective;
    };
    localStorage.setItem(themeKey, theme);
    apply();
    preferred.addEventListener("change", apply);
    return () => preferred.removeEventListener("change", apply);
  }, [theme]);

  useEffect(() => {
    if (active) heading.current?.focus();
  }, [active]);

  useEffect(() => { if (usage.preview) { setSection("agents"); setSearch(""); } }, [usage.preview]);

  const terms = search.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const visibleGroups = groups.map((group) => ({
    ...group,
    items: group.items.filter((item) => {
      const haystack = `${group.label} ${item.label} ${item.keywords}`.toLowerCase();
      return terms.every((term) => haystack.includes(term));
    }),
  })).filter((group) => group.items.length);

  function selectSection(next: SettingsSection) {
    if (usage.preview) onDismissUsagePreview();
    if (next !== section) content.current?.scrollTo({ top: 0 });
    setSection(next);
  }

  return (
    <section aria-labelledby="settings-heading" className={active
      ? "absolute inset-0 grid grid-cols-[clamp(180px,20vw,240px)_minmax(0,1fr)] max-[700px]:grid-cols-1 max-[700px]:grid-rows-[auto_minmax(0,1fr)]"
      : "hidden"}>
      <aside className="min-h-0 overflow-y-auto border-r border-border px-3 pb-5 pt-6 max-[700px]:border-b max-[700px]:border-r-0 max-[700px]:py-3">
        <h1 id="settings-heading" ref={heading} tabIndex={-1} className="px-2 text-xl font-semibold tracking-tight outline-none">设置</h1>
        <div className="relative mb-5 mt-4 max-[700px]:mb-2 max-[700px]:mt-2">
          <AppIcon name="search" size={15} className="pointer-events-none absolute left-3 top-1/2 z-10 -translate-y-1/2 text-muted-foreground" aria-hidden />
          <Input type="search" aria-label="搜索设置" placeholder="搜索设置" value={search}
            className="w-full pl-9"
            onChange={(event) => setSearch(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Escape" && search) {
                event.preventDefault();
                setSearch("");
              }
            }} />
        </div>
        <nav aria-label="设置分类" className="flex flex-col gap-4 max-[700px]:flex-row max-[700px]:flex-wrap max-[700px]:gap-2">
          {visibleGroups.map((group) => (
            <div key={group.label} role="group" aria-label={group.label}>
              <p className="mb-1 px-2 text-xs text-muted-foreground max-[700px]:sr-only">{group.label}</p>
              <div className="flex flex-col gap-0.5 max-[700px]:flex-row">
                {group.items.map((item) => (
                  <Button key={item.id} variant={section === item.id ? "secondary" : "ghost"}
                    aria-current={section === item.id ? "page" : undefined}
                    icon={<AppIcon name={item.icon} size={16} className="text-muted-foreground" aria-hidden />}
                    className="w-full justify-start max-[700px]:w-auto" onClick={() => selectSection(item.id)}>
                    {item.label}
                  </Button>
                ))}
              </div>
            </div>
          ))}
          {visibleGroups.length === 0 && <p role="status" className="px-2 text-xs text-muted-foreground">没有匹配的设置</p>}
        </nav>
      </aside>
      <div ref={content} className="min-h-0 min-w-0 overflow-y-auto overscroll-contain px-6 py-6 [scrollbar-gutter:stable] lg:px-10">
        <div className="mx-auto w-full max-w-[760px]">
          {section === "appearance" && (
            <section aria-labelledby="appearance-heading">
              <h2 id="appearance-heading" className="mb-6 text-xl font-semibold tracking-tight">外观</h2>
              <UICard variant="outline" className="flex flex-wrap items-center justify-between gap-3 rounded-panel px-4 py-3">
                <span className="text-sm font-medium">颜色主题</span>
                <Select aria-label="颜色主题" options={themes} value={theme} onChange={setTheme} size="sm" className="settings-select min-w-28" />
              </UICard>
            </section>
          )}
          {section === "agents" && <AgentSettings active={active} usage={usage} />}
          {section === "network" && <NetworkSettings />}
          {section === "ssh" && <SshSettings />}
        </div>
      </div>
    </section>
  );
}

