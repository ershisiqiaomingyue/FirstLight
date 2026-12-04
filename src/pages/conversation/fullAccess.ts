const FULL_ACCESS = new Set(["dangerfullaccess", "fullaccess", "agentfullaccess"]);

/** 完全访问、智能体完全访问。其它档位（只读、工作区可写、计划）不拦截。 */
export function isFullAccessMode(value: string, label?: string): boolean {
  const key = value.toLowerCase().replace(/[^a-z]/g, "");
  if (FULL_ACCESS.has(key)) return true;
  const shown = (label ?? "").replace(/\s/g, "");
  return shown === "完全访问" || shown === "智能体完全访问";
}
