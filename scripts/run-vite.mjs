import { copyFileSync, existsSync, mkdirSync, realpathSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const require = createRequire(join(projectRoot, "package.json"));

if (process.platform === "win32") {
  const esbuildEntry = realpathSync(require.resolve("esbuild"));
  const esbuildRoot = dirname(dirname(esbuildEntry));
  const esbuildVersion = require(join(esbuildRoot, "package.json")).version;
  const source = join(dirname(esbuildRoot), "@esbuild", "win32-x64", "esbuild.exe");
  const binaryDirectory = join(projectRoot, ".cache", "esbuild");
  const binary = join(binaryDirectory, `esbuild-win32-x64-${esbuildVersion}.exe`);

  if (!existsSync(source)) {
    throw new Error(`Windows esbuild binary not found: ${source}`);
  }
  mkdirSync(binaryDirectory, { recursive: true });
  if (!existsSync(binary) || statSync(binary).size !== statSync(source).size) {
    copyFileSync(source, binary);
  }
  process.env.ESBUILD_BINARY_PATH = binary;
}

const viteCli = join(projectRoot, "node_modules", "vite", "bin", "vite.js");
const child = spawn(process.execPath, [viteCli, ...process.argv.slice(2)], {
  cwd: projectRoot,
  env: process.env,
  stdio: "inherit",
  windowsHide: false,
});

child.on("error", (error) => {
  console.error(error);
  process.exitCode = 1;
});
child.on("exit", (code, signal) => {
  process.exitCode = signal ? 1 : (code ?? 1);
});
