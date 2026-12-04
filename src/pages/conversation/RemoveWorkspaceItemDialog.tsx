import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  buttonVariants,
} from "rain-ui";

export type RemovalPrompt = { kind: "conversation" | "project"; name: string };

export function RemoveWorkspaceItemDialog({ prompt, onCancel, onConfirm }: {
  prompt: RemovalPrompt | null;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  const deleting = prompt?.kind === "conversation";

  return (
    <AlertDialog open={prompt !== null} onOpenChange={(open) => { if (!open) onCancel(); }}>
      {prompt && (
        <AlertDialogContent className="bg-popover sm:max-w-[400px]">
          <AlertDialogHeader>
            <AlertDialogTitle>{deleting ? "删除对话？" : "删除项目？"}</AlertDialogTitle>
            <AlertDialogDescription className="break-words">
              {deleting
                ? `「${prompt.name}」的对话记录将被删除，无法撤销。`
                : `将从 FirstLight 删除「${prompt.name}」的项目入口。目录和对话记录会保留，重新打开目录即可恢复入口。`}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter className="flex-row items-center justify-end [&>button]:w-14">
            <AlertDialogCancel className={buttonVariants({ variant: "ghost", size: "sm", className: "border-input shadow-none" })}>
              取消
            </AlertDialogCancel>
            <AlertDialogAction
              className={buttonVariants({ variant: "destructive", size: "sm" })}
              onClick={onConfirm}
            >
              删除
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      )}
    </AlertDialog>
  );
}
