import { useRef, useState, type MouseEvent } from "react";
import { ContextMenu, type ContextMenuItem } from "rain-ui";
import { AgentIcon, modelLabel } from "../pickers";
import { AppIcon, Badge, Button, Input, Tooltip } from "rain-ui";
import { BotSidebarNewMenu, BotSidebarOptionsMenu, type BotSidebarOptions } from "./BotSidebarMenus";
import { sessionMarker, visibleOrb } from "../effects";
import { StatusPill } from "../StatusPill";
import type { Session } from "../types";
import "./sidebar.css";

const iconFiles = import.meta.glob("../../../assets/bots/*.jpg", { eager: true, import: "default" }) as Record<string, string>;
const botIcons = [
  "cloud", "moon", "star", "drop", "sun", "pebble", "bubble", "bulb", "marshmallow", "planet",
  "heart", "bell", "gem", "balloon", "snow", "leaf", "donut", "book", "flower", "comet",
].map((name) => {
  const file = Object.entries(iconFiles).find(([path]) => path.endsWith(`/${name}.jpg`));
  if (!file) throw new Error(`缺少 Bot 图标 ${name}`);
  return file[1];
});

type PreviewBot = {
  name: string;
  avatar: string;
  message: string;
  time?: string;
  ageHours?: number;
  group?: boolean;
  status?: "paused" | "sleeping";
};

const previewBots: PreviewBot[] = [
  { name: "FirstLight", avatar: botIcons[0], message: "你：测试", time: "2h", ageHours: 2, group: true },
  { name: "Review", avatar: botIcons[2], message: "收到，这边正常。已把工作记录整理好。", time: "3h", ageHours: 3 },
  { name: "代码提交", avatar: botIcons[3], message: "Hi! What should I start on?", time: "1d", ageHours: 24 },
  { name: "测试", avatar: botIcons[4], message: "你是本项目的测试 Bot。", status: "paused" },
  { name: "需求与代码符合性评审", avatar: botIcons[5], message: "你是需求与代码符合性评审 Bot。" },
  { name: "代码开发", avatar: botIcons[6], message: "你是本项目的代码实现 Bot。", status: "sleeping" },
  { name: "Bot管理员", avatar: botIcons[7], message: "你好，想让我先协调哪项工作？", time: "1d", ageHours: 24 },
];

const previewProject = { name: "FirstLight", session: "Codex Chat", engineId: "codex", engineName: "Codex", time: "3h" };

