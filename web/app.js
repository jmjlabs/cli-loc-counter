import init, { analyze_snippet } from "./pkg/cli_loc_counter.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const fileEl = document.getElementById("fileName");
const inputEl = document.getElementById("inputText");
const langBadge = document.getElementById("langBadge");
const mCode = document.getElementById("mCode");
const mComment = document.getElementById("mComment");
const mBlank = document.getElementById("mBlank");
let ready = false;

const PRESETS = {
  rs: { name: "main.rs", text: '// entry point\n\n/* multi-line\n   doc block */\nfn main() {\n    println!("hello");\n}\n' },
  py: { name: "app.py", text: '# module doc\n\ndef greet(name):\n    # print greeting\n    print(f"hi {name}")\n' },
  html: { name: "index.html", text: '<!-- header -->\n<html>\n  <body>\n    <h1>Hi</h1>\n  </body>\n</html>\n' },
};

function run() {
  if (!ready) return;
  const res = JSON.parse(analyze_snippet(fileEl.value, inputEl.value));
  if (!res.ok) {
    langBadge.textContent = "Unknown";
    terminalEl.textContent = `cli-loc-counter: ${res.error}`;
    return;
  }
  langBadge.textContent = res.lang;
  mCode.textContent = String(res.code);
  mComment.textContent = String(res.comment);
  mBlank.textContent = String(res.blank);
  terminalEl.textContent = res.table;
}

for (const btn of document.querySelectorAll("[data-preset]")) {
  btn.addEventListener("click", () => {
    const p = PRESETS[btn.dataset.preset];
    if (!p) return;
    fileEl.value = p.name;
    inputEl.value = p.text;
    run();
  });
}
fileEl.addEventListener("input", run);
inputEl.addEventListener("input", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
