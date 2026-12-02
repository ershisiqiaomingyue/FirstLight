import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useRef, useState } from "react";
import {
  AppIcon, Avatar, AvatarFallback, Button, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
  Popover, PopoverContent, PopoverTrigger,
  UICheckbox,
} from "rain-ui";
import { SettingsDialog } from "../pages/settings/SettingsDialog";

const destinations = {
  home: { label: "主页", icon: "home" },
  artifacts: { label: "产物", icon: "layers" },
  learn: { label: "学习", icon: "bookmark" },
} as const;
export type Surface = keyof typeof destinations;

type NavigationProps = {
  surface: Surface;
  onNavigate: (surface: Surface) => void;
};

export function DesktopMenu({ surface, onNavigate, onNew, preview, onPreviewChange }: NavigationProps & {
  onNew: () => void;
  preview: boolean;
  onPreviewChange: (enabled: boolean) => void;
}) {
  const desktop = isTauri();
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
      <Popover>
        <PopoverTrigger asChild>
          <Button
            variant="ghost"
            size="sm"
            className="desktop-debug"
            title="组件调试"
            icon={<AppIcon name="bug" className="size-3.5" aria-hidden="true" />}
          >
            Debug
          </Button>
        </PopoverTrigger>
        <PopoverContent align="end" sideOffset={8} className="w-52 p-2" aria-label="组件调试">
          <p className="px-2 py-1 text-xs font-medium text-muted-foreground">组件调试</p>
          <label className="desktop-debug-option">
            <UICheckbox checked={preview} onCheckedChange={(checked) => onPreviewChange(checked === true)} />
            <span>对话导航内容</span>
          </label>
        </PopoverContent>
      </Popover>
      <div className="desktop-window-actions">
        {windowActions.map(({ label, icon, run }) => (
          <Button
            key={label}
            variant="ghost"
            icon={<AppIcon name={icon} className="size-3.5" aria-hidden="true" />}
            aria-label={label}
            title={label}
            disabled={!desktop}
            onClick={() => { void run().catch(console.error); }}
          />
        ))}
      </div>
    </header>
  );
}

export function DesktopNavigation({ surface, onNavigate, beamEnabled, onBeamChange }: NavigationProps & {
  beamEnabled: boolean;
  onBeamChange: (enabled: boolean) => void;
}) {
  const [accountOpen, setAccountOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const avatarButton = useRef<HTMLButtonElement>(null);

  return (
    <nav className="desktop-navigation" aria-label="主导航">
      {(Object.keys(destinations) as Surface[]).map((id) => (
        <Button
          key={id}
          variant="ghost"
          className="desktop-nav-item"
          data-destination={id}
          aria-label={destinations[id].label}
          title={destinations[id].label}
          aria-current={surface === id ? "page" : undefined}
          onClick={() => onNavigate(id)}
          icon={<AppIcon name={destinations[id].icon} className="size-[17px]" aria-hidden="true" />}
        />
      ))}
      <Popover open={accountOpen} onOpenChange={setAccountOpen}>
        <PopoverTrigger asChild>
          <Button
            ref={avatarButton}
            variant="ghost"
            size="icon"
            className="desktop-nav-item"
            aria-label="本机用户"
            title="本机用户"
          >
            <LocalAvatar />
          </Button>
        </PopoverTrigger>
        <PopoverContent
          side="right"
          align="end"
          sideOffset={10}
          className="w-44 p-3"
          aria-label="本机用户"
          onCloseAutoFocus={(event) => {
            if (settingsOpen) event.preventDefault();
          }}
        >
          <div className="flex items-center gap-2 text-sm font-medium">
            <LocalAvatar />
            <span>本机用户</span>
          </div>
          <Button
            variant="ghost"
            className="mt-2 w-full justify-start"
            icon={<AppIcon name="settings" aria-hidden="true" />}
            onClick={() => {
              setAccountOpen(false);
              setSettingsOpen(true);
            }}
          >
            设置
          </Button>
        </PopoverContent>
      </Popover>
      <SettingsDialog
        open={settingsOpen}
        onOpenChange={setSettingsOpen}
        onRestoreFocus={() => avatarButton.current?.focus()}
        beamEnabled={beamEnabled}
        onBeamChange={onBeamChange}
      />
    </nav>
  );
}

function LocalAvatar() {
  return (
    <Avatar className="size-6" aria-hidden="true">
      <AvatarFallback className="bg-transparent text-secondary-foreground">
        <AppIcon name="user" className="size-4" />
      </AvatarFallback>
    </Avatar>
  );
}
