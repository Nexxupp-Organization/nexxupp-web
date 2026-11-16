import { PrismLight } from "react-syntax-highlighter";
import tsLang from "react-syntax-highlighter/dist/esm/languages/prism/typescript";
import pythonLang from "react-syntax-highlighter/dist/esm/languages/prism/python";
import goLang from "react-syntax-highlighter/dist/esm/languages/prism/go";
import rustLang from "react-syntax-highlighter/dist/esm/languages/prism/rust";
import bashLang from "react-syntax-highlighter/dist/esm/languages/prism/bash";

PrismLight.registerLanguage("typescript", tsLang);
PrismLight.registerLanguage("python", pythonLang);
PrismLight.registerLanguage("go", goLang);
PrismLight.registerLanguage("rust", rustLang);
PrismLight.registerLanguage("bash", bashLang);

/**
 * Shared Prism instance with the languages the site highlights.
 * Importing this module registers them exactly once.
 */
export { PrismLight as SyntaxHighlighter };
export { vscDarkPlus } from "react-syntax-highlighter/dist/esm/styles/prism";
