import { Fragment, useState } from "react";
import { useFullAccessConfirm } from "./FullAccessDialog";
import {
  AppIcon, Button, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel,
  DropdownMenuPortal, DropdownMenuRadioGroup,
  DropdownMenuRadioItem, DropdownMenuSub, DropdownMenuSubContent,
  DropdownMenuSubTrigger, DropdownMenuTrigger, DropdownMenuSeparator, ProviderLogo, PROVIDER_NAMES, Select, Spinner, Tooltip,
  type ProviderId, type SelectOption,
} from "rain-ui";
import type { Engine, Option } from "./types";

const brands: Partial<Record<string, ProviderId>> = {
  codex: "openai", claude: "anthropic", gemini: "gemini", dsh: "deepseek", deepseek: "deepseek",
  grok: "grok", workbuddy: "workbuddy", kimi: "kimi", qoder: "qoder", zcode: "zcode", opencode: "opencode",
};

const providerAliases: Array<[string, ProviderId]> = [
  ["deepseek", "deepseek"], ["glm", "glm"], ["zhipu", "glm"],
  ["qwen", "qwen"], ["dashscope", "qwen"], ["alibaba", "qwen"],
  ["kimi", "kimi"], ["moonshot", "kimi"], ["openai", "openai"],
  ["anthropic", "anthropic"], ["claude", "anthropic"],
  ["gemini", "gemini"], ["google", "gemini"], ["grok", "grok"],
  ["xai", "grok"], ["mimo", "mimo"], ["workbuddy", "workbuddy"],
];

function providerFromGroup(group?: string): ProviderId | undefined {
  if (!group) return undefined;
  const normalized = group.toLowerCase().replace(/[^a-z0-9]/g, "");
  return providerAliases.find(([alias]) => normalized.includes(alias))?.[1];
}

function modelProvider(group: string | null, label: string, value: string): ProviderId | undefined {
  // dsh 的选项分组在不同后端版本里可能是显示名、provider id，或泛化的 API 名；
  // 再用模型显示名和值兜底，这样 GLM、DeepSeek 等仍会显示各自品牌标。
  return providerFromGroup([group, label, value].filter(Boolean).join(" "));
}

export function AgentIcon({ id, size = 15 }: { id: string; size?: number }) {
  const brand = brands[id] ?? brands[id.replace(/-(acp|code|cli)$/, "")];
  return brand ? <ProviderLogo provider={brand} size={size} /> : <AppIcon name="bot" size={size} aria-hidden />;
}

const modeLabels: Record<string, string> = {
  default: "默认", acceptedits: "接受编辑", plan: "计划模式",
  bypasspermissions: "跳过权限确认", dontask: "不询问",
  ask: "询问确认", build: "执行模式", auto: "自动",
  accept: "接受编辑", normal: "默认", delegate: "委托模式",
  yolo: "自动批准", autoedit: "自动编辑",
  readonly: "只读", workspacewrite: "工作区可写",
  agent: "智能体模式", agentfullaccess: "智能体完全访问", fullaccess: "完全访问",
  dangerfullaccess: "完全访问",
};

const effortLabels: Record<string, string> = {
  default: "默认", off: "关闭", low: "低", medium: "中", high: "高",
  xhigh: "极高", max: "最大", ultra: "超强",
};

