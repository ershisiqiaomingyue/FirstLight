import { AppIcon, Button, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger, Tooltip } from "rain-ui";
import type { Session } from "./types";

const futureTools = [
  ["plug", "MCP"],
  ["bot", "子智能体"],
  ["file-pen", "文件改动"],
  ["terminal", "终端"],
  ["browser", "网页预览"],
  ["smartphone", "真机面板"],
  ["bug", "组件调试"],
  ["info", "会话环境"],
] as const;

export function ConversationHeader({ session, sidebarExpanded, onToggleSidebar, onCopy, onDelete, busy }: {
  session: Session | null;
  sidebarExpanded: boolean;
  onToggleSidebar: () => void;
  onCopy: (text: string) => void;
  onDelete: (session: Session) => void;
  busy: boolean;
}) {
  const title = session?.title || "新会话";
  const toggleLabel = sidebarExpanded ? "收起对话侧栏" : "展开对话侧栏";
  return (
    <header className="conversation-header">
      <Tooltip asChild content={toggleLabel}>
        <Button type="button" variant="ghost" size="icon-sm" className="conversation-sidebar-toggle"
          aria-label={toggleLabel} aria-expanded={sidebarExpanded}
          aria-controls="conversation-sidebar" onClick={onToggleSidebar} icon={<AppIcon name="panel-left" size={15} />} />
      </Tooltip>
      <Tooltip asChild content={title}><h1 className="conversation-title">{title}</h1></Tooltip>
      <div className="conversation-header-actions" role="group" aria-label="对话工具">
        {futureTools.map(([icon, name]) => (
          <Tooltip asChild key={icon} content={name + "（暂未接入）"}>
            <span tabIndex={0} className="inline-flex [&>button]:pointer-events-none">
              <Button type="button" variant="ghost" size="icon-sm" disabled aria-label={name + "（暂未接入）"}
                icon={<AppIcon name={icon} size={14} />} />
            </span>
          </Tooltip>
        ))}
        {session && (
          <DropdownMenu>
            <Tooltip asChild content="对话操作">
              <DropdownMenuTrigger asChild>
                <Button type="button" variant="ghost" size="icon-sm" aria-label="对话操作" icon={<AppIcon name="more" />} />
              </DropdownMenuTrigger>
            </Tooltip>
            <DropdownMenuContent align="end">
              <DropdownMenuItem onSelect={() => onCopy(session.title)}>复制标题</DropdownMenuItem>
              <DropdownMenuItem onSelect={() => onCopy(session.messages
                .filter((message) => message.kind === "user" || message.kind === "assistant")
                .map((message) => message.text).join("\n\n"))}>复制对话内容</DropdownMenuItem>
              <DropdownMenuItem disabled={busy} onSelect={() => onDelete(session)}>删除对话</DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        )}
      </div>
    </header>
  );
}
