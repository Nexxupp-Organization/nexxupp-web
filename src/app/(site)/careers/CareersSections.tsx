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

const BENEFITS_KO: Benefit[] = [
  {
    n: "01",
    title: "원격 근무",
    body: "가장 생산성이 높은 곳에서 일하세요. 원격 우선 방식으로 유연성을 누리면서 협업과 소통을 통해 팀원들과 긴밀하게 연결될 수 있습니다.",
  },
  {
    n: "02",
    title: "의미 있는 주도권",
    body: "실제 프로젝트를 책임지고 아이디어를 제안하며 의미 있는 기술적 결정을 내리세요. 우리는 주도성을 중시하며 스스로 업무를 이끌어가는 것을 신뢰합니다.",
  },
  {
    n: "03",
    title: "지속적인 성장",
    body: "새로운 기술을 탐구하고 전문성을 키우며, 역량을 한 단계 더 끌어올리는 도전에 나서세요.",
  },
];

const HIRING_ITEMS_KO: AccordionItem[] = [
  {
    question: "지원자를 위한 AI 활용 안내",
    answer: (
      <>
        AI 도구로 면접을 준비하는 것은 환영합니다. 다만 실시간 면접에서는
        면접관의 별도 안내가 없는 한 직접 과제를 완료해 주세요. 지원자의 사고
        방식을 파악하기 위함입니다.
      </>
    ),
  },
  {
    question: "우리가 찾는 인재",
    answer: (
      <>
        장인 정신을 중요하게 여기고, 명확하게 소통하며, 어려운 문제에
        주도적으로 임하는 호기심 많고 친절하며 유능한 사람. 전통적인 경로를
        거치지 않았어도 괜찮습니다.
      </>
    ),
  },
  {
    question: "면접 과정",
    answer: (
      <>
        대부분 리크루터와의 면담, 채용 관리자와의 대화, 역량 기반 과제,
        그리고 향후 함께 일할 팀원과의 최종 라운드로 진행됩니다. 정확한 절차는
        미리 안내해 드립니다.
      </>
    ),
  },
  {
    question: "지원자의 안전을 중요하게 생각합니다",
    answer: (
      <>
        채용 과정에서 금전, 은행 정보, 민감한 서류를 절대 요구하지 않습니다.
        공식 이메일은 검증된 회사 도메인에서만 발송됩니다.
      </>
    ),
  },
  {
    question: "개인정보 처리방침",
    answer: (
      <>
        지원 데이터는 채용 목적으로만 사용되며 지원자 개인정보 고지에 따라
        처리됩니다. 언제든지 열람 또는 삭제를 요청할 수 있습니다.
      </>
    ),
  },
  {
    question: "지원자 및 면접 편의 지원",
    answer: (
      <>
        어느 단계에서든 조정이 필요하면 리크루터에게 알려 주세요. 지원자가
        최선의 역량을 보여줄 수 있도록 과정을 조정해 드립니다.
      </>
    ),
  },
];

const FAQ_ITEMS_KO: AccordionItem[] = [
  {
    question: "Nexxupp은 완전 원격 근무인가요?",
    answer: (
      <>
        네. Nexxupp은 원격 우선 기업이며 대부분의 직무가 원격으로 수행되도록
        설계되었습니다. 명확한 소통, 공유 문서, 정기적인 온라인 협업을 통해
        모두가 연결되어 있습니다.
      </>
    ),
  },
  {
    question: "다른 나라에서 일할 수 있나요?",
    answer: (
      <>
        직무와 거주 지역에 따라 다릅니다. 고용과 규정 준수를 지원할 수 있는
        지역에서 채용하며, 지원 국가의 세부 사항은 채용 과정에서 리크루터가
        확인해 드립니다.
      </>
    ),
  },
  {
    question: "근무 시간은 유연한가요?",
    answer: (
      <>
        엄격한 일일 일정보다 결과를 중시합니다. 대부분의 팀은 유연하게
        근무하며 회의와 협업을 위해 겹치는 시간을 조율하고, 기대 사항은 각
        팀과 직무에 따라 설정됩니다.
      </>
    ),
  },
  {
    question: "Nexxupp은 개발 장비를 제공하나요?",
    answer: (
      <>
        네. 직무에 필요한 하드웨어, 소프트웨어, 개발 도구를 제공하므로
        어디서든 효과적으로 일할 수 있습니다.
      </>
    ),
  },
  {
    question: "직원이 오프라인 회의에 참석해야 하나요?",
    answer: (
      <>
        아니요. 매일 사무실 출근은 필수가 아닙니다. 대면 모임을 할 때는
        모두가 원격으로도 참여할 수 있도록 미리 계획합니다.
      </>
    ),
  },
  {
    question: "팀은 원격에서 어떻게 협업하나요?",
    answer: (
      <>
        서면 소통, 공유 문서, 온라인 회의, 정기적인 체크인으로 시간대를 넘어
        협업합니다. 지식 공유와 명확한 역할 분담이 모두의 연결을 돕습니다.
      </>
    ),
  },
];

