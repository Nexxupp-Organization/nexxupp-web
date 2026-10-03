"use client";

import { useEffect, useState, type ReactNode } from "react";
import {
  changePassword,
  deleteAccount,
  exportAccount,
  getSessions,
  logoutAllSessions,
  logoutSession,
  mfaDisable,
  mfaEnable,
  mfaSetup,
  mfaStatus,
} from "../api";
import type { MfaSetupResponse, SessionInfo } from "../types";
import {
  createCheckout,
  deleteProduct,
  enableProduct,
  getSettings,
  getUsage,
  listMyProducts,
  provisionCortexKey,
  updateSettings,
} from "@/features/account/api";
import type {
  UsageResponse,
  UserProductsResponse,
} from "@/features/account/types";
import type { UserSettings } from "../types";
import styles from "./ProfilePage.module.css";

function errMsg(err: unknown): string {
  return err instanceof Error ? err.message : "Something went wrong.";
}

function Section({
  title,
  children,
}: {
  title: string;
  children: ReactNode;
}) {
  return (
    <div className={styles.section}>
      <h2 className={styles.sectionTitle}>{title}</h2>
      {children}
    </div>
  );
}

/** Simple account panels over the connected /me + auth APIs. */
export default function AccountSections() {
  return (
    <>
      <ProductsSection />
      <BillingSection />
      <PreferencesSection />
      <SecuritySection />
      <DeveloperSection />
      <DangerSection />
    </>
  );
}

