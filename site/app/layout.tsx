import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Tallyho: token usage, limits and resets for your AI tools",
  description:
    "Tallyho tracks token usage, limits and reset times for Claude Code, Codex, Gemini, Copilot and opencode. Local-first, for Windows and macOS.",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
