import { ErrorResponse } from "@pomodoru/shared";
import { apiBaseUrl, tokenStore } from "@/state/stores";

export type ApiErrorKind = "network" | "http" | "invalid-response";

export class ApiError extends Error {
  constructor(
    readonly kind: ApiErrorKind,
    message: string,
    readonly status: number | null = null,
  ) {
    super(message);
    this.name = "ApiError";
  }

  get isUnauthorized(): boolean {
    return this.status === 401;
  }
}

export type Schema<T> = { safeParse(data: unknown): { success: true; data: T } | { success: false } };

type Request = {
  method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE";
  query?: Record<string, string | number | undefined>;
  body?: unknown;
};

/** The single path to the backend: adds the access token, parses the reply with a shared zod schema. */
export async function apiFetch<T>(path: string, schema: Schema<T>, { method = "GET", query, body }: Request = {}): Promise<T> {
  const search = Object.entries(query ?? {})
    .filter((entry): entry is [string, string | number] => entry[1] !== undefined)
    .map(([key, value]) => `${encodeURIComponent(key)}=${encodeURIComponent(String(value))}`)
    .join("&");
  const url = `${apiBaseUrl()}${path}${search ? `?${search}` : ""}`;
  const headers: Record<string, string> = { accept: "application/json" };
  const token = tokenStore.get();
  if (token) headers["cf-access-token"] = token;
  if (body !== undefined) headers["content-type"] = "application/json";

  let response: Response;
  try {
    response = await fetch(url, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) });
  } catch (error) {
    throw new ApiError("network", `Can't reach ${apiBaseUrl()}: ${(error as Error).message}`);
  }

  const json: unknown = await response.json().catch(() => undefined);
  if (!response.ok) {
    const message = ErrorResponse.safeParse(json).data?.error ?? `${method} ${path} failed`;
    throw new ApiError("http", message, response.status);
  }
  const parsed = schema.safeParse(json);
  if (!parsed.success) throw new ApiError("invalid-response", `Unexpected response from ${method} ${path}`, response.status);
  return parsed.data;
}
