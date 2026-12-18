"use client";

import { useId, useState, type ReactNode } from "react";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { useLocale } from "@/features/i18n/useLocale";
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

interface Benefit {
  n: string;
  title: string;
  body: string;
}

const BENEFITS: Benefit[] = [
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

const BENEFITS_JA: Benefit[] = [
  {
    n: "01",
    title: "リモートワーク",
    body: "最も生産性が高まる場所で働けます。リモートファーストの働き方で、コラボレーションとコミュニケーションを通じてチームのつながりを保ちながら、柔軟性を提供します。",
  },
  {
    n: "02",
    title: "意義あるオーナーシップ",
    body: "実際のプロジェクトに責任を持ち、アイデアを出し、重要な技術的判断を行います。当事者意識を重視し、仕事を任せることを信頼しています。",
  },
  {
    n: "03",
    title: "継続的な学び",
    body: "新しい技術を探求し、専門性を高め、能力をさらに伸ばす挑戦に取り組みます。",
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

const HIRING_ITEMS_JA: AccordionItem[] = [
  {
    question: "候補者のAI利用について",
    answer: (
      <>
        AIツールを使って準備することは歓迎します。ライブ面接では、面接官の
        指示がない限りご自身で課題を完了していただきます。あなたの考え方を
        理解するためです。
      </>
    ),
  },
  {
    question: "求める人材",
    answer: (
      <>
        職人技を大切にし、明確にコミュニケーションでき、困難な課題に
        オーナーシップを持って取り組む、好奇心旺盛で優しく有能な人材。
        経歴が従来の道筋である必要はありません。
      </>
    ),
  },
  {
    question: "面接プロセス",
    answer: (
      <>
        一般的なプロセスは、リクルーターとの面談、採用マネージャーとの対話、
        スキル課題、そして将来のチームメイトとの最終面接です。正確なステップは
        事前にお伝えします。
      </>
    ),
  },
  {
    question: "あなたの安全を大切にしています",
    answer: (
      <>
        採用プロセス中に支払い、銀行情報、機密書類を求めることは一切ありません。
        公式メールは検証済みの会社ドメインからのみ送信されます。
      </>
    ),
  },
  {
    question: "プライバシーポリシー",
    answer: (
      <>
        応募データは採用目的にのみ使用され、候補者プライバシー通知に従って
        取り扱われます。アクセスや削除はいつでもご請求いただけます。
      </>
    ),
  },
  {
    question: "応募者・面接の配慮について",
    answer: (
      <>
        いずれかの段階で調整が必要な場合は、リクルーターへお知らせください。
        あなたのベストな仕事を示せるよう、プロセスを柔軟に調整します。
      </>
    ),
  },
];

const FAQ_ITEMS_JA: AccordionItem[] = [
  {
    question: "Nexxuppは完全リモートですか？",
    answer: (
      <>
        はい。Nexxuppはリモートファーストの企業であり、ほとんどの職種は
        リモートで働けるように設計されています。明確なコミュニケーション、
        共有ドキュメント、定期的なオンラインでの協働を通じて、全員のつながりを
        保っています。
      </>
    ),
  },
  {
    question: "海外から働けますか？",
    answer: (
      <>
        職種と居住地によります。雇用とコンプライアンスをサポートできる地域で
        採用しています。あなたの国での詳細は、採用プロセス中にリクルーターが
        確認します。
      </>
    ),
  },
  {
    question: "勤務時間は柔軟ですか？",
    answer: (
      <>
        厳密な日々のスケジュールよりも成果を重視しています。ほとんどのチームは
        柔軟な勤務時間で、会議や協働のための重なる時間を調整しています。
        期待値は各チームと職種によって設定されます。
      </>
    ),
  },
  {
    question: "Nexxuppは開発機器を支給しますか？",
    answer: (
      <>
        はい。職種に必要なハードウェア、ソフトウェア、開発ツールを支給します。
        どこにいても効果的に働けます。
      </>
    ),
  },
  {
    question: "出社は必須ですか？",
    answer: (
      <>
        いいえ。毎日の出社は必須ではありません。オフラインで集まる場合も、
        全員がリモート参加できるよう事前に計画します。
      </>
    ),
  },
  {
    question: "チームはリモートでどのように連携しますか？",
    answer: (
      <>
        書面でのコミュニケーション、共有ドキュメント、オンライン会議、
        定期的なチェックインを活用し、タイムゾーンをまたいで連携しています。
        知識の共有と明確なオーナーシップが、全員のつながりを支えます。
      </>
    ),
  },
];

function BenefitCard({
  benefit,
  featured = false,
}: {
  benefit: Benefit;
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
  const { locale } = useLocale();
  const isJa = locale === "ja";
  const reduce = useReducedMotion();
  const fade = fadeProps(reduce);
  const benefits = isJa ? BENEFITS_JA : BENEFITS;
  const hiringItems = isJa ? HIRING_ITEMS_JA : HIRING_ITEMS;
  const faqItems = isJa ? FAQ_ITEMS_JA : FAQ_ITEMS;

  return (
    <div className={styles.page}>
      <section aria-labelledby="support-heading">
        <div className={styles.supportHead}>
          <motion.h2
            id="support-heading"
            className={styles.title}
            {...fade}
          >
            {isJa ? "私たちがサポートすること" : "How we support you"}
          </motion.h2>
          <motion.p className={styles.copy} {...fade}>
            {isJa
              ? "優れた仕事は地理的な制約に縛られません。最高のパフォーマンスを発揮するために必要な柔軟性、リソース、機会を提供することを大切にしています。"
              : "Great work shouldn’t be limited by geography. We believe in giving people the flexibility, resources and opportunities they need to do their best work."}
          </motion.p>
        </div>

        <motion.div className={styles.cards} {...fade}>
          {benefits.map((benefit, i) => (
            <BenefitCard
              key={benefit.n}
              benefit={benefit}
              featured={i === 0}
            />
          ))}
        </motion.div>
      </section>

      <AccordionSection
        title={isJa ? "採用プロセス" : "How we hire"}
        intro={
          isJa
            ? "私たちの面接プロセスは、多様な専門性を持つ思慮深い人材を見極めるために設計されています。以下がその内容です。"
            : "Our interview process is designed to help thoughtful people with diverse expertise. Here’s what to expect."
        }
        items={hiringItems}
      />

      <AccordionSection
        title={
          isJa ? (
            "よくある質問"
          ) : (
            <>
              Frequently
              <br />
              asked questions
            </>
          )
        }
        items={faqItems}
        defaultOpen={0}
      />
    </div>
  );
}
