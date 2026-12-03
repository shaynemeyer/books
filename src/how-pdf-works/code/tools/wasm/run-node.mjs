// node tools/wasm/run-node.mjs pdf_wasm.wasm FILE.pdf
import { readFileSync } from "node:fs";
import { extractText } from "./pdf.mjs";

const [wasm, pdf] = process.argv.slice(2);
const r = await extractText(readFileSync(wasm), readFileSync(pdf));
process.stdout.write(r.text);
console.error(`pages ${r.pages}, ${r.ms.toFixed(1)} ms in WebAssembly`);
