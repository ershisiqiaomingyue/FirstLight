import { useEffect, useState } from "react";
import { AppIcon, Button, Dialog, DialogContent, DialogDescription, DialogTitle, Select } from "rain-ui";
import { AgentSettings } from "./AgentSettings";

const sections = [
  { id: "appearance", label: "外观", icon: "sun" },
  { id: "agents", label: "智能体", icon: "bot" },
] as const;

const themes = [
  { value: "system", label: "跟随系统", leading: <AppIcon name="monitor" size={15} /> },
  { value: "light", label: "浅色", leading: <AppIcon name="sun" size={15} /> },
  { value: "dark", label: "深色", leading: <AppIcon name="moon" size={15} /> },
];

const themeKey = "firstlight.appearance";
export function SettingsDialog({ open, onOpenChange, onRestoreFocus }: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onRestoreFocus: () => void;
}) {
  const [section, setSection] = useState<(typeof sections)[number]["id"]>("appearance");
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

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        className="settings-dialog flex h-[min(600px,calc(100dvh-48px))] flex-col gap-0 overflow-hidden bg-popover p-0 sm:max-w-[640px]"
        onCloseAutoFocus={(event) => {
          event.preventDefault();
          onRestoreFocus();
        }}
      >
        {/* 右侧留出关闭键的位置，标题不跟它抢同一块像素。 */}
        <header className="shrink-0 border-b border-border px-6 py-4 pr-14">
          <DialogTitle className="text-sm font-semibold">设置</DialogTitle>
          <DialogDescription className="sr-only">管理 FirstLight 的外观与智能体</DialogDescription>
        </header>
        <div className="grid min-h-0 flex-1 grid-cols-[126px_minmax(0,1fr)]">
          <nav aria-label="设置导航" className="border-r border-border bg-muted/20 p-3">
            {sections.map((item) => <Button key={item.id} variant={section === item.id ? "secondary" : "ghost"}
              aria-current={section === item.id ? "page" : undefined}
              icon={<AppIcon name={item.icon} size={16} aria-hidden />}
              className="mb-1 w-full justify-start" onClick={() => setSection(item.id)}>
              {item.label}
            </Button>)}
          </nav>
          <div className="min-h-0 overflow-y-auto px-5 py-5">
            {section === "agents" ? <AgentSettings /> : (
              <section aria-labelledby="appearance-heading">
                <h2 id="appearance-heading" className="text-sm font-semibold">外观</h2>
                <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-border px-4 py-3">
                  <span className="text-xs font-medium">颜色主题</span>
                  <Select aria-label="颜色主题" options={themes} value={theme} onChange={setTheme} className="min-w-28" />
                </div>
              </section>
            )}
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