const BENEFITS_HI: Benefit[] = [
  {
    n: "01",
    title: "रिमोट में काम",
    body: "जहाँ आप सबसे ज़्यादा उत्पादक हों, वहीं से काम करें। हमारा रिमोट-फ़र्स्ट तरीका आपको लचीलापन देता है और सहयोग व संवाद के ज़रिए सबको जोड़े रखता है।",
  },
  {
    n: "02",
    title: "सार्थक ज़िम्मेदारी",
    body: "असली प्रोजेक्ट्स की ज़िम्मेदारी लें, विचार साझा करें और सार्थक तकनीकी निर्णय लें। हम पहल को महत्व देते हैं और भरोसा करते हैं कि लोग अपने काम का नेतृत्व करें।",
  },
  {
    n: "03",
    title: "लगातार सीखना",
    body: "नई तकनीकें खोजें, अपनी विशेषज्ञता बढ़ाएँ और ऐसी चुनौतियाँ स्वीकारें जो आपकी क्षमताओं को आगे बढ़ाएँ।",
  },
];

const HIRING_ITEMS_HI: AccordionItem[] = [
  {
    question: "उम्मीदवारों के लिए AI मार्गदर्शन",
    answer: (
      <>
        तैयारी के लिए AI टूल्स का उपयोग करने वाले उम्मीदवारों का हम स्वागत
        करते हैं। लाइव इंटरव्यू में हम चाहते हैं कि आप इंटरव्यूअर के अन्यथा
        कहने तक काम खुद पूरा करें, ताकि हम आपकी सोच समझ सकें।
      </>
    ),
  },
  {
    question: "हम किस किस्म के लोगों की तलाश में हैं",
    answer: (
      <>
        जिज्ञासु, दयालु और सक्षम लोग जो अपने हुनर की कद्र करते हैं, साफ़
        संवाद करते हैं और मुश्किल समस्याओं की ज़िम्मेदारी उठाते हैं। आपका रास्ता
        पारंपरिक होना ज़रूरी नहीं है।
      </>
    ),
  },
  {
    question: "इंटरव्यू प्रक्रिया",
    answer: (
      <>
        ज़्यादातर प्रक्रियाओं में रिक्रूटर से बातचीत, हायरिंग मैनेजर से चर्चा,
        कौशल आधारित अभ्यास और भविष्य के टीममेट्स के साथ एक आख़िरी दौर शामिल
        होता है। सटीक चरण हम पहले ही बता देते हैं।
      </>
    ),
  },
  {
    question: "आपकी सुरक्षा हमारे लिए अहम है",
    answer: (
      <>
        भर्ती के दौरान हम कभी भी भुगतान, बैंक विवरण या संवेदनशील दस्तावेज़ नहीं
        माँगते। आधिकारिक ईमेल केवल हमारे सत्यापित कंपनी डोमेन से ही आते हैं।
      </>
    ),
  },
  {
    question: "गोपनीयता नीतियाँ",
    answer: (
      <>
        आपके आवेदन डेटा का उपयोग केवल भर्ती उद्देश्यों के लिए किया जाता है और
        उसे हमारी उम्मीदवार गोपनीयता सूचना के अनुसार संभाला जाता है। आप कभी भी
        पहुँच या हटाने का अनुरोध कर सकते हैं।
      </>
    ),
  },
  {
    question: "आवेदक और इंटरव्यू सुविधाएँ",
    answer: (
      <>
        अगर किसी भी चरण में आपको समायोजन की ज़रूरत हो, तो अपने रिक्रूटर को
        बताएँ। हम प्रक्रिया को आपके अनुरूप ढालकर आपको अपना सर्वश्रेष्ठ काम
        दिखाने में मदद करने के लिए खुशी से तैयार हैं।
      </>
    ),
  },
];

