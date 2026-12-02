import { AppIcon } from "rain-ui";

export function LearnPage() {
  return (
    <section className="desktop-placeholder" aria-labelledby="learn-title">
      <AppIcon name="bookmark" className="size-6 text-muted-foreground" aria-hidden="true" />
      <h1 id="learn-title">学习</h1>
      <p>暂无学习内容</p>
    </section>
  );
}
