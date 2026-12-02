import { AppIcon } from "rain-ui";

export function ArtifactsPage() {
  return (
    <section className="desktop-placeholder" aria-labelledby="artifacts-title">
      <AppIcon name="layers" className="size-6 text-muted-foreground" aria-hidden="true" />
      <h1 id="artifacts-title">产物</h1>
      <p>暂无产物</p>
    </section>
  );
}
