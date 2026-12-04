import { AppIcon, Button, Tooltip } from "rain-ui";
import type { ReactNode } from "react";
import type { Session } from "./types";
import { dshChildName, type DshChild } from "./DshActivity";
import { DshChildPicker } from "./DshChildPicker";

const futureTools = [
  ["terminal", "终端"],
] as const;

export function ConversationHeader({ session, sidebarExpanded, onToggleSidebar, previewVisible, onTogglePreview,
  childrenAgents = [], selectedChild, onSelectChild, onReturnToConversation, onStopChild, childStopping,
  backgroundTasks = [], onSelectTask, renderCommandDetails }: {
  session: Session | null;
  sidebarExpanded: boolean;
  onToggleSidebar: () => void;
  previewVisible: boolean;
  onTogglePreview: () => void;
  childrenAgents?: DshChild[];
  selectedChild?: DshChild;
  onSelectChild: (child: DshChild) => void;
  onReturnToConversation: () => void;
  onStopChild?: () => void;
  childStopping?: boolean;
  backgroundTasks?: (DshChild & { kind: "command" | "subagent" })[];
  onSelectTask: (task: DshChild) => void;
  renderCommandDetails: (task: DshChild) => ReactNode;
}) {
  const title = session?.title || "新会话";
  const sidebarLabel = sidebarExpanded ? "收起对话侧栏" : "展开对话侧栏";
  const previewLabel = previewVisible ? "收起文件预览" : "展开文件预览";
  const commands = backgroundTasks.filter((task) => task.kind === "command");
  const subagents = backgroundTasks.filter((task) => task.kind === "subagent");
  return (
    <header className="conversation-header">
      <div className="conversation-header-heading">
      <Tooltip asChild content={sidebarLabel}>
        <Button type="button" variant="ghost" size="icon-sm" className="conversation-sidebar-toggle"
          aria-label={sidebarLabel} aria-expanded={sidebarExpanded}
          aria-controls="conversation-sidebar" onClick={onToggleSidebar} icon={<AppIcon name="panel-left" size={15} />} />
      </Tooltip>
      {selectedChild ? (
        <nav className="conversation-breadcrumb" aria-label="对话位置">
          <button type="button" aria-label={`返回对话 ${title}`} onClick={onReturnToConversation}>{title}</button>
          <span aria-hidden="true">/</span>
          <h1 className="conversation-title" aria-current="page">{dshChildName(selectedChild)}</h1>
        </nav>
      ) : <h1 className="conversation-title">{title}</h1>}
      </div>
      {(childrenAgents.length > 0 || backgroundTasks.length > 0) && (
        <div className="conversation-task-pickers">
          {childrenAgents.length > 0 && <DshChildPicker key={session?.id}
            children={childrenAgents} connected={session?.connected ?? false} selectedId={selectedChild?.id}
            onSelect={onSelectChild} />}
          {subagents.length > 0 && <DshChildPicker key={`agents-${session?.id}`}
            children={subagents} connected={session?.connected ?? false} selectedId={selectedChild?.id}
            statusLabel={(task) => task.outcome ?? "状态未确认"} onSelect={onSelectTask}
            renderDetails={renderCommandDetails} />}
          {commands.length > 0 && <DshChildPicker key={`commands-${session?.id}`}
            children={commands} connected={session?.connected ?? false} noun="后台命令" icon="terminal"
            statusLabel={(task) => task.outcome ?? "状态未确认"} onSelect={onSelectTask} />}
        </div>
      )}
      <div className="conversation-header-actions" role="group" aria-label="对话工具">
        {onStopChild && <Tooltip asChild content={childStopping ? "正在停止子智能体" : "停止子智能体"}>
          <Button type="button" variant="ghost" size="icon-sm" aria-label="停止子智能体"
            disabled={childStopping} onClick={onStopChild} icon={<AppIcon name="square-fill" size={14} />} />
        </Tooltip>}
        {futureTools.map(([icon, name]) => (
          <Tooltip asChild key={icon} content={name + "（暂未接入）"}>
            <span tabIndex={0} className="inline-flex [&>button]:pointer-events-none">
              <Button type="button" variant="ghost" size="icon-sm" disabled aria-label={name + "（暂未接入）"}
                icon={<AppIcon name={icon} size={14} />} />
            </span>
          </Tooltip>
        ))}
        <Tooltip asChild content={previewLabel}>
          <Button type="button" variant="ghost" size="icon-sm" className="conversation-preview-toggle"
            aria-label={previewLabel} aria-pressed={previewVisible} onClick={onTogglePreview}
            icon={<AppIcon name="panel-left" className="is-right-panel-icon" size={15} />} />
        </Tooltip>
      </div>
    </header>
  );
}
