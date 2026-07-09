use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

use crate::api::{
    ApiClient, ApiError, ChangePasswordRequest, MfaEnableRequest, MfaSetupResponse,
    SessionResponse, UpdateProfileRequest, UserResponse, UserSearchResult,
};
use wasm_bindgen::JsCast;
use crate::auth_session::AuthSession;
use crate::i18n::{I18n, translate};
use crate::pages::auth_helpers::{api_error_message, mfa_qr_png_data_url, mfa_qr_svg};
use crate::soft_load::{await_min_skeleton, loading_started};

const ACCOUNT_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const ACCOUNT_HEADER_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10";
const ACCOUNT_STAGE_Y: &str = "pb-8 sm:pb-10 md:pb-12 lg:pb-14";
const ACCOUNT_CONTENT_Y: &str = "pb-6 sm:pb-10 md:pb-12 lg:pb-14";
const ACCOUNT_HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";
const ACCOUNT_HERO_IMAGE: &str = "/hero/hero.png";
const ACCOUNT_PANEL: &str = "account-hero-panel block w-full rounded-2xl border border-line bg-canvas-muted overflow-hidden";

const ACCOUNT_STYLES: &str = r#"
.account-editorial {
  --account-mono: "IBM Plex Mono", ui-monospace, monospace;
}

.account-hairline {
  height: 1px;
  background: var(--color-line);
  border: none;
  margin: 0;
}

.account-mobile-enable {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  width: 100%;
  min-height: 2.75rem;
  margin-top: 1.25rem;
  padding: 0.65rem 0.9rem;
  border-radius: 0.85rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  font-size: 0.875rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  text-decoration: none;
  -webkit-tap-highlight-color: transparent;
}

.account-mobile-enable svg {
  flex-shrink: 0;
  opacity: 0.55;
}

.account-desktop-enable {
  display: none;
  align-items: center;
  gap: 0.5rem;
  margin-top: 2rem;
  align-self: flex-start;
  font-size: 0.875rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  text-decoration: none;
  -webkit-tap-highlight-color: transparent;
}

.account-desktop-enable svg {
  flex-shrink: 0;
  opacity: 0.55;
}

@media (min-width: 1024px) {
  .account-mobile-enable {
    display: none;
  }

  .account-desktop-enable {
    display: inline-flex;
  }
}

.account-hero-panel {
  padding: 1rem;
  border-radius: 1rem;
  animation: account-panel-shell-in 420ms cubic-bezier(0.16, 1, 0.3, 1) 80ms both;
}

@media (min-width: 640px) {
  .account-hero-panel {
    padding: 2.25rem 2rem;
    border-radius: 1rem;
    min-height: 280px;
  }
}

@media (min-width: 1024px) {
  .account-hero-panel {
    padding: 2.75rem 2.5rem;
    border-radius: 1rem;
  }
}