const FAQ_ITEMS_HI: AccordionItem[] = [
  {
    question: "क्या Nexxupp पूरी तरह रिमोट है?",
    answer: (
      <>
        हाँ। Nexxupp एक रिमोट-फ़र्स्ट कंपनी है, इसलिए ज़्यादातर भूमिकाएँ रिमोट से
        निभाने के लिए बनाई गई हैं। हम स्पष्ट संवाद, साझा दस्तावेज़ों और नियमित
        ऑनलाइन सहयोग से सबको जोड़े रखते हैं।
      </>
    ),
  },
  {
    question: "क्या मैं किसी दूसरे देश से काम कर सकता/सकती हूँ?",
    answer: (
      <>
        यह भूमिका और आपके स्थान पर निर्भर करता है। हम उन जगहों पर भर्ती करते हैं
        जहाँ हम रोज़गार और अनुपालन का समर्थन कर सकें; आपके देश के विवरण की पुष्टि
        प्रक्रिया के दौरान रिक्रूटर कर सकते हैं।
      </>
    ),
  },
  {
    question: "क्या काम के घंटे लचीले हैं?",
    answer: (
      <>
        हम सख़्त दैनिक समय-सारिणी के बजाय नतीजों पर ध्यान देते हैं। ज़्यादातर
        टीमें लचीले घंटों में काम करती हैं और मीटिंग व सहयोग के लिए समय मिलाती
        हैं; अपेक्षाएँ हर टीम और भूमिका तय करती है।
      </>
    ),
  },
  {
    question: "क्या Nexxupp डेवलपमेंट उपकरण देता है?",
    answer: (
      <>
        हाँ। हम आपकी भूमिका के लिए ज़रूरी हार्डवेयर, सॉफ़्टवेयर और डेवलपमेंट
        टूल्स देते हैं ताकि आप जहाँ भी हों, प्रभावी ढंग से काम कर सकें।
      </>
    ),
  },
  {
    question: "क्या कर्मचारियों को ऑफ़लाइन मीटिंग में शामिल होना ज़रूरी है?",
    answer: (
      <>
        नहीं। रोज़ाना ऑफ़िस आना अनिवार्य नहीं है। जब हम आमने-सामने मिलते हैं,
        तो पहले से योजना बनाई जाती है ताकि हर कोई रिमोट से भी शामिल हो सके।
      </>
    ),
  },
  {
    question: "टीम रिमोट में कैसे सहयोग करती है?",
    answer: (
      <>
        हम लिखित संवाद, साझा दस्तावेज़, ऑनलाइन मीटिंग और नियमित चेक-इन के
        ज़रिए समय क्षेत्रों के पार तालमेल बनाए रखते हैं। ज्ञान साझा करना और
        स्पष्ट ज़िम्मेदारी सबको जोड़े रखती है।
      </>
    ),
  },
];

const BENEFITS_PT: Benefit[] = [
  {
    n: "01",
    title: "Trabalho remoto",
    body: "Trabalhe de onde você for mais produtivo. Nossa abordagem remote-first oferece flexibilidade e mantém todos conectados por meio da colaboração e da comunicação.",
  },
  {
    n: "02",
    title: "Autonomia com propósito",
    body: "Assuma a responsabilidade por projetos reais, contribua com ideias e tome decisões técnicas relevantes. Valorizamos a iniciativa e confiamos nas pessoas para conduzir o próprio trabalho.",
  },
  {
    n: "03",
    title: "Aprendizado contínuo",
    body: "Explore novas tecnologias, desenvolva sua expertise e enfrente desafios que ampliem ainda mais suas capacidades.",
  },
];

const HIRING_ITEMS_PT: AccordionItem[] = [
  {
    question: "Orientação sobre IA para candidatos",
    answer: (
      <>
        Recebemos com bons olhos candidatos que usam ferramentas de IA para se
        preparar. Em entrevistas ao vivo, pedimos que você conclua a tarefa por
        conta própria, a menos que o entrevistador diga o contrário, para que
        possamos entender como você pensa.
      </>
    ),
  },
  {
    question: "O que procuramos",
    answer: (
      <>
        Pessoas curiosas, gentis e capazes, que se importam com o ofício, se
        comunicam com clareza e assumem a responsabilidade por problemas
        difíceis. Não é preciso ter seguido um caminho tradicional.
      </>
    ),
  },
  {
    question: "O processo de entrevista",
    answer: (
      <>
        A maioria dos processos inclui uma conversa com o recrutador, uma
        conversa com o gestor de contratação, um exercício prático e uma etapa
        final com futuros colegas de equipe. Compartilharemos as etapas exatas
        desde o início.
      </>
    ),
  },
  {
    question: "Sua segurança é importante para nós",
    answer: (
      <>
        Nunca pediremos pagamento, dados bancários ou documentos sensíveis
        durante o processo de contratação. E-mails oficiais só são enviados
        pelo nosso domínio corporativo verificado.
      </>
    ),
  },
  {
    question: "Políticas de privacidade",
    answer: (
      <>
        Seus dados de candidatura são usados apenas para fins de recrutamento e
        tratados de acordo com nosso aviso de privacidade para candidatos. Você
        pode solicitar acesso ou exclusão a qualquer momento.
      </>
    ),
  },
  {
    question: "Ajustes para candidatos e entrevistas",
    answer: (
      <>
        Se você precisar de ajustes em qualquer etapa, avise seu recrutador.
        Teremos prazer em adaptar o processo para que você possa mostrar seu
        melhor trabalho.
      </>
    ),
  },
];

