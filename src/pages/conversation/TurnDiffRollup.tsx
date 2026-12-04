import { useState, type ReactNode } from "react";
import { AppIcon, Button, Tooltip } from "rain-ui";
import type { FileChange } from "./turnEdits";
import { useCopyFeedback } from "./useCopyFeedback";

const VISIBLE_FILES = 4;

export function EditedFileList({ files, activePath, onOpen }: {
  files: FileChange[];
  activePath?: string | null;
  onOpen?: (file: FileChange) => void;
}) {
  if (!files.length) return null;
  return (
    <div className="fl-edited" aria-label={`已编辑 ${files.length} 个文件`}>
      <ul>
        {files.map((file) => (
          <li key={file.path} className="fl-inline-edit">
            <span className="fl-step-icon" aria-hidden="true"><AppIcon name="edit" size={14} /></span>
            <span className="fl-edited-prefix">已编辑</span>
            <Tooltip asChild content={file.path}>
              <button type="button" className="fl-edited-name fl-edited-link"
                aria-current={file.path === activePath ? "true" : undefined}
                aria-label={`预览 ${file.name}`} onClick={() => onOpen?.(file)}>
                {file.name}
              </button>
            </Tooltip>
            <LineCounts added={file.added} removed={file.removed} />
          </li>
        ))}
      </ul>
    </div>
  );
}

export function TurnDiffCard({ files, activePath, onOpen, endTime }: {
  files: FileChange[];
  activePath?: string | null;
  onOpen?: (file: FileChange) => void;
  endTime?: ReactNode;
}) {
  const [showAll, setShowAll] = useState(false);
  const { copied, copy, failure } = useCopyFeedback();
  if (!files.length) return null;
  const visible = showAll ? files : files.slice(0, VISIBLE_FILES);
  const remaining = files.length - visible.length;
  const added = files.reduce((sum, file) => sum + (file.added ?? 0), 0);
  const removed = files.reduce((sum, file) => sum + (file.removed ?? 0), 0);
  return (
    <div className="fl-turn-diff-wrap">
      <section className="fl-turn-diff" aria-label={`已编辑 ${files.length} 个文件`}>
        <header>
          <span className="fl-turn-diff-mark" aria-hidden="true"><AppIcon name="file-diff" size={15} /></span>
          <span className="fl-turn-diff-title">已编辑 {files.length} 个文件</span>
          <span className="fl-diff-counts" aria-label={`新增 ${added} 行，删除 ${removed} 行`}>
            <span className="fl-diff-add">+{added}</span>
            <span className="fl-diff-del">−{removed}</span>
          </span>
          <Button type="button" variant="secondary" size="xs" onClick={() => onOpen?.(files[0]!)}>查看变更</Button>
        </header>
        <ul>
          {visible.map((file) => (
            <li key={file.path}>
              <FileRow file={file} active={file.path === activePath} onOpen={onOpen} />
            </li>
          ))}
        </ul>
        {remaining > 0 ? (
          <Button type="button" variant="ghost" size="sm" onClick={() => setShowAll(true)}>
            显示其余 {remaining} 个
          </Button>
        ) : null}
      </section>
      <footer className="fl-turn-diff-actions">
        <Tooltip asChild content={failure || (copied ? "已复制文件清单" : "复制文件清单")}>
          <Button type="button" variant="ghost" size="icon-xs" aria-label={copied ? "已复制文件清单" : "复制文件清单"}
            onClick={() => void copy(files.map((file) => `${file.path}  +${file.added ?? 0}  −${file.removed ?? 0}`).join("\n"))}
            icon={<AppIcon name={copied ? "check" : "copy"} size={13} />} />
        </Tooltip>
        {endTime}
        {failure ? <span className="fl-turn-diff-copy-error" role="alert">{failure}</span> : null}
      </footer>
    </div>
  );
}

function FileRow({ file, active, onOpen }: {
  file: FileChange;
  active: boolean;
  onOpen?: (file: FileChange) => void;
}) {
  return (
    <Tooltip asChild content={file.path}>
      <button
        type="button"
        className="fl-turn-diff-file"
        aria-current={active ? "true" : undefined}
        aria-label={`预览 ${file.name}`}
        onClick={() => onOpen?.(file)}
      >
        <span className="fl-edited-name">{file.name}</span>
        <LineCounts added={file.added} removed={file.removed} />
      </button>
    </Tooltip>
  );
}

function LineCounts({ added, removed }: { added: number | null; removed: number | null }) {
  if (added === null && removed === null) return null;
  const addedLabel = added === null ? "" : `新增 ${added} 行`;
  const removedLabel = removed === null ? "" : `删除 ${removed} 行`;
  return (
    <span className="fl-diff-counts" aria-label={[addedLabel, removedLabel].filter(Boolean).join("，")}>
      {added !== null ? <span className="fl-diff-add">+{added}</span> : null}
      {removed !== null ? <span className="fl-diff-del">−{removed}</span> : null}
    </span>
  );
}