export function optionChoices(option: Option, engineId?: string): SelectOption[] {
  const choices = option.choices.map((choice) => {
    const provider = option.kind === "model"
      ? modelProvider(choice.group, choice.label, choice.value)
      : undefined;
    const group = option.kind === "model"
      ? choice.group || provider
        ? {
            id: choice.groupId || provider || choice.group!,
            label: choice.group || (provider ? PROVIDER_NAMES[provider] : "其他模型"),
          }
        : undefined
      : undefined;
    const label = option.kind === "mode"
      ? modeLabels[choice.value.toLowerCase().replace(/[^a-z]/g, "")] ??
        modeLabels[choice.label.toLowerCase().replace(/[^a-z]/g, "")] ?? choice.label
      : option.kind === "effort" ? effortLabels[choice.value] ?? choice.label : choice.label;
    return {
      value: choice.value,
      label,
      leading: option.kind === "model" && engineId
        ? provider
          ? <ProviderLogo provider={provider} size={15} />
          : <AgentIcon id={engineId} />
        : undefined,
      group,
    };
  });
  if (option.kind !== "model") return choices;

  // Rain UI Select 将连续的 group 渲染成分段；按 provider 首次出现顺序稳定归拢，
  // 保留每条 ACP 原始值，避免同名模型或重复 provider 被覆盖。
  const groupOrder = new Map<string, number>();
  for (const choice of choices) {
    const id = choice.group?.id ?? "__ungrouped__";
    if (!groupOrder.has(id)) groupOrder.set(id, groupOrder.size);
  }
  return choices
    .map((choice, index) => ({ choice, index }))
    .sort((a, b) => {
      const aGroup = a.choice.group?.id ?? "__ungrouped__";
      const bGroup = b.choice.group?.id ?? "__ungrouped__";
      return groupOrder.get(aGroup)! - groupOrder.get(bGroup)! || a.index - b.index;
    })
    .map(({ choice }) => choice);
}

export function modelLabel(option?: Option) {
  return option?.choices.find((choice) => choice.value === option.current)?.label;
}

/** 将引擎提供的模型按 provider 归组；同名模型跨 provider 时保留各自选项和值。 */
function groupModelChoices(choices: SelectOption[]) {
  const groups = new Map<string, { label: string; choices: SelectOption[] }>();
  for (const choice of choices) {
    const id = choice.group?.id ?? "__ungrouped__";
    const group = groups.get(id) ?? {
      label: choice.group?.label ?? "其他模型",
      choices: [],
    };
    group.choices.push(choice);
    groups.set(id, group);
  }
  return [...groups.entries()].map(([id, group]) => ({ id, ...group }));
}

export function engineSelectOptions(engines: Engine[]): SelectOption[] {
  return [...engines]
    .sort((a, b) => Number(a.status !== "ready") - Number(b.status !== "ready"))
    .map((engine) => ({
      label: engine.name,
      value: engine.id,
      leading: <AgentIcon id={engine.id} />,
      description: engine.status === "ready" ? undefined : engine.detail,
      disabled: engine.status !== "ready",
    }));
}

type AgentPickerProps = {
  engines: Engine[];
  value: string;
  disabled?: boolean;
  inDialog?: boolean;
  onChange: (engineId: string) => void;
};

export function AgentPicker({ engines, value, disabled, inDialog, onChange }: AgentPickerProps) {
  return (
    <Select
      options={engineSelectOptions(engines)}
      value={value}
      onChange={onChange}
      size={inDialog ? "md" : "sm"}
      disabled={disabled}
      placeholder="选择智能体"
      aria-label="选择智能体"
      className={inDialog ? "w-full" : "prompt-control prompt-agent-control w-auto max-w-44 rounded-full shadow-none"}
    />
  );
}

type ControlProps = {
  disabled: boolean;
  onOptionChange: (id: string, value: string) => void;
};

export function ModePicker({ mode, disabled, onOptionChange }: ControlProps & { mode: Option }) {
  const { request, dialog } = useFullAccessConfirm();
  const choices = optionChoices(mode);
  return (
    <>
      <Select
        options={choices}
        value={mode.current}
        onChange={(value) => {
          const label = choices.find((choice) => choice.value === value)?.label;
          request(mode.kind, value, typeof label === "string" ? label : undefined, () => onOptionChange(mode.id, value));
        }}
        size="sm"
        disabled={disabled}
        aria-label={mode.id === "permission" ? "权限" : "交互模式"}
        placeholder={mode.id === "permission" ? "权限" : "交互模式"}
        className="prompt-control prompt-mode-control w-auto max-w-40 rounded-full shadow-none"
      />
      {dialog}
    </>
  );
}

