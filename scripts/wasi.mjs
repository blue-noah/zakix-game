#!/usr/bin/env node
// Fa girare un programma WebAssembly con WASI: è il `runner` di cargo per wasm32-wasip1.
// Uso: node scripts/wasi.mjs programma.wasm [argomenti]
import { readFile } from "node:fs/promises";
import { WASI } from "node:wasi";

const [program, ...args] = process.argv.slice(2);
if (!program) {
  console.error("manca il programma da eseguire");
  process.exit(2);
}
const wasi = new WASI({ version: "preview1", args: [program, ...args], env: {}, returnOnExit: true });
const module = await WebAssembly.compile(await readFile(program));
const instance = await WebAssembly.instantiate(module, wasi.getImportObject());
process.exit(wasi.start(instance));
