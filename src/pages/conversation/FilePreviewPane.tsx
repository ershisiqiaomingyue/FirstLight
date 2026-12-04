import { isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import {
  AppIcon, Button, DropdownMenu, DropdownMenuContent, DropdownMenuItem,
  DropdownMenuSeparator, DropdownMenuTrigger, Popover, PopoverContent, PopoverTrigger, Tooltip,
} from "rain-ui";
import { toast } from "sonner";
import {
  listFileOpeners, openWorkspaceFile, previewWorkspaceFile,
  type FileOpener, type WorkspaceFilePreview,
} from "./api";
import { filePreviewForPath, streamsPreviewByRange } from "./file-preview/file-preview-kind";
import { codeRows, diffView, locationMenuRoot, pathCrumbs } from "./filePreviewRows";
import { FilePreviewResizeHandle } from "./FilePreviewResizeHandle";
import { PathLocationMenu } from "./PathLocationMenu";
import type { FileChange } from "./turnEdits";
import { useCopyFeedback } from "./useCopyFeedback";

export function FilePreviewPane({ workspace, file, visible, onClose, onOpen, onWidth }: {
  workspace: string;
  file: FileChange;
  visible: boolean;
  onClose: () => void;
  onOpen?: (file: FileChange) => void;
  onWidth: (width: number) => void;
}) {
  const [loaded, setLoaded] = useState<WorkspaceFilePreview | null>(null);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);
  const [showDiff, setShowDiff] = useState(Boolean(file.hunk));
  const [wide, setWide] = useState(false);
  const [openCrumb, setOpenCrumb] = useState<number | null>(null);
  const [openFolds, setOpenFolds] = useState<string[]>([]);
  const [openers, setOpeners] = useState<FileOpener[]>([]);
  const { copied, copy, failure } = useCopyFeedback();
  const classified = filePreviewForPath(file.path);

  useEffect(() => {
    setShowDiff(Boolean(file.hunk));
    if (!isTauri() || !workspace) {
      setLoaded(null);
      setError(workspace ? "" : "这个对话还没有工作区");
      setLoading(false);
      return;
    }
    let cancelled = false;
    setLoading(true);
    setError("");
    previewWorkspaceFile(workspace, file.path)
      .then((preview) => {
        if (!cancelled) setLoaded(preview);
      })
      .catch((reason: unknown) => {
        if (cancelled) return;
        setLoaded(null);
        setError(reason instanceof Error ? reason.message : String(reason));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [workspace, file.path, file.hunk]);

  useEffect(() => {
    if (!isTauri()) return;
    let cancelled = false;
    listFileOpeners()
      .then((items) => {
        if (!cancelled) setOpeners(items);
      })
      .catch(() => {
        if (!cancelled) setOpeners([]);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const path = loaded?.path || file.path;
  const crumbs = pathCrumbs(workspace, path);
  const copyText = loaded?.text ?? file.hunk ?? path;
  const folds = new Set(openFolds);
  const rows = codeRows(loaded?.text ?? "", null, false);
  const changes = diffView(loaded?.text ?? "", file.hunk, folds);
  const image = loaded?.kind === "image" && loaded.dataUrl && !showDiff;

  async function openWith(opener: string) {
    try {
      await openWorkspaceFile(workspace, file.path, opener);
    } catch (reason) {
      toast.error("打不开这个文件", { description: reason instanceof Error ? reason.message : String(reason) });
    }
  }

  return (
    <aside className={`file-preview-pane${wide ? " is-wide" : ""}${visible ? "" : " is-hidden"}`} aria-label={`${file.name} 预览`}>
      {!wide ? (
        <FilePreviewResizeHandle onWidth={onWidth} />
      ) : null}
      <div className="file-preview-tabbar">
        <div className="file-preview-tab">
          <AppIcon name="file-text" size={14} />
          <span>{file.name}</span>
          <Tooltip asChild content="关闭预览">
            <Button type="button" variant="ghost" size="icon-xs" className="file-preview-close" aria-label="关闭预览" onClick={onClose}
              icon={<AppIcon name="close" size={12} />} />
          </Tooltip>
        </div>
        <span className="file-preview-toolbar-gap" />
        <div className="file-preview-pane-actions" role="group" aria-label="预览布局">
          <Tooltip asChild content={wide ? "退出全屏视图" : "全屏查看"}>
            <Button type="button" variant="ghost" size="icon-sm" aria-pressed={wide}
              aria-label={wide ? "退出全屏视图" : "全屏查看"} onClick={() => setWide((value) => !value)}
              icon={<PreviewLayoutIcon expanded={wide} />} />
          </Tooltip>
        </div>
      </div>
      <div className="file-preview-path">
        {crumbs.map((crumb, index) => {
          const menu = locationMenuRoot(crumbs, index);
          return (
            <span key={`${crumb.path}:${crumb.name}`} className="file-preview-crumb">
              {index > 0 ? <span className="file-preview-slash">/</span> : null}
              <Popover open={openCrumb === index} onOpenChange={(open) => setOpenCrumb(open ? index : null)}>
                <PopoverTrigger asChild>
                  <button type="button" className={index === crumbs.length - 1 ? "is-current" : undefined}
                    aria-label={`选择 ${crumb.name}`}>
                    {crumb.name}
                  </button>
                </PopoverTrigger>
                <PopoverContent align="start" className="w-[240px] p-0">
                  <PathLocationMenu workspace={workspace} directory={menu.directory} expandedPath={menu.expanded}
                    activePath={crumbs[crumbs.length - 1]?.path ?? ""}
                    onOpen={(entry) => {
                      setOpenCrumb(null);
                      if (entry.path.replace(/\\/g, "/").toLowerCase() === (crumbs[crumbs.length - 1]?.path ?? "").toLowerCase()) return;
                      onOpen?.({ path: entry.path, name: entry.name, added: null, removed: null, hunk: null });
                    }} />
                </PopoverContent>
              </Popover>
            </span>
          );
        })}
      <div className="file-preview-toolbar">
        <span className="file-preview-toolbar-gap" />
        <Tooltip asChild content={showDiff ? "显示文件" : "查看更改"}>
          <Button type="button" variant={showDiff ? "secondary" : "ghost"} size="sm" className="file-preview-mode-toggle" aria-pressed={showDiff}
            aria-label={showDiff ? "显示文件" : "查看更改"}
            disabled={!file.hunk} onClick={() => setShowDiff((value) => !value)}>
            <AppIcon name="file-diff" size={14} />
            <span className="file-preview-mode-label">{showDiff ? "显示文件" : "查看更改"}</span>
          </Button>
        </Tooltip>
        <Tooltip asChild content={failure || (copied ? "已复制" : "复制")}>
          <Button type="button" variant="ghost" size="icon-sm" aria-label={copied ? "已复制" : "复制"}
            onClick={() => void copy(copyText)}
            icon={<AppIcon name={copied ? "check" : "copy"} size={15} />} />
        </Tooltip>
        <div className="file-preview-open-group" role="group" aria-label="打开文件">
          <Tooltip asChild content={`使用${openers[0]?.label ?? "默认程序"}打开`}>
            <Button type="button" variant="secondary" size="sm" className="file-preview-open-primary"
              onClick={() => void openWith(openers[0]?.id ?? "default")}>
              <OpenerMark id={openers[0]?.id ?? "default"} iconDataUrl={openers[0]?.iconDataUrl} />
              打开
            </Button>
          </Tooltip>
          <span className="file-preview-open-divider" aria-hidden="true" />
          <DropdownMenu>
            <Tooltip asChild content="选择打开方式">
              <span className="file-preview-open-tooltip-anchor">
                <DropdownMenuTrigger asChild>
                  <Button type="button" variant="secondary" size="icon-sm" className="file-preview-open-menu-trigger"
                    aria-label="选择打开方式" icon={<AppIcon name="chevron-down" size={12} />} />
                </DropdownMenuTrigger>
              </span>
            </Tooltip>
          <DropdownMenuContent align="end">
            {openers.map((opener) => (
              <DropdownMenuItem key={opener.id} onSelect={() => void openWith(opener.id)}>
                <OpenerMark id={opener.id} iconDataUrl={opener.iconDataUrl} />
                {opener.label}
              </DropdownMenuItem>
            ))}
            <DropdownMenuItem onSelect={() => void openWith("default")}>
              <OpenerMark id="default" />
              默认程序
            </DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem onSelect={() => void openWith("reveal")}>
              <OpenerMark id="reveal" />
              打开所在文件夹
            </DropdownMenuItem>
          </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </div>
      </div>
      {showDiff && file.hunk && (file.added !== null || file.removed !== null) ? (
        <p className="file-preview-turn">上一轮
          {file.added !== null ? <span className="is-add">+{file.added}</span> : null}
          {file.removed !== null ? <span className="is-del">−{file.removed}</span> : null}
        </p>
      ) : null}
      <div className="file-preview-body" tabIndex={0}>
        {loading ? <p className="file-preview-note">正在读取</p> : null}
        {error ? <p className="file-preview-note" role="alert">{error}</p> : null}
        {failure ? <p className="file-preview-note" role="alert">{failure}</p> : null}
        {image ? <img src={loaded?.dataUrl ?? ""} alt={file.name} /> : null}
        {loaded?.kind === "image" && loaded.truncated ? <p className="file-preview-note">图片超过 1 MB，这里不展开。</p> : null}
        {(loaded?.kind === "media" || (streamsPreviewByRange(classified) && !loaded)) ? (
          <p className="file-preview-note">音频和视频不在对话里播放。</p>
        ) : null}
        {(loaded?.kind === "pdf" || (classified?.kind === "pdf" && !loaded)) ? (
          <p className="file-preview-note">PDF 不在对话里打开。</p>
        ) : null}
        {loaded?.kind === "binary" ? <p className="file-preview-note">这是二进制文件，没有文本可预览。</p> : null}
        {!image && !showDiff && rows.length > 0 ? (
          <div className="file-preview-code" role="table" aria-label={file.name}>
            {rows.map((row, index) => (
              <div key={`${row.gutter}:${index}`} className="file-preview-line is-same" role="row">
                <span className="file-preview-gutter" role="rowheader">{row.gutter}</span>
                <span className="file-preview-text" role="cell">{row.text || " "}</span>
              </div>
            ))}
          </div>
        ) : null}
        {!image && showDiff && changes.length > 0 ? (
          <div className="file-preview-code is-diff" role="table" aria-label={`${file.name} 的更改`}>
            {changes.map((row, index) => row.kind === "fold" ? (
              <button key={row.key} type="button" className="file-preview-fold" onClick={() => setOpenFolds((current) => current.includes(row.key) ? current : [...current, row.key])}>
                {row.count} 行未改动
              </button>
            ) : (
              <div key={`${row.kind}:${row.oldNo}:${row.newNo}:${index}`} className={`file-preview-line is-${row.kind}`} role="row">
                <span className="file-preview-gutter" role="rowheader">{row.oldNo}</span>
                <span className="file-preview-gutter" role="rowheader">{row.newNo}</span>
                <span className="file-preview-text" role="cell">{row.text || " "}</span>
              </div>
            ))}
          </div>
        ) : null}
        {loaded?.truncated && loaded.kind === "text" ? <p className="file-preview-note">只显示了前 256 KB。</p> : null}
      </div>
    </aside>
  );
}

function OpenerMark({ id, iconDataUrl }: { id: string; iconDataUrl?: string | null }) {
  if (iconDataUrl) return <img className="file-preview-opener-image" src={iconDataUrl} alt="" aria-hidden="true" />;
  return <AppIcon name={openerIcon(id)} size={14} aria-hidden="true" />;
}

function openerIcon(id: string): "terminal" | "folder" | "app-window" | "code" {
  if (id === "bash") return "terminal";
  if (id === "reveal") return "folder";
  if (id === "zed") return "code";
  return "app-window";
}

function PreviewLayoutIcon({ expanded }: { expanded: boolean }) {
  return (
    <svg className="file-preview-layout-icon" viewBox="0 0 24 24" fill="none" aria-hidden="true">
      {expanded ? (
        <path d="M8 3v5H3m18 0h-5V3M3 16h5v5m13-5h-5v5" />
      ) : (
        <path d="M8 3H5a2 2 0 0 0-2 2v3m13-5h3a2 2 0 0 1 2 2v3M3 16v3a2 2 0 0 0 2 2h3m8 0h3a2 2 0 0 0 2-2v-3" />
      )}
    </svg>
  );
}
