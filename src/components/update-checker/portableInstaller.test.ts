// Standalone assert check (no JS unit-test runner in this repo). Run with:
//   bun src/components/update-checker/portableInstaller.test.ts
import assert from "node:assert";
import { resolvePortableInstallerUrl } from "./portableInstaller";

const X64_SETUP =
  "https://releases.example.com/monteblanc/v0.9.5/Monteblanc_0.9.5_x64-setup.exe";
const ARM64_SETUP =
  "https://releases.example.com/monteblanc/v0.9.5/Monteblanc_0.9.5_arm64-setup.exe";

// Synthetic installer manifest; this project has no configured update feed.
const manifest = {
  version: "0.9.5",
  platforms: {
    "windows-x86_64-nsis": { url: X64_SETUP, signature: "…" },
    "windows-x86_64-msi": {
      url: "https://releases.example.com/monteblanc/v0.9.5/Monteblanc_0.9.5_x64_en-US.msi",
    },
    "windows-aarch64-nsis": { url: ARM64_SETUP, signature: "…" },
    "darwin-aarch64": {
      url: "https://releases.example.com/monteblanc/v0.9.5/Monteblanc_aarch64.app.tar.gz",
    },
  },
};

// x64 Windows -> the x64 NSIS asset, pinned to the release tag
assert.equal(
  resolvePortableInstallerUrl(manifest, "windows", "x86_64"),
  X64_SETUP,
);

// arm64 Windows -> the arm64 NSIS asset
assert.equal(
  resolvePortableInstallerUrl(manifest, "windows", "aarch64"),
  ARM64_SETUP,
);

// no manifest (check() failed or returned no update) -> no link
assert.equal(resolvePortableInstallerUrl(undefined, "windows", "x86_64"), null);

// no NSIS bundle for this arch -> no link
assert.equal(resolvePortableInstallerUrl(manifest, "windows", "x86"), null);

// non-Windows portable install -> no link, never a Windows .exe
assert.equal(resolvePortableInstallerUrl(manifest, "macos", "aarch64"), null);

// malformed manifest -> no link
assert.equal(
  resolvePortableInstallerUrl({ platforms: "nope" }, "windows", "x86_64"),
  null,
);

for (const url of [
  "file:///tmp/setup.exe",
  "https://user:pass@releases.example.com/setup.exe",
  "not a URL",
]) {
  assert.equal(
    resolvePortableInstallerUrl(
      { platforms: { "windows-x86_64-nsis": { url } } },
      "windows",
      "x86_64",
    ),
    null,
  );
}

console.log("portableInstaller: all assertions passed");
