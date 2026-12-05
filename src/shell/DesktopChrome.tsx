import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useState, type ComponentProps } from "react";
import {
  AppIcon, Button, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
  Popover, PopoverContent, PopoverTrigger, Tooltip,
} from "rain-ui";
import type { UsageEndpoints, UsageProviderId } from "./usagePreferences";
import { AgentUsage } from "./AgentUsage";
import { DebugPanel } from "./DebugPanel";

const destinations = {
  home: { label: "主页", icon: "home" },
  artifacts: { label: "产物", icon: "layers" },
  learn: { label: "学习", icon: "bookmark" },
  settings: { label: "设置", icon: "settings" },
} as const;
export type Surface = keyof typeof destinations;

type NavigationProps = {
  surface: Surface;
  onNavigate: (surface: Surface) => void;
};

export function DesktopMenu({ surface, onNavigate, onNew, debug }: NavigationProps & {
  onNew: () => void;
  debug: Omit<ComponentProps<typeof DebugPanel>, "onClose">;
}) {
  const desktop = isTauri();
  const [debugOpen, setDebugOpen] = useState(false);
  const windowActions = [
    { label: "最小化", icon: "minus", run: () => getCurrentWindow().minimize() },
    { label: "最大化或还原", icon: "square", run: () => getCurrentWindow().toggleMaximize() },
    { label: "关闭窗口", icon: "close", run: () => getCurrentWindow().close() },
  ] as const;

  return (
    <header className="desktop-menu" aria-label="窗口菜单">
      <span className="desktop-wordmark" data-tauri-drag-region>FirstLight</span>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="sm">文件</Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          <DropdownMenuItem onSelect={onNew}>新建对话</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="sm">视图</Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          {(Object.keys(destinations) as Surface[]).map((id) => (
            <DropdownMenuItem key={id} onSelect={() => onNavigate(id)} aria-current={surface === id ? "page" : undefined}>
              {destinations[id].label}
            </DropdownMenuItem>
          ))}
        </DropdownMenuContent>
      </DropdownMenu>
      <div className="desktop-drag-region" data-tauri-drag-region />
      <Popover open={debugOpen} onOpenChange={setDebugOpen}>
        <Tooltip asChild content="Debug">
        <PopoverTrigger asChild>
          <Button
            variant="ghost"
            size="icon"
            className="desktop-debug"
            aria-label="Debug"
            icon={<AppIcon name="bug" className="size-3.5" aria-hidden="true" />}
          />
        </PopoverTrigger>
        </Tooltip>
        <PopoverContent align="end" sideOffset={8}
          className="max-h-[var(--radix-popover-content-available-height)] w-80 overflow-y-auto p-2" aria-label="组件调试">
          <DebugPanel {...debug} onClose={() => setDebugOpen(false)} />
        </PopoverContent>
      </Popover>
      <div className="desktop-window-actions">
        {windowActions.map(({ label, icon, run }) => {
          const button = <Button
            variant="ghost"
            icon={<AppIcon name={icon} className="size-3.5" aria-hidden="true" />}
            aria-label={label}
            disabled={!desktop}
            onClick={() => { void run().catch(console.error); }}
          />;
          return <Tooltip asChild key={label} content={desktop ? label : `${label}仅在桌面端可用`}>
            {desktop ? button : <span tabIndex={0} className="inline-flex [&>button]:pointer-events-none">{button}</span>}
          </Tooltip>;
        })}
      </div>
    </header>
  );
}

export function DesktopNavigation({ surface, onNavigate, usageProviders, usageEndpoints, usagePreview, onDismissUsagePreview }: NavigationProps & {
  usageProviders: UsageProviderId[];
  usageEndpoints: UsageEndpoints;
  usagePreview: boolean;
  onDismissUsagePreview: () => void;
}) {
  return (
    <nav className="desktop-navigation" aria-label="主导航">
      {(["home"] as const).map((id) => (
        <Tooltip asChild content={destinations[id].label} key={id}>
        <Button
          variant="ghost"
          className="desktop-nav-item"
          data-destination={id}
          aria-label={destinations[id].label}
          aria-current={surface === id ? "page" : undefined}
          onClick={() => onNavigate(id)}
          icon={<AppIcon name={destinations[id].icon} className="size-[17px]" aria-hidden="true" />}
        />
        </Tooltip>
      ))}
      <div className="desktop-nav-bottom">
        <AgentUsage providers={usageProviders} endpoints={usageEndpoints} preview={usagePreview} onDismissPreview={onDismissUsagePreview} />
        <Tooltip asChild content="设置">
          <Button variant="ghost" size="icon" className="desktop-nav-item"
            data-destination="settings"
            aria-label="设置"
            aria-current={surface === "settings" ? "page" : undefined}
            onClick={() => onNavigate("settings")}
            icon={<AppIcon name="settings" className="size-[17px]" aria-hidden />}
          />
        </Tooltip>
      </div>
    </nav>
  );
}
