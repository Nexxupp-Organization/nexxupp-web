"use client";

import { useEffect, useState } from "react";
import { registerRxButton } from "@/components/rx-button";

export default function Home() {
  const [clicked, setClicked] = useState<string | null>(null);

  useEffect(() => {
    registerRxButton();
  }, []);

  useEffect(() => {
    const btn = document.querySelector("rx-button");
    const onClicked = (e: Event) => setClicked(JSON.stringify((e as CustomEvent).detail));
    btn?.addEventListener("clicked", onClicked);
    return () => btn?.removeEventListener("clicked", onClicked);
  }, []);

  return (
    <main style={{ fontFamily: "system-ui, sans-serif", padding: "2rem" }}>
      <h1>nexcom</h1>
      <p>React web components, embeddable in the Leptos frontends via /wc/all.js</p>
      <rx-button label="Click me" />
      <p>{clicked ? `clicked: ${clicked}` : "not clicked yet"}</p>
    </main>
  );
}