import Faq, { type FaqItem } from "@/components/Faq/Faq";

// Answers stay at the guarantee level: no storage, model, or process details.
const ITEMS: FaqItem[] = [
  {
    question: "How is Companion different from a chatbot with chat history?",
    answer: (
      <>
        Chat history gives you a log to scroll through. Companion works from
        what it learned across those conversations — your preferences,
        decisions, and open threads — so context is applied, not just stored.
      </>
    ),
  },
  {
    question: "Do you train on my conversations?",
    answer: (
      <>
        Not without your approval. What you tell it stays with your account, and
        anything that would leave it is shown to you first.
      </>
    ),
  },
  {
    question: "What happens when it gets something wrong?",
    answer: (
      <>
        Tell it. The correction is kept and applied next time, so the same
        mistake doesn’t come back and you don’t explain it twice.
      </>
    ),
  },
  {
    question: "Can it change how it behaves on its own?",
    answer: (
      <>
        No. Every change to its behavior is proposed first and takes effect only
        after you approve it. Nothing runs unattended behind your back.
      </>
    ),
  },
  {
    question: "What does Companion cost?",
    answer: (
      <>
        A flat subscription — no per-message metering and no per-question
        billing. You get one assistant that keeps getting better for as long as
        you use it.
      </>
    ),
  },
];

/** Companion-specific FAQ, rendered with the shared accordion. */
export default function CompanionFaq() {
  return <Faq items={ITEMS} title="Questions about Companion" />;
}
