import { NextResponse } from "next/server";

export const dynamic = "force-dynamic";

const MAX_BODY_BYTES = 12_000;
const RATE_LIMIT_WINDOW_MS = 10 * 60 * 1000;
const RATE_LIMIT_MAX = 5;
const MAX_TRACKED_IPS = 1000;
const UPSTREAM_TIMEOUT_MS = 10_000;

const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
const FORM_ID_PATTERN = /^[A-Za-z0-9_-]{1,64}$/;

interface RateLimitEntry {
  count: number;
  resetAt: number;
}

// Best-effort in-memory rate limit per running instance. Good for a single
// Node server; use a shared store (Redis/KV) if deployed across many regions.
const rateLimit = new Map<string, RateLimitEntry>();

function getClientIp(request: Request): string {
  const forwarded = request.headers.get("x-forwarded-for");
  if (forwarded) return forwarded.split(",")[0]?.trim() || "unknown";
  return request.headers.get("x-real-ip")?.trim() || "unknown";
}

function isRateLimited(ip: string): boolean {
  const now = Date.now();
  const entry = rateLimit.get(ip);

  if (!entry || entry.resetAt <= now) {
    if (rateLimit.size >= MAX_TRACKED_IPS) {
      for (const [key, value] of rateLimit) {
        if (value.resetAt <= now) rateLimit.delete(key);
      }
      if (rateLimit.size >= MAX_TRACKED_IPS) {
        const oldest = rateLimit.keys().next().value;
        if (oldest !== undefined) rateLimit.delete(oldest);
      }
    }
    rateLimit.set(ip, { count: 1, resetAt: now + RATE_LIMIT_WINDOW_MS });
    return false;
  }

  if (entry.count >= RATE_LIMIT_MAX) return true;
  entry.count += 1;
  return false;
}

function isSameOrigin(request: Request): boolean {
  const host =
    request.headers.get("x-forwarded-host")?.split(",")[0]?.trim() ||
    request.headers.get("host");
  if (!host) return false;

  const source = request.headers.get("origin") ?? request.headers.get("referer");
  if (!source) return false;

  try {
    return new URL(source).host === host;
  } catch {
    return false;
  }
}

function json(body: unknown, status = 200) {
  return NextResponse.json(body, {
    status,
    headers: { "Cache-Control": "no-store" },
  });
}

function cleanString(value: unknown, maxLength: number): string | null {
  if (typeof value !== "string") return null;
  const trimmed = value.trim();
  if (!trimmed || trimmed.length > maxLength) return null;
  return trimmed;
}

export async function POST(request: Request) {
  if (!isSameOrigin(request)) {
    return json({ ok: false, error: "forbidden" }, 403);
  }

  const contentType = request.headers.get("content-type") ?? "";
  if (!contentType.toLowerCase().startsWith("application/json")) {
    return json({ ok: false, error: "unsupported_media_type" }, 415);
  }

  const contentLength = Number(request.headers.get("content-length") ?? 0);
  if (Number.isFinite(contentLength) && contentLength > MAX_BODY_BYTES) {
    return json({ ok: false, error: "payload_too_large" }, 413);
  }

  const ip = getClientIp(request);
  if (isRateLimited(ip)) {
    return json({ ok: false, error: "rate_limited" }, 429);
  }

  let body: unknown;
  try {
    const raw = await request.text();
    if (Buffer.byteLength(raw, "utf8") > MAX_BODY_BYTES) {
      return json({ ok: false, error: "payload_too_large" }, 413);
    }
    body = JSON.parse(raw);
  } catch {
    return json({ ok: false, error: "invalid_json" }, 400);
  }

  if (!body || typeof body !== "object" || Array.isArray(body)) {
    return json({ ok: false, error: "invalid_body" }, 400);
  }

  const data = body as Record<string, unknown>;

  // Silently accept honeypot hits so bots do not learn they were caught.
  if (typeof data._gotcha === "string" && data._gotcha.trim() !== "") {
    return json({ ok: true }, 200);
  }

  const name = cleanString(data.name, 120);
  const email = cleanString(data.email, 254);
  const subject = cleanString(data.subject, 200);
  const message = cleanString(data.message, 5000);

  if (!name || !email || !subject || !message) {
    return json({ ok: false, error: "invalid_fields" }, 400);
  }
  if (!EMAIL_PATTERN.test(email)) {
    return json({ ok: false, error: "invalid_email" }, 400);
  }

  const formId = process.env.FORMSPREE_FORM_ID?.trim();
  if (!formId || !FORM_ID_PATTERN.test(formId)) {
    console.error("Contact form is misconfigured: missing FORMSPREE_FORM_ID");
    return json({ ok: false, error: "service_unavailable" }, 503);
  }

  try {
    const upstream = await fetch(`https://formspree.io/f/${formId}`, {
      method: "POST",
      headers: {
        Accept: "application/json",
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        name,
        email,
        subject,
        message,
        _subject: `New message from the Nexxupp website: ${subject}`,
        _replyto: email,
      }),
      signal: AbortSignal.timeout(UPSTREAM_TIMEOUT_MS),
      cache: "no-store",
    });

    if (!upstream.ok) {
      console.error(`Formspree delivery failed with status ${upstream.status}`);
      return json({ ok: false, error: "delivery_failed" }, 502);
    }
  } catch (error) {
    console.error("Formspree request failed", error);
    return json({ ok: false, error: "delivery_failed" }, 502);
  }

  return json({ ok: true }, 200);
}

export function GET() {
  return json({ ok: false, error: "method_not_allowed" }, 405);
}

export function PUT() {
  return json({ ok: false, error: "method_not_allowed" }, 405);
}

export function PATCH() {
  return json({ ok: false, error: "method_not_allowed" }, 405);
}

export function DELETE() {
  return json({ ok: false, error: "method_not_allowed" }, 405);
}
