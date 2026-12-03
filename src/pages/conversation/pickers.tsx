import { useState } from "react";
import {
  AppIcon, Button, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuPortal, DropdownMenuRadioGroup,
  DropdownMenuRadioItem, DropdownMenuSub, DropdownMenuSubContent,
  DropdownMenuSubTrigger, DropdownMenuTrigger, ProviderLogo, Select,
  type ProviderId, type SelectOption,
} from "rain-ui";
import type { Engine, Option } from "./types";

const brands: Partial<Record<string, ProviderId>> = {
  codex: "openai", claude: "anthropic", gemini: "gemini", dsh: "deepseek", deepseek: "deepseek",
};

export function AgentIcon({ id }: { id: string }) {
  const brand = brands[id] ?? brands[id.replace(/-(acp|code|cli)$/, "")];
  return brand ? <ProviderLogo provider={brand} size={15} /> : <AppIcon name="bot" size={15} aria-hidden />;
}

const modeLabels: Record<string, string> = {
  default: "默认", acceptedits: "接受编辑", plan: "计划模式",
  bypasspermissions: "跳过权限确认", dontask: "不询问",
  ask: "询问确认", build: "执行模式", auto: "自动",
  accept: "接受编辑", normal: "默认", delegate: "委托模式",
  yolo: "自动批准", autoedit: "自动编辑",
  readonly: "只读", workspacewrite: "工作区可写",
  agent: "智能体模式", agentfullaccess: "智能体完全访问", fullaccess: "完全访问",
};

const effortLabels: Record<string, string> = {
  default: "默认", off: "关闭", low: "低", medium: "中", high: "高",
  xhigh: "极高", max: "最大", ultra: "超强",
};

export function optionChoices(option: Option, engineId?: string): SelectOption[] {
  return option.choices.map((choice) => ({
    value: choice.value,
    label: option.kind === "mode"
      ? modeLabels[choice.value.toLowerCase().replace(/[^a-z]/g, "")] ??
        modeLabels[choice.label.toLowerCase().replace(/[^a-z]/g, "")] ?? choice.label
      : option.kind === "effort" ? effortLabels[choice.value] ?? choice.label : choice.label,
    leading: option.kind === "model" && engineId ? <AgentIcon id={engineId} /> : undefined,
    group: option.kind === "model" && choice.group ? { id: choice.group, label: choice.group } : undefined,
  }));
}

export function modelLabel(option?: Option) {
  return option?.choices.find((choice) => choice.value === option.current)?.label;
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
      className={inDialog ? "w-full" : "w-auto max-w-44 rounded-full border-transparent bg-secondary shadow-none"}
    />
  );
}

type ControlProps = {
  disabled: boolean;
  onOptionChange: (id: string, value: string) => void;
};

export function ModePicker({ mode, disabled, onOptionChange }: ControlProps & { mode: Option }) {
  return <Select
    options={optionChoices(mode)}
    value={mode.current}
    onChange={(value) => onOptionChange(mode.id, value)}
    size="sm"
    disabled={disabled}
    aria-label="交互模式"
    placeholder="交互模式"
    className="w-auto max-w-40 rounded-full border-transparent bg-secondary shadow-none"
  />;
}

export function ModelPicker({ engineId, model, effort, effortHint, disabled, onOptionChange }: ControlProps & {
  engineId: string;
  model?: Option;
  effort?: Option;
  effortHint?: string;
}) {
  const [openSubmenu, setOpenSubmenu] = useState<string | null>(null);
  if (!model && !effort) return null;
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
      <DropdownMenuTrigger asChild>
        <Button variant="secondary" size="sm" disabled={disabled} aria-label="模型与思考强度"
          icon={<AgentIcon id={engineId} />} className="max-w-44 rounded-full">
          <span className="truncate">{modelLabel(model) ?? (model ? "选择模型" : "思考强度")}</span>
          <AppIcon name="chevron-down" size={12} aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" side="top" sideOffset={6} collisionPadding={12} className="min-w-36">
        {[model, effort].map((option) => option && option.choices.length > 0 ? (
          <DropdownMenuSub key={option.id} {...submenuState(option.id)}>
            <DropdownMenuSubTrigger>{option.kind === "model" ? "模型" : "思考强度"}</DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent {...submenuSpacing}
                className="conversation-model-submenu max-h-[min(18rem,var(--radix-dropdown-menu-content-available-height))] min-w-40 overflow-y-auto">
                <DropdownMenuRadioGroup value={option.current} onValueChange={(value) => onOptionChange(option.id, value)}>
                  {optionChoices(option, engineId).map((choice) => (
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
