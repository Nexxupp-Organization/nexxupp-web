"use client";

import { useEffect, useRef, useState } from "react";
import { motion } from "framer-motion";
import styles from "./HeroVideo.module.css";

// Temporary home-hero media: a background video with a play/pause control in
// the bottom-right corner. Swap the `media` prop in `app/page.tsx` back to the
// canvas ribbons to remove it.
const SRC =
  "https://res.cloudinary.com/dzulab559/video/upload/v1796985797/314066_rjftgo.mp4";

function PauseIcon() {
  return (
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <rect x="3" y="2" width="3.5" height="12" rx="1" fill="currentColor" />
      <rect x="9.5" y="2" width="3.5" height="12" rx="1" fill="currentColor" />
    </svg>
  );
}

function PlayIcon() {
  return (
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <path d="M4 2.2v11.6a.8.8 0 0 0 1.22.68l9.1-5.8a.8.8 0 0 0 0-1.36l-9.1-5.8A.8.8 0 0 0 4 2.2Z" fill="currentColor" />
    </svg>
  );
}

export default function HeroVideo() {
  const videoRef = useRef<HTMLVideoElement>(null);
  const [playing, setPlaying] = useState(true);

  // Autoplay can be blocked (battery saver, data saver), so trust the element
  // rather than the initial guess.
  useEffect(() => {
    const video = videoRef.current;
    if (video) setPlaying(!video.paused);
  }, []);

  const toggle = () => {
    const video = videoRef.current;
    if (!video) return;
    if (video.paused) void video.play();
    else video.pause();
  };

  return (
    <>
      <video
        ref={videoRef}
        className={styles.video}
        src={SRC}
        autoPlay
        muted
        loop
        playsInline
        aria-hidden="true"
        onPlay={() => setPlaying(true)}
        onPause={() => setPlaying(false)}
      />
      <motion.button
        type="button"
        className={styles.control}
        onClick={toggle}
        aria-label={playing ? "Pause background video" : "Play background video"}
        whileHover={{ scale: 1.06 }}
        whileTap={{ scale: 0.94 }}
      >
        {playing ? <PauseIcon /> : <PlayIcon />}
      </motion.button>
    </>
  );
}
