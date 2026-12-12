"use client";

import Faq, { type FaqItem } from "@/components/Faq/Faq";

const ITEMS: FaqItem[] = [
  {
    question: "How do I get an API key for Cortex?",
    answer: (
      <>
        Sign in to the Console and open the Developer section of your profile,
        then create a Cortex API key. Send it as a bearer token in the{" "}
        <code>Authorization</code> header to{" "}
        <code>api.cortex.nexxupp.com</code>. Creating a new key leaves older keys
        valid, so rotate keys deliberately.
      </>
    ),
  },
  {
    question: "Is Cortex free to use through the API?",
    answer: (
      <>
        Verified accounts start with 15 free credits — enough to try ingestion,
        retrieval, and a few turns. After that, the API is prepaid from your
        credit wallet.
      </>
    ),
  },
  {
    question: "How much does Cortex cost through the API?",
    answer: (
      <>
        Credits are prepaid: 250 for $2.99 or 1,000 for $9.99. Pro activation is
        a one-time $0.99 fee and includes 49 credits, and top-ups require a paid
        plan. Messages, retrieval, context, and events are included — only turns
        consume credits, and failed turns are refunded.
      </>
    ),
  },
  {
    question: "Can I use the OpenAI or Anthropic SDK with Cortex?",
    answer: (
      <>
        No. Cortex has its own memory-first API, so it isn&apos;t a drop-in
        replacement for the OpenAI or Anthropic SDKs. Official SDKs cover
        TypeScript, Python, Rust, and Go, and any other language can call the
        REST endpoints directly.
      </>
    ),
  },
  {
    question: "Which models are available in the API?",
    answer: (
      <>
        There&apos;s no model parameter. Cortex selects and routes the model for
        each turn server-side — extraction, retrieval, and the reply — so your
        code never pins a model name or context window.
      </>
    ),
  },
  {
    question: "Where is the API documentation for Cortex?",
    answer: (
      <>
        The live reference is at{" "}
        <a
          href="https://api.cortex.nexxupp.com/docs"
          target="_blank"
          rel="noreferrer"
        >
          api.cortex.nexxupp.com/docs
        </a>
        , and the public console is at{" "}
        <a
          href="https://api.cortex.nexxupp.com/console"
          target="_blank"
          rel="noreferrer"
        >
          api.cortex.nexxupp.com/console
        </a>
        . The quickstarts on this page run in all four SDKs.
      </>
    ),
  },
  {
    question: "Can I use Cortex through my cloud provider?",
    answer: (
      <>
        Not today. Cortex is called directly over HTTPS at{" "}
        <code>api.cortex.nexxupp.com</code> with an API key — it isn&apos;t sold
        through cloud marketplaces.
      </>
    ),
  },
  {
    question: "Is there an enterprise API for Cortex?",
    answer: (
      <>
        Yes. Team and Business plans add 5 or 25 seats, 800 or 4,000 monthly
        credits, and 100 GB or 500 GB of storage on top of Pro&apos;s 20 GB.
      </>
    ),
  },
  {
    question:
      "Can I use Cortex to generate videos, ads, logos, or voiceovers?",
    answer: (
      <>
        No. Cortex is the memory and retrieval layer — it doesn&apos;t generate
        video, images, logos, or voiceovers. Pair it with a generation model so
        whatever it produces is grounded in stored context.
      </>
    ),
  },
];

export default function FaqSection() {
  return <Faq items={ITEMS} />;
}