const FAQ_ITEMS_PT: AccordionItem[] = [
  {
    question: "A Nexxupp é totalmente remota?",
    answer: (
      <>
        Sim. A Nexxupp é uma empresa remote-first, então a maioria das funções
        foi criada para ser exercida remotamente. Mantemos todos conectados por
        meio de comunicação clara, documentação compartilhada e colaboração
        online regular.
      </>
    ),
  },
  {
    question: "Posso trabalhar de outro país?",
    answer: (
      <>
        Depende da função e de onde você mora. Contratamos em locais onde
        conseguimos oferecer suporte ao emprego e à conformidade; seu
        recrutador pode confirmar os detalhes para o seu país durante o
        processo.
      </>
    ),
  },
  {
    question: "Os horários de trabalho são flexíveis?",
    answer: (
      <>
        Priorizamos resultados, e não jornadas diárias rígidas. A maioria das
        equipes trabalha em horários flexíveis e coordena períodos de
        sobreposição para reuniões e colaboração, com expectativas definidas
        por cada equipe e função.
      </>
    ),
  },
  {
    question: "A Nexxupp fornece equipamentos de desenvolvimento?",
    answer: (
      <>
        Sim. Fornecemos o hardware, software e ferramentas de desenvolvimento
        necessários para sua função, para que você trabalhe com eficiência de
        onde estiver.
      </>
    ),
  },
  {
    question: "Funcionários precisam participar de reuniões presenciais?",
    answer: (
      <>
        Não. Não há exigência de comparecer ao escritório todos os dias. Quando
        nos encontramos presencialmente, planejamos com antecedência para que
        todos possam participar remotamente.
      </>
    ),
  },
  {
    question: "Como a equipe colabora remotamente?",
    answer: (
      <>
        Contamos com comunicação escrita, documentos compartilhados, reuniões
        online e check-ins regulares para manter o alinhamento entre fusos
        horários. O compartilhamento de conhecimento e a responsabilidade clara
        ajudam todos a permanecerem conectados.
      </>
    ),
  },
];

const BENEFITS_DE: Benefit[] = [
  {
    n: "01",
    title: "Remote arbeiten",
    body: "Arbeite dort, wo du am produktivsten bist. Unser Remote-First-Ansatz gibt dir Flexibilität und hält alle durch Zusammenarbeit und Kommunikation verbunden.",
  },
  {
    n: "02",
    title: "Bedeutsame Verantwortung",
    body: "Übernimm Verantwortung für echte Projekte, bringe Ideen ein und triff wichtige technische Entscheidungen. Wir schätzen Eigeninitiative und vertrauen darauf, dass du deine Arbeit selbstverantwortlich gestaltest.",
  },
  {
    n: "03",
    title: "Ständiges Lernen",
    body: "Entdecke neue Technologien, entwickle deine Expertise weiter und stell dich Herausforderungen, die deine Fähigkeiten voranbringen.",
  },
];

const HIRING_ITEMS_DE: AccordionItem[] = [
  {
    question: "KI-Unterstützung für Bewerber",
    answer: (
      <>
        Wir begrüßen Bewerber, die KI-Tools zur Vorbereitung nutzen. In
        Live-Interviews bitten wir dich, die Aufgabe selbst zu lösen, sofern der
        Interviewer nichts anderes sagt, damit wir sehen, wie du denkst.
      </>
    ),
  },
  {
    question: "Wen wir suchen",
    answer: (
      <>
        Neugierige, freundliche und fähige Menschen, denen Handwerk etwas
        bedeutet, die klar kommunizieren und schwierige Probleme
        eigenverantwortlich angehen. Dein Werdegang muss nicht traditionell
        sein.
      </>
    ),
  },
  {
    question: "Der Interviewprozess",
    answer: (
      <>
        Die meisten Prozesse umfassen ein Gespräch mit dem Recruiter, ein
        Gespräch mit der Führungskraft, eine fachliche Aufgabe und eine letzte
        Runde mit künftigen Teamkollegen. Die genauen Schritte teilen wir dir
        vorab mit.
      </>
    ),
  },
  {
    question: "Deine Sicherheit ist uns wichtig",
    answer: (
      <>
        Während des Bewerbungsprozesses verlangen wir niemals Zahlungen,
        Bankdaten oder sensible Dokumente. Offizielle E-Mails kommen
        ausschließlich von unserer verifizierten Unternehmensdomain.
      </>
    ),
  },
  {
    question: "Datenschutzerklärungen",
    answer: (
      <>
        Deine Bewerbungsdaten werden nur für Zwecke der Personalgewinnung
        verwendet und gemäß unserer Datenschutzhinweise für Bewerber behandelt.
        Du kannst jederzeit Auskunft oder Löschung beantragen.
      </>
    ),
  },
  {
    question: "Barrierefreiheit und Anpassungen im Bewerbungsgespräch",
    answer: (
      <>
        Wenn du in einer Phase Anpassungen benötigst, sag deinem Recruiter
        Bescheid. Wir passen den Prozess gern an, damit du deine beste Arbeit
        zeigen kannst.
      </>
    ),
  },
];

