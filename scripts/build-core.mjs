import { spawnSync } from "node:child_process";

const result = spawnSync(
  "wasm-pack",
  [
    "build",
    "crates/pixes-app",
    "--release",
    "--target",
    "web",
    "--out-dir",
    "../../src/wasm-app",
  ],
  { stdio: "inherit", env: { ...process.env, CARGO_BUILD_JOBS: "2" } },
);

if (result.status !== 0) {
  process.exit(result.status || 1);
}
