"use client";

import { useEffect, useRef, useState, type ReactNode } from "react";
import { motion } from "framer-motion";
import Image from "next/image";
import Link from "next/link";
import { useRouter } from "next/navigation";
import {
  getMyProfile,
  logoutUser,
  updateMyProfile,
  uploadMyAvatar,
} from "../api";
import type { UserProfile } from "../types";
import { clearSession, pingSession, readSession } from "../session";
import { ApiError } from "@/lib/api-client";
import Sidebar from "@/components/Sidebar/Sidebar";
import {
  BillingSection,
  DangerSection,
  DeveloperSection,
  PreferencesSection,
  ProductsSection,
  SecuritySection,
} from "./AccountSections";
import styles from "./ProfilePage.module.css";

const MAX_AVATAR_BYTES = 5 * 1024 * 1024;
const AVATAR_TYPES = ["image/png", "image/jpeg", "image/webp", "image/gif"];

type Panel =
  | "profile"
  | "products"
  | "billing"
  | "preferences"
  | "security"
  | "developer"
  | "danger";

const PANELS = [
  {
    id: "profile",
    label: "Profile",
    icon: (
      <>
        <circle cx="12" cy="8" r="4" />
        <path d="M4 21c0-4 3.6-6.5 8-6.5s8 2.5 8 6.5" />
      </>
    ),
  },
  {
    id: "products",
    label: "Products",
    icon: <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />,
  },
  {
    id: "billing",
    label: "Billing",
    icon: (
      <>
        <rect x="2" y="5" width="20" height="14" rx="2" />
        <path d="M2 10h20" />
      </>
    ),
  },
  {
    id: "preferences",
    label: "Preferences",
    icon: (
      <>
        <circle cx="12" cy="12" r="3" />
        <path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1L7 17M17 7l2.1-2.1" />
      </>
    ),
  },
  {
    id: "security",
    label: "Security",
    icon: <path d="M12 2l8 3v6c0 5-3.5 9.3-8 11-4.5-1.7-8-6-8-11V5z" />,
  },
  {
    id: "developer",
    label: "Developer",
    icon: <path d="M8 6l-6 6 6 6M16 6l6 6-6 6" />,
  },
  {
    id: "danger",
    label: "Danger zone",
    icon: (
      <>
        <path d="M12 3l10 18H2z" />
        <path d="M12 10v5M12 18.5v.5" />
      </>
    ),
  },
] satisfies { id: Panel; label: string; icon: ReactNode }[];

function errMsg(err: unknown): string {
  return err instanceof Error ? err.message : "Something went wrong.";
}

