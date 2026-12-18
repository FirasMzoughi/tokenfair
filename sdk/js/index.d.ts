export interface TokenfairOptions {
  /** Your gateway, e.g. "https://ai.example.com". */
  baseUrl: string;
  /** A Tokenfair key: browser (tf_pk_), mobile (tf_mk_), or server (tf_sk_, on a server only). */
  key: string;
  /** The signed-in user's login token, or a function that returns it. */
  userToken?: string | null | (() => string | null | Promise<string | null>);
  /** A stable id for this install, for mobile keys without login. */
  deviceId?: string | null;
  /** The user's id, for server keys only. */
  user?: string | null;
  /** Language of Tokenfair's own messages, such as "ar". */
  lang?: string | null;
  fetch?: typeof fetch;
}

export interface ChatMessage {
  role: "system" | "user" | "assistant";
  content: string;
}

export declare class TokenfairError extends Error {
  /** HTTP status, or 0 when the gateway could not be reached. */
  status: number;
  /** Tokenfair's code, such as "user_daily_limit". */
  code: string | null;
  retryAfter: number | null;
  resetsAt: string | null;
  body: unknown;
  readonly isLimit: boolean;
}

export declare class Tokenfair {
  constructor(options: TokenfairOptions);
  static newDeviceId(): string;
  baseUrl: string;
  key: string;
  userToken: TokenfairOptions["userToken"];
  deviceId: string | null;
  user: string | null;
  lang: string | null;
  /** Requests left today for this user, from the last answer. */
  remaining: number | null;
  /** Provider that answered the last request. */
  provider: string | null;
  chat(
    input: string | ChatMessage[],
    options?: { model?: string; maxTokens?: number; onToken?: (piece: string, full: string) => void; signal?: AbortSignal },
  ): Promise<string>;
  transcribe(
    audio: Blob | ArrayBuffer | Uint8Array,
    options?: { filename?: string; language?: string; prompt?: string; model?: string; signal?: AbortSignal },
  ): Promise<string>;
  speak(text: string, options?: { voice?: string; model?: string; signal?: AbortSignal }): Promise<{ audio: ArrayBuffer; contentType: string }>;
  image(prompt: string, options?: { model?: string; seed?: number; signal?: AbortSignal }): Promise<{ base64: string; dataUrl: string }>;
}

export default Tokenfair;
