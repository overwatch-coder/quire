import type { ComponentProps, ReactNode } from "react";
import { ArrowDown } from "lucide-react";
import { StickToBottom, useStickToBottomContext } from "use-stick-to-bottom";

export type ConversationProps = ComponentProps<typeof StickToBottom>;

/**
 * Auto-sticking chat viewport backed by `use-stick-to-bottom` (shadcn AI Elements pattern).
 */
export function Conversation({ className = "", ...props }: ConversationProps) {
  return (
    <StickToBottom
      className={`q-conversation ${className}`.trim()}
      initial="smooth"
      resize="smooth"
      role="log"
      {...props}
    />
  );
}

export type ConversationContentProps = ComponentProps<typeof StickToBottom.Content>;

export function ConversationContent({
  className = "",
  ...props
}: ConversationContentProps) {
  return (
    <StickToBottom.Content
      className={`q-conversation-content ${className}`.trim()}
      {...props}
    />
  );
}

export interface ConversationEmptyStateProps {
  icon?: ReactNode;
  title: string;
  description?: string;
}

export function ConversationEmptyState({
  icon,
  title,
  description,
}: ConversationEmptyStateProps) {
  return (
    <div className="q-conversation-empty">
      {icon && <div className="q-conversation-empty-icon">{icon}</div>}
      <div className="q-conversation-empty-title">{title}</div>
      {description && <div className="q-conversation-empty-desc">{description}</div>}
    </div>
  );
}

export function ConversationScrollButton({
  className = "",
}: {
  className?: string;
}) {
  const { isAtBottom, scrollToBottom } = useStickToBottomContext();
  if (isAtBottom) return null;

  return (
    <button
      type="button"
      className={`q-scroll-bottom-btn ${className}`.trim()}
      onClick={() => void scrollToBottom()}
      title="Jump to latest message"
      aria-label="Scroll to latest message"
    >
      <ArrowDown size={14} strokeWidth={1.8} />
    </button>
  );
}
