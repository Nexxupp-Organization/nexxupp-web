"use client";

import { useState, type ReactNode } from "react";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import { useLocale } from "@/features/i18n/useLocale";
import { motion } from "framer-motion";
import Hero from "@/components/Hero/Hero";
import ModeSelector from "@/components/ModeSelector/ModeSelector";
import { SyntaxHighlighter, vscDarkPlus } from "@/components/CodeBlock/prism";
import styles from "./ApiHero.module.css";

const MODES = ["Cortex", "Luna"];

const COPY: {
  headline: ReactNode;
  headlineJa: ReactNode;
  headlineZh: ReactNode;
  headlineKo: ReactNode;
  headlineHi: ReactNode;
  headlinePt: ReactNode;
  headlineDe: ReactNode;
  headlineFr: ReactNode;
  headlineEs: ReactNode;
  subtitle: string;
  subtitleJa: string;
  subtitleZh: string;
  subtitleKo: string;
  subtitleHi: string;
  subtitlePt: string;
  subtitleDe: string;
  subtitleFr: string;
  subtitleEs: string;
}[] = [
  {
    headline: (
      <span key="cortex-headline">
        Build with <LocalizedLink href="/cortex">Cortex</LocalizedLink>, a persistent learning
        system
      </span>
    ),
    headlineJa: (
      <span key="cortex-headline-ja">
        永続学習システム
        <LocalizedLink href="/cortex">Cortex</LocalizedLink>
        で構築する
      </span>
    ),
    headlineZh: (
      <span key="cortex-headline-zh">
        使用持久学习系统
        <LocalizedLink href="/cortex">Cortex</LocalizedLink>
        构建
      </span>
    ),
    headlineKo: (
      <span key="cortex-headline-ko">
        영구 학습 시스템{" "}
        <LocalizedLink href="/cortex">Cortex</LocalizedLink>
        로 구축하기
      </span>
    ),
    headlineHi: (
      <span key="cortex-headline-hi">
        स्थायी लर्निंग सिस्टम{" "}
        <LocalizedLink href="/cortex">Cortex</LocalizedLink> के साथ बनाएँ
      </span>
    ),
    headlinePt: (
      <span key="cortex-headline-pt">
        Construa com o{" "}
        <LocalizedLink href="/cortex">Cortex</LocalizedLink>, um sistema de
        aprendizado persistente
      </span>
    ),
    headlineDe: (
      <span key="cortex-headline-de">
        Baue mit <LocalizedLink href="/cortex">Cortex</LocalizedLink>, einem
        persistenten Lernsystem
      </span>
    ),
    headlineFr: (
      <span key="cortex-headline-fr">
        Construisez avec <LocalizedLink href="/cortex">Cortex</LocalizedLink>,
        un système d’apprentissage persistant
      </span>
    ),
    headlineEs: (
      <span key="cortex-headline-es">
        Construye con <LocalizedLink href="/cortex">Cortex</LocalizedLink>, un
        sistema de aprendizaje persistente
      </span>
    ),
    subtitle:
      "Memory that learns as you work and retrieves exactly what you need, when you need it.",
    subtitleJa:
      "働くほどに学習する記憶が、必要なときに必要な情報を正確に引き出します。",
    subtitleZh:
      "随着工作不断学习的记忆，在需要时准确检索你需要的内容。",
    subtitleKo:
      "업무하면서 학습하는 기억이 필요한 순간에 필요한 내용을 정확히 찾아냅니다.",
    subtitleHi:
      "काम करते-करते सीखने वाली याददाश्त ज़रूरत पड़ने पर ठीक वही जानकारी निकालती है जो आपको चाहिए।",
    subtitlePt:
      "Uma memória que aprende enquanto você trabalha e recupera exatamente o que você precisa, quando precisa.",
    subtitleDe:
      "Ein Gedächtnis, das beim Arbeiten lernt und genau das abruft, was du brauchst, wenn du es brauchst.",
    subtitleFr:
      "Une mémoire qui apprend à mesure que vous travaillez et récupère exactement ce qu’il vous faut, quand vous en avez besoin.",
    subtitleEs:
      "Una memoria que aprende mientras trabajas y recupera exactamente lo que necesitas, cuando lo necesitas.",
  },
  {
    headline: <span key="luna-headline">Build with Luna</span>,
    headlineJa: <span key="luna-headline-ja">Lunaで構築する</span>,
    headlineZh: <span key="luna-headline-zh">使用 Luna 构建</span>,
    headlineKo: <span key="luna-headline-ko">Luna로 구축하기</span>,
    headlineHi: <span key="luna-headline-hi">Luna के साथ बनाएँ</span>,
    headlinePt: <span key="luna-headline-pt">Construa com o Luna</span>,
    headlineDe: <span key="luna-headline-de">Baue mit Luna</span>,
    headlineFr: <span key="luna-headline-fr">Construisez avec Luna</span>,
    headlineEs: <span key="luna-headline-es">Construye con Luna</span>,
    subtitle: "Luna is on the way.",
    subtitleJa: "Lunaは近日公開予定です。",
    subtitleZh: "Luna 即将推出。",
    subtitleKo: "Luna가 곧 출시됩니다.",
    subtitleHi: "Luna जल्द ही आ रहा है।",
    subtitlePt: "O Luna está a caminho.",
    subtitleDe: "Luna ist auf dem Weg.",
    subtitleFr: "Luna arrive bientôt.",
    subtitleEs: "Luna está en camino.",
  },
];

