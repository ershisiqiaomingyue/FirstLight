import {
  ModelProviderPicker,
  Select,
  type ProviderOption,
  type ReasoningLevel,
  type SelectOption,
} from "rain-ui";
import type { Engine, Option, Session } from "./types";

const statusLabel: Record<string, string> = {
  ready: "已就绪",
  missing: "未安装",
  unsupported: "不支持对话",
};

/** 智能体选择：按目录分档（一级 / 二级 / 三级 / 其他），没装上的看得见但选不了。 */
export function AgentPicker({
  engines,
  value,
  disabled,
  onChange,
}: {
  engines: Engine[];
  value: string;
  disabled: boolean;
  onChange: (engineId: string) => void;
}) {
  const options: SelectOption[] = engines.map((engine) => ({
    label: engine.name,
    value: engine.id,
    group: { id: engine.tier, label: engine.tier },
    // 未就绪时把原因写在第二行：是没装、缺依赖，还是这条通道根本不支持对话。
    description: engine.status === "ready" ? engine.detail : `${statusLabel[engine.status] ?? engine.status} · ${engine.detail}`,
    disabled: engine.status !== "ready",
    trailing: engine.status === "ready" ? undefined : statusLabel[engine.status] ?? engine.status,
  }));

  return (
    <Select
      options={options}
      value={value}
      onChange={onChange}
      size="sm"
      disabled={disabled}
      placeholder="选择智能体"
      aria-label="选择智能体"
      className="w-auto max-w-52 shrink-0 rounded-full border-transparent bg-secondary text-secondary-foreground shadow-none"
    />
  );
}

/**
 * 把模型选项按 `group`（供应商）拆成 picker 要的两层。
 *
 * dsh 这类引擎的模型 value 是 `["deepseek-official","deepseek-v4-flash"]` 这种复合串，
 * 只能原样回给 `session/set_config_option`，所以 value 就是选项值本身，label 才给人看。
 */
function modelProviders(
  option: Option,
  engineName: string,
  supportsReasoning: boolean,
): { providers: ProviderOption[]; providerId: string } {
  const groups = new Map<string, ProviderOption>();
  for (const choice of option.choices) {
    const key = choice.group ?? engineName;
    const provider = groups.get(key) ?? { id: key, name: key, models: [] };
    provider.models.push({
      id: choice.value,
      name: choice.label,
      description: choice.description ?? undefined,
      // picker 靠这个开关渲染「思考」按钮，所以它必须跟着引擎真的报没报
      // `thought_level` 走。写死 true 会让 claude / opencode 这类压根没有强度
      // 档位的引擎多出一个按了没反应、或者按了会报错的按钮。
      supportsReasoning,
    });
    groups.set(key, provider);
  }
  const current = option.choices.find((choice) => choice.value === option.current);
  return {
    providers: [...groups.values()],
    providerId: current?.group ?? engineName,
  };
}

/**
 * 会话控件：模型 + 思考强度 +（有的话）交互模式。
 *
 * 三项都来自智能体在 `session/new` 里回的 `configOptions`，所以只在会话连上后才出现；
 * 回写时一律用智能体给的 option id 和 value id，不猜名字。
 */
export function SessionControls({
  session,
  engineName,
  disabled,
  onOptionChange,
}: {
  session: Session;
  engineName: string;
  disabled: boolean;
  onOptionChange: (optionId: string, value: string) => void;
}) {
  const model = session.options.find((option) => option.kind === "model");
  // 后端把 ACP 的 `thought_level` 归成 `effort`（见 lib.rs 的 option_kind），
  // 这里必须跟着改，否则思考强度选择器永远找不到选项。
  const effort = session.options.find((option) => option.kind === "effort");
  const mode = session.options.find((option) => option.kind === "mode");
  if (!model && !effort && !mode) return null;

  const effortOptions = effort?.choices.map((choice) => ({ value: choice.value, label: choice.label })) ?? [];
  const groups = model ? modelProviders(model, engineName, effortOptions.length > 0) : null;

  return (
    <div className="flex min-w-0 shrink-0 items-center gap-1.5">
      {mode ? (
        <Select
          options={mode.choices.map((choice) => ({
            label: choice.label,
            value: choice.value,
            description: choice.description ?? undefined,
          }))}
          value={mode.current}
          onChange={(value) => onOptionChange(mode.id, value)}
          size="sm"
          disabled={disabled}
          aria-label={mode.name}
          placeholder={mode.name}
          className="w-auto max-w-40 shrink-0 rounded-full border-transparent bg-secondary text-secondary-foreground shadow-none"
        />
      ) : null}
      {groups ? (
        <ModelProviderPicker
          providers={groups.providers}
          selectedProviderId={groups.providerId}
          selectedModelId={model?.current ?? ""}
          reasoningLevel={(effort?.current ?? "medium") as ReasoningLevel}
          reasoningOptions={effortOptions.length > 0 ? effortOptions : undefined}
          onSelect={(_providerId, modelId) => model && onOptionChange(model.id, modelId)}
          onReasoningLevelChange={effort ? (level) => onOptionChange(effort.id, level) : undefined}
          disabled={disabled}
        />
      ) : effort ? (
        <Select
          options={effortOptions}
          value={effort.current}
          onChange={(value) => onOptionChange(effort.id, value)}
          size="sm"
          disabled={disabled}
          aria-label={effort.name}
          placeholder={effort.name}
          className="w-auto max-w-40 shrink-0 rounded-full border-transparent bg-secondary text-secondary-foreground shadow-none"
        />
      ) : null}
    </div>
  );
}