export function workspaceName(path: string) {
  const parts = path.split(/[/\\]/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}

export function WorkspaceSidebar({ sessions, openedProjects, defaultWorkspace, selectedId, preview, onOpen, onAddProject, onNewSession, onRemoveProject, onDeleteSession }: {
  sessions: Session[];
  openedProjects: string[];
  defaultWorkspace: string;
  selectedId: string | undefined;
  preview: boolean;
  onOpen: (id: string) => void;
  onAddProject: () => void;
  /** 目录行上的 `+`：在这个项目里新起会话（弹窗选智能体与模型）。 */
  onNewSession: (path: string) => void;
  onRemoveProject: (path: string) => void;
  onDeleteSession: (session: Session) => void;
}) {
  const [menu, setMenu] = useState<{ x: number; y: number; trigger: HTMLElement; items: ContextMenuItem[] } | null>(null);
  function showMenu(event: MouseEvent<HTMLElement>, items: ContextMenuItem[]) {
    event.preventDefault();
    event.stopPropagation();
    setMenu({ x: event.clientX, y: event.clientY, trigger: event.currentTarget, items });
  }
  const [search, setSearch] = useState("");
  const [previewSelection, setPreviewSelection] = useState("代码提交");
  const [botOptions, setBotOptions] = useState<BotSidebarOptions>({ sort: "manual", hidePaused: false, hideSleeping: false });
  const [addedBots, setAddedBots] = useState<PreviewBot[]>([]);
  const searchRef = useRef<HTMLInputElement>(null);
  const query = search.trim().toLowerCase();
  const projects = new Map<string, Session[]>();
  if (defaultWorkspace) projects.set(defaultWorkspace, []);
  for (const path of openedProjects) {
    if (path.toLowerCase().includes(query)) projects.set(path, []);
  }
  for (const session of sessions) {
    const model = modelLabel(session.options.find((item) => item.kind === "model"));
    if (![session.workspace, session.title, session.engineName, model ?? ""].some((value) => value.toLowerCase().includes(query))) continue;
    const project = projects.get(session.workspace);
    if (project) project.push(session);
    else projects.set(session.workspace, [session]);
  }
  const bots = preview ? [...previewBots, ...addedBots].filter((bot) =>
    (!botOptions.hidePaused || bot.status !== "paused") &&
    (!botOptions.hideSleeping || bot.status !== "sleeping") &&
    (bot.name.toLowerCase().includes(query) || bot.message.toLowerCase().includes(query))) : [];
  if (botOptions.sort === "recent") {
    bots.sort((a, b) => (a.ageHours ?? Number.MAX_SAFE_INTEGER) - (b.ageHours ?? Number.MAX_SAFE_INTEGER));
  } else if (botOptions.sort === "name") {
    bots.sort((a, b) => a.name.localeCompare(b.name, "zh-CN"));
  }
  const showPreviewProject = preview &&
    [previewProject.name, previewProject.session, previewProject.engineName].some((value) => value.toLowerCase().includes(query));

  function createPreview(kind: "bot" | "group") {
    const group = kind === "group";
    const name = `${group ? "新建群组" : "新建 Bot"} ${addedBots.length + 1}`;
    setAddedBots([...addedBots, { name, group, avatar: botIcons[(addedBots.length + previewBots.length) % botIcons.length], message: "模拟预览", time: "刚刚", ageHours: 0 }]);
    setPreviewSelection(name);
    setSearch("");
  }

  return (
    <aside id="conversation-sidebar" className="workspace-sidebar" aria-label="Bot 与项目" data-preview={preview || undefined}>
      <div className="workspace-search">
        <AppIcon name="search" className="size-4" aria-hidden="true" />
        <Input ref={searchRef} type="search" aria-label="搜索 Bot 与项目" placeholder="搜索" value={search} onChange={(event) => setSearch(event.target.value)} />
      </div>
      <details className="workspace-section" open>
        <summary id="bots-heading">
          <AppIcon name="chevron-right" className="workspace-disclosure size-3.5" aria-hidden="true" />
          <span>Bots</span>
        </summary>
        {preview ? (
          <div className="workspace-section-actions">
            <Tooltip asChild content="搜索 Bot">
              <Button variant="ghost" size="icon-xs" icon={<AppIcon name="search" />} aria-label="搜索 Bot" onClick={() => searchRef.current?.focus()} />
            </Tooltip>
            <BotSidebarOptionsMenu options={botOptions} onChange={setBotOptions} />
            <BotSidebarNewMenu onCreate={createPreview} />
          </div>
        ) : null}
        {bots.length > 0 ? (
          <ul className="workspace-bots" aria-label="模拟 Bots">
            {bots.map((bot) => (
              <li key={bot.name}>
                <Tooltip asChild content={bot.message}>
                <Button
                  variant="ghost"
                  className="workspace-bot"
                  aria-pressed={previewSelection === bot.name}
                  aria-label={bot.name}
                  onClick={() => setPreviewSelection(bot.name)}
                >
                  {bot.group ? (
                    <span className="workspace-bot-group-avatar" aria-hidden="true">
                      <img src={bot.avatar} alt="" />
                      <img src={botIcons[1]} alt="" />
                      <span>+4</span>
                    </span>
                  ) : (
                    <span className="workspace-bot-avatar" aria-hidden="true"><img src={bot.avatar} alt="" /></span>
                  )}
                  <span className="workspace-bot-copy">
                    <span className="workspace-bot-heading">
                      <span className="workspace-bot-name">{bot.name}</span>
                      {bot.time ? <span className="workspace-row-time">{bot.time}</span> : null}
                    </span>
                    <span className="workspace-bot-message">{bot.message}</span>
                  </span>
                  {bot.group ? null : <AppIcon name="chevron-right" className="workspace-row-chevron size-3.5" aria-hidden="true" />}
                </Button>
                </Tooltip>
              </li>
            ))}
          </ul>
        ) : <p className="workspace-empty">{query ? "没有匹配的 Bot" : "暂无 Bot"}</p>}
      </details>
      <details className="workspace-section" open>
        <summary id="projects-heading">
          <AppIcon name="chevron-right" className="workspace-disclosure size-3.5" aria-hidden="true" />
          <span>项目</span>
        </summary>
        <div className="workspace-section-actions">
          {preview ? (
            <>
              {([{ icon: "bell", label: "项目通知" }, { icon: "sliders", label: "项目筛选" }] as const).map(({ icon, label }) => (
                <Tooltip asChild key={icon} content={`${label}（暂未接入）`}>
                  <span tabIndex={0} className="inline-flex">
                    <Button variant="ghost" size="icon-xs" icon={<AppIcon name={icon} />} aria-label={label} disabled />
                  </span>
                </Tooltip>
              ))}
            </>
          ) : null}
          <Tooltip asChild content="打开项目目录">
            <Button variant="ghost" size="icon-xs" className="workspace-add-action" icon={<AppIcon name="plus" />} aria-label="添加项目" onClick={onAddProject} />
          </Tooltip>
        </div>
        {showPreviewProject ? (
          <details className="workspace-project workspace-preview-project" aria-label="模拟项目" open>
            <summary>
              <AppIcon name="chevron-right" className="workspace-disclosure size-3.5 shrink-0" aria-hidden="true" />
              <span className="workspace-project-icon"><AppIcon name="folder" className="size-3" aria-hidden="true" /></span>
              <span>{previewProject.name}</span>
            </summary>
            <ul>
              <li>
                <Button
                  variant="ghost"
                  className="workspace-session"
                  aria-pressed={previewSelection === previewProject.session}
                  onClick={() => setPreviewSelection(previewProject.session)}
                >
                  <span className="workspace-session-status" aria-hidden="true" />
                  <span className="workspace-session-copy">
                    <span className="truncate">{previewProject.session}</span>
                    <ConversationAgent id={previewProject.engineId} name={previewProject.engineName} />
                  </span>
                  <span className="workspace-row-time">{previewProject.time}</span>
                </Button>
              </li>
            </ul>
          </details>
        ) : null}
        {projects.size === 0 && !showPreviewProject ? <p className="workspace-empty">{query ? "没有匹配的项目" : "暂无项目"}</p> : null}
        {[...projects].map(([path, items]) => (
          <details className="workspace-project" key={path} open>
            <summary onContextMenu={(event) => showMenu(event, [
              { label: "新建对话", icon: <AppIcon name="plus" size={15} />, onSelect: () => onNewSession(path) },
              ...(path === defaultWorkspace ? [] : [{
                label: "删除项目",
                icon: <AppIcon name="trash" size={15} />,
                danger: true,
                onSelect: () => onRemoveProject(path),
              }]),
            ])}>
              <AppIcon name="chevron-right" className="workspace-disclosure size-3.5 shrink-0" aria-hidden="true" />
              <AppIcon name="folder" className="size-3.5 shrink-0" aria-hidden="true" />
              <Tooltip asChild content={path}>
                <span className="truncate">{path === defaultWorkspace ? "默认工作区" : workspaceName(path)}</span>
              </Tooltip>
              {/* 目录行上的加号：在这个项目里新起一个会话，先挑智能体和模型。
                  它在 summary 里，不挡住冒泡的话点一下会把目录折叠掉。 */}
              <Tooltip asChild content="新建会话">
              <Button
                variant="ghost"
                size="icon-xs"
                className="workspace-add-action workspace-project-add"
                icon={<AppIcon name="plus" />}
                aria-label={`在 ${workspaceName(path)} 中新建会话`}
                onClick={(event) => {
                  event.preventDefault();
                  event.stopPropagation();
                  onNewSession(path);
                }}
              />
              </Tooltip>
            </summary>
            {items.length === 0 ? <p className="workspace-empty">暂无对话</p> : null}
            <ul>
              {items.map((item) => {
                const marker = sessionMarker(item.phase);
                const orb = visibleOrb(item.phase, item.orb);
                const model = modelLabel(item.options.find((option) => option.kind === "model"));
                const details = [item.title, item.engineName, model, orb ? item.phaseLabel || "运行中" : marker].filter(Boolean).join(" · ");
                return (
                  <li key={item.id}>
                    <Tooltip asChild content={details}>
                    <Button
                      variant="ghost"
                      className="workspace-session"
                      aria-current={item.id === selectedId ? "page" : undefined}
                      onClick={() => onOpen(item.id)}
                      onContextMenu={(event) => showMenu(event, [
                        { label: "删除对话", icon: <AppIcon name="trash" size={15} />, danger: true, onSelect: () => onDeleteSession(item) },
                      ])}
                    >
                      <span className="workspace-session-status">
                        {orb ? <StatusPill state={orb} label={item.phaseLabel || "运行中"} size="nav" /> : null}
                      </span>
                      <span className="workspace-session-copy">
                        <span className="truncate">{item.title}</span>
                        <ConversationAgent id={item.engineId} name={item.engineName}
                          model={model} />
                      </span>
                      {marker && !orb ? <Badge variant="warning">{marker}</Badge> : null}
                    </Button>
                    </Tooltip>
                  </li>
                );
              })}
            </ul>
          </details>
        ))}
      </details>
      {menu && <ContextMenu {...menu} label="对话导航操作" onClose={() => setMenu(null)} />}
    </aside>
  );
}

function ConversationAgent({ id, name, model }: { id: string; name: string; model?: string }) {
  return (
    <span className="workspace-session-agent">
      <AgentIcon id={id} />
      <span className="truncate">{name}</span>
      {model && <span className="truncate">· {model}</span>}
    </span>
  );
}
