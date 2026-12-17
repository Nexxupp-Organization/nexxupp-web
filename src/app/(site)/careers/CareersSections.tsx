"use client";

import { useId, useState, type ReactNode } from "react";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { CAREERS_HERO_IMAGE } from "./heroImage";
import styles from "./CareersSections.module.css";

const EASE: [number, number, number, number] = [0.22, 1, 0.36, 1];

function fadeProps(reduce: boolean | null) {
  return {
    initial: reduce ? false : { opacity: 0, y: 10 },
    whileInView: { opacity: 1, y: 0 },
    viewport: { once: true, amount: 0.1 },
    transition: { duration: reduce ? 0 : 0.8, ease: EASE },
  };
}

const BENEFITS = [
  {
    n: "01",
    title: "Work remotely",
    body: "Work from wherever you’re most productive. Our remote-first approach gives you flexibility while keeping everyone connected through collaboration and communication.",
  },
  {
    n: "02",
    title: "Meaningful ownership",
    body: "Take responsibility for real projects, contribute ideas and make meaningful technical decisions. We value initiative and trust people to own their work.",
  },
  {
    n: "03",
    title: "Continuous learning",
    body: "Explore new technologies, develop your expertise and take on challenges that push your capabilities further.",
  },
];

interface AccordionItem {
  question: string;
  answer: ReactNode;
}

const HIRING_ITEMS: AccordionItem[] = [
  {
    question: "AI guidance for candidates",
    answer: (
      <>
        We welcome candidates who use AI tools to prepare. During live
        interviews, we ask that you complete the work yourself unless an
        interviewer says otherwise, so we can see how you think.
      </>
    ),
  },
  {
    question: "What we are looking for",
    answer: (
      <>
        Curious, kind and capable people who care about the craft, communicate
        clearly, and take ownership of hard problems. Your path doesn’t need to
        be traditional.
      </>
    ),
  },
  {
    question: "The interview process",
    answer: (
      <>
        Most processes include a recruiter conversation, a hiring manager chat,
        a skills-based exercise, and a final round with future teammates. We’ll
        share the exact steps up front.
      </>
    ),
  },
  {
    question: "Your safety matters to us",
    answer: (
      <>
        We will never ask for payment, banking details, or sensitive documents
        during hiring. Official emails only come from our verified company
        domain.
      </>
    ),
  },
  {
    question: "Privacy policies",
    answer: (
      <>
        Your application data is used only for recruiting purposes and handled
        according to our candidate privacy notice. You can request access or
        deletion at any time.
      </>
    ),
  },
  {
    question: "Applicant and interview accommodations",
    answer: (
      <>
        If you need adjustments at any stage, let your recruiter know. We’re
        happy to tailor the process so you can show your best work.
      </>
    ),
  },
];

const FAQ_ITEMS: AccordionItem[] = [
  {
    question: "Is Nexxupp fully remote?",
    answer: (
      <>
        Yes. Nexxupp is a remote-first company, so most roles are designed to be
        performed remotely. We keep everyone connected through clear
        communication, shared documentation, and regular online collaboration.
      </>
    ),
  },
  {
    question: "Can I work from another country?",
    answer: (
      <>
        It depends on the role and where you’re based. We hire in locations
        where we can support employment and compliance; your recruiter can
        confirm the details for your country during the process.
      </>
    ),
  },
  {
    question: "Are working hours flexible?",
    answer: (
      <>
        We focus on outcomes rather than strict daily schedules. Most teams work
        flexible hours and coordinate overlapping time for meetings and
        collaboration, with expectations set by each team and role.
      </>
    ),
  },
  {
    question: "Does Nexxupp provide development equipment?",
    answer: (
      <>
        Yes. We provide the hardware, software, and development tools needed for
        your role so you can work effectively from wherever you are.
      </>
    ),
  },
  {
    question: "Are employees required to attend physical meetings?",
    answer: (
      <>
        No. There is no mandatory daily office attendance. When we do meet in
        person, it’s planned in advance so everyone can participate remotely.
      </>
    ),
  },
  {
    question: "How does the team collaborate remotely?",
    answer: (
      <>
        We rely on written communication, shared docs, online meetings, and
        regular check-ins to stay aligned across time zones. Knowledge sharing
        and clear ownership help everyone stay connected.
      </>
    ),
  },
];