const SDKS = [
  {
    id: "typescript",
    lang: "typescript",
    name: "TypeScript",
    registry: "npm",
    file: "quickstart.ts",
    manager: "npm i",
    pkg: "@nexxupp/cortex-sdk",
    code: `import { Cortex } from "@nexxupp/cortex-sdk"

const cortex = new Cortex()

await cortex.messages.create({
  userId: "acme",
  message: "Maya prefers oat-milk lattes.",
})

const hits = await cortex.messages.search({
  userId: "acme",
  query: "What does Maya like?",
})

console.log(hits.snippets[0]?.text)`,
  },
  {
    id: "python",
    lang: "python",
    name: "Python",
    registry: "PyPI",
    file: "quickstart.py",
    manager: "pip install",
    pkg: "cortex-sdk",
    code: `from cortex_sdk import Cortex

client = Cortex()

client.messages.create(
    user_id="acme",
    message="Maya prefers oat-milk lattes.",
)

hits = client.messages.search(
    user_id="acme",
    query="What does Maya like?",
)

print(hits.snippets[0].text)`,
  },
  {
    id: "rust",
    lang: "rust",
    name: "Rust",
    registry: "crates.io",
    file: "main.rs",
    manager: "cargo add",
    pkg: "cortex-rust",
    code: `use cortex_rust::CortexClient;

#[tokio::main]
async fn main() -> Result<(), cortex_rust::CortexError> {
    let cortex = CortexClient::from_env()?;

    cortex.create_message("acme", "Maya prefers oat-milk lattes.").await?;
    let hits = cortex.search_messages("acme", "What does Maya like?").await?;

    println!("{:?}", hits.snippets.first().map(|s| &s.text));
    Ok(())
}`,
  },
  {
    id: "go",
    lang: "go",
    name: "Go",
    registry: "Go modules",
    file: "main.go",
    manager: "go get",
    pkg: "github.com/Nexxupp-Organization/cortex-sdks/go",
    code: `package main

import (
	"fmt"
	"log"

	"github.com/Nexxupp-Organization/cortex-sdks/go"
)

func main() {
	cortex, err := cortex.NewFromEnv()
	if err != nil {
		log.Fatal(err)
	}

	cortex.CreateMessage("acme", "Maya prefers oat-milk lattes.")
	hits, _ := cortex.SearchMessages("acme", "What does Maya like?")

	fmt.Println(hits.Snippets[0].Text)
}`,
  },
];

function CopyButton({ value, label }: { value: string; label: string }) {
  const { locale } = useLocale();
  const [copied, setCopied] = useState(false);
  const copiedText =
    locale === "ja"
      ? "コピーしました"
      : locale === "zh-CN"
        ? "已复制"
        : locale === "ko"
          ? "복사됨"
          : locale === "hi"
            ? "कॉपी हो गया"
            : locale === "pt-BR"
              ? "Copiado"
              : locale === "de"
                ? "Kopiert"
                : locale === "fr"
                  ? "Copié"
                  : locale === "es"
                    ? "Copiado"
                    : "Copied";
  const copyText =
    locale === "ja"
      ? "コピー"
      : locale === "zh-CN"
        ? "复制"
        : locale === "ko"
          ? "복사"
          : locale === "hi"
            ? "कॉपी करें"
            : locale === "pt-BR"
              ? "Copiar"
              : locale === "de"
                ? "Kopieren"
                : locale === "fr"
                  ? "Copier"
                  : locale === "es"
                    ? "Copiar"
                    : "Copy";

  return (
    <motion.button
      type="button"
      className={`${styles.copy} ${copied ? styles.copyCopied : ""}`}
      aria-label={copied ? copiedText : label}
      whileTap={{ scale: 0.95 }}
      onClick={async () => {
        try {
          await navigator.clipboard.writeText(value);
          setCopied(true);
          window.setTimeout(() => setCopied(false), 1400);
        } catch {
          // Clipboard access can be blocked; leave the label unchanged.
        }
      }}
    >
      <span aria-live="polite">{copied ? copiedText : copyText}</span>
    </motion.button>
  );
}

