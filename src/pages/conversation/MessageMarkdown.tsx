import { memo, type ReactNode } from "react";
import { AppIcon, Button, Tooltip } from "rain-ui";
import ReactMarkdown, { defaultUrlTransform } from "react-markdown";
import rehypeHighlight from "rehype-highlight";
import remarkGfm from "remark-gfm";
import { useCopyFeedback } from "./useCopyFeedback";

function asText(value: ReactNode): string {
  if (typeof value === "string" || typeof value === "number") return String(value);
  if (Array.isArray(value)) return value.map(asText).join("");
  return "";
}

function CodeBlock({ children, code, language }: { children: ReactNode; code: string; language?: string }) {
  const { copied, copy, failure } = useCopyFeedback();
  return (
    <div className="message-code">
      <div className="message-code-header">
        <span>{language ?? "代码"}</span>
        <Tooltip asChild content={failure || (copied ? "已复制代码" : "复制代码")}>
          <Button type="button" variant="ghost" size="icon-xs"
            aria-label={copied ? "已复制代码" : "复制代码"} onClick={() => void copy(code)}
            icon={<AppIcon name={copied ? "check" : "copy"} size={13} />} />
        </Tooltip>
        {failure && <span role="alert">{failure}</span>}
      </div>
      <pre tabIndex={0}>{children}</pre>
    </div>
  );
}

export const MessageMarkdown = memo(function MessageMarkdown({ text }: { text: string }) {
  return <div className="message-markdown">
    <ReactMarkdown
      skipHtml
      remarkPlugins={[remarkGfm]}
      rehypePlugins={[[rehypeHighlight, { detect: false }]]}
      urlTransform={(url) => /^https?:\/\//i.test(url) ? defaultUrlTransform(url) : ""}
      components={{
        code: ({ children, className }) => {
          const source = asText(children);
          const code = <code className={className}>{children}</code>;
          return source.length > 48 && /[\\/]/.test(source)
            ? <Tooltip asChild content={source}>{code}</Tooltip>
            : code;
        },
        a: ({ href, title, children }) => href
          ? <Tooltip asChild content={title ? `${title} · ${href}` : href}>
            <a href={href} target="_blank" rel="noopener noreferrer">{children}</a>
          </Tooltip>
          : <span>{children}</span>,
        // Workspaces and remote responses are not trusted to load arbitrary image URLs silently.
        img: ({ src, alt }) => src
          ? <Tooltip asChild content={src}><a href={src} target="_blank" rel="noopener noreferrer">{alt || "查看图片"}</a></Tooltip>
          : <span>{alt || "图片"}</span>,
        table: ({ children }) => <div className="message-table-scroll" tabIndex={0} role="region" aria-label="消息表格"><table>{children}</table></div>,
        pre: ({ node, children }) => {
          const code = node?.children.find((child) => child.type === "element" && child.tagName === "code");
          const value = (part: typeof code): string => part?.type === "element"
            ? part.children.map((child) => child.type === "text" ? child.value : child.type === "element" ? value(child) : "").join("")
            : "";
          const classes = code?.type === "element" && Array.isArray(code.properties.className) ? code.properties.className : [];
          const language = classes.find((name) => typeof name === "string" && name.startsWith("language-"));
          return <CodeBlock code={(code ? value(code) : asText(children)).replace(/\n$/, "")}
            language={typeof language === "string" ? language.slice("language-".length) : undefined}>{children}</CodeBlock>;
        },
      }}
    >{text}</ReactMarkdown>
  </div>;
});
