import type {
  ChatRequestOptions,
  ChatTransport,
  UIMessage,
  UIMessageChunk,
} from "ai";
import type { ProviderConfig, ProviderKind } from "../types";
import type { QuireClient } from "./client";

export interface QuireMessageMetadata {
  modelId?: string;
  provider?: ProviderKind;
}

export type QuireUIMessage = UIMessage<QuireMessageMetadata>;

export interface QuireTransportContext {
  client: QuireClient;
  itemKey: string;
  modelId: string;
  provider: ProviderConfig;
}

export function extractMessageText(message: QuireUIMessage): string {
  return message.parts
    .filter((p): p is { type: "text"; text: string } => p.type === "text")
    .map((p) => p.text)
    .join("");
}

/**
 * Bridges `@ai-sdk/react`'s `useChat` hook to Quire's `/quire/v1/ai/ask` local server route.
 */
export class QuireChatTransport implements ChatTransport<QuireUIMessage> {
  constructor(private readonly getContext: () => QuireTransportContext) {}

  async sendMessages(
    options: {
      trigger: "submit-message" | "regenerate-message";
      chatId: string;
      messageId: string | undefined;
      messages: QuireUIMessage[];
      abortSignal: AbortSignal | undefined;
    } & ChatRequestOptions
  ): Promise<ReadableStream<UIMessageChunk<QuireMessageMetadata>>> {
    const lastUserMessage = [...options.messages]
      .reverse()
      .find((m) => m.role === "user");
    const question = lastUserMessage ? extractMessageText(lastUserMessage).trim() : "";
    if (!question) {
      throw new Error("Question is empty");
    }

    const { client, itemKey, modelId, provider } = this.getContext();
    const response = await client.askAi(
      [itemKey],
      question,
      modelId,
      provider,
      options.abortSignal
    );

    const textId = `txt-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
    const metadata: QuireMessageMetadata = {
      modelId: response.modelId,
      provider: response.provider,
    };

    return new ReadableStream<UIMessageChunk<QuireMessageMetadata>>({
      start(controller) {
        controller.enqueue({
          type: "start",
          messageMetadata: metadata,
        });
        controller.enqueue({
          type: "text-start",
          id: textId,
        });
        controller.enqueue({
          type: "text-delta",
          id: textId,
          delta: response.answer,
        });
        controller.enqueue({
          type: "text-end",
          id: textId,
        });
        controller.enqueue({
          type: "finish",
          finishReason: "stop",
          messageMetadata: metadata,
        });
        controller.close();
      },
    });
  }

  async reconnectToStream(): Promise<ReadableStream<UIMessageChunk<QuireMessageMetadata>> | null> {
    return null;
  }
}
