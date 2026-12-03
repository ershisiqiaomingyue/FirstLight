import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  buttonVariants,
} from "rain-ui";

export type RemovalPrompt = { kind: "conversation" | "project"; name: string };

export function RemoveWorkspaceItemDialog({ prompt, onCancel, onConfirm }: {
  prompt: RemovalPrompt | null;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  const deleting = prompt?.kind === "conversation";
  const action = deleting ? "删除对话" : "移出侧栏";

  return (
    <AlertDialog open={prompt !== null} onOpenChange={(open) => { if (!open) onCancel(); }}>
      {prompt && (
        <AlertDialogContent className="bg-popover sm:max-w-[400px]">
          <AlertDialogHeader>
            <AlertDialogTitle>{deleting ? "删除对话？" : "移出项目？"}</AlertDialogTitle>
            <AlertDialogDescription className="break-words">
              {deleting
                ? `「${prompt.name}」的对话记录将被删除，无法撤销。`
                : `「${prompt.name}」将从侧栏隐藏。重新打开该目录即可找回项目和对话。`}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel asChild>
              <Button variant="ghost" size="sm">取消</Button>
            </AlertDialogCancel>
            <AlertDialogAction
              className={buttonVariants({ variant: deleting ? "destructive" : "secondary", size: "sm" })}
              onClick={onConfirm}
            >
              {action}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      )}
    </AlertDialog>
  );
}
