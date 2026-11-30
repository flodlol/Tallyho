"use client";

import { useEffect, useRef, useState } from "react";

export const reducedMotion = () =>
  typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

/** True once the element has scrolled into view (and stays true). */
export function useInView<T extends Element>(margin = "0px 0px -15% 0px") {
  const ref = useRef<T>(null);
  const [seen, setSeen] = useState(false);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const io = new IntersectionObserver(
      ([e]) => {
        if (e.isIntersecting) {
          setSeen(true);
          io.disconnect();
        }
      },
      { rootMargin: margin },
    );
    io.observe(el);
    return () => io.disconnect();
  }, [margin]);
  return [ref, seen] as const;
}

/**
 * "armed" before the element is seen (cells drawn empty), "go" once it is.
 * Server render and reduced motion stay "idle": everything visible, no animation.
 */
export function useReveal<T extends Element>() {
  const [ref, seen] = useInView<T>();
  const [state, setState] = useState<"idle" | "armed" | "go">("idle");
  useEffect(() => {
    if (reducedMotion()) return;
    setState(seen ? "go" : "armed");
  }, [seen]);
  return [ref, state, seen] as const;
}