export function ModelPicker({ engineId, model, effort, effortHint, disabled, loading, onRefresh, onOptionChange }: ControlProps & {
  engineId: string;
  model?: Option;
  effort?: Option;
  effortHint?: string;
  loading?: boolean;
  onRefresh: () => void;
}) {
  const [openSubmenu, setOpenSubmenu] = useState<string | null>(null);
  if (!model && !effort) {
    return (
      <Tooltip asChild content={loading ? "正在读取智能体的模型列表" : "没有加载到模型，点击重试"}>
        <span className="inline-flex shrink-0">
          <Button variant="secondary" size="sm" disabled={disabled || loading} onClick={onRefresh}
            aria-label={loading ? "正在读取模型" : "重新读取模型"}
            icon={<AgentIcon id={engineId} />}
            className="prompt-control prompt-model-control max-w-44 rounded-full">
            <span className="truncate">{loading ? "读取模型中" : "重新读取模型"}</span>
            {loading ? <Spinner size={13} /> : <AppIcon name="refresh" size={12} aria-hidden />}
          </Button>
        </span>
      </Tooltip>
    );
  }
  const submenuSpacing = {
    sideOffset: 4,
    collisionPadding: 12,
    sticky: "always",
  } as const;

  function submenuState(id: string) {
    return {
      open: openSubmenu === id,
      onOpenChange: (open: boolean) => {
        setOpenSubmenu((current) => open ? id : current === id ? null : current);
      },
    };
  }
  return (
    <DropdownMenu onOpenChange={(open) => { if (!open) setOpenSubmenu(null); }}>
      <Tooltip asChild content={disabled ? "对话运行中暂不可切换模型或思考强度" : "模型与思考强度"}>
      <span className="inline-flex min-w-0" tabIndex={disabled ? 0 : undefined}>
      <DropdownMenuTrigger asChild>
        <Button variant="secondary" size="sm" disabled={disabled} aria-label="模型与思考强度"
          icon={<AgentIcon id={engineId} />} className="prompt-control prompt-model-control max-w-44 rounded-full">
          <span className="truncate">{modelLabel(model) ?? (model ? "选择模型" : "思考强度")}</span>
          <AppIcon name="chevron-down" size={12} aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      </span>
      </Tooltip>
      <DropdownMenuContent align="end" side="top" sideOffset={6} collisionPadding={12} className="min-w-36">
        {[model, effort].map((option) => option && option.choices.length > 0 ? (
          <DropdownMenuSub key={option.id} {...submenuState(option.id)}>
            <DropdownMenuSubTrigger>{option.kind === "model" ? "模型" : "思考强度"}</DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent {...submenuSpacing}
                className="conversation-model-submenu max-h-[min(18rem,var(--radix-dropdown-menu-content-available-height))] min-w-40 overflow-y-auto">
                <DropdownMenuRadioGroup value={option.current} onValueChange={(value) => onOptionChange(option.id, value)}>
                  {option.kind === "model"
                    ? groupModelChoices(optionChoices(option, engineId)).map((group, index) => (
                        <Fragment key={group.id}>
                          {index > 0 && <DropdownMenuSeparator />}
                          <DropdownMenuLabel className="px-2 py-1 text-xs font-medium text-muted-foreground">
                            {group.label}
                          </DropdownMenuLabel>
                          {group.choices.map((choice) => (
                            <DropdownMenuRadioItem key={choice.value} value={choice.value}>
                              {choice.leading}
                              {choice.label}
                            </DropdownMenuRadioItem>
                          ))}
                        </Fragment>
                      ))
                    : optionChoices(option, engineId).map((choice) => (
                        <DropdownMenuRadioItem key={choice.value} value={choice.value}>
                          {choice.leading}
                          {choice.label}
                        </DropdownMenuRadioItem>
                      ))}
                </DropdownMenuRadioGroup>
              </DropdownMenuSubContent>
            </DropdownMenuPortal>
          </DropdownMenuSub>
        ) : null)}
        {!effort && effortHint && (
          <DropdownMenuSub {...submenuState("effort-unavailable")}>
            <DropdownMenuSubTrigger>思考强度</DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent {...submenuSpacing} className="conversation-model-submenu">
                <DropdownMenuItem disabled>{effortHint}</DropdownMenuItem>
              </DropdownMenuSubContent>
            </DropdownMenuPortal>
          </DropdownMenuSub>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