export default function ProfilePage({
  userId,
  canonicalize = false,
}: {
  /** When set, only the owner (me.id === userId) may view this page. */
  userId?: string;
  /** When true and no userId given, replace the URL with /user/[my id]. */
  canonicalize?: boolean;
}) {
  const router = useRouter();
  const fileRef = useRef<HTMLInputElement>(null);
  const [profile, setProfile] = useState<UserProfile | null>(null);
  const [status, setStatus] = useState<"checking" | "guest" | "ready">(() =>
    typeof window === "undefined" || !readSession() ? "guest" : "checking"
  );
  const [loadError, setLoadError] = useState<string | null>(null);
  const [username, setUsername] = useState("");
  const [saving, setSaving] = useState(false);
  const [avatarBusy, setAvatarBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [panel, setPanel] = useState<Panel>("profile");
  const [isEditing, setIsEditing] = useState(false);
  const [pendingAvatar, setPendingAvatar] = useState<{
    file: File;
    url: string;
  } | null>(null);

  useEffect(() => {
    if (status !== "checking") return;
    let cancelled = false;
    getMyProfile()
      .then((me) => {
        if (cancelled) return;
        setProfile(me);
        setUsername(me.username ?? "");
        if (canonicalize && !userId) {
          router.replace(`/user/${me.id}`);
          return;
        }
        setStatus("ready");
      })
      .catch((err: unknown) => {
        if (cancelled) return;
        if (err instanceof ApiError && err.status === 401) {
          // Refresh token is gone too (revoked, expired, or never issued
          // here) — drop the stale hint so the navbar agrees and send the
          // user straight to login instead of an expired-session notice.
          clearSession();
          pingSession();
          router.replace("/login");
          return;
        }
        setLoadError(errMsg(err));
        setStatus("guest");
      });
    return () => {
      cancelled = true;
    };
  }, [status, router, canonicalize, userId]);

  function clearPendingAvatar() {
    setPendingAvatar((prev) => {
      if (prev) URL.revokeObjectURL(prev.url);
      return null;
    });
  }

  function startEdit() {
    setUsername(profile?.username ?? "");
    setNotice(null);
    clearPendingAvatar();
    setIsEditing(true);
  }

  function cancelEdit() {
    setUsername(profile?.username ?? "");
    setNotice(null);
    clearPendingAvatar();
    setIsEditing(false);
  }

  async function saveUsername() {
    const value = username.trim();
    if (value.length > 30) {
      setNotice("Username must be 30 characters or fewer.");
      return;
    }
    setSaving(true);
    setNotice(null);
    try {
      const me = await updateMyProfile({ username: value || undefined });
      setProfile(me);
      setUsername(me.username ?? "");
      pingSession();
      setNotice("Profile updated.");
      setIsEditing(false);
    } catch (err: unknown) {
      setNotice(errMsg(err));
    } finally {
      setSaving(false);
    }
  }

  // Selecting a file only stages a local preview — nothing uploads until
  // the user confirms with "Upload picture".
  function stageAvatar(file: File | undefined) {
    if (!file) return;
    if (!AVATAR_TYPES.includes(file.type)) {
      setNotice("Avatar must be a PNG, JPEG, WebP, or GIF.");
      return;
    }
    if (file.size > MAX_AVATAR_BYTES) {
      setNotice("Avatar must be 5MB or smaller.");
      return;
    }
    setNotice(null);
    setPendingAvatar((prev) => {
      if (prev) URL.revokeObjectURL(prev.url);
      return { file, url: URL.createObjectURL(file) };
    });
    if (fileRef.current) fileRef.current.value = "";
  }

  function discardAvatar() {
    clearPendingAvatar();
    setNotice(null);
  }

  async function confirmAvatar() {
    if (!pendingAvatar) return;
    setAvatarBusy(true);
    setNotice(null);
    try {
      const me = await uploadMyAvatar(pendingAvatar.file);
      setProfile(me);
      pingSession();
      clearPendingAvatar();
      setNotice("Profile picture updated.");
    } catch (err: unknown) {
      setNotice(errMsg(err));
    } finally {
      setAvatarBusy(false);
    }
  }

  // Revoke the staged object URL if the component unmounts mid-preview.
  useEffect(() => {
    return () => {
      setPendingAvatar((prev) => {
        if (prev) URL.revokeObjectURL(prev.url);
        return prev;
      });
    };
  }, []);

  async function removeAvatar() {
    setAvatarBusy(true);
    setNotice(null);
    try {
      const me = await updateMyProfile({ remove_avatar: true });
      setProfile(me);
      pingSession();
      setNotice("Profile picture removed.");
    } catch (err: unknown) {
      setNotice(errMsg(err));
    } finally {
      setAvatarBusy(false);
    }
  }

  async function logout() {
    try {
      await logoutUser();
    } catch {
      // Server revocation failing shouldn't trap the user here.
    }
    clearSession();
    router.push("/");
  }

  if (status === "checking") {
    return (
      <div className={styles.wrap}>
        <p className={styles.muted}>Loading your profile…</p>
      </div>
    );
  }

  if (status === "guest") {
    return (
      <div className={styles.wrap}>
        <h1 className={styles.title}>Your profile</h1>
        <p className={styles.muted}>
          {loadError ?? "You need to be signed in to see this page."}
        </p>
        <Link className={styles.primary} href="/login">
          Log in
        </Link>
      </div>
    );
  }

  // The backend exposes no public profiles — /user/[id] is the owner's page.
  if (userId && profile && profile.id !== userId) {
    return (
      <div className={styles.wrap}>
        <h1 className={styles.title}>Your profile</h1>
        <p className={styles.muted}>This profile isn&apos;t available.</p>
        <Link className={styles.primary} href={`/user/${profile.id}`}>
          Go to my profile
        </Link>
      </div>
    );
  }

  const initial = (profile?.username || profile?.email || "?")
    .trim()
    .charAt(0)
    .toUpperCase();

  const displayName =
    profile?.username || profile?.email.split("@")[0] || "Unnamed";

  return (
    <div className={styles.wrap}>
      <div className={styles.layout}>
        <Sidebar
          items={PANELS}
          active={panel}
          onSelect={(id) => setPanel(id as Panel)}
        />
        <div className={styles.content}>
          <div className={styles.card}>
            {panel === "profile" && (
              <div className={styles.section}>
                <div className={styles.sectionHead}>
                  <h2 className={styles.sectionHeadTitle}>Profile</h2>
                  {!isEditing ? (
                    <button
                      type="button"
                      className={`${styles.secondary} ${styles.editBtn}`}
                      onClick={startEdit}
                    >
                      Edit profile
                    </button>
                  ) : (
                    <div className={styles.headActions}>
                      <button
                        type="button"
                        className={`${styles.ghost} ${styles.editBtn}`}
                        disabled={saving || avatarBusy}
                        onClick={cancelEdit}
                      >
                        Cancel
                      </button>
                      <button
                        type="button"
                        className={`${styles.primary} ${styles.editBtnPrimary}`}
                        disabled={saving || avatarBusy}
                        onClick={() => void saveUsername()}
                      >
                        {saving ? "Saving…" : "Save"}
                      </button>
                    </div>
                  )}
                </div>

                <motion.div
                  key={isEditing ? "edit" : "view"}
                  className={styles.profileBody}
                  initial={{ opacity: 0, y: 6 }}
                  animate={{ opacity: 1, y: 0 }}
                  transition={{ duration: 0.18 }}
                >
                  {!isEditing ? (
                    <>
                      <div className={styles.identity}>
                        {profile?.avatar_url ? (
                          <Image
                            className={styles.identityAvatar}
                            src={profile.avatar_url}
                            alt="Your profile picture"
                            width={72}
                            height={72}
                          />
                        ) : (
                          <span
                            className={styles.identityFallback}
                            aria-hidden="true"
                          >
                            {initial}
                          </span>
                        )}
                        <div className={styles.identityText}>
                          <div className={styles.heroHandle}>
                            {profile?.username ? (
                              <>
                                <span className={styles.at} aria-hidden="true">
                                  @
                                </span>
                                {profile.username}
                              </>
                            ) : (
                              displayName
                            )}
                            {profile?.is_verified && (
                              <span className={styles.verified}>Verified</span>
                            )}
                          </div>
                          <div className={styles.heroMeta}>
                            {profile?.email}
                            {!profile?.is_verified && (
                              <span className={styles.unverified}>
                                Unverified
                              </span>
                            )}
                          </div>
                        </div>
                      </div>

                      <div className={styles.row}>
                        <span className={styles.label}>Username</span>
                        <span className={styles.value}>
                          {profile?.username ? (
                            <span className={styles.handle}>
                              <span className={styles.at} aria-hidden="true">
                                @
                              </span>
                              {profile.username}
                            </span>
                          ) : (
                            <span className={styles.muted}>Not set</span>
                          )}
                        </span>
                      </div>
                      <div className={styles.row}>
                        <span className={styles.label}>Email</span>
                        <span className={styles.value}>{profile?.email}</span>
                      </div>
                    </>
                  ) : (
                    <>
                      <div className={styles.avatarRow}>
                        {profile?.avatar_url ? (
                          <Image
                            className={styles.avatar}
                            src={profile.avatar_url}
                            alt="Your profile picture"
                            width={96}
                            height={96}
                          />
                        ) : (
                          <span
                            className={styles.avatarFallback}
                            aria-hidden="true"
                          >
                            {initial}
                          </span>
                        )}
                        <div className={styles.avatarEdit}>
                          <input
                            ref={fileRef}
                            type="file"
                            accept={AVATAR_TYPES.join(",")}
                            hidden
                            aria-label="Choose a profile picture"
                            onChange={(e) => void onFile(e.target.files?.[0])}
                          />
                          <div className={styles.avatarActions}>
                            <button
                              type="button"
                              className={styles.secondary}
                              disabled={avatarBusy}
                              onClick={() => fileRef.current?.click()}
                            >
                              {avatarBusy
                                ? "Uploading…"
                                : profile?.avatar_url
                                  ? "Change picture"
                                  : "Upload picture"}
                            </button>
                            {profile?.avatar_url && (
                              <button
                                type="button"
                                className={styles.ghostDanger}
                                disabled={avatarBusy}
                                onClick={() => void removeAvatar()}
                              >
                                Remove
                              </button>
                            )}
                          </div>
                          <p className={styles.hint}>
                            PNG, JPEG, WebP or GIF · up to 5MB
                          </p>
                        </div>
                      </div>

                      <label className={styles.field}>
                        <span className={styles.labelRow}>
                          <span className={styles.label}>Username</span>
                          <span className={styles.count}>
                            {username.length}/30
                          </span>
                        </span>
                        <span className={styles.handleInput}>
                          <span className={styles.atLarge} aria-hidden="true">
                            @
                          </span>
                          <input
                            className={styles.handleInputEl}
                            value={username}
                            maxLength={30}
                            autoComplete="username"
                            placeholder="choose-a-handle"
                            disabled={saving}
                            aria-label="Username"
                            onChange={(e) => setUsername(e.target.value)}
                            onKeyDown={(e) => {
                              if (e.key === "Enter") void saveUsername();
                              if (e.key === "Escape") cancelEdit();
                            }}
                          />
                        </span>
                        <span className={styles.hint}>
                          3–30 characters: lowercase letters, numbers,
                          underscores.
                        </span>
                      </label>

                      <div className={styles.row}>
                        <span className={styles.label}>Email</span>
                        <span className={styles.value}>
                          {profile?.email}{" "}
                          {profile?.is_verified && (
                            <span className={styles.verified}>Verified</span>
                          )}
                        </span>
                        <span className={styles.hint}>
                          Email can&apos;t be changed here — contact support if
                          you need a new one.
                        </span>
                      </div>
                    </>
                  )}
                </motion.div>

                {notice && (
                  <p className={styles.notice} role="status">
                    {notice}
                  </p>
                )}

                <div className={styles.actions}>
                  <button
                    type="button"
                    className={styles.ghost}
                    onClick={() => void logout()}
                  >
                    Log out
                  </button>
                </div>
              </div>
            )}
            {panel === "products" && <ProductsSection />}
            {panel === "billing" && <BillingSection />}
            {panel === "preferences" && <PreferencesSection />}
            {panel === "security" && <SecuritySection />}
            {panel === "developer" && <DeveloperSection />}
            {panel === "danger" && <DangerSection />}
          </div>
        </div>
      </div>
    </div>
  );
}
