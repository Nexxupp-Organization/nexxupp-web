// rx-button — a React button exposed as a web component.
//
// Renders as <rx-button label="..."> and emits a `clicked` CustomEvent
// on the host element when pressed. Any Leptos page can embed it:
//
//   <script src="/wc/all.js"></script>
//   <rx-button label="Click me"></rx-button>
//
//   const btn = document.querySelector("rx-button");
//   btn.addEventListener("clicked", (e) => console.log(e.detail));

import { registerReactRuntime, defineReactComponent } from "wc-bridge/react-adapter.js";
import { createRoot } from "react-dom/client";
import React from "react";

export function RxButton({ label, __emit }: { label?: string; __emit?: (name: string, detail: unknown) => void }) {
  const onClick = () => {
    __emit?.("clicked", { label, at: Date.now() });
  };
  return (
    <button
      onClick={onClick}
      style={{
        background: "var(--wc-color-primary, #000)",
        color: "var(--wc-color-text, #fff)",
        border: "1px solid var(--wc-color-text, #fff)",
        padding: "0.6rem 1.2rem",
        borderRadius: "4px",
        fontFamily: "var(--wc-font, system-ui, sans-serif)",
        cursor: "pointer",
      }}
    >
      {label}
    </button>
  );
}

let defined = false;

export function registerRxButton() {
  if (defined) return;
  defined = true;
  registerReactRuntime(React, createRoot);
  defineReactComponent("rx-button", RxButton, {
    attrs: { label: "string" },
    useShadow: true,
  });
}