@keyframes account-panel-shell-in {
  from {
    opacity: 0;
    transform: translateY(8px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.account-shell {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.75rem;
}

.account-shell--enter {
  animation: account-shell-in 520ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

@keyframes account-shell-in {
  from {
    opacity: 0;
    transform: translateY(12px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

@media (min-width: 1024px) {
  .account-shell {
    grid-template-columns: 19rem minmax(0, 1fr);
    gap: 3rem;
    align-items: start;
  }
}

/* ── Sidebar: profile card + tabs ─────────────────────────────── */

.account-sidebar {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
  min-width: 0;
}

@media (min-width: 1024px) {
  .account-sidebar {
    position: sticky;
    top: 4.5rem;
  }
}

.account-profile-card {
  border-radius: 1rem;
  background: var(--color-canvas);
  border: 1px solid var(--color-line);
  padding: 1.25rem;
  display: flex;
  flex-direction: column;
  gap: 1rem;
  animation: account-shell-in 520ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

.account-profile-identity {
  display: flex;
  align-items: flex-start;
  gap: 0.9rem;
  min-width: 0;
  animation: account-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

.account-avatar {
  flex-shrink: 0;
  width: 3.25rem;
  height: 3.25rem;
  border-radius: 0.9rem;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 1.1875rem;
  font-weight: 600;
  letter-spacing: -0.03em;
  color: var(--color-hero);
  background: var(--color-canvas-muted);
  border: 1px solid var(--color-line);
  overflow: hidden;
}

.account-avatar img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.account-profile-id {
  min-width: 0;
  flex: 1;
}

.account-profile-member {
  font-family: var(--account-mono);
  font-size: 0.625rem;
  font-weight: 500;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--color-sage-faint);
  margin-bottom: 0.35rem;
}

.account-profile-email {
  font-size: 0.9375rem;
  font-weight: 600;
  letter-spacing: -0.015em;
  line-height: 1.35;
  word-break: break-word;
  color: var(--color-hero);
}

.account-profile-status {
  margin-top: 0.35rem;
  font-family: var(--account-mono);
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: 0.03em;
  color: var(--color-sage-light);
}

.account-profile-lead {
  font-size: 0.8125rem;
  font-weight: 300;
  line-height: 1.6;
  color: var(--color-sage);
  animation: account-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) 90ms both;
}

.account-stage-in {
  animation: account-panel-shell-in 480ms cubic-bezier(0.16, 1, 0.3, 1) 60ms both;
}

.account-profile-metrics {
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 0;
  border-top: 1px solid var(--color-line);
  border-bottom: 1px solid var(--color-line);
}

.account-metric {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.8rem 0;
  border-bottom: 1px solid var(--color-line);
  animation: account-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

.account-metric:last-child {
  border-bottom: none;
}

.account-metric-label {
  font-family: var(--account-mono);
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  color: var(--color-sage-faint);
}

.account-metric-value {
  font-size: 0.8125rem;
  font-weight: 500;
  letter-spacing: -0.01em;
  color: var(--color-sage-dark);
  text-align: right;
}

.account-profile-actions {
  display: flex;
  gap: 0.5rem;
}

.account-profile-link {
  display: none;
}

.account-profile-logout {
  flex: 1;
  min-height: 2.5rem;
  padding: 0.55rem 0.85rem;
  border-radius: 0.75rem;
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  background: transparent;
  border: 1px solid var(--color-line);
  cursor: pointer;
  transition:
    background 280ms cubic-bezier(0.16, 1, 0.3, 1),
    color 280ms cubic-bezier(0.16, 1, 0.3, 1),
    border-color 280ms cubic-bezier(0.16, 1, 0.3, 1),
    opacity 280ms ease,
    transform 200ms cubic-bezier(0.16, 1, 0.3, 1);
  -webkit-tap-highlight-color: transparent;
  animation: account-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) 280ms both;
}

.account-profile-logout:active:not(:disabled) {
  transform: scale(0.97);
}

.account-profile-logout:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

/* ── Tabs: row on mobile, stacked column on desktop ───────────── */

.account-tabs {
  display: flex;
  gap: 0;
  overflow-x: auto;
  scrollbar-width: none;
  padding: 0;
  border-bottom: 1px solid var(--color-line);
  background: transparent;
  border-radius: 0;
  animation: account-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) 180ms both;
}

.account-tabs::-webkit-scrollbar {
  display: none;
}

@media (min-width: 1024px) {
  .account-tabs {
    flex-direction: column;
    border-bottom: none;
    border-right: 1px solid var(--color-line);
    padding-right: 0.5rem;
  }
}

.account-tab {
  flex: 1 0 auto;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  min-height: 2.5rem;
  padding: 0.5rem 0.85rem;
  margin-bottom: -1px;
  border: none;
  border-bottom: 2px solid transparent;
  border-radius: 0;
  background: transparent;
  color: var(--color-sage-light);
  font-size: 0.8125rem;
  font-weight: 500;
  white-space: nowrap;
  cursor: pointer;
  transition:
    color 280ms cubic-bezier(0.16, 1, 0.3, 1),
    border-color 280ms cubic-bezier(0.16, 1, 0.3, 1),
    transform 200ms cubic-bezier(0.16, 1, 0.3, 1);
  -webkit-tap-highlight-color: transparent;
}

.account-tab:active:not(.account-tab--active) {
  transform: scale(0.97);
}

.account-tab svg {
  width: 1rem;
  height: 1rem;
  flex-shrink: 0;
  opacity: 0.55;
}

@media (min-width: 1024px) {
  .account-tab {
    justify-content: flex-start;
    margin-bottom: 0;
    margin-right: -1px;
    border-bottom: none;
    border-right: 2px solid transparent;
    padding: 0.55rem 0.75rem;
  }
}

.account-tab--active {
  color: var(--color-hero);
  border-bottom-color: var(--color-hero);
}

@media (min-width: 1024px) {
  .account-tab--active {
    border-bottom-color: transparent;
    border-right-color: var(--color-hero);
  }
}

.account-tab--active svg {
  opacity: 0.8;
}

/* ── Content column ────────────────────────────────────────────── */

.account-content {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
  animation: account-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) 240ms both;
}

.account-banner {
  border-radius: 1rem;
  padding: 0.95rem 1.1rem;
  font-size: 0.9375rem;
  line-height: 1.55;
  animation: account-banner-in 340ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

@keyframes account-banner-in {
  from {
    opacity: 0;
    transform: translateY(-6px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.account-banner--error {
  color: var(--color-brand);
  background: color-mix(in srgb, var(--color-brand) 5%, var(--color-canvas-muted));
  border: 1px solid color-mix(in srgb, var(--color-brand) 14%, var(--color-line));
}

.account-banner--success {
  color: var(--color-sage-dark);
  background: color-mix(in srgb, var(--color-brand) 6%, var(--color-canvas-muted));
  border: 1px solid color-mix(in srgb, var(--color-brand) 18%, var(--color-line));
}

.account-notice {
  display: flex;
  align-items: flex-start;
  gap: 0.75rem;
  padding: 0.85rem 0;
  font-size: 0.8125rem;
  line-height: 1.55;
  color: var(--color-sage);
  border-top: 1px solid var(--color-line);
  border-bottom: 1px solid var(--color-line);
}

.account-notice-icon {
  display: none;
}

.account-notice-body {
  min-width: 0;
  flex: 1;
}

.account-notice-title {
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--color-hero);
  margin-bottom: 0.2rem;
}

.account-panel-card {
  padding: 0;
  border: none;
  background: transparent;
  animation: account-panel-in 420ms cubic-bezier(0.16, 1, 0.3, 1) 80ms both;
}

.account-panel-card--busy {
  opacity: 0.55;
  pointer-events: none;
  transition: opacity 280ms ease;
}

@keyframes account-panel-in {
  from {
    opacity: 0;
    transform: translateY(8px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.account-chapter-head {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 0.5rem 0.85rem;
  margin-bottom: 0.6rem;
  padding-bottom: 1rem;
  border-bottom: 1px solid var(--color-line);
}

.account-chapter-title {
  font-size: 1rem;
  font-weight: 600;
  letter-spacing: -0.015em;
  color: var(--color-hero);
  line-height: 1.3;
}

@media (min-width: 640px) {
  .account-chapter-title {
    font-size: 1.125rem;
  }
}

.account-chapter-lead {
  font-size: 0.8125rem;
  font-weight: 300;
  line-height: 1.6;
  color: var(--color-sage);
  max-width: 40rem;
  margin-bottom: 1.25rem;
}

@media (min-width: 640px) {
  .account-chapter-lead {
    font-size: 0.875rem;
    margin-bottom: 1.5rem;
  }
}

.account-field {
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
}

.account-field-label {
  font-family: var(--account-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--color-sage-light);
}

.account-input {
  min-height: 2.9rem;
  padding: 0.65rem 0.9rem;
  border-radius: 0.85rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  color: var(--color-hero);
  font-size: 1rem;
  transition: border-color 180ms ease, box-shadow 180ms ease;
  -webkit-tap-highlight-color: transparent;
}

.account-input:focus {
  outline: none;
  border-color: color-mix(in srgb, var(--color-brand) 35%, var(--color-line));
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-brand) 10%, transparent);
}

.account-form-grid {
  display: grid;
  gap: 1rem;
}

@media (min-width: 640px) {
  .account-form-grid--pair {
    grid-template-columns: 1fr 1fr;
  }
}

.account-hint {
  font-size: 0.8125rem;
  font-weight: 300;
  line-height: 1.55;
  color: var(--color-sage-faint);
}

.account-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem;
  margin-top: 1.25rem;
}

@media (max-width: 639px) {
  .account-actions {
    flex-direction: column;
  }
}

.account-btn {
  position: relative;
  min-height: 2.75rem;
  padding: 0.55rem 1.1rem;
  border-radius: 0.8rem;
  font-size: 0.875rem;
  font-weight: 600;
  cursor: pointer;
  transition:
    background 280ms cubic-bezier(0.16, 1, 0.3, 1),
    color 280ms cubic-bezier(0.16, 1, 0.3, 1),
    border-color 280ms cubic-bezier(0.16, 1, 0.3, 1),
    opacity 280ms ease,
    box-shadow 280ms cubic-bezier(0.16, 1, 0.3, 1),
    transform 200ms cubic-bezier(0.16, 1, 0.3, 1);
  -webkit-tap-highlight-color: transparent;
}

.account-btn:active:not(:disabled):not(.account-btn--loading) {
  transform: scale(0.97);
}

@media (max-width: 639px) {
  .account-btn {
    width: 100%;
  }
}

.account-btn:disabled:not(.account-btn--loading) {
  opacity: 0.45;
  cursor: not-allowed;
}

.account-btn--loading {
  cursor: wait;
}

.account-btn-content {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 5.75rem;
  min-height: 1.3rem;
}

.account-btn-face {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.45rem;
  white-space: nowrap;
  transition:
    opacity 260ms cubic-bezier(0.16, 1, 0.3, 1),
    transform 260ms cubic-bezier(0.16, 1, 0.3, 1);
}

.account-btn-face--idle {
  opacity: 1;
  transform: translateY(0) scale(1);
}

.account-btn-face--busy {
  position: absolute;
  inset: 0;
  opacity: 0;
  transform: translateY(5px) scale(0.96);
  pointer-events: none;
}

.account-btn--loading .account-btn-face--idle {
  opacity: 0;
  transform: translateY(-5px) scale(0.96);
}

.account-btn--loading .account-btn-face--busy {
  opacity: 1;
  transform: translateY(0) scale(1);
}

.account-spinner {
  width: 0.95rem;
  height: 0.95rem;
  flex-shrink: 0;
  animation: account-spin 0.85s linear infinite;
}

@keyframes account-spin {
  to { transform: rotate(360deg); }
}

.account-btn-primary {
  color: var(--color-canvas);
  background: var(--color-brand);
  border: 1px solid var(--color-brand);
  box-shadow: 0 4px 14px color-mix(in srgb, var(--color-brand) 18%, transparent);
}

.account-btn-primary:hover:not(:disabled) {
  background: var(--color-hero);
  box-shadow: 0 6px 18px color-mix(in srgb, var(--color-hero) 22%, transparent);
}

.account-btn-ghost {
  color: var(--color-sage-dark);
  background: transparent;
  border: 1px solid var(--color-line);
}

.account-btn-ghost:hover:not(:disabled) {
  color: var(--color-brand);
  border-color: color-mix(in srgb, var(--color-brand) 35%, var(--color-line));
}

.account-btn-danger {
  color: var(--color-brand);
  background: transparent;
  border: 1px solid color-mix(in srgb, var(--color-brand) 22%, var(--color-line));
}

.account-btn-danger:hover:not(:disabled) {
  background: color-mix(in srgb, var(--color-brand) 5%, var(--color-canvas-muted));
}

/* ── MFA badge + stage ─────────────────────────────────────────── */

.account-mfa-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.35rem 0.65rem;
  border-radius: 999px;
  font-family: var(--account-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--color-sage-faint);
  background: var(--color-canvas);
  border: 1px solid var(--color-line);
}

.account-mfa-badge--on {
  color: var(--color-sage-dark);
}

.account-mfa-badge-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: currentColor;
}

.account-mfa-stage {
  margin-top: 1.25rem;
  border-radius: 1.25rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  overflow: hidden;
}

.account-mfa-stage-inner {
  padding: 1.5rem 1.25rem;
}

@media (min-width: 640px) {
  .account-mfa-stage-inner {
    padding: 1.85rem 1.75rem;
  }
}

.account-mfa-steps {
  display: grid;
  gap: 1.75rem;
}

@media (min-width: 768px) {
  .account-mfa-steps {
    grid-template-columns: auto minmax(0, 1fr);
    align-items: start;
    gap: 2.25rem;
  }
}

.account-mfa-step-label {
  font-family: var(--account-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--color-sage-light);
  margin-bottom: 0.85rem;
}

.account-mfa-qr-wrap {
  display: flex;
  justify-content: center;
}

.account-mfa-qr {
  width: 11rem;
  height: 11rem;
  border-radius: 1.1rem;
  background: #fff;
  padding: 0.9rem;
  border: 1px solid color-mix(in srgb, var(--color-line) 80%, transparent);
  box-shadow: 0 8px 24px color-mix(in srgb, var(--color-hero) 6%, transparent);
}

.account-mfa-qr img,
.account-mfa-qr > svg {
  width: 100%;
  height: 100%;
}

.account-mfa-manual {
  border-top: 1px solid var(--color-line);
}

.account-mfa-manual summary {
  list-style: none;
  cursor: pointer;
  padding: 1rem 1.25rem;
  font-size: 0.875rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  display: flex;
  align-items: center;
  justify-content: space-between;
  transition: color 180ms ease;
}

.account-mfa-manual summary::-webkit-details-marker {
  display: none;
}

.account-mfa-manual summary:hover {
  color: var(--color-brand);
}

.account-mfa-manual-body {
  padding: 0 1.25rem 1.15rem;
}

.account-mfa-secret {
  font-family: var(--account-mono);
  font-size: 0.75rem;
  line-height: 1.6;
  word-break: break-all;
  color: var(--color-hero);
  padding: 0.75rem 0.9rem;
  border-radius: 0.75rem;
  background: var(--color-canvas-muted);
  border: 1px solid var(--color-line);
  user-select: all;
}

.account-backup-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.5rem;
  margin-top: 0.75rem;
}

@media (min-width: 480px) {
  .account-backup-grid {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}

.account-backup-code {
  font-family: var(--account-mono);
  font-size: 0.75rem;
  text-align: center;
  padding: 0.55rem 0.4rem;
  border-radius: 0.55rem;
  color: var(--color-sage-dark);
  background: var(--color-canvas);
  border: 1px dashed color-mix(in srgb, var(--color-brand) 22%, var(--color-line));
}

.account-backup-panel {
  margin-top: 1rem;
  padding: 1.15rem 1.25rem;
  border-radius: 1rem;
  border: 1px solid color-mix(in srgb, var(--color-brand) 18%, var(--color-line));
  background: color-mix(in srgb, var(--color-brand) 4%, var(--color-canvas));
}

.account-backup-title {
  font-size: 0.9375rem;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--color-hero);
  margin-bottom: 0.35rem;
}

.account-mfa-manage {
  margin-top: 1.5rem;
  padding-top: 1.5rem;
  border-top: 1px solid var(--color-line);
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

/* ── Sessions ─────────────────────────────────────────────────── */

.account-session-index {
  display: flex;
  flex-direction: column;
}

.account-session-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 0.5rem 0.75rem;
  padding: 1rem 0;
  border-bottom: 1px solid var(--color-line);
  background: transparent;
  animation: account-row-in 480ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

.account-session-row:first-child {
  border-top: 1px solid var(--color-line);
}

@keyframes account-row-in {
  from {
    opacity: 0;
    transform: translateY(6px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.account-session-row:last-child {
  border-bottom: none;
}

.account-session-row--current {
  background: transparent;
}

.account-session-body {
  min-width: 0;
}

.account-session-name {
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--color-hero);
  line-height: 1.35;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.account-session-detail {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.35rem 0.5rem;
  margin-top: 0.15rem;
  font-size: 0.6875rem;
  color: var(--color-sage-faint);
  line-height: 1.35;
}

.account-session-detail-sep {
  color: var(--color-line);
  user-select: none;
}

.account-session-current {
  flex-shrink: 0;
  font-family: var(--account-mono);
  font-size: 0.625rem;
  font-weight: 500;
  letter-spacing: 0.04em;
  color: var(--color-sage-light);
}

.account-session-revoke {
  flex-shrink: 0;
  padding: 0.2rem 0;
  border: none;
  background: none;
  font-size: 0.75rem;
  font-weight: 500;
  color: var(--color-sage-faint);
  cursor: pointer;
  transition:
    color 280ms cubic-bezier(0.16, 1, 0.3, 1),
    opacity 280ms ease,
    transform 200ms cubic-bezier(0.16, 1, 0.3, 1);
}

.account-session-revoke:active:not(:disabled) {
  transform: scale(0.97);
}

.account-session-revoke:hover:not(:disabled) {
  color: var(--color-brand);
}

.account-session-revoke:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.account-session-empty {
  text-align: center;
  padding: 2.5rem 1.5rem;
  font-size: 0.9375rem;
  font-weight: 300;
  color: var(--color-sage);
  border-radius: 1rem;
  border: 1px dashed color-mix(in srgb, var(--color-line) 90%, transparent);
  background: color-mix(in srgb, var(--color-canvas) 50%, transparent);
}

.account-session-auth {
  margin-bottom: 1.5rem;
  max-width: 22rem;
}

@media (max-width: 639px) {
  .account-session-auth {
    max-width: none;
  }
}

/* ── Loading / gate ──────────────────────────────────────────────── */

.account-skel {
  background: linear-gradient(
    100deg,
    color-mix(in srgb, var(--color-line) 45%, transparent) 20%,
    color-mix(in srgb, var(--color-line) 85%, transparent) 40%,
    color-mix(in srgb, var(--color-line) 45%, transparent) 60%
  );
  background-size: 200% 100%;
  animation: account-skeleton 1.6s ease-in-out infinite;
  border-radius: 0.75rem;
}

@keyframes account-skeleton {
  0% { background-position: 150% 0; }
  100% { background-position: -50% 0; }
}

.account-loading-shell {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.75rem;
}

@media (min-width: 1024px) {
  .account-loading-shell {
    grid-template-columns: 19rem minmax(0, 1fr);
    gap: 3rem;
  }
}

.account-gate {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 280px;
  padding: 2rem 1rem;
}

.account-gate-card {
  text-align: center;
  width: 100%;
  max-width: 26rem;
  animation: account-gate-in 360ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

@keyframes account-gate-in {
  from {
    opacity: 0;
    transform: translateY(14px) scale(0.98);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

.account-gate-icon {
  width: 3.25rem;
  height: 3.25rem;
  margin: 0 auto 1.25rem;
  border-radius: 1rem;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-sage);
  background: var(--color-canvas);
  border: 1px solid var(--color-line);
}

.account-gate-title {
  font-size: 1.5rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  color: var(--color-hero);
  margin-bottom: 0.75rem;
}

.account-gate-body {
  font-size: 0.9375rem;
  font-weight: 300;
  line-height: 1.65;
  color: var(--color-sage);
  margin-bottom: 1.5rem;
}

@media (max-width: 1023px) {
  .account-shell {
    gap: 1.25rem;
  }
}
"#;

fn email_initial(email: &str) -> String {
    email
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .collect()
}

fn looks_like_device_id(value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() {
        return false;
    }
    if value.contains(' ') {
        return false;
    }
    if value.contains("Mozilla") || value.contains('/') {
        return false;
    }
    value.len() >= 20
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'))
}

fn parse_user_agent_label(ua: &str) -> String {
    let browser = if ua.contains("Edg/") {
        "Edge"
    } else if ua.contains("Firefox/") {
        "Firefox"
    } else if ua.contains("Chrome/") || ua.contains("CriOS/") {
        "Chrome"
    } else if ua.contains("Safari/") && !ua.contains("Chrome") {
        "Safari"
    } else {
        "Browser"
    };

    let os = if ua.contains("iPad") {
        "iPad"
    } else if ua.contains("iPhone") {
        "iPhone"
    } else if ua.contains("Android") {
        "Android"
    } else if ua.contains("Mac OS X") || ua.contains("Macintosh") {
        "macOS"
    } else if ua.contains("Windows") {
        "Windows"
    } else if ua.contains("Linux") {
        "Linux"
    } else {
        "Unknown OS"
    };

    format!("{browser} · {os}")
}

fn session_device_name(device: Option<&str>, is_current: bool) -> Option<String> {
    let raw = device?.trim();
    if raw.is_empty() {
        return None;
    }

    if looks_like_device_id(raw) {
        return None;
    }

    if raw.contains("Mozilla/") || raw.len() > 64 {
        return Some(parse_user_agent_label(raw));
    }

    if raw.len() <= 48 {
        return Some(raw.to_string());
    }

    if is_current {
        None
    } else {
        Some(parse_user_agent_label(raw))
    }
}

fn format_session_time(raw: &str) -> String {
    let date = raw.split('T').next().unwrap_or(raw);
    if date.len() != 10 {
        return raw.to_string();
    }

    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return raw.to_string();
    }

    let year = parts[0];
    let month = parts[1].parse::<usize>().ok();
    let day = parts[2].parse::<usize>().ok();

    let months = [
        "", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];

    match (month, day) {
        (Some(m), Some(d)) if (1..=12).contains(&m) => format!("{} {d}, {year}", months[m]),
        _ => raw.to_string(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AccountTab {
    Password,
    Security,
    Sessions,
}

fn protection_level(verified: bool, mfa: bool) -> (&'static str, u8) {
    match (verified, mfa) {
        (true, true) => ("account.shield.strong", 100),
        (true, false) => ("account.shield.good", 62),
        (false, true) => ("account.shield.good", 55),
        (false, false) => ("account.shield.basic", 28),
    }
}

#[component]
fn AccountStyles() -> impl IntoView {
    view! { <style>{ACCOUNT_STYLES}</style> }
}

#[component]
fn AccountSpinner() -> impl IntoView {
    view! {
        <svg class="account-spinner" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.5" opacity="0.22"/>
            <path
                d="M21 12a9 9 0 0 0-9-9"
                stroke="currentColor"
                stroke-width="2.5"
                stroke-linecap="round"
            />
        </svg>
    }
}

#[component]
fn AnimatedButton(
    loading: Signal<bool>,
    disabled: Signal<bool>,
    btn_class: &'static str,
    idle_text: Signal<String>,
    busy_text: Signal<String>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(default = false)] submit: bool,
) -> impl IntoView {
    view! {
        <button
            type=if submit { "submit" } else { "button" }
            class=move || format!(
                "account-btn {btn_class} {}",
                if loading.get() { "account-btn--loading" } else { "" }
            )
            disabled=move || disabled.get() || loading.get()
            on:click=move |ev| {
                if submit {
                    return;
                }
                if let Some(handler) = on_click {
                    handler.run(());
                }
                let _ = ev;
            }
        >
            <span class="account-btn-content">
                <span class="account-btn-face account-btn-face--idle">
                    {move || idle_text.get()}
                </span>
                <span class="account-btn-face account-btn-face--busy">
                    <AccountSpinner />
                    {move || busy_text.get()}
                </span>
            </span>
        </button>
    }
}

#[component]
fn AccountTabsNav(active: ReadSignal<AccountTab>, on_select: Callback<AccountTab>) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let tabs = [
        (AccountTab::Password, "account.nav.general", "password"),
        (AccountTab::Security, "account.nav.security", "security"),
        (AccountTab::Sessions, "account.nav.sessions", "devices"),
    ];

    view! {
        <nav class="account-tabs" aria-label="Account sections">
            {tabs
                .into_iter()
                .map(|(tab, label_key, icon)| {
                    let is_active = move || active.get() == tab;
                    view! {
                        <button
                            type="button"
                            class=move || format!(
                                "account-tab {}",
                                if is_active() { "account-tab--active" } else { "" }
                            )
                            aria-current=move || if is_active() { "true" } else { "false" }
                            on:click=move |_| on_select.run(tab)
                        >
                            {match icon {
                                "password" => view! {
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <rect x="5" y="11" width="14" height="10" rx="2"/>
                                        <path d="M8 11V8a4 4 0 0 1 8 0v3"/>
                                    </svg>
                                }.into_any(),
                                "security" => view! {
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>
                                    </svg>
                                }.into_any(),
                                _ => view! {
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <rect x="3" y="4" width="18" height="12" rx="2"/>
                                        <path d="M8 20h8m-4-4v4"/>
                                    </svg>
                                }.into_any(),
                            }}
                            <span>{move || translate(i18n.locale.get(), label_key)}</span>
                        </button>
                    }
                })
                .collect_view()}
        </nav>
    }
}


#[component]
fn SessionRow(
    device: Option<String>,
    ip: Option<String>,
    created_at: String,
    is_current: bool,
    session_id: String,
    index: usize,
    busy: Signal<bool>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let device_label = move || {
        session_device_name(device.as_deref(), is_current).unwrap_or_else(|| {
            if is_current {
                translate(i18n.locale.get(), "account.sessions.this_device")
            } else {
                translate(i18n.locale.get(), "account.sessions.unknown_device")
            }
        })
    };
    let title_label = device_label();
    let time_label = format_session_time(&created_at);
    let ip_value = ip.filter(|value| !value.is_empty());
    let row_delay = format!("{}ms", 120 + index.saturating_mul(70));

    view! {
        <div
            class=format!(
                "account-session-row{}",
                if is_current { " account-session-row--current" } else { "" }
            )
            style=format!("animation-delay: {row_delay};")
        >
            <div class="account-session-body">
                <p class="account-session-name" title=title_label.clone()>
                    {device_label}
                </p>
                <div class="account-session-detail">
                    {ip_value.as_ref().map(|value| view! {
                        <span>{value.clone()}</span>
                    })}
                    {ip_value.is_some().then(|| view! {
                        <span class="account-session-detail-sep" aria-hidden="true">"·"</span>
                    })}
                    <span>{time_label.clone()}</span>
                </div>
            </div>
            {if is_current {
                view! {
                    <span class="account-session-current">
                        {move || translate(i18n.locale.get(), "account.sessions.current_short")}
                    </span>
                }.into_any()
            } else {
                let id = session_id.clone();
                view! {
                    <button
                        type="button"
                        class="account-session-revoke"
                        disabled=move || busy.get()
                        on:click=move |_| on_revoke.run(id.clone())
                    >
                        {move || translate(i18n.locale.get(), "account.sessions.revoke")}
                    </button>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn AccountLoadingSkeleton() -> impl IntoView {
    view! {
        <div class="account-loading-shell" aria-busy="true" aria-live="polite">
            <div class="space-y-4">
                <div class="account-skel h-28 w-full rounded-2xl"></div>
                <div class="space-y-2">
                    <div class="account-skel h-3 w-24"></div>
                    <div class="account-skel h-3 w-32"></div>
                    <div class="account-skel h-3 w-28"></div>
                </div>
                <div class="flex gap-2 pt-2">
                    <div class="account-skel h-9 w-full rounded-xl"></div>
                    <div class="account-skel h-9 w-full rounded-xl"></div>
                    <div class="account-skel h-9 w-full rounded-xl"></div>
                </div>
            </div>
            <div class="space-y-5">
                <div class="account-skel h-8 w-40"></div>
                <div class="account-skel h-4 w-full"></div>
                <div class="account-skel h-4 w-11/12"></div>
                <div class="account-skel h-32 w-full rounded-2xl"></div>
                <div class="account-skel h-10 w-36 rounded-xl"></div>
            </div>
        </div>
    }
}

#[component]
fn AccountBanner(message: Signal<Option<String>>, kind: &'static str) -> impl IntoView {
    view! {
        {move || message.get().map(|msg| view! {
            <div
                class=format!("account-banner account-banner--{kind}")
                role=if kind == "error" { "alert" } else { "status" }
            >
                {msg}
            </div>
        })}
    }
}

#[component]
pub fn AccountPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let session = AuthSession::use_ctx();
    let navigate = use_navigate();

    let (loading, set_loading) = signal(true);
    let (load_error, set_load_error) = signal(false);
    let (auth_required, set_auth_required) = signal(false);
    let (user, set_user) = signal::<Option<UserResponse>>(None);
    let (sessions, set_sessions) = signal::<Vec<SessionResponse>>(Vec::new());
    let (mfa_enabled, set_mfa_enabled) = signal(false);
    let (backup_remaining, set_backup_remaining) = signal(0i64);

    let (mfa_setup, set_mfa_setup) = signal::<Option<MfaSetupResponse>>(None);
    let (mfa_code, set_mfa_code) = signal(String::new());
    let (backup_codes, set_backup_codes) = signal::<Option<Vec<String>>>(None);
    let (password_or_code, set_password_or_code) = signal(String::new());
    let (session_password, set_session_password) = signal(String::new());

    let (current_password, set_current_password) = signal(String::new());
    let (new_password, set_new_password) = signal(String::new());
    let (username_edit, set_username_edit) = signal(String::new());
    let (search_query, set_search_query) = signal(String::new());
    let (search_results, set_search_results) = signal::<Vec<UserSearchResult>>(Vec::new());

    let (busy, set_busy) = signal(false);
    let (error, set_error) = signal::<Option<String>>(None);
    let (success, set_success) = signal::<Option<String>>(None);
    let (active_tab, set_active_tab) = signal(AccountTab::Security);

    let on_tab_select = Callback::new(move |tab: AccountTab| {
        set_active_tab.set(tab);
    });

    let go_login = Callback::new({
        let navigate = navigate.clone();
        move |_: ()| {
            let target = i18n.localize("/auth");
            let _ = navigate(
                &target,
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        }
    });

    let fetch_profile = {
        let api = api.clone();
        move |show_loading: bool| {
            let api = api.clone();
            let started = if show_loading {
                set_loading.set(true);
                set_auth_required.set(false);
                set_load_error.set(false);
                Some(loading_started())
            } else {
                None
            };
            set_error.set(None);
            wasm_bindgen_futures::spawn_local(async move {
                let mut result = api.me().await;

                if let Err(ApiError::Api { status: 401, .. }) = &result {
                    if session.logged_in.get_untracked() {
                        gloo_timers::future::TimeoutFuture::new(200).await;
                        result = api.me().await;
                    }
                }

                match result {
                    Ok(profile) => {
                        session.mark_logged_in();
                        set_username_edit.set(profile.username.clone().unwrap_or_default());
                        set_user.set(Some(profile));
                        set_load_error.set(false);
                        set_auth_required.set(false);
                        if let Ok(status) = api.auth_mfa_status().await {
                            set_mfa_enabled.set(status.mfa_enabled);
                            set_backup_remaining.set(status.backup_codes_remaining);
                        }
                        if let Ok(list) = api.auth_sessions().await {
                            set_sessions.set(list);
                        }
                    }
                    Err(err) => {
                        if matches!(&err, ApiError::Api { status: 401, .. }) {
                            set_user.set(None);
                            set_sessions.set(Vec::new());
                            session.mark_logged_out();
                            set_auth_required.set(true);
                            set_load_error.set(false);
                        } else {
                            set_load_error.set(true);
                            if !show_loading {
                                set_error.set(Some(api_error_message(&err)));
                            }
                        }
                    }
                }
                if let Some(started) = started {
                    await_min_skeleton(started).await;
                    set_loading.set(false);
                }
            });
        }
    };

    let reload = Callback::new({
        let fetch_profile = fetch_profile.clone();
        move |_: ()| fetch_profile(true)
    });

    let refresh = Callback::new({
        let fetch_profile = fetch_profile.clone();
        move |_: ()| fetch_profile(false)
    });

    Effect::new({
        let reload = reload.clone();
        move |_| reload.run(())
    });

    let on_save_username = Callback::new({
        let api = api.clone();
        let refresh = refresh.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            let value = username_edit.get_untracked().trim().to_string();
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            let refresh = refresh.clone();
            spawn_local(async move {
                let body = UpdateProfileRequest {
                    username: if value.is_empty() {
                        None
                    } else {
                        Some(value)
                    },
                    remove_avatar: false,
                };
                match api.update_profile(&body).await {
                    Ok(profile) => {
                        set_user.set(Some(profile.clone()));
                        set_username_edit.set(profile.username.unwrap_or_default());
                        set_success.set(Some("Profile updated.".to_string()));
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_remove_avatar = Callback::new({
        let api = api.clone();
        let refresh = refresh.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            let refresh = refresh.clone();
            spawn_local(async move {
                let body = UpdateProfileRequest {
                    username: None,
                    remove_avatar: true,
                };
                match api.update_profile(&body).await {
                    Ok(profile) => {
                        set_user.set(Some(profile));
                        set_success.set(Some("Avatar removed.".to_string()));
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_avatar_file = Callback::new({
        let api = api.clone();
        let refresh = refresh.clone();
        move |ev: ev::Event| {
            if busy.get_untracked() {
                return;
            }
            let Some(target) = ev.target() else { return };
            let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else { return };
            let Some(files) = input.files() else { return };
            let Some(file) = files.get(0) else { return };
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            let refresh = refresh.clone();
            spawn_local(async move {
                match api.upload_avatar(file).await {
                    Ok(profile) => {
                        set_user.set(Some(profile));
                        set_success.set(Some("Avatar uploaded.".to_string()));
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_search_users = Callback::new({
        let api = api.clone();
        move |_| {
            let q = search_query.get_untracked().trim().to_string();
            if q.is_empty() {
                set_search_results.set(Vec::new());
                return;
            }
            let api = api.clone();
            spawn_local(async move {
                match api.search_users(&q, 10).await {
                    Ok(results) => set_search_results.set(results),
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
            });
        }
    });

    let on_change_password = Callback::new({
        let api = api.clone();
        let go_login = go_login.clone();
        move |ev: ev::SubmitEvent| {
            ev.prevent_default();
            if busy.get_untracked() {
                return;
            }
            let current = current_password.get_untracked();
            let new_pw = new_password.get_untracked();
            if current.is_empty() || new_pw.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.password_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            let go_login = go_login.clone();
            spawn_local(async move {
                match api
                    .auth_change_password(&ChangePasswordRequest {
                        current_password: current,
                        new_password: new_pw,
                    })
                    .await
                {
                    Ok(response) => {
                        set_success.set(Some(response.message));
                        set_current_password.set(String::new());
                        set_new_password.set(String::new());
                        go_login.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_mfa_setup = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            set_backup_codes.set(None);
            set_mfa_code.set(String::new());
            let api = api.clone();
            spawn_local(async move {
                match api.auth_mfa_setup().await {
                    Ok(setup) => set_mfa_setup.set(Some(setup)),
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_mfa_enable = Callback::new({
        let api = api.clone();
        let refresh = refresh.clone();
        move |ev: ev::SubmitEvent| {
            ev.prevent_default();
            if busy.get_untracked() {
                return;
            }
            let code = mfa_code.get_untracked().trim().to_string();
            if code.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.mfa_code_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            let refresh = refresh.clone();
            spawn_local(async move {
                match api.auth_mfa_enable(&MfaEnableRequest { code }).await {
                    Ok(response) => {
                        set_success.set(Some(response.message));
                        set_backup_codes.set(Some(response.backup_codes));
                        set_mfa_setup.set(None);
                        set_mfa_code.set(String::new());
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_mfa_disable = Callback::new({
        let api = api.clone();
        let go_login = go_login.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            let value = password_or_code.get_untracked().trim().to_string();
            if value.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.auth_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            let go_login = go_login.clone();
            spawn_local(async move {
                match api.auth_mfa_disable(&value).await {
                    Ok(response) => {
                        session.mark_logged_out();
                        set_success.set(Some(response.message));
                        set_password_or_code.set(String::new());
                        set_mfa_setup.set(None);
                        set_backup_codes.set(None);
                        go_login.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_regenerate_backup = Callback::new({
        let api = api.clone();
        let refresh = refresh.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            let value = password_or_code.get_untracked().trim().to_string();
            if value.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.auth_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            let refresh = refresh.clone();
            spawn_local(async move {
                match api.auth_mfa_regenerate_backup_codes(&value).await {
                    Ok(response) => {
                        set_success.set(Some(response.message));
                        set_backup_codes.set(Some(response.backup_codes));
                        set_password_or_code.set(String::new());
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_logout = Callback::new({
        let api = api.clone();
        let navigate = navigate.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            set_busy.set(true);
            let api = api.clone();
            let navigate = navigate.clone();
            spawn_local(async move {
                let _ = api.auth_logout().await;
                session.mark_logged_out();
                let target = i18n.localize("/");
                let _ = navigate(
                    &target,
                    NavigateOptions {
                        replace: true,
                        ..Default::default()
                    },
                );
                set_busy.set(false);
            });
        }
    });

    let on_logout_all = Callback::new({
        let api = api.clone();
        let go_login = go_login.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            let password = session_password.get_untracked();
            if password.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.password_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            let go_login = go_login.clone();
            spawn_local(async move {
                match api.auth_logout_all(&password).await {
                    Ok(_) => {
                        session.mark_logged_out();
                        go_login.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_revoke_session = Callback::new({
        let api = api.clone();
        let refresh = refresh.clone();
        move |session_id: String| {
            if busy.get_untracked() {
                return;
            }
            let password = session_password.get_untracked();
            if password.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.password_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            let refresh = refresh.clone();
            spawn_local(async move {
                match api.auth_logout_session(&session_id, &password).await {
                    Ok(response) => {
                        set_success.set(Some(response.message));
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    view! {
        <section class="account-editorial w-full overflow-x-hidden">
            <AccountStyles />

            <div class=format!("{ACCOUNT_SHELL} {ACCOUNT_HEADER_Y} animate-fade-up")>
                <div class="w-full min-w-0 flex flex-col items-start">
                    <h1 class=ACCOUNT_HEADLINE>
                        {move || translate(i18n.locale.get(), "account.title")}
                    </h1>

                    <p class="mt-3 sm:mt-5 md:mt-6 text-xs sm:text-sm md:text-base font-light leading-[1.6] sm:leading-[1.65] text-sage max-w-2xl">
                        {move || translate(i18n.locale.get(), "account.subtitle")}
                    </p>

                    <p class="mt-2 sm:mt-3 text-xs sm:text-sm font-light leading-[1.6] sm:leading-[1.65] text-sage-light max-w-2xl">
                        {move || translate(i18n.locale.get(), "account.subtitle_detail")}
                    </p>

                    <A href=move || i18n.localize("/enable") attr:class="account-desktop-enable">
                        <span>{move || translate(i18n.locale.get(), "account.profile.manage_products")}</span>
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="m9 18 6-6-6-6"/>
                        </svg>
                    </A>
                </div>

                <A href=move || i18n.localize("/enable") attr:class="account-mobile-enable">
                    <span>{move || translate(i18n.locale.get(), "account.profile.manage_products")}</span>
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                        <path d="m9 18 6-6-6-6"/>
                    </svg>
                </A>
            </div>

            <div class=format!("{ACCOUNT_SHELL} {ACCOUNT_STAGE_Y} animate-fade-up")>
                <img
                    src=ACCOUNT_HERO_IMAGE
                    alt="Nexxupp research environment"
                    class="account-stage-in block w-full min-h-[220px] sm:min-h-[280px] md:min-h-[360px] lg:min-h-[420px] rounded-2xl object-cover object-center"
                />
            </div>

            <div class=format!("{ACCOUNT_SHELL} {ACCOUNT_CONTENT_Y} animate-fade-up")>
            {move || if loading.get() {
                view! {
                    <div class=ACCOUNT_PANEL>
                        <AccountLoadingSkeleton />
                    </div>
                }.into_any()
            } else if load_error.get() && user.get().is_none() {
                view! {
                    <div class=ACCOUNT_PANEL>
                        <div class="account-gate">
                            <div class="account-gate-card state-reveal">
                                <div class="state-card-icon mx-auto mb-4" aria-hidden="true">
                                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <path d="M12 2v4m0 12v4M4.93 4.93l2.83 2.83m8.48 8.48 2.83 2.83M2 12h4m12 0h4M4.93 19.07l2.83-2.83m8.48-8.48 2.83-2.83"/>
                                    </svg>
                                </div>
                                <h2 class="account-gate-title">
                                    {translate(i18n.locale.get(), "account.title")}
                                </h2>
                                <p class="account-gate-body">
                                    {translate(i18n.locale.get(), "account.error.load")}
                                </p>
                                <button
                                    type="button"
                                    class="account-btn account-btn-primary inline-flex items-center justify-center w-full"
                                    on:click=move |_| reload.run(())
                                >
                                    {translate(i18n.locale.get(), "account.action.retry")}
                                </button>
                            </div>
                        </div>
                    </div>
                }.into_any()
            } else if auth_required.get() {
                view! {
                    <div class=ACCOUNT_PANEL>
                        <div class="account-gate">
                            <div class="account-gate-card">
                                <div class="account-gate-icon" aria-hidden="true">
                                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <rect x="5" y="11" width="14" height="10" rx="2"/>
                                        <path d="M8 11V8a4 4 0 0 1 8 0v3"/>
                                    </svg>
                                </div>
                                <h2 class="account-gate-title">
                                    {translate(i18n.locale.get(), "account.title")}
                                </h2>
                                <p class="account-gate-body">
                                    {translate(i18n.locale.get(), "account.error_auth")}
                                </p>
                                <A
                                    href=move || i18n.localize("/auth")
                                    attr:class="account-btn account-btn-primary inline-flex items-center justify-center w-full"
                                >
                                    {translate(i18n.locale.get(), "nav.login")}
                                </A>
                            </div>
                        </div>
                    </div>
                }.into_any()
            } else if let Some(profile) = user.get() {
                let initial = email_initial(&profile.email);
                let verified = profile.is_verified;
                let avatar_url = profile.avatar_url.clone();
                let display_username = profile.username.clone();

                view! {
                    <div class=ACCOUNT_PANEL>
                    <div class="account-shell account-shell--enter">
                        // ── Sidebar: identity + tabs ───────────────────
                        <aside class="account-sidebar">
                            <div class="account-profile-card">
                                <div class="account-profile-identity">
                                    {if let Some(url) = avatar_url.clone() {
                                        view! {
                                            <div class="account-avatar">
                                                <img src=url alt="Profile avatar" />
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class="account-avatar">{initial.clone()}</div>
                                        }.into_any()
                                    }}
                                    <div class="account-profile-id">
                                        <p class="account-profile-member">
                                            {move || translate(i18n.locale.get(), "account.rail.member")}
                                        </p>
                                        {display_username.clone().map(|name| view! {
                                            <p class="account-profile-email">{"@"}{name}</p>
                                        })}
                                        <p class="account-profile-email">{profile.email.clone()}</p>
                                        <p class="account-profile-status">
                                            {move || if verified {
                                                translate(i18n.locale.get(), "account.profile.verified")
                                            } else {
                                                translate(i18n.locale.get(), "account.mobile.unverified_short")
                                            }}
                                        </p>
                                    </div>
                                </div>

                                <p class="account-profile-lead">
                                    {move || translate(i18n.locale.get(), "account.profile.card_lead")}
                                </p>

                                <dl class="account-profile-metrics">
                                    <div class="account-metric" style="animation-delay: 120ms;">
                                        <dt class="account-metric-label">
                                            {move || translate(i18n.locale.get(), "account.mobile.stat_devices")}
                                        </dt>
                                        <dd class="account-metric-value">
                                            {move || sessions.get().len().to_string()}
                                        </dd>
                                    </div>
                                    <div class="account-metric" style="animation-delay: 190ms;">
                                        <dt class="account-metric-label">
                                            {move || translate(i18n.locale.get(), "account.profile.mfa_label")}
                                        </dt>
                                        <dd class="account-metric-value">
                                            {move || if mfa_enabled.get() {
                                                translate(i18n.locale.get(), "account.mfa.status_on")
                                            } else {
                                                translate(i18n.locale.get(), "account.mfa.status_off")
                                            }}
                                        </dd>
                                    </div>
                                    <div class="account-metric" style="animation-delay: 260ms;">
                                        <dt class="account-metric-label">
                                            {move || translate(i18n.locale.get(), "account.shield.label")}
                                        </dt>
                                        <dd class="account-metric-value">
                                            {move || {
                                                let (key, _) = protection_level(verified, mfa_enabled.get());
                                                translate(i18n.locale.get(), key)
                                            }}
                                        </dd>
                                    </div>
                                </dl>

                                <div class="account-profile-actions">
                                    <button
                                        type="button"
                                        class="account-profile-logout"
                                        disabled=move || busy.get()
                                        on:click=move |_| on_logout.run(())
                                    >
                                        {move || translate(i18n.locale.get(), "account.logout")}
                                    </button>
                                </div>
                            </div>

                            <AccountTabsNav active=active_tab on_select=on_tab_select />
                        </aside>

                        // ── Content ─────────────────────────────────────
                        <div class="account-content">
                            <AccountBanner message=Signal::derive(move || error.get()) kind="error" />
                            <AccountBanner message=Signal::derive(move || success.get()) kind="success" />

                            {(!verified).then(|| view! {
                                <div class="account-notice" role="status">
                                    <div class="account-notice-icon" aria-hidden="true">
                                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                            <circle cx="12" cy="12" r="10"/>
                                            <path d="M12 8v4m0 4h.01"/>
                                        </svg>
                                    </div>
                                    <div class="account-notice-body">
                                        <p class="account-notice-title">
                                            {translate(i18n.locale.get(), "account.profile.unverified")}
                                        </p>
                                    </div>
                                </div>
                            })}

                            {move || match active_tab.get() {
                                AccountTab::Password => view! {
                                    <div class=move || format!(
                                        "account-panel-card {}",
                                        if busy.get() { "account-panel-card--busy" } else { "" }
                                    )>
                                        <div class="account-chapter-head">
                                            <h2 class="account-chapter-title">
                                                {translate(i18n.locale.get(), "account.profile.title")}
                                            </h2>
                                        </div>
                                        <p class="account-chapter-lead">
                                            {translate(i18n.locale.get(), "account.profile.subtitle")}
                                        </p>

                                        <div class="account-form-grid account-form-grid--pair mb-8">
                                            <div class="account-field">
                                                <label for="profile-username" class="account-field-label">
                                                    {translate(i18n.locale.get(), "account.profile.username_label")}
                                                </label>
                                                <input
                                                    id="profile-username"
                                                    type="text"
                                                    autocomplete="username"
                                                    class="account-input"
                                                    prop:value=move || username_edit.get()
                                                    on:input=move |ev| set_username_edit.set(event_target_value(&ev))
                                                />
                                                <p class="account-hint mt-2">
                                                    {translate(i18n.locale.get(), "account.profile.username_hint")}
                                                </p>
                                            </div>
                                            <div class="account-field">
                                                <label class="account-field-label">
                                                    {translate(i18n.locale.get(), "account.profile.avatar_label")}
                                                </label>
                                                <input
                                                    type="file"
                                                    accept="image/*"
                                                    class="account-input"
                                                    on:change=move |ev| on_avatar_file.run(ev)
                                                />
                                                {profile.avatar_url.is_some().then(|| view! {
                                                    <button
                                                        type="button"
                                                        class="account-btn account-btn-ghost mt-2"
                                                        disabled=move || busy.get()
                                                        on:click=move |_| on_remove_avatar.run(())
                                                    >
                                                        {translate(i18n.locale.get(), "account.profile.avatar_remove")}
                                                    </button>
                                                })}
                                            </div>
                                        </div>
                                        <div class="account-actions mb-8">
                                            <AnimatedButton
                                                loading=Signal::derive(move || busy.get())
                                                disabled=Signal::derive(|| false)
                                                btn_class="account-btn-primary"
                                                idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.profile.username_save"))
                                                busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.updating"))
                                                on_click=Callback::new(move |_: ()| on_save_username.run(()))
                                            />
                                        </div>

                                        <div class="account-field max-w-md mb-8">
                                            <label for="user-search" class="account-field-label">
                                                {translate(i18n.locale.get(), "account.profile.search_users")}
                                            </label>
                                            <div class="flex gap-2">
                                                <input
                                                    id="user-search"
                                                    type="search"
                                                    class="account-input flex-1"
                                                    prop:value=move || search_query.get()
                                                    on:input=move |ev| set_search_query.set(event_target_value(&ev))
                                                    placeholder=translate(i18n.locale.get(), "account.profile.search_placeholder")
                                                />
                                                <button
                                                    type="button"
                                                    class="account-btn account-btn-ghost"
                                                    on:click=move |_| on_search_users.run(())
                                                >
                                                    {translate(i18n.locale.get(), "account.profile.search_users")}
                                                </button>
                                            </div>
                                            {move || {
                                                let results = search_results.get();
                                                if results.is_empty() {
                                                    return view! { <span></span> }.into_any();
                                                }
                                                view! {
                                                    <ul class="mt-3 space-y-2">
                                                        {results.into_iter().map(|u| view! {
                                                            <li class="text-sm text-sage flex items-center gap-2">
                                                                {u.avatar_url.clone().map(|url| view! {
                                                                    <img src=url class="w-6 h-6 rounded-full object-cover" alt="" />
                                                                })}
                                                                <span>{"@"}{u.username}</span>
                                                            </li>
                                                        }).collect_view()}
                                                    </ul>
                                                }.into_any()
                                            }}
                                        </div>

                                        <hr class="account-hairline mb-8" />

                                        <div class="account-chapter-head">
                                            <h2 class="account-chapter-title">
                                                {translate(i18n.locale.get(), "account.password.title")}
                                            </h2>
                                        </div>
                                        <p class="account-chapter-lead">
                                            {translate(i18n.locale.get(), "account.password.lead")}
                                        </p>
                                        <form on:submit=move |ev| on_change_password.run(ev)>
                                            <div class="account-form-grid account-form-grid--pair">
                                                <div class="account-field">
                                                    <label for="current-password" class="account-field-label">
                                                        {translate(i18n.locale.get(), "account.password.current")}
                                                    </label>
                                                    <input
                                                        id="current-password"
                                                        type="password"
                                                        autocomplete="current-password"
                                                        required
                                                        class="account-input"
                                                        prop:value=move || current_password.get()
                                                        on:input=move |ev| set_current_password.set(event_target_value(&ev))
                                                    />
                                                </div>
                                                <div class="account-field">
                                                    <label for="new-password" class="account-field-label">
                                                        {translate(i18n.locale.get(), "account.password.new")}
                                                    </label>
                                                    <input
                                                        id="new-password"
                                                        type="password"
                                                        autocomplete="new-password"
                                                        required
                                                        class="account-input"
                                                        prop:value=move || new_password.get()
                                                        on:input=move |ev| set_new_password.set(event_target_value(&ev))
                                                    />
                                                </div>
                                            </div>
                                            <p class="account-hint mt-3">
                                                {translate(i18n.locale.get(), "auth.register.password_hint")}
                                            </p>
                                            <div class="account-actions">
                                                <AnimatedButton
                                                    submit=true
                                                    loading=Signal::derive(move || busy.get())
                                                    disabled=Signal::derive(|| false)
                                                    btn_class="account-btn-primary"
                                                    idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.password.submit"))
                                                    busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.updating"))
                                                />
                                            </div>
                                        </form>
                                    </div>
                                }.into_any(),

                                AccountTab::Security => view! {
                                    <div class=move || format!(
                                        "account-panel-card {}",
                                        if busy.get() { "account-panel-card--busy" } else { "" }
                                    )>
                                        <div class="account-chapter-head">
                                            <h2 class="account-chapter-title">
                                                {translate(i18n.locale.get(), "account.mfa.title")}
                                            </h2>
                                            <span class=move || format!(
                                                "account-mfa-badge {}",
                                                if mfa_enabled.get() { "account-mfa-badge--on" } else { "" }
                                            )>
                                                <span class="account-mfa-badge-dot"></span>
                                                {move || if mfa_enabled.get() {
                                                    translate(i18n.locale.get(), "account.mfa.status_on")
                                                } else {
                                                    translate(i18n.locale.get(), "account.mfa.status_off")
                                                }}
                                            </span>
                                        </div>
                                        <p class="account-chapter-lead">
                                            {move || if mfa_enabled.get() {
                                                translate(i18n.locale.get(), "account.mfa.enabled")
                                            } else {
                                                translate(i18n.locale.get(), "account.mfa.disabled")
                                            }}
                                        </p>

                                        {mfa_enabled.get().then(|| view! {
                                            <p class="account-hint mb-4">
                                                {translate(i18n.locale.get(), "account.mfa.backup_remaining")
                                                    .replace("{count}", &backup_remaining.get().to_string())}
                                            </p>
                                        })}

                                        {move || if let Some(codes) = backup_codes.get() {
                                            view! {
                                                <div class="account-backup-panel">
                                                    <p class="account-backup-title">
                                                        {translate(i18n.locale.get(), "account.mfa.backup_codes_title")}
                                                    </p>
                                                    <p class="account-hint">
                                                        {translate(i18n.locale.get(), "account.mfa.backup_codes_hint")}
                                                    </p>
                                                    <div class="account-backup-grid">
                                                        {codes.into_iter().map(|code| view! {
                                                            <span class="account-backup-code">{code}</span>
                                                        }).collect_view()}
                                                    </div>
                                                </div>
                                            }.into_any()
                                        } else if let Some(setup) = mfa_setup.get() {
                                            let qr_png = mfa_qr_png_data_url(setup.qr_code.as_deref());
                                            let qr_svg = mfa_qr_svg(&setup.otpauth_url);
                                            view! {
                                                <div class="account-mfa-stage">
                                                    <div class="account-mfa-stage-inner">
                                                        <div class="account-mfa-steps">
                                                            <div>
                                                                <p class="account-mfa-step-label">
                                                                    {translate(i18n.locale.get(), "account.mfa.step_scan")}
                                                                </p>
                                                                <p class="account-hint mb-3">
                                                                    {translate(i18n.locale.get(), "account.mfa.scan_apps")}
                                                                </p>
                                                                <div class="account-mfa-qr-wrap">
                                                                    <div class="account-mfa-qr">
                                                                        {if let Some(src) = qr_png {
                                                                            view! {
                                                                                <img src=src alt="MFA QR code" />
                                                                            }.into_any()
                                                                        } else if let Some(svg) = qr_svg {
                                                                            view! {
                                                                                <div inner_html=svg></div>
                                                                            }.into_any()
                                                                        } else {
                                                                            view! {
                                                                                <p class="account-hint text-center py-8">
                                                                                    {translate(i18n.locale.get(), "account.mfa.qr_error")}
                                                                                </p>
                                                                            }.into_any()
                                                                        }}
                                                                    </div>
                                                                </div>
                                                            </div>

                                                            <div>
                                                                <p class="account-mfa-step-label">
                                                                    {translate(i18n.locale.get(), "account.mfa.step_verify")}
                                                                </p>
                                                                <p class="account-hint mb-4">
                                                                    {translate(i18n.locale.get(), "account.mfa.setup_hint")}
                                                                </p>
                                                                <form on:submit=move |ev| on_mfa_enable.run(ev)>
                                                                    <div class="account-field max-w-xs">
                                                                        <label for="mfa-enable-code" class="account-field-label">
                                                                            {translate(i18n.locale.get(), "auth.mfa.code")}
                                                                        </label>
                                                                        <input
                                                                            id="mfa-enable-code"
                                                                            type="text"
                                                                            inputmode="numeric"
                                                                            autocomplete="off"
                                                                            maxlength="8"
                                                                            required
                                                                            class="account-input"
                                                                            prop:value=move || mfa_code.get()
                                                                            on:input=move |ev| set_mfa_code.set(event_target_value(&ev))
                                                                            placeholder=translate(i18n.locale.get(), "account.mfa.code_placeholder")
                                                                        />
                                                                    </div>
                                                                    <div class="account-actions">
                                                                        <AnimatedButton
                                                                            submit=true
                                                                            loading=Signal::derive(move || busy.get())
                                                                            disabled=Signal::derive(|| false)
                                                                            btn_class="account-btn-primary"
                                                                            idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.mfa.confirm_enable"))
                                                                            busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.enabling"))
                                                                        />
                                                                    </div>
                                                                </form>
                                                            </div>
                                                        </div>
                                                    </div>
                                                    <details class="account-mfa-manual">
                                                        <summary>
                                                            <span>{translate(i18n.locale.get(), "account.mfa.manual_entry")}</span>
                                                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                                                <path d="m9 18 6-6-6-6"/>
                                                            </svg>
                                                        </summary>
                                                        <div class="account-mfa-manual-body space-y-2">
                                                            <p class="account-field-label">
                                                                {translate(i18n.locale.get(), "account.mfa.setup_key_label")}
                                                            </p>
                                                            <p class="account-mfa-secret">{setup.secret.clone()}</p>
                                                            <a
                                                                href=setup.otpauth_url.clone()
                                                                class="text-sm font-medium text-brand hover:underline break-all"
                                                            >
                                                                {translate(i18n.locale.get(), "account.mfa.open_authenticator")}
                                                            </a>
                                                        </div>
                                                    </details>
                                                </div>
                                            }.into_any()
                                        } else if !mfa_enabled.get() {
                                            view! {
                                                <div class="account-actions">
                                                    <AnimatedButton
                                                        loading=Signal::derive(move || busy.get())
                                                        disabled=Signal::derive(|| false)
                                                        btn_class="account-btn-primary"
                                                        idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.mfa.start_setup"))
                                                        busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.setting_up"))
                                                        on_click=Callback::new(move |_: ()| on_mfa_setup.run(()))
                                                    />
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                                        }}

                                        {mfa_enabled.get().then(|| view! {
                                            <div class="account-mfa-manage">
                                                <div class="account-field max-w-sm">
                                                    <label for="mfa-action-code" class="account-field-label">
                                                        {translate(i18n.locale.get(), "account.mfa.password_or_code")}
                                                    </label>
                                                    <input
                                                        id="mfa-action-code"
                                                        type="password"
                                                        autocomplete="current-password"
                                                        class="account-input"
                                                        prop:value=move || password_or_code.get()
                                                        on:input=move |ev| set_password_or_code.set(event_target_value(&ev))
                                                    />
                                                </div>
                                                <div class="account-actions" style="margin-top: 0;">
                                                    <AnimatedButton
                                                        loading=Signal::derive(move || busy.get())
                                                        disabled=Signal::derive(|| false)
                                                        btn_class="account-btn-ghost"
                                                        idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.mfa.regenerate_backup"))
                                                        busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.regenerating"))
                                                        on_click=Callback::new(move |_: ()| on_regenerate_backup.run(()))
                                                    />
                                                    <AnimatedButton
                                                        loading=Signal::derive(move || busy.get())
                                                        disabled=Signal::derive(|| false)
                                                        btn_class="account-btn-danger"
                                                        idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.mfa.disable"))
                                                        busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.disabling"))
                                                        on_click=Callback::new(move |_: ()| on_mfa_disable.run(()))
                                                    />
                                                </div>
                                            </div>
                                        })}
                                    </div>
                                }.into_any(),

                                AccountTab::Sessions => view! {
                                    <div class=move || format!(
                                        "account-panel-card {}",
                                        if busy.get() { "account-panel-card--busy" } else { "" }
                                    )>
                                        <div class="account-chapter-head">
                                            <h2 class="account-chapter-title">
                                                {translate(i18n.locale.get(), "account.sessions.title")}
                                            </h2>
                                        </div>
                                        <p class="account-chapter-lead">
                                            {translate(i18n.locale.get(), "account.sessions.hint")}
                                        </p>

                                        <div class="account-session-auth account-field">
                                            <label for="session-password" class="account-field-label">
                                                {translate(i18n.locale.get(), "account.sessions.password_label")}
                                            </label>
                                            <input
                                                id="session-password"
                                                type="password"
                                                autocomplete="current-password"
                                                class="account-input"
                                                prop:value=move || session_password.get()
                                                on:input=move |ev| set_session_password.set(event_target_value(&ev))
                                            />
                                        </div>

                                        {if sessions.get().is_empty() {
                                            view! {
                                                <p class="account-session-empty">
                                                    {translate(i18n.locale.get(), "account.sessions.empty")}
                                                </p>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <div class="account-session-index">
                                                    {sessions.get().into_iter().enumerate().map(|(index, sess)| {
                                                        view! {
                                                            <SessionRow
                                                                device=sess.device.clone()
                                                                ip=sess.ip.clone()
                                                                created_at=sess.created_at.clone()
                                                                is_current=sess.is_current
                                                                session_id=sess.id.clone()
                                                                index=index
                                                                busy=Signal::derive(move || busy.get())
                                                                on_revoke=on_revoke_session
                                                            />
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            }.into_any()
                                        }}

                                        <div class="account-actions mt-6">
                                            <AnimatedButton
                                                loading=Signal::derive(move || busy.get())
                                                disabled=Signal::derive(|| false)
                                                btn_class="account-btn-danger"
                                                idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.sessions.logout_all"))
                                                busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.signing_out"))
                                                on_click=Callback::new(move |_: ()| on_logout_all.run(()))
                                            />
                                        </div>
                                    </div>
                                }.into_any(),
                            }}
                        </div>
                    </div>
                    </div>
                }.into_any()
            } else {
                view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
            }}
            </div>
        </section>
    }
}