function SdkPanel() {
  const { locale } = useLocale();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
  const isKo = locale === "ko";
  const isHi = locale === "hi";
  const isPt = locale === "pt-BR";
  const isDe = locale === "de";
  const isFr = locale === "fr";
  const isEs = locale === "es";
  const [active, setActive] = useState(0);
  const sdk = SDKS[active];

  return (
    <div className={styles.panel}>
      <div className={styles.rail}>
        <div
          className={styles.railPill}
          role="tablist"
          aria-label={
            isJa
              ? "SDKの言語"
              : isZh
                ? "SDK 语言"
                : isKo
                  ? "SDK 언어"
                  : isHi
                    ? "SDK भाषा"
                    : isPt
                      ? "Idioma do SDK"
                      : isDe
                        ? "SDK-Sprache"
                        : isFr
                          ? "Langue du SDK"
                          : isEs
                            ? "Idioma del SDK"
                            : "SDK language"
          }
          aria-orientation="vertical"
        >
          {SDKS.map((item, i) => (
            <motion.button
              key={item.id}
              type="button"
              role="tab"
              className={styles.railItem}
              aria-selected={i === active}
              aria-controls="sdk-example"
              onClick={() => setActive(i)}
              animate={{ color: i === active ? "#fff" : "#b5b5b5" }}
              transition={{ duration: 0.15 }}
            >
              {i === active && (
                <motion.span
                  className={styles.railDisc}
                  layoutId="sdk-rail-disc"
                  transition={{ type: "spring", stiffness: 400, damping: 40 }}
                />
              )}
              <span className={styles.railName}>{item.name}</span>
              <span className={styles.railMeta}>{item.registry}</span>
            </motion.button>
          ))}
        </div>
      </div>

      <div className={styles.stage} id="sdk-example" role="tabpanel">
        <div className={styles.install}>
          <div className={styles.codeHead}>
            <span className={styles.headerLabel}>
              {isJa
                ? "ターミナル"
                : isZh
                  ? "终端"
                  : isKo
                    ? "터미널"
                    : isHi
                      ? "टर्मिनल"
                      : isPt
                        ? "Terminal"
                        : isDe
                          ? "Terminal"
                          : isFr
                            ? "Terminal"
                            : "Terminal"}
            </span>
            <CopyButton
              value={`${sdk.manager} ${sdk.pkg}`}
              label={
                isJa
                  ? "インストールコマンドをコピー"
                  : isZh
                    ? "复制安装命令"
                    : isKo
                      ? "설치 명령어 복사"
                      : isHi
                        ? "इंस्टॉल कमांड कॉपी करें"
                        : isPt
                          ? "Copiar comando de instalação"
                          : isDe
                            ? "Installationsbefehl kopieren"
                            : isFr
                              ? "Copier la commande d’installation"
                              : isEs
                                ? "Copiar comando de instalación"
                                : "Copy install command"
              }
            />
          </div>
          <div className={styles.installBody}>
            <span className={styles.prompt} aria-hidden="true">
              1
            </span>
            <code className={styles.installCode}>
              <span className={styles.installRunner}>{sdk.manager}</span>{" "}
              <span className={styles.installPkg}>{sdk.pkg}</span>
            </code>
          </div>
        </div>

        <div className={styles.codeBox}>
          <div className={styles.codeHead}>
            <span className={styles.headerLabel}>{sdk.file}</span>
            <CopyButton
              value={sdk.code}
              label={
                isJa
                  ? "サンプルコードをコピー"
                  : isZh
                    ? "复制示例代码"
                    : isKo
                      ? "예제 코드 복사"
                      : isHi
                        ? "उदाहरण कोड कॉपी करें"
                        : isPt
                          ? "Copiar código de exemplo"
                          : isDe
                            ? "Beispielcode kopieren"
                            : isFr
                              ? "Copier le code d’exemple"
                              : isEs
                                ? "Copiar código de ejemplo"
                                : "Copy example code"
              }
            />
          </div>
          <div className={styles.code}>
            <SyntaxHighlighter
              language={sdk.lang}
              style={vscDarkPlus}
              showLineNumbers
              lineNumberStyle={{
                color: "#b0b0b0",
                minWidth: "2ch",
                paddingRight: "17px",
                userSelect: "none",
              }}
              customStyle={{
                margin: 0,
                padding: "16px",
                background: "transparent",
                border: 0,
                borderRadius: 0,
                minWidth: "max-content",
                fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace",
                fontSize: 13,
                lineHeight: 1.6,
                tabSize: 2,
              }}
              codeTagProps={{
                style: { background: "transparent", fontFamily: "inherit" },
              }}
            >
              {sdk.code}
            </SyntaxHighlighter>
          </div>
        </div>
      </div>
    </div>
  );
}

