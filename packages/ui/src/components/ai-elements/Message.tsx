import type { ButtonHTMLAttributes, HTMLAttributes, ReactNode } from "react";
import ReactMarkdown, { type Components } from "react-markdown";
import remarkGfm from "remark-gfm";

export interface MessageProps extends HTMLAttributes<HTMLDivElement> {
  from: "user" | "assistant";
}

export function Message({
  from,
  className = "",
  children,
  ...props
}: MessageProps) {
  return (
    <div
      className={`q-message ${from === "user" ? "q-message-user" : "q-message-assistant"} ${className}`.trim()}
      data-role={from}
      {...props}
    >
      {children}
    </div>
  );
}

export function MessageHeader({
  author,
  meta,
}: {
  author: string;
  meta?: string;
}) {
  return (
    <div className="q-ai-msg-head">
      <strong>{author}</strong>
      {meta && <span className="q-mono-sub">{meta}</span>}
    </div>
  );
}

export function MessageContent({
  className = "",
  children,
  ...props
}: HTMLAttributes<HTMLDivElement>) {
  return (
    <div className={`q-message-content ${className}`.trim()} {...props}>
      {children}
    </div>
  );
}

const markdownComponents: Components = {
  a: ({ href, children, ...props }) => (
    <a href={href} target="_blank" rel="noreferrer" {...props}>
      {children}
    </a>
  ),
};

export function MessageResponse({ children }: { children: string }) {
  return (
    <div className="q-md">
      <ReactMarkdown remarkPlugins={[remarkGfm]} components={markdownComponents}>
        {children}
      </ReactMarkdown>
    </div>
  );
}

export function MessageActions({
  className = "",
  children,
  ...props
}: HTMLAttributes<HTMLDivElement>) {
  return (
    <div className={`q-message-actions ${className}`.trim()} {...props}>
      {children}
    </div>
  );
}

export interface MessageActionProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  label: string;
  children: ReactNode;
}

export function MessageAction({
  label,
  children,
  className = "",
  ...props
}: MessageActionProps) {
  return (
    <button
      type="button"
      className={`q-message-action-btn ${className}`.trim()}
      title={label}
      aria-label={label}
      {...props}
    >
      {children}
    </button>
  );
}
