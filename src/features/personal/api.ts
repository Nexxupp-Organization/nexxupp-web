import { authedFetch } from "@/features/auth/api";

/** One row of GET /personal/photos/timeline (images only, newest first). */
export interface PhotoTimelineItem {
  id: string;
  folder_id: string | null;
  filename: string;
  mime_type: string;
  url: string;
  bytes: number;
  taken_at: string | null;
  upload_mode: string | null;
  created_at: string;
}

export type PhotoUploadMode = "auto" | "selected";

/** SHA-256 hex of a file for auto-backup dedup (`content_hash`). */
export async function sha256Hex(file: Blob): Promise<string> {
  const buf = await file.arrayBuffer();
  const digest = await crypto.subtle.digest("SHA-256", buf);
  return [...new Uint8Array(digest)]
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

/**
 * POST /personal/files — upload one photo (multipart `file`, ≤15MB).
 * Optional photo fields: capture time, content hash (dedup: same hash
 * returns the existing row with no second charge), backup mode.
 */
export function uploadPhoto(
  file: Blob,
  opts?: {
    takenAt?: string;
    contentHash?: string;
    uploadMode?: PhotoUploadMode;
    folderId?: string;
  },
  init?: RequestInit
): Promise<PhotoTimelineItem> {
  const form = new FormData();
  form.append("file", file);
  if (opts?.takenAt) form.append("taken_at", opts.takenAt);
  if (opts?.contentHash) form.append("content_hash", opts.contentHash);
  if (opts?.uploadMode) form.append("upload_mode", opts.uploadMode);
  const query = opts?.folderId
    ? `?folder_id=${encodeURIComponent(opts.folderId)}`
    : "";
  return authedFetch<PhotoTimelineItem>(`/personal/files${query}`, {
    method: "POST",
    body: form,
    ...init,
  });
}

/**
 * GET /personal/photos/timeline — cursor page. Pass the last row's
 * `created_at` + `id` as the next page's `before_*`. Omit both for page 1.
 */
export function listPhotosTimeline(
  opts?: {
    limit?: number;
    beforeCreatedAt?: string;
    beforeId?: string;
  },
  init?: RequestInit
): Promise<PhotoTimelineItem[]> {
  const params = new URLSearchParams();
  if (opts?.limit !== undefined) params.set("limit", String(opts.limit));
  if (opts?.beforeCreatedAt) params.set("before_created_at", opts.beforeCreatedAt);
  if (opts?.beforeId) params.set("before_id", opts.beforeId);
  const query = params.toString() ? `?${params.toString()}` : "";
  return authedFetch<PhotoTimelineItem[]>(
    `/personal/photos/timeline${query}`,
    init
  );
}
