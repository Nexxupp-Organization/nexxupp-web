"use client";

import { useId, useState, type ReactNode } from "react";
import Image from "next/image";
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

const BENEFITS_ZH: Benefit[] = [
  {
    n: "01",
    title: "远程办公",
    body: "在最适合你高效工作的任何地方工作。远程优先的方式让你拥有灵活性，同时通过协作与沟通保持团队紧密连接。",
  },
  {
    n: "02",
    title: "有意义的自主权",
    body: "对真实项目负责，贡献想法并做出有意义的技术决策。我们重视主动性，并信任你主导自己的工作。",
  },
  {
    n: "03",
    title: "持续学习",
    body: "探索新技术，提升专业知识，迎接推动能力不断成长的挑战。",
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

const HIRING_ITEMS_ZH: AccordionItem[] = [
  {
    question: "候选人使用 AI 的说明",
    answer: (
      <>
        我们欢迎候选人使用 AI 工具进行准备。在实时面试中，除非面试官另有说明，
        请自行完成考核，以便我们了解你的思考方式。
      </>
    ),
  },
  {
    question: "我们寻找的人才",
    answer: (
      <>
        好奇、友善且有能力的人，重视工艺、沟通清晰，并能主动承担难题。
        你的职业路径不必循规蹈矩。
      </>
    ),
  },
  {
    question: "面试流程",
    answer: (
      <>
        大多数流程包括与招聘人员的沟通、与招聘经理的交流、技能考核，
        以及与未来团队成员的最终面试。我们会提前告知具体步骤。
      </>
    ),
  },
  {
    question: "你的安全对我们很重要",
    answer: (
      <>
        招聘过程中，我们绝不会要求付款、银行信息或敏感文件。
        官方邮件只会来自我们经验证的公司域名。
      </>
    ),
  },
  {
    question: "隐私政策",
    answer: (
      <>
        你的申请数据仅用于招聘目的，并按照候选人隐私声明处理。
        你可以随时请求访问或删除。
      </>
    ),
  },
  {
    question: "申请人与面试便利安排",
    answer: (
      <>
        如果你在任一阶段需要调整，请告知招聘人员。
        我们很乐意调整流程，让你展现出最好的水平。
      </>
    ),
  },
];

const FAQ_ITEMS_ZH: AccordionItem[] = [
  {
    question: "Nexxupp 是完全远程办公吗？",
    answer: (
      <>
        是的。Nexxupp 是一家远程优先的公司，大多数职位都设计为可远程完成。
        我们通过清晰的沟通、共享文档和定期的线上协作保持全员连接。
      </>
    ),
  },
  {
    question: "我可以在其他国家工作吗？",
    answer: (
      <>
        这取决于职位和你的所在地。我们会在能够支持雇佣与合规的地区招聘。
        招聘人员会在流程中确认你所在国家的具体细节。
      </>
    ),
  },
  {
    question: "工作时间灵活吗？",
    answer: (
      <>
        我们关注结果，而不是严格的每日日程。大多数团队工作时间灵活，
        并协调重叠时段用于会议和协作，具体期望由各团队和职位设定。
      </>
    ),
  },
  {
    question: "Nexxupp 会提供开发设备吗？",
    answer: (
      <>
        会。我们会提供职位所需的硬件、软件和开发工具，
        让你无论身在何处都能高效工作。
      </>
    ),
  },
  {
    question: "员工必须参加线下会议吗？",
    answer: (
      <>
        不需要。没有强制的每日到办公室要求。当我们确实线下见面时，
        会提前计划，让每个人都能远程参与。
      </>
    ),
  },
  {
    question: "团队如何远程协作？",
    answer: (
      <>
        我们依靠书面沟通、共享文档、线上会议和定期同步，跨时区保持一致。
        知识共享和清晰的职责分工让每个人保持连接。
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
        <Image
          className={styles.cardBg}
          src={CAREERS_HERO_IMAGE}
          alt=""
          aria-hidden="true"
          fill
          sizes="(max-width: 800px) 100vw, 60vw"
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
  const isZh = locale === "zh-CN";
  const reduce = useReducedMotion();
  const fade = fadeProps(reduce);
  const benefits = isJa ? BENEFITS_JA : isZh ? BENEFITS_ZH : BENEFITS;
  const hiringItems = isJa
    ? HIRING_ITEMS_JA
    : isZh
      ? HIRING_ITEMS_ZH
      : HIRING_ITEMS;
  const faqItems = isJa ? FAQ_ITEMS_JA : isZh ? FAQ_ITEMS_ZH : FAQ_ITEMS;

  return (
    <div className={styles.page}>
      <section aria-labelledby="support-heading">
        <div className={styles.supportHead}>
          <motion.h2
            id="support-heading"
            className={styles.title}
            {...fade}
          >
            {isJa
              ? "私たちがサポートすること"
              : isZh
                ? "我们如何支持你"
                : "How we support you"}
          </motion.h2>
          <motion.p className={styles.copy} {...fade}>
            {isJa
              ? "優れた仕事は地理的な制約に縛られません。最高のパフォーマンスを発揮するために必要な柔軟性、リソース、機会を提供することを大切にしています。"
              : isZh
                ? "出色的工作不应受地域限制。我们相信要为人们提供所需的灵活性、资源和机会，让他们发挥最佳水平。"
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
        title={
          isJa ? "採用プロセス" : isZh ? "招聘流程" : "How we hire"
        }
        intro={
          isJa
            ? "私たちの面接プロセスは、多様な専門性を持つ思慮深い人材を見極めるために設計されています。以下がその内容です。"
            : isZh
              ? "我们的面试流程旨在发掘拥有多元专业能力且有思考力的人才。以下是你可以期待的内容。"
              : "Our interview process is designed to help thoughtful people with diverse expertise. Here’s what to expect."
        }
        items={hiringItems}
      />

      <AccordionSection
        title={
          isJa ? (
            "よくある質問"
          ) : isZh ? (
            "常见问题"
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