const FAQ_ITEMS_DE: AccordionItem[] = [
  {
    question: "Ist Nexxupp vollständig remote?",
    answer: (
      <>
        Ja. Nexxupp ist ein Remote-First-Unternehmen, daher sind die meisten
        Stellen für die Arbeit aus der Ferne ausgelegt. Wir halten alle durch
        klare Kommunikation, gemeinsame Dokumentation und regelmäßige
        Online-Zusammenarbeit verbunden.
      </>
    ),
  },
  {
    question: "Kann ich aus einem anderen Land arbeiten?",
    answer: (
      <>
        Das hängt von der Stelle und deinem Wohnort ab. Wir stellen dort ein, wo
        wir Beschäftigung und Compliance unterstützen können; dein Recruiter
        kann die Einzelheiten für dein Land im Laufe des Prozesses bestätigen.
      </>
    ),
  },
  {
    question: "Sind die Arbeitszeiten flexibel?",
    answer: (
      <>
        Wir konzentrieren uns auf Ergebnisse statt auf starre Tagespläne. Die
        meisten Teams arbeiten flexibel und stimmen überlappende Zeiten für
        Meetings und Zusammenarbeit ab; die Erwartungen legt jedes Team und jede
        Rolle fest.
      </>
    ),
  },
  {
    question: "Stellt Nexxupp Entwicklungsausstattung zur Verfügung?",
    answer: (
      <>
        Ja. Wir stellen die Hardware, Software und Entwicklungstools bereit, die
        du für deine Rolle brauchst, damit du von überall aus effektiv arbeiten
        kannst.
      </>
    ),
  },
  {
    question: "Müssen Mitarbeiter an Präsenzmeetings teilnehmen?",
    answer: (
      <>
        Nein. Es gibt keine Pflicht, täglich ins Büro zu kommen. Wenn wir uns
        persönlich treffen, planen wir das im Voraus, damit alle auch remote
        teilnehmen können.
      </>
    ),
  },
  {
    question: "Wie arbeitet das Team remote zusammen?",
    answer: (
      <>
        Wir setzen auf schriftliche Kommunikation, gemeinsame Dokumente,
        Online-Meetings und regelmäßige Abstimmungen, um über Zeitzonen hinweg
        abgestimmt zu bleiben. Wissensaustausch und klare Verantwortlichkeiten
        halten alle verbunden.
      </>
    ),
  },
];

const BENEFITS_FR: Benefit[] = [
  {
    n: "01",
    title: "Travailler à distance",
    body: "Travaillez là où vous êtes le plus productif. Notre approche axée sur le télétravail vous offre de la flexibilité et garde tout le monde connecté grâce à la collaboration et à la communication.",
  },
  {
    n: "02",
    title: "Des responsabilités significatives",
    body: "Prenez en charge de vrais projets, partagez vos idées et prenez des décisions techniques importantes. Nous valorisons l’initiative et faisons confiance aux personnes pour mener leur travail de manière autonome.",
  },
  {
    n: "03",
    title: "Un apprentissage continu",
    body: "Découvrez de nouvelles technologies, développez votre expertise et relevez des défis qui feront progresser vos compétences.",
  },
];

const HIRING_ITEMS_FR: AccordionItem[] = [
  {
    question: "L’assistance de l’IA pour les candidats",
    answer: (
      <>
        Nous accueillons favorablement les candidats qui utilisent des outils
        d’IA pour se préparer. Lors des entretiens en direct, nous vous
        demandons de résoudre l’exercice vous-même, sauf indication contraire
        de l’intervieweur, afin de voir comment vous réfléchissez.
      </>
    ),
  },
  {
    question: "Qui nous recherchons",
    answer: (
      <>
        Des personnes curieuses, bienveillantes et compétentes, attachées à
        leur métier, capables de communiquer clairement et de résoudre des
        problèmes complexes avec autonomie. Votre parcours n’a pas besoin
        d’être traditionnel.
      </>
    ),
  },
  {
    question: "Le processus d’entretien",
    answer: (
      <>
        La plupart des processus comprennent un entretien avec le recruteur, un
        échange avec le responsable du recrutement, un exercice pratique et une
        dernière étape avec de futurs collègues. Nous vous communiquerons les
        étapes exactes dès le début.
      </>
    ),
  },
  {
    question: "Votre sécurité compte pour nous",
    answer: (
      <>
        Tout au long du processus de candidature, nous ne demandons jamais de
        paiements, de coordonnées bancaires ni de documents sensibles. Les
        e-mails officiels proviennent uniquement de notre domaine d’entreprise
        vérifié.
      </>
    ),
  },
  {
    question: "Politiques de confidentialité",
    answer: (
      <>
        Vos données de candidature sont utilisées uniquement à des fins de
        recrutement et traitées conformément à notre avis de confidentialité
        pour les candidats. Vous pouvez demander l’accès ou la suppression de
        vos données à tout moment.
      </>
    ),
  },
  {
    question: "Accessibilité et aménagements lors des entretiens",
    answer: (
      <>
        Si vous avez besoin d’aménagements à une étape du processus, faites-le
        savoir à votre recruteur. Nous adaptons volontiers le processus pour
        vous permettre de montrer votre meilleur travail.
      </>
    ),
  },
];

