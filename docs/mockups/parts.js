// Shared by simple.html and modes.html. Each page sets `at`, the moment the card is drawn in.
const I = { row:'<rect x="1" y="3" width="4" height="8" rx="1"/><rect x="8" y="3" width="4" height="8" rx="1"/>', col:'<rect x="2" y="1" width="10" height="4" rx="1"/><rect x="2" y="8" width="10" height="4" rx="1"/>',
  text:'<path d="M2 3h10M7 3v9"/>', block:'<rect x="2" y="2" width="10" height="10" rx="1.5"/>', link:'<path d="M6 8a2.5 2.5 0 0 0 3.6 0l1.8-1.8a2.5 2.5 0 0 0-3.6-3.6L7 3.4M8 6a2.5 2.5 0 0 0-3.6 0L2.600 7.800a2.500 2.500 0 0 0 3.600 3.600L7 10.600"/>', cursor:'<path d="M3 2l8 5-4 1-1.5 4z"/>', rust:'<path d="M7 1l5 3v6l-5 3-5-3V4z"/>' };
const svg = k => `<svg viewBox="0 0 14 14">${I[k]}</svg>`;
const pick = t => `<span class="pick"><b></b><b></b><b></b><u>${t}</u></span>`, twin = '<span class="twin"></span>';
function card(x, main) {
  const opts = x === "single" ? ["Yes, run it locally"] : ["Postgres in a container", "SQLite in memory", "Mock the repository"];
  const title = x === "single" ? "Run the full suite before pushing?" : x === "long" ? "The migration renames orders.total to orders.amount_cents and three services still read the old column. Which order should the rollout take?" : "Which database should the integration tests use?";
  const mark = i => !main || at === "link" ? "" : at === "edit" ? (i === 1 ? pick("Option") : twin) : (i === 0 ? pick("Option · Selected") : "");
  const body = x === "answered" ? '<div style="color:#a1c181">✓ Postgres in a container</div>' :
    `<div class="qopts">${opts.map((o, i) => `<div class="qopt ${i ? "" : "on"} ${x === "hover" && i === 1 ? "hov" : ""} ${x === "focus" && !i ? "focus" : ""}"><span class="r"></span>${o}${i || x === "single" ? "" : "<small>Recommended</small>"}${mark(i)}</div>`).join("")}</div>
     <div class="qfoot"><span class="btn">Skip</span><span class="btn primary">Answer</span></div>`;
  return `<div class="qcard"><div class="qhead"><i>?</i>Claude ${x === "answered" ? "asked" : "is asking"}</div><div class="qtitle">${title}${main && at === "link" ? pick("Title") : ""}</div>${body}</div>`;
}
const L = (d, k, n, tag = "", sel = "") => `<div style="--d:${d}" class="${sel}">${svg(k)}${n}${tag}</div>`;
const data = t => `<span class="tag">${t}</span>`, cond = t => `<span class="tag q">${t}</span>`;
const prop = (l, v, c = "") => `<div class="prop ${c}"><label>${l}</label>${v}</div>`, val = (v, e = "", c = "") => `<div class="val ${c}"><span>${v}</span><em>${e}</em></div>`;
const seg = (a, on) => `<div class="seg">${a.map(x => `<span class="${x === on ? "on" : ""}">${x}</span>`).join("")}</div>`;
const sw = c => `<span class="swatch" style="background:${c}"></span>`;
const pad9 = on => `<div class="grid9">${[...Array(9)].map((_, i) => `<i class="${i === on ? "on" : ""}"></i>`).join("")}</div>`;
const states = on => `<div class="chips">${["Normal", "Selected", "Mouse over", "Keyboard focus", "+"].map(s => `<span class="chip ${s === on ? "on" : ""}">${s}</span>`).join("")}</div>`;
const ex = [["normal", "Normal"], ["hover", "Mouse over"], ["focus", "Keyboard focus"], ["long", "Long title"], ["single", "Single option"], ["answered", "Answered"]];