export default function ApiHero() {
  const { locale } = useLocale();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
  const isKo = locale === "ko";
  const isHi = locale === "hi";
  const isPt = locale === "pt-BR";
  const isDe = locale === "de";
  const isFr = locale === "fr";
  const isEs = locale === "es";
  const [active, setActive] = useState(0);
  const copy = COPY[active];

  return (
    <>
      <Hero
        aboveHeader={
          <ModeSelector modes={MODES} value={active} onChange={setActive} />
        }
        titleLines={[
          isJa
            ? copy.headlineJa
            : isZh
              ? copy.headlineZh
              : isKo
                ? copy.headlineKo
                : isHi
                  ? copy.headlineHi
                  : isPt
                    ? copy.headlinePt
                    : isDe
                      ? copy.headlineDe
                      : isFr
                        ? copy.headlineFr
                        : isEs
                          ? copy.headlineEs
                          : copy.headline,
        ]}
        subtitle={
          isJa
            ? copy.subtitleJa
            : isZh
              ? copy.subtitleZh
              : isKo
                ? copy.subtitleKo
                : isHi
                  ? copy.subtitleHi
                  : isPt
                    ? copy.subtitlePt
                    : isDe
                      ? copy.subtitleDe
                      : isFr
                        ? copy.subtitleFr
                        : isEs
                          ? copy.subtitleEs
                          : copy.subtitle
        }
        media={active === 0 ? <SdkPanel /> : <LunaPanel />}
        panelAuto={active === 0}
      />
    </>
  );
}

function LunaPanel() {
  const { locale } = useLocale();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
  const isKo = locale === "ko";
  const isHi = locale === "hi";
  const isPt = locale === "pt-BR";
  const isDe = locale === "de";
  const isFr = locale === "fr";
  const isEs = locale === "es";
  return (
    <div className={styles.luna}>
      <p className={styles.lunaTitle}>
        {isJa
          ? "LunaのSDKは近日公開予定です。"
          : isZh
            ? "Luna SDK 即将推出。"
            : isKo
              ? "Luna SDK가 곧 출시됩니다."
              : isHi
                ? "Luna SDKs जल्द ही आ रहे हैं।"
                : isPt
                  ? "Os SDKs do Luna estão a caminho."
                  : isDe
                    ? "Die Luna-SDKs sind in Arbeit."
                    : isFr
                      ? "Les SDK Luna arrivent bientôt."
                      : isEs
                        ? "Los SDK de Luna están en camino."
                        : "Luna SDKs are on the way."}
      </p>
      <p className={styles.lunaBody}>
        {isJa
          ? "Cortexは現在4つの言語で利用可能です。"
          : isZh
            ? "Cortex 目前已支持四种语言。"
            : isKo
              ? "Cortex는 현재 네 가지 언어를 지원합니다."
              : isHi
                ? "Cortex अभी चार भाषाओं में उपलब्ध है।"
                : isPt
                  ? "O Cortex está disponível hoje em quatro linguagens."
                  : isDe
                    ? "Cortex ist heute in vier Sprachen verfügbar."
                    : isFr
                      ? "Cortex est disponible aujourd’hui en quatre langues."
                      : isEs
                        ? "Cortex está disponible hoy en cuatro idiomas."
                        : "Cortex is available today in four languages."}
      </p>
    </div>
  );
}
