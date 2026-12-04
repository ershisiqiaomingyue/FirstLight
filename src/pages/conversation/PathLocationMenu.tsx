import { isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { AppIcon } from "rain-ui";
import { listWorkspaceEntries, type WorkspaceEntry } from "./api";

export function PathLocationMenu({ workspace, directory, expandedPath, activePath, onOpen }: {
  workspace: string;
  directory: string;
  expandedPath: string | null;
  activePath: string;
  onOpen: (entry: WorkspaceEntry) => void;
}) {
  const [expanded, setExpanded] = useState<string[]>(expandedPath ? [expandedPath] : []);

  useEffect(() => {
    setExpanded(expandedPath ? [expandedPath] : []);
  }, [directory, expandedPath]);

  return (
    <div className="file-preview-locations" role="tree" aria-label="选择位置">
      <LocationLevel
        workspace={workspace}
        directory={directory}
        depth={0}
        expanded={expanded}
        activePath={activePath}
        onToggle={(path) => setExpanded((current) => current.includes(path) ? current.filter((item) => item !== path) : [...current, path])}
        onOpen={onOpen}
      />
    </div>
  );
}

function LocationLevel({ workspace, directory, depth, expanded, activePath, onToggle, onOpen }: {
  workspace: string;
  directory: string;
  depth: number;
  expanded: string[];
  activePath: string;
  onToggle: (path: string) => void;
  onOpen: (entry: WorkspaceEntry) => void;
}) {
  const [entries, setEntries] = useState<WorkspaceEntry[] | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    if (!isTauri()) {
      setEntries([]);
      setError("只能在桌面里选择位置");
      return;
    }
    let cancelled = false;
    setError("");
    listWorkspaceEntries(workspace, directory)
      .then((items) => {
        if (!cancelled) setEntries(items);
      })
      .catch((reason: unknown) => {
        if (cancelled) return;
        setEntries([]);
        setError(reason instanceof Error ? reason.message : String(reason));
      });
    return () => {
      cancelled = true;
    };
  }, [workspace, directory]);

  if (error) return <p className="file-preview-location-note" role="alert">{error}</p>;
  if (!entries) return <p className="file-preview-location-note">正在读取</p>;
  if (!entries.length) return <p className="file-preview-location-note">这个文件夹是空的</p>;

  return (
    <div role="group">
      {entries.map((entry) => {
        const open = entry.kind === "dir" && expanded.includes(entry.path);
        const current = entry.path.toLowerCase() === activePath.toLowerCase();
        return (
          <div key={entry.path} role="treeitem" aria-expanded={entry.kind === "dir" ? open : undefined} aria-selected={current}>
            <button type="button" className="file-preview-location" style={{ paddingInlineStart: 6 + depth * 14 }}
              aria-current={current ? "true" : undefined}
              onClick={() => entry.kind === "dir" ? onToggle(entry.path) : onOpen(entry)}>
              {entry.kind === "dir"
                ? <AppIcon name={open ? "chevron-down" : "chevron-right"} size={12} />
                : <AppIcon name="file" size={14} />}
              <span>{entry.name}</span>
            </button>
            {open ? (
              <LocationLevel workspace={workspace} directory={entry.path} depth={depth + 1}
                expanded={expanded} activePath={activePath} onToggle={onToggle} onOpen={onOpen} />
            ) : null}
          </div>
        );
      })}
    </div>
  );
}
