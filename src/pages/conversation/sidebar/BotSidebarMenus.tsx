import {
  AppIcon, Button, DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
  DropdownMenuLabel, DropdownMenuPortal, DropdownMenuRadioGroup, DropdownMenuRadioItem,
  DropdownMenuSeparator, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger, Tooltip,
} from "rain-ui";

const sorts = { manual: "手动", recent: "最近活动", name: "名称" } as const;

export interface BotSidebarOptions {
  sort: keyof typeof sorts;
  hidePaused: boolean;
  hideSleeping: boolean;
}

export function BotSidebarOptionsMenu({ options, onChange }: {
  options: BotSidebarOptions;
  onChange: (options: BotSidebarOptions) => void;
}) {
  return (
    <DropdownMenu>
      <Tooltip asChild content="筛选 Bot">
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon-xs" icon={<AppIcon name="sliders" />} aria-label="筛选 Bot" />
      </DropdownMenuTrigger>
      </Tooltip>
      <DropdownMenuContent side="right" align="start" sideOffset={8} className="bot-sidebar-menu w-72" aria-label="Bot 选项">
        <DropdownMenuLabel>Bot 选项</DropdownMenuLabel>
        <DropdownMenuSub>
          <DropdownMenuSubTrigger>
            <span className="flex-1">排序方式</span>
            <span className="bot-menu-value">{sorts[options.sort]}</span>
          </DropdownMenuSubTrigger>
          <DropdownMenuPortal>
            <DropdownMenuSubContent sideOffset={6} className="bot-sidebar-menu w-36" aria-label="排序方式">
              <DropdownMenuRadioGroup value={options.sort}>
                {(Object.keys(sorts) as BotSidebarOptions["sort"][]).map((sort) => (
                  <DropdownMenuRadioItem key={sort} value={sort} onSelect={() => onChange({ ...options, sort })}>
                    {sorts[sort]}
                  </DropdownMenuRadioItem>
                ))}
              </DropdownMenuRadioGroup>
            </DropdownMenuSubContent>
          </DropdownMenuPortal>
        </DropdownMenuSub>
        <DropdownMenuSeparator />
        <DropdownMenuLabel>筛选条件</DropdownMenuLabel>
        <DropdownMenuCheckboxItem
          checked={options.hidePaused}
          className="bot-menu-filter"
          onSelect={(event) => event.preventDefault()}
          onCheckedChange={(hidePaused) => onChange({ ...options, hidePaused })}
        >
          <AppIcon name="pause" aria-hidden="true" />
          <span className="flex-1">隐藏已暂停的 Bots</span>
          <span className="bot-menu-switch" aria-hidden="true" />
        </DropdownMenuCheckboxItem>
        <DropdownMenuCheckboxItem
          checked={options.hideSleeping}
          className="bot-menu-filter"
          onSelect={(event) => event.preventDefault()}
          onCheckedChange={(hideSleeping) => onChange({ ...options, hideSleeping })}
        >
          <AppIcon name="moon" aria-hidden="true" />
          <span className="flex-1">隐藏休眠的工作者</span>
          <span className="bot-menu-switch" aria-hidden="true" />
        </DropdownMenuCheckboxItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function BotSidebarNewMenu({ onCreate }: { onCreate: (kind: "bot" | "group") => void }) {
  return (
    <DropdownMenu>
      <Tooltip asChild content="添加 Bot">
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon-xs" icon={<AppIcon name="plus" />} aria-label="添加 Bot" />
      </DropdownMenuTrigger>
      </Tooltip>
      <DropdownMenuContent side="right" align="start" sideOffset={8} className="bot-sidebar-menu w-44" aria-label="新增 Bot 或群组">
        <DropdownMenuSub>
          <DropdownMenuSubTrigger><AppIcon name="bot" aria-hidden="true" />新建 Bot</DropdownMenuSubTrigger>
          <DropdownMenuPortal>
            <DropdownMenuSubContent sideOffset={6} className="bot-sidebar-menu w-44" aria-label="新建 Bot">
              <DropdownMenuItem onSelect={() => onCreate("bot")}><AppIcon name="plus" aria-hidden="true" />从空白开始</DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem disabled><AppIcon name="layout-grid" aria-hidden="true" />浏览模板</DropdownMenuItem>
              <DropdownMenuItem disabled><AppIcon name="link" aria-hidden="true" />从链接创建…</DropdownMenuItem>
              <DropdownMenuItem disabled><AppIcon name="download" aria-hidden="true" />从其他应用导入…</DropdownMenuItem>
            </DropdownMenuSubContent>
          </DropdownMenuPortal>
        </DropdownMenuSub>
        <DropdownMenuItem onSelect={() => onCreate("group")}><AppIcon name="layers" aria-hidden="true" />新建群组</DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
