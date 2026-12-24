"use client";

import { useState } from "react";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { useLocale } from "@/features/i18n/useLocale";
import { CONTACT_FORM_COPY } from "./formCopy";
import styles from "./ContactForm.module.css";

const CONTACT_ENDPOINT = "/api/contact";
const STEP_COUNT = 4;

type FormStatus = "idle" | "submitting" | "success" | "error";

interface FormValues {
  name: string;
  email: string;
  subject: string;
  message: string;
}

const EMPTY_VALUES: FormValues = {
  name: "",
  email: "",
  subject: "",
  message: "",
};

const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

export default function ContactForm() {
  const { locale } = useLocale();
  const copy = CONTACT_FORM_COPY[locale];
  const reduceMotion = useReducedMotion();
  const [step, setStep] = useState(0);
  const [values, setValues] = useState<FormValues>(EMPTY_VALUES);
  const [fieldError, setFieldError] = useState<string | null>(null);
  const [status, setStatus] = useState<FormStatus>("idle");

  function setField(key: keyof FormValues, value: string) {
    setValues((prev) => ({ ...prev, [key]: value }));
    if (fieldError) setFieldError(null);
    if (status === "error") setStatus("idle");
  }

  function validateStep(): boolean {
    if (step === 0) {
      if (!values.name.trim()) {
        setFieldError(copy.required);
        return false;
      }
    } else if (step === 1) {
      if (!values.email.trim()) {
        setFieldError(copy.required);
        return false;
      }
      if (!EMAIL_PATTERN.test(values.email.trim())) {
        setFieldError(copy.invalidEmail);
        return false;
      }
    } else if (step === 2) {
      if (!values.subject.trim()) {
        setFieldError(copy.required);
        return false;
      }
    } else if (step === 3) {
      if (!values.message.trim()) {
        setFieldError(copy.required);
        return false;
      }
    }
    return true;
  }

  async function handleSubmit(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault();
    if (status === "submitting") return;

    if (step < STEP_COUNT - 1) {
      if (!validateStep()) return;
      setFieldError(null);
      setStep((s) => s + 1);
      return;
    }

    if (!validateStep()) return;
    setStatus("submitting");

    try {
      const response = await fetch(CONTACT_ENDPOINT, {
        method: "POST",
        headers: {
          Accept: "application/json",
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          ...values,
          _gotcha: "",
        }),
      });

      if (!response.ok) {
        setStatus("error");
        return;
      }

      setValues(EMPTY_VALUES);
      setStep(0);
      setStatus("success");
    } catch {
      setStatus("error");
    }
  }

  function goBack() {
    if (status === "submitting") return;
    setFieldError(null);
    setStep((s) => Math.max(0, s - 1));
  }

  const stepMotion = reduceMotion
    ? {}
    : {
        initial: { opacity: 0 },
        animate: { opacity: 1 },
        exit: { opacity: 0 },
        transition: { duration: 0.18, ease: "easeOut" as const },
      };

  const success = status === "success";

  return (
    <form className={styles.form} onSubmit={handleSubmit} noValidate>
      {!success && status === "error" && (
        <motion.div
          role="alert"
          className={styles.errorBanner}
          initial={reduceMotion ? false : { opacity: 0 }}
          animate={{ opacity: 1 }}
        >
          {copy.error}
        </motion.div>
      )}

      <AnimatePresence initial={false} mode="wait">
        {success ? (
          <motion.div
            key="success"
            role="status"
            className={styles.successPanel}
            initial={reduceMotion ? false : { opacity: 0 }}
            animate={{ opacity: 1 }}
          >
            <p className={styles.successText}>{copy.success}</p>
            <button
              type="button"
              className={styles.back}
              onClick={() => setStatus("idle")}
            >
              {copy.sendAnother}
            </button>
          </motion.div>
        ) : (
          <motion.div key={step} className={styles.step} {...stepMotion}>
            {step === 0 && (
              <div className={styles.field}>
                <label htmlFor="contact-name">{copy.nameLabel}</label>
                <input
                  id="contact-name"
                  name="name"
                  type="text"
                  placeholder={copy.namePlaceholder}
                  autoComplete="name"
                  value={values.name}
                  onChange={(e) => setField("name", e.target.value)}
                  autoFocus
                  aria-invalid={fieldError ? true : undefined}
                  aria-describedby={fieldError ? "contact-error" : undefined}
                />
              </div>
            )}

            {step === 1 && (
              <div className={styles.field}>
                <label htmlFor="contact-email">{copy.emailLabel}</label>
                <input
                  id="contact-email"
                  name="email"
                  type="email"
                  placeholder={copy.emailPlaceholder}
                  autoComplete="email"
                  value={values.email}
                  onChange={(e) => setField("email", e.target.value)}
                  autoFocus
                  aria-invalid={fieldError ? true : undefined}
                  aria-describedby={fieldError ? "contact-error" : undefined}
                />
              </div>
            )}

            {step === 2 && (
              <div className={styles.field}>
                <label htmlFor="contact-subject">{copy.subjectLabel}</label>
                <input
                  id="contact-subject"
                  name="subject"
                  type="text"
                  placeholder={copy.subjectPlaceholder}
                  value={values.subject}
                  onChange={(e) => setField("subject", e.target.value)}
                  autoFocus
                  aria-invalid={fieldError ? true : undefined}
                  aria-describedby={fieldError ? "contact-error" : undefined}
                />
              </div>
            )}

            {step === 3 && (
              <div className={styles.field}>
                <label htmlFor="contact-message">{copy.messageLabel}</label>
                <textarea
                  id="contact-message"
                  name="message"
                  rows={5}
                  placeholder={copy.messagePlaceholder}
                  value={values.message}
                  onChange={(e) => setField("message", e.target.value)}
                  autoFocus
                  aria-invalid={fieldError ? true : undefined}
                  aria-describedby={fieldError ? "contact-error" : undefined}
                />
              </div>
            )}
          </motion.div>
        )}
      </AnimatePresence>

      {!success && (
        <>
          {fieldError && (
            <p id="contact-error" role="alert" className={styles.fieldError}>
              {fieldError}
            </p>
          )}

          <div className={styles.actions}>
            {step > 0 && (
              <button
                type="button"
                className={styles.back}
                onClick={goBack}
                disabled={status === "submitting"}
              >
                {copy.back}
              </button>
            )}
            <motion.button
              type="submit"
              className={styles.submit}
              disabled={status === "submitting"}
              whileTap={reduceMotion ? undefined : { scale: 0.97 }}
            >
              {step === STEP_COUNT - 1
                ? status === "submitting"
                  ? copy.submitting
                  : copy.submit
                : copy.next}
            </motion.button>
          </div>
        </>
      )}
    </form>
  );
}