function BenefitCard({
  benefit,
  featured = false,
}: {
  benefit: (typeof BENEFITS)[number];
  featured?: boolean;
}) {
  return (
    <article className={styles.card}>
      {featured && (
        <img
          className={styles.cardBg}
          src={CAREERS_HERO_IMAGE}
          alt=""
          aria-hidden="true"
        />
      )}
      <span className={styles.n} aria-hidden="true">
        {benefit.n}
      </span>
      <div className={styles.cardContent}>
        <h3>{benefit.title}</h3>
        <p>{benefit.body}</p>
      </div>
    </article>
  );
}

function AccordionList({
  items,
  defaultOpen = null,
}: {
  items: AccordionItem[];
  defaultOpen?: number | null;
}) {
  const [open, setOpen] = useState<number | null>(defaultOpen);
  const baseId = useId();
  const reduce = useReducedMotion();

  return (
    <div className={styles.accordion}>
      {items.map((item, i) => {
        const isOpen = open === i;
        const buttonId = `${baseId}-question-${i}`;
        const panelId = `${baseId}-answer-${i}`;
        return (
          <div
            key={item.question}
            className={`${styles.item} ${isOpen ? styles.open : ""}`}
          >
            <h3 className={styles.itemHeading}>
              <button
                type="button"
                id={buttonId}
                className={styles.trigger}
                aria-expanded={isOpen}
                aria-controls={panelId}
                onClick={() => setOpen(isOpen ? null : i)}
              >
                <span>{item.question}</span>
                <motion.span
                  className={styles.plus}
                  aria-hidden="true"
                  animate={{ rotate: isOpen ? 45 : 0 }}
                  transition={{
                    duration: reduce ? 0 : 0.4,
                    ease: EASE,
                  }}
                />
              </button>
            </h3>

            <AnimatePresence initial={false}>
              {isOpen && (
                <motion.div
                  key="panel"
                  id={panelId}
                  role="region"
                  aria-labelledby={buttonId}
                  className={styles.panel}
                  initial={reduce ? false : { height: 0, opacity: 0 }}
                  animate={{ height: "auto", opacity: 1 }}
                  exit={reduce ? { opacity: 0 } : { height: 0, opacity: 0 }}
                  transition={{
                    duration: reduce ? 0 : 0.45,
                    ease: EASE,
                  }}
                >
                  <p className={styles.answer}>{item.answer}</p>
                </motion.div>
              )}
            </AnimatePresence>
          </div>
        );
      })}
    </div>
  );
}

function AccordionSection({
  title,
  intro,
  items,
  defaultOpen = null,
}: {
  title: ReactNode;
  intro?: string;
  items: AccordionItem[];
  defaultOpen?: number | null;
}) {
  const reduce = useReducedMotion();
  const headingId = useId();
  const fade = fadeProps(reduce);

  return (
    <section className={styles.split} aria-labelledby={headingId}>
      <motion.header className={styles.splitHead} {...fade}>
        <h2 id={headingId} className={styles.title}>
          {title}
        </h2>
        {intro && <p className={styles.copy}>{intro}</p>}
      </motion.header>

      <motion.div {...fade}>
        <AccordionList items={items} defaultOpen={defaultOpen} />
      </motion.div>
    </section>
  );
}

/** Support, hiring and FAQ sections below the careers hero. */
export default function CareersSections() {
  const reduce = useReducedMotion();
  const fade = fadeProps(reduce);

  return (
    <div className={styles.page}>
      <section aria-labelledby="support-heading">
        <div className={styles.supportHead}>
          <motion.h2
            id="support-heading"
            className={styles.title}
            {...fade}
          >
            How we support you
          </motion.h2>
          <motion.p className={styles.copy} {...fade}>
            Great work shouldn’t be limited by geography. We believe in giving
            people the flexibility, resources and opportunities they need to do
            their best work.
          </motion.p>
        </div>

        <motion.div className={styles.cards} {...fade}>
          {BENEFITS.map((benefit, i) => (
            <BenefitCard
              key={benefit.n}
              benefit={benefit}
              featured={i === 0}
            />
          ))}
        </motion.div>
      </section>

      <AccordionSection
        title="How we hire"
        intro="Our interview process is designed to help thoughtful people with diverse expertise. Here’s what to expect."
        items={HIRING_ITEMS}
      />

      <AccordionSection
        title={
          <>
            Frequently
            <br />
            asked questions
          </>
        }
        items={FAQ_ITEMS}
        defaultOpen={0}
      />
    </div>
  );
}
