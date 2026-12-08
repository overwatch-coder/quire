import { useEffect, useMemo, useRef, useState } from "react";
import { useChat } from "@ai-sdk/react";
import { Copy, RefreshCw, RotateCcw, Sparkles, Square } from "lucide-react";
import { toast } from "sonner";
import type { QuireClient } from "../api/client";
import {
  QuireChatTransport,
  extractMessageText,
  type QuireUIMessage,
} from "../api/chatTransport";
import type {
  Item,
  ModelInfo,
  PolicyScope,
  ProviderConfig,
  ProviderDescriptor,
  ProviderKind,
} from "../types";
import {
  Conversation,
  ConversationContent,
  ConversationEmptyState,
  ConversationScrollButton,
} from "./ai-elements/Conversation";
import {
  Message,
  MessageAction,
  MessageActions,
  MessageContent,
  MessageHeader,
  MessageResponse,
} from "./ai-elements/Message";
import type { AiSettingsState } from "./SettingsView";

interface AiDrawerProps {
  client: QuireClient;
  item: Item | null;
  policy: PolicyScope;
  providers: ProviderDescriptor[];
  discoveredModelsByProvider: Partial<Record<ProviderKind, ModelInfo[]>>;
  discoveringModels: boolean;
  aiSettings: AiSettingsState;
  initialMessages: QuireUIMessage[];
  onMessagesChange: (itemKey: string, messages: QuireUIMessage[]) => void;
  onUpdateAiSettings: (next: AiSettingsState) => void;
  onDiscoverModels: (cfg: ProviderConfig) => Promise<void>;
  onOpenSettings: () => void;
}

interface PaperChatSessionProps {
  client: QuireClient;
  item: Item;
  policy: PolicyScope;
  blockedByPolicy: boolean;
  isLocalProvider: boolean;
  aiSettings: AiSettingsState;
  initialMessages: QuireUIMessage[];
  onMessagesChange: (itemKey: string, messages: QuireUIMessage[]) => void;
  onOpenSettings: () => void;
  registerClearHandler: (fn: (() => void) | null) => void;
}

function PaperChatSession({
  client,
  item,
  policy,
  blockedByPolicy,
  isLocalProvider,
  aiSettings,
  initialMessages,
  onMessagesChange,
  onOpenSettings,
  registerClearHandler,
}: PaperChatSessionProps) {
  const [question, setQuestion] = useState("");
  const activeCfg = aiSettings.configs[aiSettings.activeProvider];

  const contextRef = useRef({
    client,
    itemKey: item.key,
    modelId: aiSettings.activeModelId,
    provider: activeCfg,
  });
  contextRef.current = {
    client,
    itemKey: item.key,
    modelId: aiSettings.activeModelId,
    provider: activeCfg,
  };

  const transport = useMemo(
    () => new QuireChatTransport(() => contextRef.current),
    []
  );

  const {
    messages,
    sendMessage,
    regenerate,
    setMessages,
    stop,
    status,
    error,
    clearError,
  } = useChat<QuireUIMessage>({
    id: item.key,
    messages: initialMessages,
    transport,
  });

  useEffect(() => {
    onMessagesChange(item.key, messages);
  }, [item.key, messages, onMessagesChange]);

  useEffect(() => {
    registerClearHandler(() => {
      setMessages([]);
      clearError();
    });
    return () => registerClearHandler(null);
  }, [registerClearHandler, setMessages, clearError]);

  const busy = status === "submitted" || status === "streaming";

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    const q = question.trim();
    if (!q || blockedByPolicy || busy) return;
    setQuestion("");
    clearError();
    await sendMessage({ text: q });
  }

  const lastAssistantId = [...messages]
    .reverse()
    .find((m) => m.role === "assistant")?.id;

  return (
    <>
      <Conversation>
        <ConversationContent>
          {policy.aiPolicy === "disabled" ? (
            <div className="q-notice is-blocked">
              <strong>AI Disabled</strong> — Global privacy is set to Strict (No AI).{" "}
              <button type="button" className="q-link-btn" onClick={onOpenSettings}>
                Settings →
              </button>
            </div>
          ) : policy.aiPolicy === "local_ollama" && !isLocalProvider ? (
            <div className="q-notice is-local">
              <strong>Local AI Only</strong> — Switch to Ollama or local MLX in{" "}
              <button type="button" className="q-link-btn" onClick={onOpenSettings}>
                Settings →
              </button>{" "}
              to query this paper.
            </div>
          ) : (
            <div className="q-notice">
              Grounded in{" "}
              <span style={{ fontFamily: "var(--font-mono)" }}>
                {item.citekey || item.key}
              </span>
            </div>
          )}

          {messages.length === 0 ? (
            <ConversationEmptyState
              icon={<Sparkles size={16} strokeWidth={1.7} />}
              title="Ask about this paper"
              description="Quire AI answers from the paper’s title, metadata, abstract, notes, and highlights."
            />
          ) : (
            messages.map((message) => {
              const text = extractMessageText(message);
              if (message.role === "user") {
                return (
                  <Message key={message.id} from="user">
                    <MessageHeader author="You" />
                    <MessageContent>
                      <div className="q-ai-msg-user-text">{text}</div>
                    </MessageContent>
                  </Message>
                );
              }
              return (
                <Message key={message.id} from="assistant">
                  <MessageHeader
                    author="Quire AI"
                    meta={message.metadata?.modelId}
                  />
                  <MessageContent>
                    <MessageResponse>{text}</MessageResponse>
                  </MessageContent>
                  <MessageActions>
                    <MessageAction
                      label="Copy response"
                      onClick={() => {
                        navigator.clipboard?.writeText(text).catch(() => {});
                        toast.success("Copied response");
                      }}
                    >
                      <Copy size={12} strokeWidth={1.7} />
                    </MessageAction>
                    {message.id === lastAssistantId && !busy && (
                      <MessageAction
                        label="Regenerate response"
                        onClick={() => void regenerate({ messageId: message.id })}
                      >
                        <RefreshCw size={12} strokeWidth={1.7} />
                      </MessageAction>
                    )}
                  </MessageActions>
                </Message>
              );
            })
          )}

          {busy && (
            <Message from="assistant">
              <MessageHeader
                author="Quire AI"
                meta={aiSettings.activeModelId || undefined}
              />
              <MessageContent>
                <div style={{ fontSize: 12, color: "var(--muted)" }}>Thinking…</div>
              </MessageContent>
            </Message>
          )}

          {error && (
            <div className="q-notice is-blocked">
              <strong>Quire AI Error</strong> — {error.message}
            </div>
          )}
        </ConversationContent>

        <ConversationScrollButton />
      </Conversation>

      <form className="q-ai-footer" onSubmit={(e) => void handleSubmit(e)}>
        <input
          className="q-input"
          type="text"
          value={question}
          onChange={(e) => setQuestion(e.target.value)}
          placeholder={
            blockedByPolicy ? "Blocked by Privacy settings" : "Ask Quire AI about this paper…"
          }
          disabled={blockedByPolicy || busy}
        />
        {busy ? (
          <button
            type="button"
            className="q-btn"
            onClick={() => void stop()}
            title="Stop generation"
          >
            <Square size={12} strokeWidth={1.8} />
            Stop
          </button>
        ) : (
          <button
            type="submit"
            className="q-btn q-btn-primary"
            disabled={blockedByPolicy || !question.trim()}
          >
            Ask
          </button>
        )}
      </form>
    </>
  );
}