const FAQ_ITEMS_FR: AccordionItem[] = [
  {
    question: "Nexxupp est-elle entièrement à distance ?",
    answer: (
      <>
        Oui. Nexxupp est une entreprise qui privilégie le télétravail ; la
        plupart des postes sont donc conçus pour être exercés à distance. Nous
        gardons tout le monde connecté grâce à une communication claire, une
        documentation partagée et une collaboration régulière en ligne.
      </>
    ),
  },
  {
    question: "Puis-je travailler depuis un autre pays ?",
    answer: (
      <>
        Cela dépend du poste et de votre lieu de résidence. Nous recrutons là
        où nous pouvons assurer le soutien à l’emploi et la conformité ; votre
        recruteur pourra confirmer les détails pour votre pays au cours du
        processus.
      </>
    ),
  },
  {
    question: "Les horaires de travail sont-ils flexibles ?",
    answer: (
      <>
        Nous nous concentrons sur les résultats plutôt que sur des plannings
        rigides. La plupart des équipes travaillent de manière flexible et
        coordonnent des plages communes pour les réunions et la collaboration ;
        chaque équipe et chaque poste définit les attentes.
      </>
    ),
  },
  {
    question: "Nexxupp fournit-elle du matériel de développement ?",
    answer: (
      <>
        Oui. Nous fournissons le matériel, les logiciels et les outils de
        développement nécessaires à votre poste afin que vous puissiez
        travailler efficacement où que vous soyez.
      </>
    ),
  },
  {
    question: "Les collaborateurs doivent-ils participer à des réunions en présentiel ?",
    answer: (
      <>
        Non. Il n’y a aucune obligation de se rendre au bureau tous les jours.
        Lorsque nous nous rencontrons en personne, nous planifions à l’avance
        afin que tout le monde puisse aussi participer à distance.
      </>
    ),
  },
  {
    question: "Comment l’équipe collabore-t-elle à distance ?",
    answer: (
      <>
        Nous privilégions la communication écrite, les documents partagés, les
        réunions en ligne et des points réguliers pour rester alignés à travers
        les fuseaux horaires. Le partage des connaissances et des
        responsabilités claires maintiennent tout le monde connecté.
      </>
    ),
  },
];

const BENEFITS_ES: Benefit[] = [
  {
    n: "01",
    title: "Trabajo remoto",
    body: "Trabaja donde seas más productivo. Nuestro enfoque centrado en el trabajo remoto te ofrece flexibilidad y mantiene a todos conectados mediante la colaboración y la comunicación.",
  },
  {
    n: "02",
    title: "Responsabilidad real",
    body: "Lidera proyectos reales, comparte tus ideas y toma decisiones técnicas importantes. Valoramos la iniciativa y confiamos en que las personas dirijan su trabajo de forma autónoma.",
  },
  {
    n: "03",
    title: "Aprendizaje continuo",
    body: "Explora nuevas tecnologías, desarrolla tu experiencia y asume retos que harán crecer tus habilidades.",
  },
];

