import type { NextConfig } from "next";

// Static export: the site is plain HTML/CSS and can be hosted anywhere.
const config: NextConfig = { output: "export", images: { unoptimized: true } };
export default config;