export function ProductsSection() {
  const [data, setData] = useState<UserProductsResponse | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    listMyProducts()
      .then((res) => {
        if (!cancelled) setData(res);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  async function enable(slug: string) {
    setBusy(true);
    setNotice(null);
    try {
      setData(await enableProduct(slug));
    } catch (err: unknown) {
      setNotice(errMsg(err));
    } finally {
      setBusy(false);
    }
  }

  async function remove(slug: string) {
    const password = window.prompt("Confirm with your password:");
    if (!password) return;
    setBusy(true);
    setNotice(null);
    try {
      setData(await deleteProduct(slug, password));
    } catch (err: unknown) {
      setNotice(errMsg(err));
    } finally {
      setBusy(false);
    }
  }

  if (!data) return null;
  return (
    <Section title="My products">
      {data.needs_setup && (
        <p className={styles.muted}>Nothing enabled yet — pick one below.</p>
      )}
      {data.products.map((p) => (
        <div key={p.slug} className={styles.listRow}>
          <span className={styles.value}>
            {p.name}{" "}
            <span className={styles.badge}>
              {p.status === "enabled"
                ? "Enabled"
                : p.status === "deleted"
                  ? "Removed"
                  : "Available"}
            </span>
          </span>
          {p.status === "enabled" ? (
            <button
              type="button"
              className={styles.ghost}
              disabled={busy}
              onClick={() => void remove(p.slug)}
            >
              Remove
            </button>
          ) : (
            <button
              type="button"
              className={styles.secondary}
              disabled={busy}
              onClick={() => void enable(p.slug)}
            >
              Enable
            </button>
          )}
        </div>
      ))}
      {notice && <p className={styles.notice}>{notice}</p>}
    </Section>
  );
}

export function BillingSection() {
  const [usage, setUsage] = useState<UsageResponse | null>(null);
  const [amount, setAmount] = useState("500");
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    getUsage()
      .then((res) => {
        if (!cancelled) setUsage(res);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  async function checkout(pack: string, amount_rupees?: number) {
    setBusy(true);
    setNotice(null);
    try {
      const res = await createCheckout({ pack, amount_rupees });
      window.location.href = res.url;
    } catch (err: unknown) {
      setNotice(errMsg(err));
      setBusy(false);
    }
  }

  if (!usage) return null;
  return (
    <Section title="Billing">
      <div className={styles.row}>
        <span className={styles.label}>Balance</span>
        <span className={styles.value}>
          {usage.balance} credits · {usage.tier} · {usage.billing_status}
        </span>
      </div>
      <div className={styles.row}>
        <span className={styles.label}>Storage</span>
        <span className={styles.value}>
          {(usage.storage_bytes_used / 1048576).toFixed(1)} /{" "}
          {(usage.storage_quota_bytes / 1073741824).toFixed(1)} GB
        </span>
      </div>
      <div className={styles.actions}>
        <button
          type="button"
          className={styles.secondary}
          disabled={busy}
          onClick={() => void checkout("base")}
        >
          Go Pro
        </button>
        <input
          className={styles.smallInput}
          value={amount}
          inputMode="numeric"
          aria-label="Top-up amount in rupees"
          onChange={(e) => setAmount(e.target.value.replace(/[^0-9]/g, ""))}
        />
        <button
          type="button"
          className={styles.secondary}
          disabled={busy}
          onClick={() =>
            void checkout("custom", Math.max(50, Number(amount) || 50))
          }
        >
          Top up
        </button>
      </div>
      {usage.recent.length > 0 && (
        <div className={styles.row}>
          <span className={styles.label}>Recent</span>
          {usage.recent.slice(0, 5).map((e) => (
            <span key={e.id} className={styles.value}>
              {e.reason} · {(e.delta_milli / 1000).toFixed(1)}
            </span>
          ))}
        </div>
      )}
      {notice && <p className={styles.notice}>{notice}</p>}
    </Section>
  );
}

export function PreferencesSection() {
  const [settings, setSettings] = useState<UserSettings | null>(null);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    getSettings()
      .then((res) => {
        if (!cancelled) setSettings(res);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  async function save(patch: Partial<UserSettings>) {
    setSaving(true);
    setNotice(null);
    try {
      setSettings(await updateSettings(patch));
      setNotice("Preferences saved.");
    } catch (err: unknown) {
      setNotice(errMsg(err));
    } finally {
      setSaving(false);
    }
  }

  if (!settings) return null;
  return (
    <Section title="Preferences">
      <div className={styles.grid2}>
        <label className={styles.field}>
          <span className={styles.label}>Theme</span>
          <select
            className={styles.input}
            value={settings.theme}
            disabled={saving}
            onChange={(e) => void save({ theme: e.target.value })}
          >
            <option value="system">System</option>
            <option value="light">Light</option>
            <option value="dark">Dark</option>
          </select>
        </label>
        <label className={styles.field}>
          <span className={styles.label}>Week starts on</span>
          <select
            className={styles.input}
            value={settings.week_starts_on}
            disabled={saving}
            onChange={(e) => void save({ week_starts_on: Number(e.target.value) })}
          >
            <option value={1}>Monday</option>
            <option value={0}>Sunday</option>
          </select>
        </label>
      </div>
      <label className={styles.field}>
        <span className={styles.label}>Timezone</span>
        <input
          className={styles.input}
          defaultValue={settings.timezone}
          key={settings.timezone}
          onBlur={(e) =>
            e.target.value !== settings.timezone &&
            void save({ timezone: e.target.value || "UTC" })
          }
        />
      </label>
      <label className={styles.check}>
        <input
          type="checkbox"
          checked={settings.email_notifications}
          disabled={saving}
          onChange={(e) => void save({ email_notifications: e.target.checked })}
        />{" "}
        Email notifications
      </label>
      {notice && <p className={styles.notice}>{notice}</p>}
    </Section>
  );
}

export function SecuritySection() {
  const [sessions, setSessions] = useState<SessionInfo[] | null>(null);
  const [current, setCurrent] = useState("");
  const [next, setNext] = useState("");
  const [notice, setNotice] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  function reload() {
    getSessions()
      .then(setSessions)
      .catch(() => {});
  }

  useEffect(reload, []);

  async function revokeOne(id: string) {
    const password = window.prompt("Confirm with your password:");
    if (!password) return;
    setBusy(true);
    try {
      await logoutSession(id, { password });
      reload();
    } catch (err: unknown) {
      setNotice(errMsg(err));
    } finally {
      setBusy(false);
    }
  }

  async function revokeAll() {
    const password = window.prompt("Confirm with your password:");
    if (!password) return;
    setBusy(true);
    try {
      await logoutAllSessions({ password });
      window.location.href = "/login";
    } catch (err: unknown) {
      setNotice(errMsg(err));
      setBusy(false);
    }
  }

  async function changePw() {
    if (!current || next.length < 10) {
      setNotice("New password must be at least 10 characters.");
      return;
    }
    setBusy(true);
    setNotice(null);
    try {
      await changePassword({ current_password: current, new_password: next });
      setCurrent("");
      setNext("");
      setNotice("Password changed.");
    } catch (err: unknown) {
      setNotice(errMsg(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Section title="Security">
      <div className={styles.row}>
        <span className={styles.label}>Sessions</span>
        {(sessions ?? []).map((s) => (
          <span key={s.id} className={styles.value}>
            {s.device ?? "Unknown device"} · {s.ip ?? "no ip"}
            {s.is_current ? " · this device" : ""}{" "}
            {!s.is_current && (
              <button
                type="button"
                className={styles.ghost}
                disabled={busy}
                onClick={() => void revokeOne(s.id)}
              >
                Revoke
              </button>
            )}
          </span>
        ))}
        <button
          type="button"
          className={styles.ghost}
          disabled={busy}
          onClick={() => void revokeAll()}
        >
          Log out everywhere
        </button>
      </div>
      <div className={styles.grid2}>
        <input
          className={styles.input}
          type="password"
          placeholder="Current password"
          value={current}
          onChange={(e) => setCurrent(e.target.value)}
        />
        <input
          className={styles.input}
          type="password"
          placeholder="New password (10+ chars)"
          value={next}
          onChange={(e) => setNext(e.target.value)}
        />
      </div>
      <div className={styles.actions}>
        <button
          type="button"
          className={styles.secondary}
          disabled={busy}
          onClick={() => void changePw()}
        >
          Change password
        </button>
      </div>
      <MfaBlock onNotice={setNotice} />
      {notice && <p className={styles.notice}>{notice}</p>}
    </Section>
  );
}

function MfaBlock({ onNotice }: { onNotice: (m: string) => void }) {
  const [enabled, setEnabled] = useState<boolean | null>(null);
  const [setup, setSetup] = useState<MfaSetupResponse | null>(null);
  const [code, setCode] = useState("");
  const [secret, setSecret] = useState("");

  useEffect(() => {
    mfaStatus()
      .then((s) => setEnabled(s.mfa_enabled))
      .catch(() => {});
  }, []);

  async function start() {
    try {
      setSetup(await mfaSetup());
    } catch (err: unknown) {
      onNotice(errMsg(err));
    }
  }

  async function enable() {
    try {
      await mfaEnable({ code });
      setEnabled(true);
      setSetup(null);
      setCode("");
      onNotice("Authenticator enabled.");
    } catch (err: unknown) {
      onNotice(errMsg(err));
    }
  }

  async function disable() {
    if (!secret) {
      onNotice("Enter your password or a code to disable.");
      return;
    }
    try {
      await mfaDisable({ password_or_code: secret });
      setEnabled(false);
      setSecret("");
      onNotice("Authenticator disabled.");
    } catch (err: unknown) {
      onNotice(errMsg(err));
    }
  }

  if (enabled === null) return null;
  return (
    <div className={styles.row}>
      <span className={styles.label}>Authenticator app</span>
      <span className={styles.value}>{enabled ? "On" : "Off"}</span>
      {!enabled && !setup && (
        <div className={styles.actions}>
          <button
            type="button"
            className={styles.secondary}
            onClick={() => void start()}
          >
            Set up
          </button>
        </div>
      )}
      {!enabled && setup && (
        <>
          {setup.qr_code && (
            <img
              src={`data:image/png;base64,${setup.qr_code}`}
              alt="Authenticator QR code"
              width={160}
              height={160}
            />
          )}
          <span className={styles.value}>Secret: {setup.secret}</span>
          <div className={styles.actions}>
            <input
              className={styles.smallInput}
              value={code}
              inputMode="numeric"
              placeholder="6-digit code"
              onChange={(e) => setCode(e.target.value)}
            />
            <button
              type="button"
              className={styles.secondary}
              onClick={() => void enable()}
            >
              Enable
            </button>
          </div>
        </>
      )}
      {enabled && (
        <div className={styles.actions}>
          <input
            className={styles.smallInput}
            value={secret}
            type="password"
            placeholder="Password or code"
            onChange={(e) => setSecret(e.target.value)}
          />
          <button
            type="button"
            className={styles.ghost}
            onClick={() => void disable()}
          >
            Disable
          </button>
        </div>
      )}
    </div>
  );
}

export function DeveloperSection() {
  const [key, setKey] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  async function provision() {
    if (
      !window.confirm(
        "Mint a new Cortex API key? Older keys stay valid until revoked."
      )
    )
      return;
    setBusy(true);
    setNotice(null);
    try {
      const res = await provisionCortexKey();
      setKey(res.api_key);
    } catch (err: unknown) {
      setNotice(errMsg(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Section title="Developer">
      <div className={styles.actions}>
        <button
          type="button"
          className={styles.secondary}
          disabled={busy}
          onClick={() => void provision()}
        >
          {busy ? "Minting…" : "New Cortex API key"}
        </button>
        {key && (
          <button
            type="button"
            className={styles.ghost}
            onClick={() => void navigator.clipboard.writeText(key)}
          >
            Copy key
          </button>
        )}
      </div>
      {key && (
        <p className={styles.key} role="status">
          {key}
        </p>
      )}
      {notice && <p className={styles.notice}>{notice}</p>}
    </Section>
  );
}

export function DangerSection() {
  const [notice, setNotice] = useState<string | null>(null);

  async function download() {
    try {
      const data = await exportAccount();
      const blob = new Blob([JSON.stringify(data, null, 2)], {
        type: "application/json",
      });
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = "nexxupp-export.json";
      a.click();
      URL.revokeObjectURL(a.href);
    } catch (err: unknown) {
      setNotice(errMsg(err));
    }
  }

  async function remove() {
    const password = window.prompt("Type your password to delete:");
    if (!password) return;
    if (
      !window.confirm(
        "Delete your account? Shared items without a handoff will block this (409)."
      )
    )
      return;
    try {
      await deleteAccount({ password });
      window.location.href = "/";
    } catch (err: unknown) {
      setNotice(errMsg(err));
    }
  }

  return (
    <Section title="Danger zone">
      <div className={styles.actions}>
        <button
          type="button"
          className={styles.secondary}
          onClick={() => void download()}
        >
          Export my data
        </button>
        <button
          type="button"
          className={styles.danger}
          onClick={() => void remove()}
        >
          Delete account
        </button>
      </div>
      {notice && <p className={styles.notice}>{notice}</p>}
    </Section>
  );
}