const HIRING_ITEMS_ES: AccordionItem[] = [
  {
    question: "Asistencia de IA para candidatos",
    answer: (
      <>
        Damos la bienvenida a los candidatos que utilizan herramientas de IA
        para prepararse. En las entrevistas en directo, te pedimos que resuelvas
        el ejercicio tú mismo, salvo que el entrevistador indique lo contrario,
        para que podamos ver cómo piensas.
      </>
    ),
  },
  {
    question: "A quién buscamos",
    answer: (
      <>
        Personas curiosas, atentas y capaces, comprometidas con su oficio, que
        se comuniquen con claridad y resuelvan problemas complejos con
        autonomía. Tu trayectoria no tiene por qué ser tradicional.
      </>
    ),
  },
  {
    question: "El proceso de entrevista",
    answer: (
      <>
        La mayoría de los procesos incluyen una entrevista con el reclutador,
        una conversación con el responsable de contratación, un ejercicio
        práctico y una última etapa con futuros compañeros. Te comunicaremos
        los pasos exactos desde el principio.
      </>
    ),
  },
  {
    question: "Tu seguridad nos importa",
    answer: (
      <>
        Durante todo el proceso de candidatura, nunca solicitamos pagos, datos
        bancarios ni documentos sensibles. Los correos oficiales proceden
        únicamente de nuestro dominio corporativo verificado.
      </>
    ),
  },
  {
    question: "Políticas de privacidad",
    answer: (
      <>
        Tus datos de candidatura se utilizan únicamente para fines de selección
        y se tratan de acuerdo con nuestro aviso de privacidad para candidatos.
        Puedes solicitar el acceso o la eliminación de tus datos en cualquier
        momento.
      </>
    ),
  },
  {
    question: "Accesibilidad y ajustes en las entrevistas",
    answer: (
      <>
        Si necesitas ajustes en cualquier etapa del proceso, comunícalo a tu
        reclutador. Adaptamos gustosamente el proceso para que puedas mostrar
        tu mejor trabajo.
      </>
    ),
  },
];