export function AiDrawer({
  client,
  item,
  policy,
  providers,
  discoveredModelsByProvider,
  discoveringModels,
  aiSettings,
  initialMessages,
  onMessagesChange,
  onUpdateAiSettings,
  onDiscoverModels,
  onOpenSettings,
}: AiDrawerProps) {
  const clearFnRef = useRef<(() => void) | null>(null);
  const activeCfg = aiSettings.configs[aiSettings.activeProvider];
  const activeDescriptor = providers.find((p) => p.kind === aiSettings.activeProvider);
  const discovered = discoveredModelsByProvider[aiSettings.activeProvider];
  const modelsToShow =
    discovered && discovered.length > 0
      ? discovered
      : activeDescriptor?.fallbackModels ?? [];

  const isLocalProvider =
    aiSettings.activeProvider === "ollama" ||
    (aiSettings.activeProvider === "openai_compatible" &&
      Boolean(
        activeCfg.baseUrl?.includes("127.0.0.1") || activeCfg.baseUrl?.includes("localhost")
      ));

  const blockedByPolicy =
    !item ||
    policy.aiPolicy === "disabled" ||
    (policy.aiPolicy === "local_ollama" && !isLocalProvider);

  return (
    <aside className="q-ai-panel">
      <div className="q-pane-header">
        <h2 className="q-pane-title" style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
          <Sparkles size={15} strokeWidth={1.7} />
          Quire AI
        </h2>
        <div className="q-pane-actions">
          <span className="q-pane-meta">
            {activeDescriptor?.label ?? aiSettings.activeProvider}
          </span>
          {item && initialMessages.length > 0 && (
            <button
              type="button"
              className="q-btn q-icon-btn"
              onClick={() => clearFnRef.current?.()}
              title="Clear conversation for this paper"
              aria-label="Clear conversation"
            >
              <RotateCcw size={13} strokeWidth={1.7} />
            </button>
          )}
        </div>
      </div>

      <div className="q-ai-model-bar">
        <select
          className="q-select"
          aria-label="Choose AI model"
          value={aiSettings.activeModelId}
          onChange={(e) =>
            onUpdateAiSettings({ ...aiSettings, activeModelId: e.target.value })
          }
        >
          {modelsToShow.length === 0 ? (
            <option value="">No models loaded — refresh</option>
          ) : (
            modelsToShow.map((m) => (
              <option key={m.id} value={m.id}>
                {m.displayName} ({m.id})
              </option>
            ))
          )}
        </select>
        <button
          type="button"
          className="q-btn q-icon-btn"
          onClick={() => void onDiscoverModels(activeCfg)}
          disabled={discoveringModels}
          title="Refresh available non-legacy models"
          aria-label="Refresh available models"
        >
          <RefreshCw
            size={13}
            strokeWidth={1.7}
            className={discoveringModels ? "q-spin" : ""}
          />
        </button>
      </div>

      {item ? (
        <PaperChatSession
          key={item.key}
          client={client}
          item={item}
          policy={policy}
          blockedByPolicy={blockedByPolicy}
          isLocalProvider={isLocalProvider}
          aiSettings={aiSettings}
          initialMessages={initialMessages}
          onMessagesChange={onMessagesChange}
          onOpenSettings={onOpenSettings}
          registerClearHandler={(fn) => {
            clearFnRef.current = fn;
          }}
        />
      ) : (
        <div className="q-ai-body">
          <div className="q-notice">Select a paper to ask grounded questions.</div>
        </div>
      )}
    </aside>
  );
}
