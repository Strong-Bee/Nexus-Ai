// Markdown renderer with syntax highlighting and copy-to-clipboard for code blocks.
import { memo, isValidElement, useState } from "react";
import ReactMarkdown from "react-markdown";
import { Prism as SyntaxHighlighter } from "react-syntax-highlighter";
import { oneDark } from "react-syntax-highlighter/dist/esm/styles/prism";
import { Check, Copy } from "lucide-react";

interface MarkdownProps {
  content: string;
}

function CodeBlock({
  language,
  code,
}: {
  language: string;
  code: string;
}) {
  const [copied, setCopied] = useState(false);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(code);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      // clipboard unavailable in some webviews; ignore
    }
  };

  return (
    <div className="relative group">
      <div className="flex items-center justify-between rounded-t-lg border border-b-0 border-border px-3 py-1.5 text-[11px] text-muted-foreground">
        <span>{language || "text"}</span>
        <button
          onClick={copy}
          className="flex items-center gap-1 rounded px-1.5 py-0.5 opacity-0 transition-opacity group-hover:opacity-100 hover:bg-surface-2 cursor-pointer"
          title="Copy code"
        >
          {copied ? <Check size={12} className="text-accent" /> : <Copy size={12} />}
          {copied ? "Copied" : "Copy"}
        </button>
      </div>
      <SyntaxHighlighter
        language={language}
        style={oneDark}
        customStyle={{
          margin: 0,
          borderRadius: "0 0 8px 8px",
          fontSize: "12px",
          background: "#0b0e13",
        }}
        codeTagProps={{
          style: { fontFamily: "var(--font-mono)" },
        }}
      >
        {code}
      </SyntaxHighlighter>
    </div>
  );
}

export const Markdown = memo(function Markdown({ content }: MarkdownProps) {
  return (
    <div className="markdown-body text-sm leading-relaxed">
      <ReactMarkdown
        components={{
          pre({ children }) {
            // Extract the <code> child so we can pass language + raw text.
            const props = (isValidElement(children) ? children.props : {}) as {
              className?: string;
              children?: unknown;
            };
            const className = props.className ?? "";
            const match = /language-(\w+)/.exec(className);
            const raw = Array.isArray(props.children)
              ? props.children.map(String).join("")
              : String(props.children ?? "").replace(/\n$/, "");
            if (match) {
              return <CodeBlock language={match[1]} code={raw} />;
            }
            return <pre>{children}</pre>;
          },
          code({ className, children, ...props }) {
            const text = String(children).replace(/\n$/, "");
            return (
              <code className={className} {...props}>
                {text}
              </code>
            );
          },
        }}
      >
        {content}
      </ReactMarkdown>
    </div>
  );
});