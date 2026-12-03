// Chapter 25: call pdf-core's WebAssembly module from JavaScript.
// Works the same in Node and in a browser: give it the module's bytes and
// a PDF's bytes, get back { pages, text, ms }.
export async function extractText(wasmBytes, pdfBytes) {
  const { instance } = await WebAssembly.instantiate(wasmBytes, {});
  const e = instance.exports;
  const t0 = performance.now();
  const p = e.pdf_alloc(pdfBytes.length);
  new Uint8Array(e.memory.buffer, p, pdfBytes.length).set(pdfBytes);
  const pages = e.pdf_extract_text(p, pdfBytes.length);
  e.pdf_free(p, pdfBytes.length);
  // Read the result only now: memory.buffer is replaced when memory grows.
  const out = new Uint8Array(e.memory.buffer, e.pdf_result_ptr(), e.pdf_result_len());
  const text = new TextDecoder().decode(out);
  return { pages, text, ms: performance.now() - t0 };
}
