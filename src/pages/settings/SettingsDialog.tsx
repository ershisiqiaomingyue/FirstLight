import { useState } from "react";
import { AppIcon, Dialog, DialogContent, DialogDescription, DialogTitle, Switch } from "rain-ui";
import { AgentSettings } from "./AgentSettings";

const categories = [
  { id: "appearance", label: "外观", icon: "sun" },
  { id: "agents", label: "智能体", icon: "bot" },
] as const;

type Category = (typeof categories)[number]["id"];

export function SettingsDialog({ open, onOpenChange, onRestoreFocus, beamEnabled, onBeamChange }: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onRestoreFocus: () => void;
  beamEnabled: boolean;
  onBeamChange: (enabled: boolean) => void;
}) {
  const [category, setCategory] = useState<Category>("appearance");

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        className="flex h-[min(560px,calc(100dvh-48px))] flex-col gap-0 overflow-hidden bg-popover p-0 sm:max-w-[760px]"
        onCloseAutoFocus={(event) => {
          event.preventDefault();
          onRestoreFocus();
        }}
      >
        <header className="border-b border-border px-6 py-5">
          <DialogTitle>设置</DialogTitle>
          <DialogDescription className="sr-only">管理 FirstLight 的偏好。</DialogDescription>
        </header>
        <div className="grid min-h-0 flex-1 grid-cols-[152px_minmax(0,1fr)]">
          <aside className="overflow-y-auto bg-muted/20 px-3 py-4" aria-label="设置分类">
            <nav className="flex flex-col gap-0.5">
              {categories.map((item) => (
                <button
                  key={item.id}
                  type="button"
                  aria-current={category === item.id ? "page" : undefined}
                  onClick={() => setCategory(item.id)}
                  className={
                    category === item.id
                      ? "flex items-center gap-2 rounded-control bg-secondary px-3 py-2 text-sm text-secondary-foreground"
                      : "flex items-center gap-2 rounded-control px-3 py-2 text-sm text-muted-foreground hover:bg-secondary/60 hover:text-foreground"
                  }
                >
                  <AppIcon name={item.icon} className="size-4" aria-hidden="true" />
                  {item.label}
                </button>
              ))}
            </nav>
          </aside>
          <section className="overflow-y-auto px-6 py-5">
            {category === "appearance" ? (
              <div className="flex flex-col gap-4">
                <div>
                  <h2 id="settings-appearance" className="text-base font-semibold">外观</h2>
                </div>
                <div className="flex items-center justify-between gap-4 rounded-panel border border-border px-4 py-3">
                  <div>
                    <p id="beam-label" className="text-sm font-medium">边框光效</p>
                    <p id="beam-description" className="mt-1 text-xs text-muted-foreground">控制输入框和发送按钮的动态边缘。</p>
                  </div>
                  <Switch
                    aria-labelledby="beam-label"
                    aria-describedby="beam-description"
                    checked={beamEnabled}
                    onCheckedChange={onBeamChange}
                  />
                </div>
              </div>
            ) : (
              <AgentSettings />
            )}
          </section>
        </div>
      </DialogContent>
    </Dialog>
  );
}
