import type { LocaleCode } from "@/features/i18n/locales";

export interface ContactFormCopy {
  title: string;
  intro: string;
  nameLabel: string;
  namePlaceholder: string;
  emailLabel: string;
  emailPlaceholder: string;
  subjectLabel: string;
  subjectPlaceholder: string;
  messageLabel: string;
  messagePlaceholder: string;
  submit: string;
  submitting: string;
  success: string;
  error: string;
  next: string;
  back: string;
  required: string;
  invalidEmail: string;
  sendAnother: string;
  close: string;
}

export const CONTACT_FORM_COPY: Record<LocaleCode, ContactFormCopy> = {
  en: {
    title: "Send us a message",
    intro:
      "Fill out the form below and our team will get back to you as soon as possible.",
    nameLabel: "Name",
    namePlaceholder: "Your name",
    emailLabel: "Email",
    emailPlaceholder: "you@example.com",
    subjectLabel: "Subject",
    subjectPlaceholder: "How can we help?",
    messageLabel: "Message",
    messagePlaceholder: "Tell us a little about what you have in mind…",
    submit: "Send message",
    submitting: "Sending…",
    success: "Thanks — your message has been sent. We’ll get back to you soon.",
    error: "Something went wrong. Please try again.",
    next: "Next",
    back: "Back",
    required: "This field is required.",
    invalidEmail: "Please enter a valid email address.",
    sendAnother: "Send another message",
    close: "Close dialog",
  },
  es: {
    title: "Envíanos un mensaje",
    intro:
      "Rellena el formulario y nuestro equipo te responderá lo antes posible.",
    nameLabel: "Nombre",
    namePlaceholder: "Tu nombre",
    emailLabel: "Correo electrónico",
    emailPlaceholder: "tu@ejemplo.com",
    subjectLabel: "Asunto",
    subjectPlaceholder: "¿En qué podemos ayudarte?",
    messageLabel: "Mensaje",
    messagePlaceholder: "Cuéntanos brevemente en qué estás pensando…",
    submit: "Enviar mensaje",
    submitting: "Enviando…",
    success: "Gracias — hemos recibido tu mensaje. Te responderemos pronto.",
    error: "Algo salió mal. Inténtalo de nuevo.",
    next: "Siguiente",
    back: "Atrás",
    required: "Este campo es obligatorio.",
    invalidEmail: "Introduce un correo electrónico válido.",
    sendAnother: "Enviar otro mensaje",
    close: "Cerrar diálogo",
  },
  fr: {
    title: "Envoyez-nous un message",
    intro:
      "Remplissez le formulaire ci-dessous et notre équipe vous répondra dès que possible.",
    nameLabel: "Nom",
    namePlaceholder: "Votre nom",
    emailLabel: "E-mail",
    emailPlaceholder: "vous@exemple.fr",
    subjectLabel: "Objet",
    subjectPlaceholder: "Comment pouvons-nous vous aider ?",
    messageLabel: "Message",
    messagePlaceholder: "Dites-nous en quelques mots ce que vous avez en tête…",
    submit: "Envoyer le message",
    submitting: "Envoi…",
    success:
      "Merci — votre message a bien été envoyé. Nous vous répondrons bientôt.",
    error: "Une erreur s’est produite. Veuillez réessayer.",
    next: "Suivant",
    back: "Retour",
    required: "Ce champ est obligatoire.",
    invalidEmail: "Veuillez saisir une adresse e-mail valide.",
    sendAnother: "Envoyer un autre message",
    close: "Fermer la fenêtre",
  },
  de: {
    title: "Nachricht senden",
    intro:
      "Fülle das Formular unten aus und unser Team meldet sich so schnell wie möglich bei dir.",
    nameLabel: "Name",
    namePlaceholder: "Dein Name",
    emailLabel: "E-Mail",
    emailPlaceholder: "du@beispiel.de",
    subjectLabel: "Betreff",
    subjectPlaceholder: "Wie können wir helfen?",
    messageLabel: "Nachricht",
    messagePlaceholder: "Erzähl uns kurz, worum es geht…",
    submit: "Nachricht senden",
    submitting: "Wird gesendet…",
    success:
      "Danke — deine Nachricht wurde gesendet. Wir melden uns bald bei dir.",
    error: "Etwas ist schiefgelaufen. Bitte versuche es erneut.",
    next: "Weiter",
    back: "Zurück",
    required: "Dieses Feld ist erforderlich.",
    invalidEmail: "Bitte gib eine gültige E-Mail-Adresse ein.",
    sendAnother: "Weitere Nachricht senden",
    close: "Dialog schließen",
  },
  "pt-BR": {
    title: "Envie uma mensagem",
    intro:
      "Preencha o formulário abaixo e nossa equipe entrará em contato o mais breve possível.",
    nameLabel: "Nome",
    namePlaceholder: "Seu nome",
    emailLabel: "E-mail",
    emailPlaceholder: "voce@exemplo.com",
    subjectLabel: "Assunto",
    subjectPlaceholder: "Como podemos ajudar?",
    messageLabel: "Mensagem",
    messagePlaceholder: "Conte-nos um pouco sobre o que você tem em mente…",
    submit: "Enviar mensagem",
    submitting: "Enviando…",
    success:
      "Obrigado — sua mensagem foi enviada. Entraremos em contato em breve.",
    error: "Algo deu errado. Tente novamente.",
    next: "Próximo",
    back: "Voltar",
    required: "Este campo é obrigatório.",
    invalidEmail: "Digite um endereço de e-mail válido.",
    sendAnother: "Enviar outra mensagem",
    close: "Fechar diálogo",
  },
  hi: {
    title: "हमें संदेश भेजें",
    intro:
      "नीचे दिया गया फ़ॉर्म भरें और हमारी टीम जल्द से जल्द आपसे संपर्क करेगी।",
    nameLabel: "नाम",
    namePlaceholder: "आपका नाम",
    emailLabel: "ईमेल",
    emailPlaceholder: "you@example.com",
    subjectLabel: "विषय",
    subjectPlaceholder: "हम आपकी कैसे मदद कर सकते हैं?",
    messageLabel: "संदेश",
    messagePlaceholder: "अपनी बात थोड़े में लिखें…",
    submit: "संदेश भेजें",
    submitting: "भेजा जा रहा है…",
    success:
      "धन्यवाद — आपका संदेश भेज दिया गया है। हम जल्द ही आपसे संपर्क करेंगे।",
    error: "कुछ गलत हो गया। कृपया फिर से प्रयास करें।",
    next: "आगे",
    back: "पीछे",
    required: "यह फ़ील्ड आवश्यक है।",
    invalidEmail: "कृपया एक वैध ईमेल पता दर्ज करें।",
    sendAnother: "एक और संदेश भेजें",
    close: "डायलॉग बंद करें",
  },
  ja: {
    title: "メッセージを送る",
    intro:
      "以下のフォームにご記入ください。できるだけ早くご連絡いたします。",
    nameLabel: "お名前",
    namePlaceholder: "お名前を入力",
    emailLabel: "メールアドレス",
    emailPlaceholder: "you@example.com",
    subjectLabel: "件名",
    subjectPlaceholder: "ご用件をお聞かせください",
    messageLabel: "メッセージ",
    messagePlaceholder: "お問い合わせ内容をご記入ください…",
    submit: "メッセージを送信",
    submitting: "送信中…",
    success: "メッセージを送信しました。近日中にご連絡いたします。",
    error: "送信に失敗しました。もう一度お試しください。",
    next: "次へ",
    back: "戻る",
    required: "この項目は必須です。",
    invalidEmail: "有効なメールアドレスを入力してください。",
    sendAnother: "別のメッセージを送る",
    close: "ダイアログを閉じる",
  },
  "zh-CN": {
    title: "发送消息",
    intro: "请填写下方表单，我们的团队会尽快与您联系。",
    nameLabel: "姓名",
    namePlaceholder: "您的姓名",
    emailLabel: "邮箱",
    emailPlaceholder: "you@example.com",
    subjectLabel: "主题",
    subjectPlaceholder: "我们能帮您什么？",
    messageLabel: "留言",
    messagePlaceholder: "请简单描述您的需求……",
    submit: "发送消息",
    submitting: "发送中…",
    success: "感谢您的留言，我们已收到，会尽快回复您。",
    error: "发送失败，请重试。",
    next: "下一步",
    back: "上一步",
    required: "此项为必填项。",
    invalidEmail: "请输入有效的邮箱地址。",
    sendAnother: "再发一条消息",
    close: "关闭对话框",
  },
  ko: {
    title: "메시지 보내기",
    intro:
      "아래 양식을 작성해 주시면 최대한 빨리 연락드리겠습니다.",
    nameLabel: "이름",
    namePlaceholder: "이름을 입력하세요",
    emailLabel: "이메일",
    emailPlaceholder: "you@example.com",
    subjectLabel: "제목",
    subjectPlaceholder: "어떤 도움이 필요하신가요?",
    messageLabel: "메시지",
    messagePlaceholder: "문의 내용을 간단히 적어 주세요…",
    submit: "메시지 보내기",
    submitting: "전송 중…",
    success: "메시지가 전송되었습니다. 곧 답변드리겠습니다.",
    error: "문제가 발생했습니다. 다시 시도해 주세요.",
    next: "다음",
    back: "이전",
    required: "필수 항목입니다.",
    invalidEmail: "올바른 이메일 주소를 입력해 주세요.",
    sendAnother: "다른 메시지 보내기",
    close: "대화상자 닫기",
  },
};
