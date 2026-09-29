/** Base URL of the Nexxupp backend API (no trailing slash). */
export const API_BASE_URL = (
  process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080"
).replace(/\/+$/, "");

export class ApiError extends Error {
  readonly status: number;
  readonly body: unknown;

  constructor(status: number, message: string, body: unknown) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.body = body;
  }
}

type FetchInit = RequestInit & {
  next?: { revalidate?: number | false; tags?: string[] };
};

/**
 * Typed fetch against the backend API. Throws {@link ApiError} on non-2xx.
 * Works in Server Components, Route Handlers, and Client Components.
 */
export async function apiFetch<T>(
  path: string,
  init?: FetchInit
): Promise<T> {
  const res = await fetch(`${API_BASE_URL}${path}`, init);
  if (!res.ok) {
    let body: unknown = null;
    try {
      body = await res.json();
    } catch {
      // Non-JSON error body — status code is the signal.
    }
    throw new ApiError(res.status, `API request failed: ${res.status} ${path}`, body);
  }
  return (await res.json()) as T;
}