const FAQ_ITEMS_ES: AccordionItem[] = [
  {
    question: "¿Nexxupp es totalmente remota?",
    answer: (
      <>
        Sí. Nexxupp es una empresa que prioriza el trabajo remoto, por lo que la
        mayoría de los puestos están diseñados para desempeñarse en remoto.
        Mantenemos a todos conectados mediante una comunicación clara,
        documentación compartida y colaboración periódica en línea.
      </>
    ),
  },
  {
    question: "¿Puedo trabajar desde otro país?",
    answer: (
      <>
        Depende del puesto y de dónde vivas. Contratamos donde podemos prestar
        apoyo laboral y cumplimiento normativo; tu reclutador podrá confirmar
        los detalles para tu país durante el proceso.
      </>
    ),
  },
  {
    question: "¿Los horarios de trabajo son flexibles?",
    answer: (
      <>
        Nos centramos en los resultados más que en horarios rígidos. La mayoría
        de los equipos trabajan de forma flexible y coordinan franjas comunes
        para reuniones y colaboración; cada equipo y puesto define las
        expectativas.
      </>
    ),
  },
  {
    question: "¿Nexxupp proporciona equipo de desarrollo?",
    answer: (
      <>
        Sí. Proporcionamos el hardware, el software y las herramientas de
        desarrollo que necesitas para tu puesto, para que puedas trabajar con
        eficacia estés donde estés.
      </>
    ),
  },
  {
    question: "¿Los empleados tienen que asistir a reuniones presenciales?",
    answer: (
      <>
        No. No hay obligación de acudir a la oficina todos los días. Cuando nos
        reunimos en persona, planificamos con antelación para que todos puedan
        participar también en remoto.
      </>
    ),
  },
  {
    question: "¿Cómo colabora el equipo en remoto?",
    answer: (
      <>
        Priorizamos la comunicación escrita, los documentos compartidos, las
        reuniones en línea y los puntos periódicos para mantenernos alineados
        entre husos horarios. Compartir conocimiento y tener responsabilidades
        claras mantiene a todos conectados.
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
  const isKo = locale === "ko";
  const isHi = locale === "hi";
  const isPt = locale === "pt-BR";
  const isDe = locale === "de";
  const isFr = locale === "fr";
  const isEs = locale === "es";
  const reduce = useReducedMotion();
  const fade = fadeProps(reduce);
  const benefits = isJa
    ? BENEFITS_JA
    : isZh
      ? BENEFITS_ZH
      : isKo
        ? BENEFITS_KO
        : isHi
          ? BENEFITS_HI
          : isPt
            ? BENEFITS_PT
            : isDe
              ? BENEFITS_DE
              : isFr
                ? BENEFITS_FR
                : isEs
                  ? BENEFITS_ES
                  : BENEFITS;
  const hiringItems = isJa
    ? HIRING_ITEMS_JA
    : isZh
      ? HIRING_ITEMS_ZH
      : isKo
        ? HIRING_ITEMS_KO
        : isHi
          ? HIRING_ITEMS_HI
          : isPt
            ? HIRING_ITEMS_PT
            : isDe
              ? HIRING_ITEMS_DE
              : isFr
                ? HIRING_ITEMS_FR
                : isEs
                  ? HIRING_ITEMS_ES
                  : HIRING_ITEMS;
  const faqItems = isJa
    ? FAQ_ITEMS_JA
    : isZh
      ? FAQ_ITEMS_ZH
      : isKo
        ? FAQ_ITEMS_KO
        : isHi
          ? FAQ_ITEMS_HI
          : isPt
            ? FAQ_ITEMS_PT
            : isDe
              ? FAQ_ITEMS_DE
              : isFr
                ? FAQ_ITEMS_FR
                : isEs
                  ? FAQ_ITEMS_ES
                  : FAQ_ITEMS;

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
                : isKo
                  ? "우리가 지원하는 것"
                  : isHi
                    ? "हम आपकी कैसे मदद करते हैं"
                    : isPt
                      ? "Como apoiamos você"
                      : isDe
                        ? "Wie wir dich unterstützen"
                        : isFr
                          ? "Comment nous vous accompagnons"
                          : isEs
                            ? "Cómo te apoyamos"
                            : "How we support you"}
          </motion.h2>
          <motion.p className={styles.copy} {...fade}>
            {isJa
              ? "優れた仕事は地理的な制約に縛られません。最高のパフォーマンスを発揮するために必要な柔軟性、リソース、機会を提供することを大切にしています。"
              : isZh
                ? "出色的工作不应受地域限制。我们相信要为人们提供所需的灵活性、资源和机会，让他们发挥最佳水平。"
                : isKo
                  ? "훌륭한 일은 지리적 제약에 묶여서는 안 됩니다. 사람들이 최고의 성과를 낼 수 있도록 필요한 유연성, 리소스, 기회를 제공한다고 믿습니다."
                  : isHi
                    ? "बेहतरीन काम को भूगोल की सीमाओं में नहीं बाँधा जाना चाहिए। हमारा मानना है कि लोगों को अपना सर्वश्रेष्ठ काम करने के लिए ज़रूरी लचीलापन, संसाधन और अवसर मिलने चाहिए।"
                    : isPt
                      ? "Excelente trabalho não deveria ser limitado pela geografia. Acreditamos em oferecer às pessoas a flexibilidade, os recursos e as oportunidades de que precisam para fazer seu melhor trabalho."
                      : isDe
                        ? "Großartige Arbeit sollte nicht durch Geografie eingeschränkt werden. Wir geben Menschen die Flexibilität, Ressourcen und Chancen, die sie für ihre beste Arbeit brauchen."
                        : isFr
                          ? "Un excellent travail ne devrait pas être limité par la géographie. Nous croyons qu’il faut offrir aux personnes la flexibilité, les ressources et les opportunités nécessaires pour donner le meilleur d’elles-mêmes."
                          : isEs
                            ? "El gran trabajo no debería estar limitado por la geografía. Creemos en dar a las personas la flexibilidad, los recursos y las oportunidades que necesitan para hacer su mejor trabajo."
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
          isJa
            ? "採用プロセス"
            : isZh
              ? "招聘流程"
              : isKo
                ? "채용 방식"
                : isHi
                  ? "हम भर्ती कैसे करते हैं"
                  : isPt
                    ? "Como contratamos"
                    : isDe
                      ? "So stellen wir ein"
                      : isFr
                        ? "Notre processus de recrutement"
                        : isEs
                          ? "Cómo contratamos"
                          : "How we hire"
        }
        intro={
          isJa
            ? "私たちの面接プロセスは、多様な専門性を持つ思慮深い人材を見極めるために設計されています。以下がその内容です。"
            : isZh
              ? "我们的面试流程旨在发掘拥有多元专业能力且有思考力的人才。以下是你可以期待的内容。"
              : isKo
                ? "우리의 면접 과정은 다양한 전문성을 갖춘 사려 깊은 인재를 발굴하기 위해 설계되었습니다. 아래에서 진행 방식을 확인하세요."
                : isHi
                  ? "हमारी इंटरव्यू प्रक्रिया विविध विशेषज्ञता वाले विचारशील लोगों को पहचानने के लिए बनाई गई है। आगे आप क्या अपेक्षा कर सकते हैं, यह देखें।"
                  : isPt
                    ? "Nosso processo de entrevista foi criado para conhecer pessoas atenciosas com experiências diversas. Veja o que esperar."
                    : isDe
                      ? "Unser Interviewprozess ist darauf ausgelegt, aufmerksame Menschen mit unterschiedlicher Expertise kennenzulernen. Das erwartet dich."
                      : isFr
                        ? "Notre processus d’entretien est conçu pour rencontrer des personnes réfléchies aux expertises variées. Voici à quoi vous attendre."
                        : isEs
                          ? "Nuestro proceso de entrevistas está diseñado para conocer a personas reflexivas con experiencia diversa. Esto es lo que puedes esperar."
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
          ) : isKo ? (
            "자주 묻는 질문"
          ) : isHi ? (
            "अक्सर पूछे जाने वाले सवाल"
          ) : isPt ? (
            "Perguntas frequentes"
          ) : isDe ? (
            "Häufige Fragen"
          ) : isFr ? (
            "Questions fréquentes"
          ) : isEs ? (
            "Preguntas frecuentes"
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
