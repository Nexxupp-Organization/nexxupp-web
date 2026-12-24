import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import { getServerLocale } from "@/features/i18n/server";
import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
import Footer from "@/components/Footer/Footer";
import styles from "./page.module.css";

const CONTACT_HERO_IMAGE =
  "https://res.cloudinary.com/dzulab559/image/upload/v1798118731/Forest_Canopy_Glow_cndnv4.png";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Contact \\ Nexxupp" },
    { title: "お問い合わせ \\ Nexxupp" },
    { title: "联系我们 \\ Nexxupp" },
    { title: "문의하기 \\ Nexxupp" },
    { title: "संपर्क करें \\ Nexxupp" },
    { title: "Contato \\ Nexxupp" },
    { title: "Kontakt \\ Nexxupp" },
    { title: "Contact \\ Nexxupp" },
    { title: "Contacto \\ Nexxupp" }
  );
}

export default async function ContactPage() {
  const locale = await getServerLocale();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
  const isKo = locale === "ko";
  const isHi = locale === "hi";
  const isPt = locale === "pt-BR";
  const isDe = locale === "de";
  const isFr = locale === "fr";
  const isEs = locale === "es";

  return (
    <main>
      <Hero
        fillViewport
        titleLines={
          isJa
            ? ["AIの未来について", <br key="break" />, "話しましょう。"]
            : isZh
              ? ["来聊聊真正重要的", <br key="break" />, "AI。"]
              : isKo
                ? ["중요한 AI에 대해", <br key="break" />, "이야기해요."]
                : isHi
                  ? ["सार्थक AI के बारे में", <br key="break" />, "बात करें।"]
                  : isPt
                    ? ["Vamos falar sobre", <br key="break" />, "IA que faz a diferença."]
                    : isDe
                      ? ["Sprechen wir über", <br key="break" />, "KI, die zählt."]
                      : isFr
                        ? ["Parlons d’une IA", <br key="break" />, "qui compte."]
                        : isEs
                          ? ["Hablemos de IA", <br key="break" />, "que importa."]
                          : ["Let’s Talk About", <br key="break" />, "AI That Matters."]
        }
        subtitle={
          isJa
            ? "Nexxuppでは、信頼できるAIを構築しています。最高のアイデアは会話から生まれると私たちは考えています。技術についてのご質問、パートナーシップのご相談、あるいは私たちがつくっているものについてもっと知りたい方も、ぜひお気軽にご連絡ください。"
            : isZh
              ? "在 Nexxupp，我们正在打造可靠的 AI，也深知最好的想法始于一次交流。无论你对我们的技术有疑问、想探讨合作，还是只是想了解更多我们正在构建的东西，我们都期待收到你的消息。"
              : isKo
                ? "Nexxupp는 신뢰할 수 있는 AI를 만들고 있으며, 최고의 아이디어는 대화에서 시작된다고 믿습니다. 기술에 대한 질문, 파트너십 논의, 또는 우리가 만들고 있는 것에 대해 더 알고 싶으시다면 언제든 연락 주세요."
                : isHi
                  ? "Nexxupp में हम भरोसेमंद AI बना रहे हैं — और हम जानते हैं कि सबसे बेहतरीन विचार एक बातचीत से शुरू होते हैं। चाहे आपकी हमारी तकनीक के बारे में कोई सवाल हो, आप साझेदारी पर चर्चा करना चाहते हों, या हम जो बना रहे हैं उसके बारे में और जानना चाहते हों, हम आपसे सुनने के लिए उत्सुक हैं।"
                  : isPt
                    ? "Na Nexxupp, estamos construindo uma IA confiável — e sabemos que as melhores ideias começam com uma conversa. Seja uma dúvida sobre nossa tecnologia, o desejo de explorar uma parceria ou simplesmente saber mais sobre o que estamos construindo, adoraríamos ouvir você."
                    : isDe
                      ? "Bei Nexxupp bauen wir verlässliche KI — und wir wissen, dass die besten Ideen mit einem Gespräch beginnen. Ob du eine Frage zu unserer Technologie hast, eine Partnerschaft erkunden möchtest oder mehr darüber erfahren willst, was wir gerade bauen: Wir freuen uns auf deine Nachricht."
                      : isFr
                        ? "Chez Nexxupp, nous construisons une IA fiable — et nous savons que les meilleures idées naissent d’une conversation. Que vous ayez une question sur notre technologie, souhaitiez explorer un partenariat ou simplement en savoir plus sur ce que nous construisons, nous serions ravis de vous entendre."
                        : isEs
                          ? "En Nexxupp estamos construyendo una IA fiable, y sabemos que las mejores ideas nacen de una conversación. Tanto si tienes una pregunta sobre nuestra tecnología, quieres explorar una colaboración o simplemente saber más sobre lo que estamos construyendo, nos encantará escucharte."
                          : "At Nexxupp, we’re building dependable AI — and we know the best ideas start with a conversation. Whether you have a question about our technology, want to explore a partnership, or simply want to learn more about what we’re building, we’d love to hear from you."
        }
        media={
          <HeroImage
            src={CONTACT_HERO_IMAGE}
            overlay={
              <span className={styles.overlayContent}>
                <span>
                  {isJa
                    ? "お気軽にご連絡ください。"
                    : isZh
                      ? "期待收到你的消息。"
                      : isKo
                        ? "여러분의 이야기를 듣고 싶습니다."
                        : isHi
                          ? "आपसे सुनकर हमें खुशी होगी।"
                          : isPt
                            ? "Vamos adorar ouvir você."
                            : isDe
                              ? "Wir freuen uns, von dir zu hören."
                              : isFr
                                ? "Nous serions ravis d’échanger avec vous."
                                : isEs
                                  ? "Nos encantará saber de ti."
                                  : "We’d love to hear from you."}
                </span>
                <a className={styles.contactBtn} href="#site-footer">
                  {isJa
                    ? "お問い合わせ"
                    : isZh
                      ? "联系我们"
                      : isKo
                        ? "연락하기"
                        : isHi
                          ? "संपर्क करें"
                          : isPt
                            ? "Fale conosco"
                            : isDe
                              ? "Kontakt aufnehmen"
                              : isFr
                                ? "Contactez-nous"
                                : isEs
                                  ? "Hablemos"
                                  : "Get in touch"}
                  <svg
                    viewBox="0 0 16 16"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.5"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    aria-hidden="true"
                  >
                    <path d="M3 8h10M9 4l4 4-4 4" />
                  </svg>
                </a>
              </span>
            }
            scrim={false}
          />
        }
      />
      <Footer />
    </main>
  );
}
