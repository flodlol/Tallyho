const REPO = "flodlol/tallyho";
const PAGE = `https://github.com/${REPO}/releases/latest`;

export type Release = {
  version: string | null;
  windows: string;
  macArm: string;
  macIntel: string;
};

/** Looks up the latest release once, at build time. Falls back to the releases page. */
export async function latestRelease(): Promise<Release> {
  const fallback: Release = { version: null, windows: PAGE, macArm: PAGE, macIntel: PAGE };
  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!res.ok) return fallback;
    const rel: { tag_name: string; assets: { name: string; browser_download_url: string }[] } = await res.json();
    const find = (re: RegExp) => rel.assets.find((a) => re.test(a.name))?.browser_download_url ?? PAGE;
    return {
      version: rel.tag_name.replace(/^v/, ""),
      windows: find(/x64-setup\.exe$/),
      macArm: find(/aarch64\.dmg$/),
      macIntel: find(/x64\.dmg$/),
    };
  } catch {
    return fallback;
  }
}
