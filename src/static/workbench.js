"use strict";

const byId = id => document.getElementById(id);

let loginRequired = false;
let selected = "";
let pending = false;
let marketPending = false;
let desktopConfig = null;
let currentHistory = "";
let currentHistoryObj = null;
let refreshing = false;
let sessionsCache = [];
let skillsCache = [];
let isComposing = false;
let lastFocusedBeforeModal = null;
let desktopState = "idle"; // idle | unbound | ready | loading | connected | error

// In-memory cache of lazily loaded full tool observations (keyed by `${sessionId}:${sequence}`)
const observationCache = new Map();

// Preserved expanded states across 1s live polling
const expandedToolCards = new Set();
const expandedRawJson = new Set();
let inspectorOpen = false;

const EXAMPLE_PROMPTS = [
  {
    title: "检查当前 Virtuoso 工程环境",
    desc: "读取工程目录结构、工艺库配置与当前可用 cellview",
    prompt: "检查当前 Virtuoso 工程环境，列出可用工艺库和关键 cellview。",
  },
  {
    title: "读取 CMOS 反相器的原理图",
    desc: "查看 NMOS/PMOS 器件尺寸、端口连接与基本参数",
    prompt: "读取当前工程中 CMOS 反相器的原理图，整理器件参数与端口连接关系。",
  },
  {
    title: "设计满足指定指标的两级运算放大器",
    desc: "规划拓扑结构、静态工作点、米勒补偿与 Spectre 验证方案",
    prompt: "请基于当前工艺库规划一个两级运算放大器（目标：DC Gain ≥ 60 dB，UGB ≥ 50 MHz，Phase Margin ≥ 60°），先检查环境并给出设计步骤。",
  },
  {
    title: "分析最近一次 Spectre 仿真结果",
    desc: "提取直流增益、单位增益带宽、相位裕度与功耗指标",
    prompt: "读取并分析最近一次 Spectre 仿真输出，汇总 DC Gain、UGB、Phase Margin、Power 等指标并指出瓶颈。",
  },
];

// ==========================================================================
// Safe DOM & Static SVG Helpers (Zero innerHTML with dynamic content)
// ==========================================================================

function el(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined && text !== null) node.textContent = String(text);
  if (className) node.className = className;
  return node;
}

const SVG_NS = "http://www.w3.org/2000/svg";

function svgIcon(name, size = 14) {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("width", String(size));
  svg.setAttribute("height", String(size));
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "1.4");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");
  svg.setAttribute("aria-hidden", "true");

  const add = (tag, attrs) => {
    const node = document.createElementNS(SVG_NS, tag);
    for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, String(v));
    svg.appendChild(node);
  };

  switch (name) {
    case "chevron":
      add("polyline", { points: "6 4 10 8 6 12" });
      break;
    case "chip":
      add("rect", { x: 4.5, y: 4.5, width: 7, height: 7, rx: 1.2 });
      add("path", { d: "M6.5 2v2.5M9.5 2v2.5M6.5 11.5V14M9.5 11.5V14M2 6.5h2.5M2 9.5h2.5M11.5 6.5H14M11.5 9.5H14" });
      break;
    case "wave":
      add("polyline", { points: "1.8 9 4.5 9 6.2 4 8.6 12 10.6 7 14.2 7" });
      break;
    case "shield":
      add("path", { d: "M8 2.2 13 4.2v3.6c0 3-2.1 5.1-5 6-2.9-.9-5-3-5-6V4.2z" });
      add("polyline", { points: "5.8 8.2 7.3 9.7 10.4 6.5" });
      break;
    case "terminal":
      add("rect", { x: 2, y: 2.5, width: 12, height: 11, rx: 1.8 });
      add("polyline", { points: "4.8 6.2 7 8 4.8 9.8" });
      add("line", { x1: 8.5, y1: 10, x2: 11.5, y2: 10 });
      break;
    case "file":
      add("path", { d: "M4 2.2h5.2L12.5 5.5v8.3H4z" });
      add("polyline", { points: "9 2.2 9 5.5 12.5 5.5" });
      break;
    case "edit":
      add("path", { d: "M10.8 2.6 13.4 5.2 6.1 12.5H3.5V9.9z" });
      break;
    case "copy":
      add("rect", { x: 5.5, y: 5.5, width: 8, height: 8, rx: 1.4 });
      add("path", { d: "M10.5 5.5V4A1.4 1.4 0 0 0 9.1 2.6H4A1.4 1.4 0 0 0 2.6 4v5.1A1.4 1.4 0 0 0 4 10.5h1.5" });
      break;
    case "check":
      add("polyline", { points: "3.5 8.5 6.5 11.5 12.5 4.8" });
      break;
    case "receipt":
      add("path", { d: "M3.5 2.5h9v11l-1.5-1-1.5 1-1.5-1-1.5 1-1.5-1-1.5 1z" });
      add("line", { x1: 5.8, y1: 6, x2: 10.2, y2: 6 });
      add("line", { x1: 5.8, y1: 8.8, x2: 9.2, y2: 8.8 });
      break;
    default:
      add("path", { d: "M10.3 2.5a3.3 3.3 0 0 0-3.9 4.2L2.8 10.3a1.3 1.3 0 1 0 1.9 1.9l3.6-3.6a3.3 3.3 0 0 0 4.2-3.9l-1.8 1.8-1.6-1.6z" });
      break;
  }
  return svg;
}

function createCopyButton(getText, label = "复制") {
  const btn = el("button", undefined, "copy-btn");
  btn.type = "button";
  const textSpan = el("span", label);
  btn.append(svgIcon("copy", 12), textSpan);
  let timer = 0;
  btn.onclick = async event => {
    event.stopPropagation();
    const content = typeof getText === "function" ? getText() : String(getText ?? "");
    try {
      await copyText(content);
      btn.classList.add("is-copied");
      textSpan.textContent = "已复制";
      clearTimeout(timer);
      timer = setTimeout(() => {
        btn.classList.remove("is-copied");
        textSpan.textContent = label;
      }, 1400);
    } catch {
      textSpan.textContent = "复制失败";
      clearTimeout(timer);
      timer = setTimeout(() => { textSpan.textContent = label; }, 1400);
    }
  };
  return btn;
}

async function copyText(text) {
  if (navigator.clipboard && navigator.clipboard.writeText) {
    await navigator.clipboard.writeText(text);
    return;
  }
  const ta = document.createElement("textarea");
  ta.value = text;
  ta.style.position = "fixed";
  ta.style.opacity = "0";
  document.body.appendChild(ta);
  ta.select();
  const ok = document.execCommand("copy");
  ta.remove();
  if (!ok) throw new Error("copy failed");
}

function classifyToolIcon(toolName) {
  const n = String(toolName || "").toLowerCase();
  if (/virtuoso|schematic|layout|cellview|skill|cadence|mos|pin|netlist/.test(n)) return "chip";
  if (/spectre|sim|wave|ac|dc|tran|stb|noise|plot/.test(n)) return "wave";
  if (/calibre|drc|lvs|pex|verify|check|erc/.test(n)) return "shield";
  if (/bash|shell|exec|cmd|run|ssh|terminal/.test(n)) return "terminal";
  if (/write|edit|patch|set|modify|update|create|save/.test(n)) return "edit";
  if (/read|get|list|ls|cat|find|search|inspect|env/.test(n)) return "file";
  return "tool";
}

function safeJsonParse(raw) {
  if (typeof raw !== "string") return raw;
  const trimmed = raw.trim();
  if (!trimmed || (trimmed[0] !== "{" && trimmed[0] !== "[")) return null;
  try {
    return JSON.parse(trimmed);
  } catch {
    return null;
  }
}

function formatPretty(value) {
  if (typeof value === "string") {
    const parsed = safeJsonParse(value);
    return parsed !== null ? JSON.stringify(parsed, null, 2) : value;
  }
  return JSON.stringify(value, null, 2);
}

// ==========================================================================
// Honest Analog IC Structured Metric Extraction (Strictly Data-Driven)
// Never fabricates metrics; never treats tool exit/status ok as DRC/LVS pass.
// ==========================================================================

const METRIC_DEFS = [
  { match: /^gain_at_start_db$/, label: "起始频点增益", unit: "dB" },
  { match: /^(unity_gain_hz|ugb_hz)$/, label: "UGB", unit: "Hz" },
  { match: /^(phase_margin_deg|pm_deg)$/, label: "Phase Margin", unit: "°" },
  { match: /^(supply_current_a|idd_a)$/, label: "IDD", unit: "A" },
  { match: /^idd$/, label: "IDD" },
  { match: /^gain_db$/, label: "Gain", unit: "dB" },
  { match: /^(dc_?gain|av0|open_?loop_?gain|gain_?db)$/, label: "DC Gain", kind: "num" },
  { match: /^(ugb|gbw|unity_?gain_?(bw|bandwidth|freq))$/, label: "UGB", kind: "num" },
  { match: /^(phase_?margin|pm|pm_?deg)$/, label: "Phase Margin", kind: "num" },
  { match: /^(power|p_?total|power_?consumption|dc_?power|static_?power)$/, label: "Power", kind: "num" },
  { match: /^(slew_?rate|sr)$/, label: "Slew Rate", kind: "num" },
  { match: /^(cmrr)$/, label: "CMRR", kind: "num" },
  { match: /^(psrr)$/, label: "PSRR", kind: "num" },
  { match: /^(drc|drc_?(status|result|summary|violations|clean))$/, label: "DRC", kind: "verify" },
  { match: /^(lvs|lvs_?(status|result|summary|match|clean))$/, label: "LVS", kind: "verify" },
  { match: /^(pex|pex_?(status|result|summary))$/, label: "PEX", kind: "verify" },
];

function interpretVerifyMetric(rawVal) {
  if (typeof rawVal === "boolean") {
    return { text: rawVal ? "true" : "false", tone: rawVal ? "ok" : "err" };
  }
  if (typeof rawVal === "number" && Number.isFinite(rawVal)) {
    return { text: String(rawVal), tone: "neutral" };
  }
  if (typeof rawVal === "string") {
    const lower = rawVal.trim().toLowerCase();
    if (/^(correct|pass|passed|clean|match|matched|0 violations?)$/.test(lower)) {
      return { text: rawVal.trim(), tone: "ok" };
    }
    if (/^(incorrect|fail|failed|dirty|mismatch|error|violation)/.test(lower)) {
      return { text: rawVal.trim(), tone: "err" };
    }
    return { text: rawVal.trim(), tone: "neutral" };
  }
  if (rawVal && typeof rawVal === "object" && !Array.isArray(rawVal)) {
    if (typeof rawVal.violations === "number") {
      const text = `${rawVal.violations} violations${rawVal.status ? " · " + rawVal.status : ""}`;
      return { text, tone: rawVal.violations !== 0 ? "err" : rawVal.status ? interpretVerifyMetric(String(rawVal.status)).tone : "neutral" };
    }
    if (typeof rawVal.clean === "boolean") {
      return { text: rawVal.clean ? "clean" : "not clean", tone: rawVal.clean ? "ok" : "err" };
    }
    if (typeof rawVal.passed === "boolean") {
      return { text: rawVal.passed ? "passed" : "failed", tone: rawVal.passed ? "ok" : "err" };
    }
    if (typeof rawVal.match === "boolean") {
      return { text: rawVal.match ? "match" : "mismatch", tone: rawVal.match ? "ok" : "err" };
    }
    if (typeof rawVal.status === "string") {
      return interpretVerifyMetric(rawVal.status);
    }
  }
  return null;
}

function formatScalarMetric(rawVal) {
  if (typeof rawVal === "number" && Number.isFinite(rawVal)) {
    return String(rawVal);
  }
  if (typeof rawVal === "string" && rawVal.trim().length > 0 && rawVal.trim().length <= 48) {
    return rawVal.trim();
  }
  if (rawVal && typeof rawVal === "object" && !Array.isArray(rawVal)) {
    const primary = rawVal.raw ?? rawVal.value ?? rawVal.val;
    if (typeof primary === "number" || typeof primary === "string") {
      const unit = typeof rawVal.unit === "string" ? rawVal.unit.trim() : "";
      const str = String(primary).trim();
      return unit && !str.includes(unit) ? `${str} ${unit}` : str;
    }
  }
  return null;
}

function extractIcMetrics(payload) {
  const parsed = typeof payload === "string" ? safeJsonParse(payload) : payload;
  if (!parsed || typeof parsed !== "object") return [];
  const found = [];
  const seenLabels = new Set();

  function walk(obj, depth) {
    if (!obj || typeof obj !== "object" || depth > 4 || found.length >= 10) return;
    if (Array.isArray(obj)) return;
    for (const [key, val] of Object.entries(obj)) {
      if (val === null || val === undefined) continue;
      const norm = key.toLowerCase().replace(/[-\s]/g, "_");
      const def = METRIC_DEFS.find(d => d.match.test(norm));
      if (def && !seenLabels.has(def.label)) {
        if (def.kind === "verify") {
          const v = interpretVerifyMetric(val);
          if (v) {
            seenLabels.add(def.label);
            found.push({ label: def.label, rawKey: key, value: v.text, tone: v.tone });
            continue;
          }
        } else {
          const text = def.unit && typeof val === "number" ? `${val} ${def.unit}` : formatScalarMetric(val);
          if (text !== null) {
            seenLabels.add(def.label);
            found.push({ label: def.label, rawKey: key, value: text, tone: "neutral" });
            continue;
          }
        }
      }
      if (typeof val === "object" && !Array.isArray(val)) {
        walk(val, depth + 1);
      }
    }
  }

  walk(parsed, 0);
  return found;
}

function renderMetricStrip(metrics) {
  if (!metrics || metrics.length === 0) return null;
  const strip = el("div", undefined, "ic-metric-strip");
  for (const item of metrics) {
    const card = el("div", undefined, "ic-metric-card");
    if (item.tone && item.tone !== "neutral") card.dataset.tone = item.tone;
    card.append(
      el("span", item.label, "ic-metric-label"),
      el("span", item.value, "ic-metric-value"),
      el("span", item.rawKey, "ic-metric-key")
    );
    strip.append(card);
  }
  return strip;
}

// ==========================================================================
// Safe DOM-Only Markdown Renderer (XSS-Proof)
// ==========================================================================

function renderInlineMarkdown(text) {
  const frag = document.createDocumentFragment();
  const pattern = /(`[^`\n]+`|\*\*[^*\n]+\*\*|\*[^*\n]+\*)/g;
  let lastIndex = 0;
  let match;
  while ((match = pattern.exec(text)) !== null) {
    if (match.index > lastIndex) {
      frag.appendChild(document.createTextNode(text.slice(lastIndex, match.index)));
    }
    const tokenStr = match[0];
    if (tokenStr.startsWith("`")) {
      frag.appendChild(el("code", tokenStr.slice(1, -1)));
    } else if (tokenStr.startsWith("**")) {
      frag.appendChild(el("strong", tokenStr.slice(2, -2)));
    } else if (tokenStr.startsWith("*")) {
      frag.appendChild(el("em", tokenStr.slice(1, -1)));
    }
    lastIndex = pattern.lastIndex;
  }
  if (lastIndex < text.length) {
    frag.appendChild(document.createTextNode(text.slice(lastIndex)));
  }
  return frag;
}

function isTableSeparator(line) {
  return /^\s*\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)+\|?\s*$/.test(line);
}

function splitTableRow(line) {
  let trimmed = line.trim();
  if (trimmed.startsWith("|")) trimmed = trimmed.slice(1);
  if (trimmed.endsWith("|")) trimmed = trimmed.slice(0, -1);
  return trimmed.split("|").map(cell => cell.trim());
}

function renderMarkdown(markdownText) {
  const container = el("div", undefined, "md-body");
  const lines = String(markdownText || "").replace(/\r\n?/g, "\n").split("\n");
  let i = 0;

  while (i < lines.length) {
    const line = lines[i];

    // Blank line
    if (!line.trim()) {
      i++;
      continue;
    }

    // Fenced code block
    const fenceMatch = line.match(/^```([\w.+-]*)\s*$/);
    if (fenceMatch) {
      const lang = fenceMatch[1] || "text";
      const codeLines = [];
      i++;
      while (i < lines.length && !/^```\s*$/.test(lines[i])) {
        codeLines.push(lines[i]);
        i++;
      }
      if (i < lines.length) i++;
      const codeText = codeLines.join("\n");
      const block = el("div", undefined, "md-code-block");
      const head = el("div", undefined, "md-code-head");
      head.append(el("span", lang), createCopyButton(codeText));
      const pre = el("pre");
      pre.append(el("code", codeText));
      block.append(head, pre);
      container.append(block);
      continue;
    }

    // Horizontal rule
    if (/^\s*(---+|\*\*\*+)\s*$/.test(line)) {
      container.append(document.createElement("hr"));
      i++;
      continue;
    }

    // Heading
    const headingMatch = line.match(/^(#{1,4})\s+(.+)$/);
    if (headingMatch) {
      const level = headingMatch[1].length;
      const h = document.createElement("h" + level);
      h.appendChild(renderInlineMarkdown(headingMatch[2].trim()));
      container.append(h);
      i++;
      continue;
    }

    // Table
    if (line.includes("|") && i + 1 < lines.length && isTableSeparator(lines[i + 1])) {
      const headers = splitTableRow(line);
      i += 2;
      const rows = [];
      while (i < lines.length && lines[i].trim() && lines[i].includes("|")) {
        rows.push(splitTableRow(lines[i]));
        i++;
      }
      const wrap = el("div", undefined, "md-table-wrap");
      const table = el("table", undefined, "md-table");
      const thead = document.createElement("thead");
      const htr = document.createElement("tr");
      for (const h of headers) {
        const th = document.createElement("th");
        th.appendChild(renderInlineMarkdown(h));
        htr.appendChild(th);
      }
      thead.appendChild(htr);
      const tbody = document.createElement("tbody");
      for (const row of rows) {
        const tr = document.createElement("tr");
        for (let c = 0; c < headers.length; c++) {
          const td = document.createElement("td");
          td.appendChild(renderInlineMarkdown(row[c] ?? ""));
          tr.appendChild(td);
        }
        tbody.appendChild(tr);
      }
      table.append(thead, tbody);
      wrap.append(table);
      container.append(wrap);
      continue;
    }

    // Blockquote
    if (/^\s*>\s?/.test(line)) {
      const quoteLines = [];
      while (i < lines.length && /^\s*>\s?/.test(lines[i])) {
        quoteLines.push(lines[i].replace(/^\s*>\s?/, ""));
        i++;
      }
      const bq = document.createElement("blockquote");
      bq.appendChild(renderInlineMarkdown(quoteLines.join("\n")));
      container.append(bq);
      continue;
    }

    // Unordered list
    if (/^\s*[-*+]\s+/.test(line)) {
      const ul = document.createElement("ul");
      while (i < lines.length && /^\s*[-*+]\s+/.test(lines[i])) {
        const li = document.createElement("li");
        li.appendChild(renderInlineMarkdown(lines[i].replace(/^\s*[-*+]\s+/, "")));
        ul.appendChild(li);
        i++;
      }
      container.append(ul);
      continue;
    }

    // Ordered list
    if (/^\s*\d+\.\s+/.test(line)) {
      const ol = document.createElement("ol");
      while (i < lines.length && /^\s*\d+\.\s+/.test(lines[i])) {
        const li = document.createElement("li");
        li.appendChild(renderInlineMarkdown(lines[i].replace(/^\s*\d+\.\s+/, "")));
        ol.appendChild(li);
        i++;
      }
      container.append(ol);
      continue;
    }

    // Paragraph (consume consecutive plain lines)
    const paraLines = [];
    while (
      i < lines.length &&
      lines[i].trim() &&
      !/^```/.test(lines[i]) &&
      !/^(#{1,4})\s+/.test(lines[i]) &&
      !/^\s*[-*+]\s+/.test(lines[i]) &&
      !/^\s*\d+\.\s+/.test(lines[i]) &&
      !/^\s*>\s?/.test(lines[i]) &&
      !/^\s*(---+|\*\*\*+)\s*$/.test(lines[i]) &&
      !(lines[i].includes("|") && i + 1 < lines.length && isTableSeparator(lines[i + 1]))
    ) {
      paraLines.push(lines[i]);
      i++;
    }
    const p = document.createElement("p");
    paraLines.forEach((pLine, idx) => {
      if (idx > 0) p.appendChild(document.createElement("br"));
      p.appendChild(renderInlineMarkdown(pLine));
    });
    container.append(p);
  }

  return container;
}

// ==========================================================================
// Status & API Transport (Exact Backend Compatibility)
// ==========================================================================

function status(message, error = false) {
  const statusEl = byId("status");
  const bar = byId("status-bar");
  const text = message || "";
  statusEl.textContent = text;
  statusEl.classList.toggle("error", Boolean(error));
  bar.classList.toggle("is-error", Boolean(error));
  bar.hidden = !text;
}

async function api(path, body, method = body === undefined ? "GET" : "POST") {
  const headers = {};

  if (body !== undefined) headers["Content-Type"] = "application/json";
  const response = await fetch("/api" + path, {
    headers,
    method,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (response.status === 401) {
    loginRequired = true;
    openModal("access-modal", byId("token"));
  }
  let value;
  try {
    value = await response.json();
  } catch {
    if (!response.ok) throw new Error(`请求失败 (${response.status})`);
    throw new Error("响应解析失败");
  }
  if (!response.ok) throw new Error(value.error || "请求失败");
  return value;
}

function targetLabel(session) {
  return [session.ssh || "本机", session.project].filter(Boolean).join(" · ");
}

function updateContextChrome(session) {
  byId("starters").hidden = byId("plan-open").disabled = !session;
  if (byId("plan-open").dataset.session !== session?.id) showPlan(false);
  byId("plan-open").dataset.session = session?.id || "";
  const sshEl = byId("target-ssh");
  const targetEl = byId("target");
  const copyBtn = byId("copy-target");
  const idPill = byId("session-id-pill");
  const composerCtx = byId("composer-context");

  if (!session) {
    sshEl.hidden = true;
    targetEl.textContent = "";
    targetEl.title = "";
    copyBtn.hidden = true;
    idPill.hidden = true;
    composerCtx.textContent = "未选择会话";
    byId("desktop-target-mini").textContent = "";
    byId("desktop-target-mini").title = "";
    return;
  }

  const sshText = session.ssh || "本机";
  const projText = session.project || "";
  sshEl.textContent = sshText;
  sshEl.hidden = false;
  targetEl.textContent = projText || "未指定工程目录";
  targetEl.title = targetLabel(session);
  copyBtn.hidden = !projText;

  idPill.textContent = session.id;
  idPill.hidden = false;

  composerCtx.textContent = targetLabel(session);
  byId("desktop-target-mini").textContent = projText || sshText;
  byId("desktop-target-mini").title = targetLabel(session);
}

function syncSendButtonState() {
  byId("miller-demo").disabled = !selected || pending;
  const msgEl = byId("message");
  const btn = byId("send-button");
  const hasText = msgEl.value.trim().length > 0;
  msgEl.disabled = pending || !selected;
  btn.disabled = pending || !selected || !hasText;
}

function setPending(value) {
  pending = value;
  document.querySelectorAll("#create button, #open-create, #refresh, #sessions button, .example-card").forEach(button => {
    button.disabled = value;
  });
  byId("turn-indicator").hidden = !value;
  syncSendButtonState();
}

// ==========================================================================
// Tool Call & Observation Card Builders
// ==========================================================================

function summarizeArgs(rawArgs) {
  const parsed = safeJsonParse(rawArgs);
  if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
    const parts = [];
    for (const [k, v] of Object.entries(parsed)) {
      if (v === null || v === undefined || v === "") continue;
      let valStr;
      if (typeof v === "string") valStr = v;
      else if (typeof v === "number" || typeof v === "boolean") valStr = String(v);
      else valStr = JSON.stringify(v);
      parts.push(`${k}=${valStr}`);
      if (parts.length >= 2) break;
    }
    return parts.join("  ");
  }
  if (typeof rawArgs === "string") return rawArgs.trim();
  return "";
}

function detectToolOutputTone(content) {
  if (content === undefined || content === null || content === "") return { label: "已返回", tone: "teal" };
  const parsed = safeJsonParse(content);
  if (parsed && typeof parsed === "object") {
    if (parsed.error || parsed.ok === false || parsed.success === false) {
      return { label: "异常", tone: "err" };
    }
    const st = String(parsed.status || "").toLowerCase();
    if (/^(err|error|fail|failed|timeout)$/.test(st)) {
      return { label: parsed.status, tone: "err" };
    }
  }
  return { label: "已返回", tone: "teal" };
}

function observationTone(statusText) {
  const s = String(statusText || "").toLowerCase();
  if (/^(err|error|fail|failed|timeout|denied)$/.test(s)) return "err";
  if (/^(running|pending|queued|working)$/.test(s)) return "warn";
  if (/^(ok|done|completed|success|succeeded)$/.test(s)) return "teal";
  return "neutral";
}

function closureReport(r) {
  const panel = el("section", undefined, "closure-result");
  panel.append(el("strong", r.cell + " · " + (r.post_pass ? "后仿达标" : "后仿未达标")),
    el("p", "待复核 · 未签核  /  LVS " + r.lvs + "  /  DRC " + (r.review?.drc_results ?? "未知") + "  /  筛选 " + r.screening_trials + " 轮"));
  const table = el("table");
  for (const [k,label,scale] of [["","指标",1],["low_freq_gain_db","增益 dB",1],["ugf_hz","UGF MHz",1e6],["phase_margin_deg","相位裕度 °",1],["vout_v","输出 V",1],["idd_a","电流 µA",1e-6]]) {
    const row = el("tr");
    const values = k ? [r.baseline_metrics,r.pre,r.post].map(m=>Number.isFinite(m?.[k]) ? (m[k]/scale).toFixed(k==="vout_v"?3:2) : "—") : ["基线后仿","前仿","后仿"];
    for (const v of [label,...values]) row.append(el(k?"td":"th", v));
    table.append(row);
  }
  panel.append(table, el("p","前后仿偏移 " + (Number.isFinite(r.review?.post_minus_pre_v) ? (1000*r.review.post_minus_pre_v).toFixed(1)+" mV" : "未知") + " · Spectre 警告 " + (r.warnings || []).join(" / ")),el("code",r.run_dir));
  return panel;
}

function buildToolCallCard(call, pairedToolMsg, toolKey) {
  const name = call.function?.name || call.name || "tool_call";
  const rawArgs = call.function?.arguments;
  const detailsEl = el("details", undefined, "tool-card");
  detailsEl.dataset.toolKey = toolKey;
  if (expandedToolCards.has(toolKey)) detailsEl.open = true;

  detailsEl.ontoggle = () => {
    if (detailsEl.open) expandedToolCards.add(toolKey);
    else expandedToolCards.delete(toolKey);
  };

  const summary = document.createElement("summary");
  const chevron = svgIcon("chevron", 13);
  chevron.classList.add("tool-chevron");
  const iconWrap = el("span", undefined, "tool-icon");
  iconWrap.append(svgIcon(classifyToolIcon(name), 14));

  const delegated = name === "delegate_schematic_optimization";
  const result = delegated && safeJsonParse(pairedToolMsg?.content)?.detail?.receipt?.result;
  const previewText = result ? result.iterations + " 次迭代 · " + result.spectre_errors + " 次仿真错误" : summarizeArgs(rawArgs);
  const badge = el("span", undefined, "tool-badge");
  if (pairedToolMsg) {
    const outInfo = detectToolOutputTone(pairedToolMsg.content);
    badge.textContent = outInfo.label;
    badge.dataset.tone = outInfo.tone;
  } else if (pending) {
    badge.textContent = "执行中";
    badge.dataset.tone = "warn";
  } else {
    badge.textContent = "已调用";
    badge.dataset.tone = "neutral";
  }

  summary.append(
    chevron,
    iconWrap,
    el("span", delegated ? "Subagent · 原理图优化" : name, "tool-name"),
    el("span", previewText, "tool-preview"),
    badge
  );

  const body = el("div", undefined, "tool-body");

  if (result) body.append(rawPanel("最优参数与指标", { params: result.best_params, metrics: result.metrics }));

  // Extracted real IC metrics from paired tool output (if present)
  if (pairedToolMsg && pairedToolMsg.content) {
    const metrics = extractIcMetrics(pairedToolMsg.content);
    const strip = renderMetricStrip(metrics);
    if (strip) body.append(strip);
  }

  // Input arguments section
  if (rawArgs !== undefined && rawArgs !== "") {
    const argText = formatPretty(rawArgs);
    const sec = el("div", undefined, "tool-section");
    const head = el("div", undefined, "tool-section-head");
    head.append(el("span", "输入参数", "tool-section-label"), createCopyButton(argText, "复制参数"));
    sec.append(head, el("pre", argText, "code-pre"));
    body.append(sec);
  }

  // Paired tool execution output section
  if (pairedToolMsg && pairedToolMsg.content !== undefined && pairedToolMsg.content !== "") {
    const outText = formatPretty(pairedToolMsg.content);
    const sec = el("div", undefined, "tool-section");
    const head = el("div", undefined, "tool-section-head");
    head.append(el("span", "执行输出", "tool-section-label"), createCopyButton(outText, "复制输出"));
    sec.append(head, el("pre", outText, "code-pre"));
    body.append(sec);
  }

  // Raw JSON inspector (nested details with preserved open state)
  const rawKey = toolKey + ":raw";
  const rawObj = pairedToolMsg ? { tool_call: call, tool_message: pairedToolMsg } : call;
  const rawStr = JSON.stringify(rawObj, null, 2);
  const rawDetails = el("details", undefined, "raw-json-details");
  if (expandedRawJson.has(rawKey)) rawDetails.open = true;
  rawDetails.ontoggle = () => {
    if (rawDetails.open) expandedRawJson.add(rawKey);
    else expandedRawJson.delete(rawKey);
  };
  const rawSummaryText = call.id ? `原始 JSON · ${call.id}` : "原始 JSON";
  const rawHead = el("div", undefined, "tool-section-head");
  rawHead.append(el("span", "完整对象", "tool-section-label"), createCopyButton(rawStr, "复制 JSON"));
  rawDetails.append(
    el("summary", rawSummaryText),
    rawHead,
    el("pre", rawStr, "code-pre")
  );
  body.append(rawDetails);

  detailsEl.append(summary, body);
  return detailsEl;
}

function buildOrphanToolMessageCard(message, toolKey) {
  const detailsEl = el("details", undefined, "tool-card");
  detailsEl.dataset.toolKey = toolKey;
  if (expandedToolCards.has(toolKey)) detailsEl.open = true;
  detailsEl.ontoggle = () => {
    if (detailsEl.open) expandedToolCards.add(toolKey);
    else expandedToolCards.delete(toolKey);
  };

  const summary = document.createElement("summary");
  const chevron = svgIcon("chevron", 13);
  chevron.classList.add("tool-chevron");
  const iconWrap = el("span", undefined, "tool-icon");
  iconWrap.append(svgIcon("receipt", 14));

  const outInfo = detectToolOutputTone(message.content);
  const badge = el("span", outInfo.label, "tool-badge");
  badge.dataset.tone = outInfo.tone;

  summary.append(
    chevron,
    iconWrap,
    el("span", "工具输出", "tool-name"),
    el("span", message.tool_call_id || "", "tool-preview"),
    badge
  );

  const body = el("div", undefined, "tool-body");
  if (message.content) {
    const strip = renderMetricStrip(extractIcMetrics(message.content));
    if (strip) body.append(strip);
    const outText = formatPretty(message.content);
    const head = el("div", undefined, "tool-section-head");
    head.append(el("span", "输出内容", "tool-section-label"), createCopyButton(outText, "复制输出"));
    body.append(head, el("pre", outText, "code-pre"));
  }

  const rawStr = JSON.stringify(message, null, 2);
  const rawDetails = el("details", undefined, "raw-json-details");
  rawDetails.append(el("summary", "原始 JSON"), el("pre", rawStr, "code-pre"));
  body.append(rawDetails);

  detailsEl.append(summary, body);
  return detailsEl;
}

function populateObservationBody(body, data) {
  body.replaceChildren();
  const strip = renderMetricStrip(extractIcMetrics(data));
  if (strip) body.append(strip);
  const jsonStr = JSON.stringify(data, null, 2);
  const sec = el("div", undefined, "tool-section");
  const head = el("div", undefined, "tool-section-head");
  head.append(el("span", "完整回执 JSON", "tool-section-label"), createCopyButton(jsonStr, "复制 JSON"));
  sec.append(head, el("pre", jsonStr, "code-pre"));
  body.append(sec);
}

function buildObservationCard(sessionId, sequence, receipt) {
  const key = sessionId + ":" + sequence;
  const panel = el("details", undefined, "tool-card");
  panel.dataset.receipt = key;

  const summary = document.createElement("summary");
  const chevron = svgIcon("chevron", 13);
  chevron.classList.add("tool-chevron");
  const iconWrap = el("span", undefined, "tool-icon");
  iconWrap.append(svgIcon(classifyToolIcon(receipt.tool), 14));
  const badge = el("span", receipt.status || "recorded", "tool-badge");
  badge.dataset.tone = observationTone(receipt.status);

  summary.append(
    chevron,
    iconWrap,
    el("span", `#${sequence}`, "tool-seq"),
    el("span", receipt.tool || "observation", "tool-name"),
    el("span", "展开按需读取完整回执", "tool-preview"),
    badge
  );

  const body = el("div", undefined, "tool-body");
  const cached = observationCache.get(key);
  let loaded = false;

  if (cached) {
    loaded = true;
    populateObservationBody(body, cached);
  } else {
    body.append(el("pre", "展开以加载完整回执…", "code-pre"));
  }

  panel.append(summary, body);

  panel.ontoggle = async () => {
    if (!panel.open || loaded) return;
    loaded = true;
    body.replaceChildren(el("pre", "正在读取完整回执…", "code-pre"));
    try {
      const result = await api(`/sessions/${encodeURIComponent(sessionId)}/observations/${sequence}`);
      observationCache.set(key, result);
      populateObservationBody(body, result);
    } catch (error) {
      loaded = false;
      body.replaceChildren(el("pre", error.message || "读取回执失败", "code-pre"));
    }
  };

  return panel;
}

// ==========================================================================
// Welcome Empty State
// ==========================================================================

function buildWelcomePanel(history) {
  const panel = el("div", undefined, "welcome-panel");

  const hero = el("div", undefined, "welcome-hero");
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 88 64");
  svg.setAttribute("width", "76");
  svg.setAttribute("height", "56");
  svg.setAttribute("fill", "none");
  svg.classList.add("welcome-schematic");
  svg.setAttribute("aria-hidden", "true");
  const add = (tag, attrs) => {
    const n = document.createElementNS(SVG_NS, tag);
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, String(v));
    svg.appendChild(n);
  };
  // Clean differential MOSFET pair symbol
  add("path", { d: "M10 32h14M24 22v20M28 22v20M28 25h10V12M28 39h10v9", stroke: "#5b9cf6", "stroke-width": "1.5", "stroke-linecap": "round", "stroke-linejoin": "round" });
  add("path", { d: "M78 32H64M64 22v20M60 22v20M60 25H50V12M60 39H50v9", stroke: "#5b9cf6", "stroke-width": "1.5", "stroke-linecap": "round", "stroke-linejoin": "round" });
  add("path", { d: "M38 48h12M44 48v10", stroke: "#3fb9a8", "stroke-width": "1.5", "stroke-linecap": "round" });
  add("circle", { cx: 44, cy: 48, r: 2, fill: "#3fb9a8" });

  const copy = el("div", undefined, "welcome-copy");
  copy.append(
    el("h3", "IC Agent 模拟电路设计工作台"),
    el("p", `当前目标：${targetLabel(history)}。输入设计目标或点击下方任务示例，Agent 将自主调用 Virtuoso、Spectre、Calibre 等工具协同执行。`)
  );
  hero.append(svg, copy);

  const grid = el("div", undefined, "welcome-examples");
  for (const item of EXAMPLE_PROMPTS) {
    const card = el("button", undefined, "example-card");
    card.type = "button";
    card.append(el("span", item.title, "example-title"), el("span", item.desc, "example-desc"));
    card.onclick = () => {
      const msg = byId("message");
      msg.value = item.prompt;
      autoResizeTextarea();
      syncSendButtonState();
      msg.focus();
    };
    grid.append(card);
  }

  panel.append(hero, grid);
  return panel;
}

// ==========================================================================
// Main Transcript Render (Preserves Scroll Position & Open Receipts)
// ==========================================================================

function display(history) {
  const serialized = JSON.stringify(history);
  if (serialized === currentHistory) return;
  currentHistory = serialized;
  currentHistoryObj = history;

  const transcript = byId("history");
  const wasAtEnd = transcript.scrollHeight - transcript.scrollTop - transcript.clientHeight < 48;
  const previousScroll = transcript.scrollTop;

  // Preserve open lazy-loaded observation DOM nodes
  const expandedReceipts = new Map(
    [...transcript.querySelectorAll("details[open][data-receipt]")]
      .map(panel => [panel.dataset.receipt, panel])
  );

  updateContextChrome(history);
  updateDesktop(history);

  const inner = el("div", undefined, "history-inner");
  const messages = history.messages || [];
  const observations = history.tool_observations || [];

  // Pre-index role="tool" messages by tool_call_id to avoid duplicate cards
  const toolMsgById = new Map();
  const consumedToolIndices = new Set();
  let modelStep = 0;
  messages.forEach((msg, idx) => {
    if (msg.role === "tool" && msg.tool_call_id) {
      toolMsgById.set(msg.tool_call_id, { msg, idx });
    }
  });

  let renderedCount = 0;

  messages.forEach((message, msgIdx) => {
    if (message.role === "tool" && message.tool_call_id && consumedToolIndices.has(msgIdx)) {
      return;
    }

    if (message.role === "user") {
      const turn = el("article", undefined, "turn turn-user");
      const head = el("div", undefined, "turn-head");
      head.append(el("span", "你", "turn-role"));
      turn.append(head);
      if (typeof message.content === "string" && message.content) {
        turn.append(el("div", message.content, "turn-user-text"));
      }
      inner.append(turn);
      renderedCount++;
      return;
    }

    if (message.role === "system") {
      const turn = el("article", undefined, "turn turn-system");
      const head = el("div", undefined, "turn-head");
      head.append(el("span", "系统", "turn-role"));
      turn.append(head);
      if (typeof message.content === "string" && message.content) {
        turn.append(el("p", message.content));
      }
      inner.append(turn);
      renderedCount++;
      return;
    }

    if (message.role === "assistant") {
      const turn = el("article", undefined, "turn turn-assistant");
      const head = el("div", undefined, "turn-head");
      head.append(el("span", "IC Agent", "turn-role"));
      const count = message.tool_calls?.length || 0;
      turn.append(rawPanel("模型步骤 " + (++modelStep) + " · 已返回 · " + count + " 个工具调用", message));
      if (typeof message.content === "string" && message.content.trim()) {
        head.append(createCopyButton(message.content, "复制回复"));
      }
      turn.append(head);

      if (typeof message.content === "string" && message.content.trim()) {
        turn.append(renderMarkdown(message.content));
      }

      if (Array.isArray(message.tool_calls) && message.tool_calls.length > 0) {
        const group = el("div", undefined, "tool-group");
        message.tool_calls.forEach((call, callIdx) => {
          let pairedMsg = null;
          if (call.id && toolMsgById.has(call.id)) {
            const match = toolMsgById.get(call.id);
            pairedMsg = match.msg;
            consumedToolIndices.add(match.idx);
          }
          const toolKey = call.id || `${history.id}:tc:${msgIdx}:${callIdx}`;
          group.append(buildToolCallCard(call, pairedMsg, toolKey));
          if (call.function?.name === "run_miller_closure" && pairedMsg?.content) {
            const r = safeJsonParse(pairedMsg.content)?.detail?.receipt?.result;
            if (r?.ok && r.post && r.review) group.append(closureReport(r));
          }
        });
        turn.append(group);
      }

      inner.append(turn);
      renderedCount++;
      return;
    }

    if (message.role === "tool") {
      // Unpaired orphan tool message — still render cleanly
      const toolKey = message.tool_call_id || `${history.id}:orphan:${msgIdx}`;
      inner.append(buildOrphanToolMessageCard(message, toolKey));
      renderedCount++;
      return;
    }

    // Fallback for any custom role
    const turn = el("article", undefined, "turn turn-system");
    turn.append(el("span", message.role || "消息", "turn-role"));
    if (typeof message.content === "string" && message.content) {
      turn.append(el("p", message.content));
    }
    inner.append(turn);
    renderedCount++;
  });

  // Lazy-loaded full observation receipts
  if (observations.length > 0) {
    const obsBlock = el("section", undefined, "observations-block");
    obsBlock.setAttribute("aria-label", "工具执行回执");
    const obsHead = el("div", undefined, "observations-header");
    obsHead.append(
      el("span", `执行回执 (${observations.length})`),
      el("span", "点击展开按需读取完整回执")
    );
    obsBlock.append(obsHead);

    observations.forEach((receipt, index) => {
      const sequence = index + 1;
      const key = history.id + ":" + sequence;
      if (expandedReceipts.has(key)) {
        obsBlock.append(expandedReceipts.get(key));
      } else {
        obsBlock.append(buildObservationCard(history.id, sequence, receipt));
      }
    });
    inner.append(obsBlock);
    renderedCount++;
  }

  if (renderedCount === 0) {
    inner.append(buildWelcomePanel(history));
  }

  // Discreet full session inspector (preserves exact parity with original)
  const inspector = el("details", undefined, "session-inspector");
  inspector.open = inspectorOpen;
  inspector.ontoggle = () => { inspectorOpen = inspector.open; };
  const fullJsonStr = JSON.stringify(history, null, 2);
  const inspBody = el("div", undefined, "session-inspector-body");
  const inspHead = el("div", undefined, "tool-section-head");
  inspHead.append(el("span", "会话原始数据结构", "tool-section-label"), createCopyButton(fullJsonStr, "复制全部 JSON"));
  inspBody.append(inspHead, el("pre", fullJsonStr, "code-pre"));
  inspector.append(el("summary", "完整会话记录 (JSON)"), inspBody);
  inner.append(inspector);

  transcript.replaceChildren(inner);
  transcript.scrollTop = wasAtEnd ? transcript.scrollHeight : previousScroll;
  updateScrollBottomBtn();
}

// ==========================================================================
// Virtuoso Live Workspace (Preserves Exact SSH + Project Binding Rule)
// ==========================================================================

function setDesktopBadge(state, label) {
  desktopState = state;
  const badge = byId("desktop-badge");
  badge.dataset.state = state;
  badge.textContent = label;
}

function updateDesktop(history) {
  const frame = byId("desktop-view");
  const empty = byId("desktop-empty");
  const statusEl = byId("desktop-status");
  const detailEl = byId("desktop-detail");
  const connectHeaderBtn = byId("desktop-connect");
  const connectHeroBtn = byId("desktop-connect-hero");
  const reloadBtn = byId("desktop-reload");
  const disconnectBtn = byId("desktop-disconnect");
  const errBanner = byId("desktop-error-banner");

  history = activeProject ? { project: activeProject.workspace_root, ssh: byId("ssh").value || null } : history;
  byId("pop-desktop").hidden = !history || !desktopConfig?.url ||
    desktopConfig.project !== history.project || (desktopConfig.ssh || null) !== (history.ssh || null);
  if (!history) {
    frame.hidden = true;
    frame.removeAttribute("src");
    empty.hidden = false;
    errBanner.hidden = true;
    connectHeaderBtn.hidden = true;
    connectHeroBtn.hidden = true;
    reloadBtn.hidden = true;
    disconnectBtn.hidden = true;
    statusEl.textContent = "选择会话以查看对应的 Virtuoso。";
    detailEl.textContent = "";
    setDesktopBadge("idle", "未选择");
    return;
  }

  const matches = Boolean(
    desktopConfig &&
    desktopConfig.project === history.project &&
    (desktopConfig.ssh || null) === (history.ssh || null)
  );

  if (!matches) {
    frame.hidden = true;
    frame.removeAttribute("src");
    empty.hidden = false;
    errBanner.hidden = true;
    connectHeaderBtn.hidden = true;
    connectHeroBtn.hidden = true;
    reloadBtn.hidden = true;
    disconnectBtn.hidden = true;
    statusEl.textContent = "这个会话没有绑定 Virtuoso VNC。";
    detailEl.textContent = `当前会话：${targetLabel(history)}`;
    setDesktopBadge("unbound", "未绑定");
    return;
  }

  const isConnectedOrLoading = frame.hasAttribute("src") && !frame.hidden;
  connectHeaderBtn.hidden = isConnectedOrLoading;
  connectHeroBtn.hidden = isConnectedOrLoading;
  reloadBtn.hidden = !isConnectedOrLoading;
  disconnectBtn.hidden = !isConnectedOrLoading;
  detailEl.textContent = targetLabel(history);

  if (!isConnectedOrLoading) {
    empty.hidden = false;
    statusEl.textContent = "此会话有对应的实时 VNC 画面。";
    setDesktopBadge("ready", "可连接");
  }
}

function connectDesktop() {
  if (byId("pop-desktop").hidden) return;
  if (!activeProject && (!desktopConfig?.url || !currentHistoryObj || currentHistoryObj.id !== selected ||
      desktopConfig.project !== currentHistoryObj.project ||
      (desktopConfig.ssh || null) !== (currentHistoryObj.ssh || null))) return;
  const frame = byId("desktop-view");
  byId("desktop-error-banner").hidden = true;
  setDesktopBadge("loading", "载入中");
  frame.src = desktopConfig.url;
  frame.hidden = false;
  byId("desktop-empty").hidden = true;
  byId("desktop-connect").hidden = true;
  byId("desktop-connect-hero").hidden = true;
  byId("desktop-reload").hidden = false;
  byId("desktop-disconnect").hidden = false;
}

function disconnectDesktop() {
  const frame = byId("desktop-view");
  frame.hidden = true;
  frame.removeAttribute("src");
  byId("desktop-error-banner").hidden = true;
  updateDesktop(currentHistoryObj);
}

byId("desktop-connect").onclick = () => connectDesktop();
byId("desktop-connect-hero").onclick = () => connectDesktop();
byId("desktop-reload").onclick = () => connectDesktop();
byId("desktop-retry").onclick = () => connectDesktop();
byId("desktop-disconnect").onclick = disconnectDesktop;

byId("desktop-view").addEventListener("load", () => {
  if (!byId("desktop-view").hasAttribute("src")) return;
  byId("desktop-error-banner").hidden = true;
  setDesktopBadge("connected", "已载入");
});

byId("desktop-view").addEventListener("error", () => {
  if (!byId("desktop-view").hasAttribute("src")) return;
  byId("desktop-error-banner").hidden = false;
  setDesktopBadge("error", "连接异常");
});

byId("desktop-fullscreen").onclick = async () => {
  const pane = byId("desktop");
  if (document.fullscreenElement === pane) {
    await document.exitFullscreen().catch(() => {});
    return;
  }
  if (pane.requestFullscreen) {
    try {
      await pane.requestFullscreen();
      return;
    } catch {
      // Fallback to CSS maximize if fullscreen API is denied
    }
  }
  pane.classList.toggle("is-maximized");
};

byId("desktop-collapse").onclick = () => setLayoutMode("chat");

// ==========================================================================
// Sessions & Live Polling
// ==========================================================================

async function refreshLive() {
  const id = selected;
  if (!id || refreshing || document.hidden) return;
  refreshing = true;
  try {
    const history = await api("/sessions/" + encodeURIComponent(id));
    if (selected !== id) return;
    display(history);
  } catch {
    // Transient read retried on next tick without interrupting current turn.
  } finally {
    refreshing = false;
  }
}

async function loadHistory(id) {
  const history = await api("/sessions/" + encodeURIComponent(id));
  selected = id;
  byId("sessions").querySelectorAll("button.session").forEach(button => {
    button.setAttribute("aria-current", String(button.dataset.id === selected));
  });
  display(history);
  syncSendButtonState();
  return history;
}

function renderSessionList() {
  const query = byId("session-search").value.trim().toLowerCase();
  byId("clear-search").hidden = !query;

  const filtered = query
    ? sessionsCache.filter(s => {
        const hay = `${s.id} ${s.ssh || "本机"} ${s.project || ""}`.toLowerCase();
        return hay.includes(query);
      })
    : sessionsCache;

  byId("session-count").textContent = query
    ? `${filtered.length}/${sessionsCache.length}`
    : String(sessionsCache.length);

  if (filtered.length === 0) {
    const msg = sessionsCache.length === 0
      ? "暂无会话，点击上方「新建会话」开始。"
      : "未找到匹配的会话。";
    byId("sessions").replaceChildren(el("p", msg, "sidebar-empty"));
    return;
  }

  const buttons = filtered.map(session => {
    const button = el("button", undefined, "session");
    button.type = "button";
    button.dataset.id = session.id;
    button.disabled = pending;
    button.setAttribute("aria-current", String(session.id === selected));
    button.title = `${session.id}\n${targetLabel(session)}`;

    const topRow = el("div", undefined, "session-row-top");
    topRow.append(
      el("span", session.id, "session-id"),
      el("span", session.ssh || "本机", "session-ssh-tag")
    );
    const pathEl = el("span", session.project || "未指定工程目录", "session-target");

    button.append(topRow, pathEl);
    button.onclick = () => perform(async () => {
      await loadHistory(session.id);
      status("");
      if (window.innerWidth <= 1120) setSidebarOpen(false);
    });
    return button;
  });

  byId("sessions").replaceChildren(...buttons);
}

async function listSessions() {
  const sessions = await api("/sessions");
  sessionsCache = sessions.filter(session => (session.project_id ?? null) === (activeProject?.id ?? null));
  renderSessionList();

  if (selected && sessionsCache.some(session => session.id === selected)) {
    await loadHistory(selected);
  } else if (sessionsCache.length) {
    await loadHistory(sessionsCache[0].id);
  } else {
    selected = "";
    currentHistory = "";
    currentHistoryObj = null;
    updateContextChrome(null);
    updateDesktop(null);
    const emptyBox = el("div", undefined, "welcome-panel");
    const copy = el("div", undefined, "welcome-copy");
    copy.append(
      el("h3", "尚未创建设计会话"),
      el("p", "点击左侧「新建会话」，指定 SSH 目标与模拟电路工程目录以开始协作。")
    );
    const cta = el("button", "新建会话", "btn btn-primary");
    cta.type = "button";
    cta.style.alignSelf = "flex-start";
    cta.onclick = () => openModal("create-modal", byId("project"));
    emptyBox.append(copy, cta);
    byId("history").replaceChildren(emptyBox);
    status("创建会话以开始对话。");
    syncSendButtonState();
  }
}

async function perform(action) {
  if (pending) return;
  setPending(true);
  try {
    await action();
  } catch (error) {
    status(error.message || "操作失败", true);
  } finally {
    setPending(false);
  }
}

// ==========================================================================
// Skills Market Drawer
// ==========================================================================

function marketStatus(message, error = false) {
  const node = byId("market-status");
  node.textContent = message || "";
  node.classList.toggle("error", Boolean(error));
}

function renderSkills() {
  const query = byId("market-search").value.trim().toLowerCase();
  const filtered = query
    ? skillsCache.filter(s => `${s.name} ${s.description || ""}`.toLowerCase().includes(query))
    : skillsCache;

  const installedCount = skillsCache.filter(s => s.installed).length;
  const badge = byId("market-badge");
  badge.textContent = String(installedCount);
  badge.hidden = installedCount === 0;

  if (filtered.length === 0) {
    byId("market-skills").replaceChildren(
      el("p", skillsCache.length ? "没有匹配的技能。" : "暂无可用技能。", "sidebar-empty")
    );
    return;
  }

  const cards = filtered.map(skill => {
    const card = el("article", undefined, "skill-card");
    const head = el("div", undefined, "skill-card-head");
    const badges = el("div", undefined, "skill-badges");

    const sourceText = skill.source === "bundled" ? "内置" : "本地";
    const sourceBadge = el("span", sourceText, "tool-badge");
    const stateBadge = el("span", skill.installed ? "已安装" : "未安装", "tool-badge");
    stateBadge.dataset.tone = skill.installed ? "ok" : "neutral";
    badges.append(sourceBadge, stateBadge);

    const labels = [skill.version && "v" + skill.version, skill.trust_level,
      ...(skill.pdk_support || []), ...(skill.permissions || []),
      ...(skill.missing_capabilities || []).map(c => "缺少 " + c)];
    for (const label of labels.filter(Boolean)) badges.append(el("span", label, "tool-badge"));
    head.append(el("h3", skill.name, "skill-name"), badges);
    card.append(head, el("p", skill.description || "", "skill-desc"));

    const doc = el("details", null, "trace-item");
    doc.append(el("summary", "SKILL.md"));
    doc.ontoggle = async () => {
      if (!doc.open || doc.childElementCount > 1) return;
      try {
        const detail = await api("/skills/" + encodeURIComponent(skill.name));
        doc.append(el("pre", detail.markdown, "code-pre"));
      } catch (error) { marketStatus(error.message, true); }
    };
    card.append(doc);
    if (skill.installed || skill.source === "bundled") {
      const foot = el("div", undefined, "skill-card-foot");
      const label = skill.installed ? "卸载" : "安装";
      const button = el("button", label, skill.installed ? "btn btn-danger-ghost btn-xs" : "btn btn-primary btn-xs");
      button.type = "button";
      button.disabled = marketPending;
      button.setAttribute("aria-label", `${label} ${skill.name}`);
      button.onclick = () => updateMarket({ name: skill.name, installed: skill.installed });
      if (skill.installed) {
        const use = el("button", "使用技能", "btn btn-primary btn-xs");
        use.onclick = () => {
          if (!selected || pending) return marketStatus("请先选择空闲会话。", true);
          const input = byId("message");
          input.value = "请使用技能 " + skill.name + " 完成以下任务：" + input.value;
          closeModal("market", false);
          input.dispatchEvent(new Event("input"));
          input.focus();
        };
        foot.append(use);
      }
      foot.append(button);
      card.append(foot);
    }
    return card;
  });

  byId("market-skills").replaceChildren(...cards);
}

async function listSkills() {
  const skills = await api("/skills");
  skillsCache = Array.isArray(skills) ? skills : [];
  renderSkills();
  return skillsCache.length;
}

async function updateMarket(skill) {
  if (marketPending) return;
  marketPending = true;
  const buttons = byId("market").querySelectorAll("button");
  buttons.forEach(button => {
    if (!button.dataset.close) button.disabled = true;
  });
  marketStatus("正在更新技能市场…");
  let success = "";
  try {
    if (skill) {
      const action = skill.installed ? "remove" : "install";
      await api("/skills/" + action, { name: skill.name });
      success = `${skill.installed ? "已卸载" : "已安装"} ${skill.name}。`;
    }
    const count = await listSkills();
    marketStatus(success || (count ? "" : "暂无可用技能。"));
  } catch (error) {
    marketStatus(success ? `${success} 刷新失败：${error.message}` : error.message, true);
  } finally {
    marketPending = false;
    byId("market").querySelectorAll("button").forEach(button => { button.disabled = false; });
    renderSkills();
  }
}

// ==========================================================================
// Connection, Forms & Modals
// ==========================================================================

async function connect() {
  const [defaults, registry] = await Promise.all([api("/defaults"), api("/projects")]);
  const previous = activeProject?.id;
  desktopOrigins ??= new Set([...registry.projects.map(p => p.novnc_url), defaults.desktop?.url]
    .filter(url => url && URL.canParse(url)).map(url => new URL(url).origin));
  renderProjects(registry);
  if (previous !== activeProject?.id) {
    drafts.set(previous, byId("message").value);
    byId("message").value = drafts.get(activeProject?.id) || "";
    autoResizeTextarea();
    selected = "";
    currentHistory = "";
    currentHistoryObj = null;
    byId("history").replaceChildren();
    byId("sessions").replaceChildren();
    byId("session-search").value = "";
    updateContextChrome(null);
  }
  disconnectDesktop();
  desktopConfig = defaults.desktop;
  byId("ssh").value = defaults.ssh || "";
  byId("project").value = activeProject?.workspace_root || defaults.project || "";
  if (activeProject?.novnc_url && /^https?:\/\//i.test(activeProject.novnc_url)) {
    desktopConfig = { url: activeProject.novnc_url, project: activeProject.workspace_root, ssh: defaults.ssh };
  }
  if (desktopConfig?.url && !["localhost", "127.0.0.1", "[::1]"].includes(location.hostname)) {
    const url = new URL(desktopConfig.url);
    if (url.protocol === "http:" && url.hostname === "127.0.0.1" && url.port) {
      const prefix = "novnc/" + url.port;
      url.searchParams.set("path", prefix + "/websockify");
      desktopConfig.url = "/" + prefix + url.pathname + url.search + url.hash;
    }
  }
  updateDesktop(null);
  if (activeProject && desktopConfig?.project === activeProject.workspace_root) connectDesktop();
  closeModal("access-modal", false);
  byId("token").value = "";
  status("");
  byId("open-market").hidden = false;
  byId("sidebar-market-btn").hidden = false;
  await Promise.all([listSessions(), updateMarket()]);
}

function openModal(id, focusTarget) {
  const modal = byId(id);
  if (!modal || !modal.hidden) return;
  lastFocusedBeforeModal = document.activeElement;
  modal.hidden = false;
  requestAnimationFrame(() => {
    if (focusTarget) focusTarget.focus();
  });
}

function closeModal(id, restoreFocus = true) {
  if (id === "access-modal" && loginRequired) return;
  const modal = byId(id);
  if (!modal || modal.hidden) return;
  modal.hidden = true;
  if (restoreFocus && lastFocusedBeforeModal && typeof lastFocusedBeforeModal.focus === "function") {
    lastFocusedBeforeModal.focus();
    lastFocusedBeforeModal = null;
  }
}

document.querySelectorAll("[data-close]").forEach(btn => {
  btn.onclick = () => closeModal(btn.dataset.close);
});

["create-modal", "access-modal", "market"].forEach(id => {
  const overlay = byId(id);
  overlay.addEventListener("click", event => {
    if (event.target === overlay) closeModal(id);
  });
});

byId("open-create").onclick = () => openModal("create-modal", byId("project"));
byId("open-market").onclick = () => openModal("market", byId("market-search"));
byId("sidebar-market-btn").onclick = () => {
  if (window.innerWidth <= 1120) setSidebarOpen(false);
  openModal("market", byId("market-search"));
};

byId("toggle-token-visibility").onclick = () => {
  const input = byId("token");
  input.type = input.type === "password" ? "text" : "password";
};

byId("access").onsubmit = async event => {
  event.preventDefault();
  try {
    await api("/auth/login", { token: byId("token").value.trim() });
    location.reload();
  } catch (error) {
    byId("login-error").textContent = error.message;
    byId("token").select();
  }
};
byId("logout").onclick = () => perform(async () => {
  await api("/auth/logout", {});
  location.reload();
});

byId("refresh").onclick = () => perform(async () => {
  status("");
  await listSessions();
});

byId("refresh-market").onclick = () => updateMarket();
byId("session-search").addEventListener("input", renderSessionList);
byId("clear-search").onclick = () => {
  byId("session-search").value = "";
  renderSessionList();
  byId("session-search").focus();
};
byId("market-search").addEventListener("input", renderSkills);

byId("copy-target").onclick = async () => {
  if (!currentHistoryObj?.project) return;
  try {
    await copyText(currentHistoryObj.project);
    status("已复制工程路径。");
    setTimeout(() => { if (byId("status").textContent === "已复制工程路径。") status(""); }, 1500);
  } catch { /* ignore */ }
};

byId("session-id-pill").onclick = async () => {
  if (!selected) return;
  try {
    await copyText(selected);
    const pill = byId("session-id-pill");
    const prev = pill.textContent;
    pill.textContent = "已复制 ID";
    setTimeout(() => { if (selected) pill.textContent = prev; }, 1200);
  } catch { /* ignore */ }
};

byId("create").onsubmit = event => {
  event.preventDefault();
  perform(async () => {
    const created = await api("/sessions", {
      ssh: byId("ssh").value.trim(),
      project: byId("project").value.trim(),
    });
    closeModal("create-modal", false);
    selected = created.id;
    await listSessions();
    status("");
    if (window.innerWidth <= 1120) setSidebarOpen(false);
    byId("message").disabled = false;
    byId("message").focus();
  });
};

// ==========================================================================
// Composer Auto-Resize, IME Protection & Submit
// ==========================================================================

function autoResizeTextarea() {
  const ta = byId("message");
  ta.style.height = "auto";
  ta.style.height = Math.min(ta.scrollHeight, 200) + "px";
}

const messageEl = byId("message");
byId("miller-demo").onclick = () => {
  messageEl.value = "完成当前 SMIC55 Miller 运放的独立候选闭环，保留基线。目标为增益 ≥65 dB、单位增益带宽 ≥20 MHz、相位裕度 ≥50°、输出静态电压 0.45–0.75 V。只用这五个工具：inspect_miller_baseline 读取基线，simulate_miller_candidate 自选尺寸并前仿（最多三个候选），build_miller_layout 用选定候选生成并回读 OA，extract_miller_layout 做 LVS 和 PEX，simulate_miller_extracted 做后仿。后三步各传上一步成功回执的 sequence。根据后仿决定是否尝试第二个独立版图候选，最多生成两个版图。报告候选、实测指标和达标情况。";
  autoResizeTextarea();
  syncSendButtonState();
  messageEl.focus();
};

messageEl.addEventListener("compositionstart", () => { isComposing = true; });
messageEl.addEventListener("compositionend", () => { isComposing = false; });
messageEl.addEventListener("input", () => {
  autoResizeTextarea();
  syncSendButtonState();
});

messageEl.addEventListener("keydown", event => {
  if (event.key === "Enter" && !event.shiftKey) {
    if (isComposing || event.isComposing || event.keyCode === 229) return;
    event.preventDefault();
    if (!pending && selected && messageEl.value.trim()) {
      const form = byId("send");
      if (form.requestSubmit) form.requestSubmit();
      else form.dispatchEvent(new Event("submit", { cancelable: true }));
    }
  }
});

byId("send").onsubmit = event => {
  event.preventDefault();
  perform(async () => {
    const message = byId("message").value.trim();
    if (!message || !selected) return;
    status("Agent 正在处理…");
    const resume = message === "/resume";
    const path = "/sessions/" + encodeURIComponent(selected) + (resume ? "/resume" : "/messages");
    let reply;
    let failure;
    try {
      const result = await api(path, resume ? {} : { message });
      reply = result.reply;
      byId("message").value = "";
      autoResizeTextarea();
    } catch (error) {
      failure = error;
    }
    try {
      await loadHistory(selected);
    } catch (error) {
      if (reply !== undefined) {
        const fallback = el("article", undefined, "turn turn-assistant");
        fallback.append(el("span", "本轮结果", "turn-role"), renderMarkdown(reply));
        const host = byId("history").querySelector(".history-inner") || byId("history");
        host.append(fallback);
      }
      throw new Error(
        [failure?.message, "历史刷新失败：" + error.message].filter(Boolean).join("。")
      );
    }
    if (failure) throw failure;
    status("");
  });
};

// Scroll-to-bottom helper
function updateScrollBottomBtn() {
  const t = byId("history");
  const farFromBottom = t.scrollHeight - t.scrollTop - t.clientHeight > 140;
  byId("scroll-bottom-btn").hidden = !farFromBottom;
}

byId("history").addEventListener("scroll", updateScrollBottomBtn, { passive: true });
byId("scroll-bottom-btn").onclick = () => {
  const t = byId("history");
  t.scrollTo({ top: t.scrollHeight, behavior: "smooth" });
};

// ==========================================================================
// Layout Switching, Sidebar Toggle & Drag-Resizable Splitters
// ==========================================================================

function setLayoutMode(mode) {
  const wb = byId("workbench");
  wb.dataset.layout = mode;
  document.querySelectorAll(".layout-btn").forEach(btn => {
    btn.setAttribute("aria-pressed", String(btn.dataset.layout === mode));
  });
}

document.querySelectorAll(".layout-btn").forEach(btn => {
  btn.onclick = () => setLayoutMode(btn.dataset.layout);
});

function setSidebarOpen(open) {
  const wb = byId("workbench");
  wb.dataset.sidebar = open ? "open" : "collapsed";
  byId("toggle-sidebar").setAttribute("aria-expanded", String(open));
  byId("sidebar-backdrop").hidden = !(open && window.innerWidth <= 1120);
}

byId("toggle-sidebar").onclick = () => {
  const isOpen = byId("workbench").dataset.sidebar !== "collapsed";
  setSidebarOpen(!isOpen);
};
byId("sidebar-backdrop").onclick = () => setSidebarOpen(false);

if (window.innerWidth <= 1120) {
  setSidebarOpen(false);
}

window.addEventListener("resize", () => {
  const isOpen = byId("workbench").dataset.sidebar === "open";
  byId("sidebar-backdrop").hidden = !(isOpen && window.innerWidth <= 1120);
});

// Resizer drag logic (Left sidebar width & Right Virtuoso ratio)
function setupResizer(handleId, onDelta) {
  const handle = byId(handleId);
  if (!handle) return;

  handle.addEventListener("mousedown", event => {
    event.preventDefault();
    document.body.classList.add("is-resizing");
    handle.classList.add("is-active");
    let lastX = event.clientX;

    const onMove = e => {
      const dx = e.clientX - lastX;
      lastX = e.clientX;
      onDelta(dx, e.clientX);
    };
    const onUp = () => {
      document.body.classList.remove("is-resizing");
      handle.classList.remove("is-active");
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  });

  handle.addEventListener("keydown", event => {
    if (event.key === "ArrowLeft") {
      event.preventDefault();
      onDelta(-20);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      onDelta(20);
    }
  });
}

setupResizer("resizer-left", dx => {
  const root = document.documentElement;
  const current = parseFloat(getComputedStyle(root).getPropertyValue("--sidebar-w")) || 256;
  const next = Math.max(210, Math.min(390, current + dx));
  root.style.setProperty("--sidebar-w", next + "px");
});

setupResizer("resizer-right", dx => {
  const wb = byId("workbench");
  const sidebar = byId("sidebar");
  const sidebarW = wb.dataset.sidebar === "collapsed" || window.innerWidth <= 1120 ? 0 : sidebar.getBoundingClientRect().width;
  const avail = Math.max(400, wb.getBoundingClientRect().width - sidebarW);
  const desktop = byId("desktop");
  const currentW = desktop.getBoundingClientRect().width;
  const nextPct = Math.max(24, Math.min(72, ((currentW - dx) / avail) * 100));
  document.documentElement.style.setProperty("--desktop-ratio", nextPct.toFixed(2) + "%");
});

// Global Keyboard Shortcuts
document.addEventListener("keydown", event => {
  if (event.key === "Escape") {
    if (!byId("create-modal").hidden) { closeModal("create-modal"); return; }
    if (!byId("market").hidden) { closeModal("market"); return; }
    if (!byId("access-modal").hidden) { closeModal("access-modal"); return; }
    if (byId("desktop").classList.contains("is-maximized")) {
      byId("desktop").classList.remove("is-maximized");
      return;
    }
  }
  const mod = event.ctrlKey || event.metaKey;
  if (!mod) return;
  const key = event.key.toLowerCase();
  if (key === "b" && !event.shiftKey) {
    event.preventDefault();
    const isOpen = byId("workbench").dataset.sidebar !== "collapsed";
    setSidebarOpen(!isOpen);
  } else if (key === "k" && !event.shiftKey) {
    event.preventDefault();
    setSidebarOpen(true);
    byId("session-search").focus();
  }
});

let activeProject;
let bridgeStatus;
let desktopOrigins;
const drafts = new Map();

function renderProjects(registry) {
  activeProject = registry.projects.find(p => p.id === registry.active_project);
  byId("project").readOnly = Boolean(activeProject);
  byId("projects").replaceChildren(...registry.projects.map(p => {
    const row = el("div", null, "project-row");
    const open = el("button", p.name, "btn btn-ghost btn-sm");
    open.title = p.workspace_root;
    open.setAttribute("aria-current", String(p === activeProject));
    open.append(el("small", p.pdk_kind.toUpperCase()));
    open.onclick = () => perform(() => openProject(p.id));
    const remove = el("button", "×", "icon-btn");
    remove.title = "注销 " + p.name;
    remove.onclick = () => {
      if (confirm("注销工程「" + p.name + "」？工作目录和历史文件将保留。")) {
        perform(async () => {
          await api("/projects/" + encodeURIComponent(p.id), undefined, "DELETE");
          await connect();
        });
      }
    };
    row.append(open, remove);
    if (p === activeProject && bridgeStatus?.id === p.id) {
      const {configured, reachable, port, error} = bridgeStatus;
      const label = reachable ? `Connected :${port}` : configured ? "Unreachable" : "Not configured";
      const badge = el("small", "Bridge · " + label, "bridge-status");
      badge.title = error || label;
      badge.style.color = reachable ? "#80e5ce" : configured ? "#ffad91" : "#9aaec8";
      row.style.flexWrap = "wrap";
      badge.style.flexBasis = "100%";
      row.append(badge);
    }
    return row;
  }));
}

async function openProject(id) {
  const {bridge} = await api("/projects/" + encodeURIComponent(id) + "/open", {});
  bridgeStatus = {id, ...bridge};
  await connect();
}

byId("add-project").onclick = () => byId("registration").showModal();
byId("register").onsubmit = event => {
  event.preventDefault();
  const form = event.currentTarget;
  perform(async () => {
    const data = Object.fromEntries([...new FormData(form)].map(([k,v]) => [k, v.trim() || null]));
    try {
      const p = await api("/projects", data);
      byId("registration").close();
      form.reset();
      await openProject(p.id);
      // A document's frame-src policy is fixed when the HTML is served.
      if (p.novnc_url && !desktopOrigins.has(new URL(p.novnc_url).origin)) {
        location.reload();
      }
    } catch (error) {
      byId("project-error").textContent = error.message;
      throw error;
    }
  });
};

function rawPanel(label, value) {
  const panel = el("details", null, "trace-item");
  panel.append(el("summary", label), el("pre", JSON.stringify(value, null, 2), "code-pre"));
  return panel;
}

function timeline(trace) {
  const list = el("div", null, "timeline");
  if (trace.error) list.append(el("p", trace.error, "failure"));
  for (const span of trace.spans) {
    const item = rawPanel(span.kind + " · " + span.name, span);
    const failed = span.error || !["ok", "running"].includes(span.status);
    const badge = el("span", span.status + " · " + span.duration_ms + " ms", "tool-badge");
    badge.dataset.tone = failed ? "err" : span.status === "ok" ? "ok" : "warn";
    item.firstChild.append(badge);
    item.classList.toggle("failure", Boolean(failed));
    item.firstChild.after(el("p", span.error || span.summary));
    list.append(item);
  }
  return list;
}

byId("show-traces").onclick = async () => {
  const drawer = byId("traces");
  const host = byId("trace-list");
  drawer.showModal();
  host.textContent = "读取中…";
  try {
    const query = activeProject ? "?project_id=" + encodeURIComponent(activeProject.id) : "";
    const runs = (await api("/traces" + query)).filter(t => t.project_id === (activeProject?.id ?? null));
    host.textContent = runs.length ? "" : "暂无运行记录";
    for (const run of runs) {
      const row = el("details", null, "trace-item");
      const time = new Date(run.started_at / 1e6).toLocaleString();
      row.append(el("summary", time + " · " + run.session_id + " · " + run.status + " · " + run.duration_ms + " ms"));
      row.classList.toggle("failure", run.status === "error");
      const body = el("div");
      row.append(body);
      row.ontoggle = async () => {
        if (!row.open || body.childElementCount) return;
        body.textContent = "读取中…";
        try {
          body.replaceChildren(timeline(await api("/traces/" + encodeURIComponent(run.trace_id))));
        } catch (error) { body.textContent = error.message; }
      };
      host.append(row);
    }
  } catch (error) { host.textContent = error.message; }
};

byId("pop-desktop").onclick = () => window.open(desktopConfig.url, "_blank", "noopener,noreferrer");

document.querySelectorAll("[data-dismiss]").forEach(button => {
  button.onclick = () => button.closest("dialog").close();
});

function badge(text, ok) {
  return el("span", text, "verdict" + (ok == null ? "" : ok ? " good" : " bad"));
}

byId("doctor-open").onclick = async () => {
  const host = byId("checks");
  host.textContent = "检查中…";
  byId("doctor").showModal();
  try {
    const { checks } = await api("/doctor");
    host.replaceChildren(...checks.map(c => {
      const row = el("article");
      row.append(badge(c.detail, c.ok), "  " + c.label);
      if (!c.ok) row.append(el("p", c.hint));
      return row;
    }));
  } catch (e) { host.textContent = e.message; }
};

for (const [title, task] of [
  ["五管 OTA 仿真优化", "确认增益、带宽、功耗指标，建立计划并记录每轮候选及饱和裕量。"],
  ["共源放大器 + PVT 扫描", "确认工艺角、电源和温度范围，比较各角增益及带宽，标出最差点。"],
  ["已有版图 LVS/后仿诊断", "先只读检查当前工程的 LVS 和后仿日志，定位失配并给出复核步骤。"]
]) {
  const button = el("button", title, "btn btn-ghost btn-xs");
  button.type = "button";
  button.onclick = () => {
    const input = byId("message");
    input.value += (input.value ? "\n" : "") + title + "。" + task;
    input.dispatchEvent(new Event("input"));
    input.focus();
  };
  byId("starters").append(button);
}

function showPlan(open) {
  byId("plan-view").hidden = !open;
  byId("plan-open").setAttribute("aria-pressed", String(open));
  byId("history").hidden = byId("send").hidden = open;
}

byId("conversation").onclick = () => showPlan(false);
byId("plan-open").onclick = async () => {
  const id = selected;
  const host = byId("plan-view");
  showPlan(true);
  host.textContent = "读取中…";
  try {
    const ledger = await api("/sessions/" + encodeURIComponent(id) + "/ledger");
    if (id !== selected) return;
    const fields = obj => Object.entries(obj).map(([k,v]) => k + "=" + JSON.stringify(v)).join("\n") || "—";
    const columns = ["方案", "参数", "实测指标", "饱和状态", "结果"];
    const rows = ledger.comparison.ranked.map(c => [
      c.label || c.id, fields(c.params), fields(c.metrics),
      c.out_of_saturation.length ? "未饱和 " + c.out_of_saturation.join(", ") : "全部饱和",
      c.passed ? "通过" : "失败"
    ]);
    const download = el("button", "导出设计报告", "btn btn-primary btn-xs");
    host.replaceChildren(download, el("h3", "设计计划"));
    const list = el("ol");
    for (const s of ledger.steps) {
      const item = el("li");
      item.append(badge(s.status, ({done:true, blocked:false})[s.status]), " " + s.title);
      if (s.note) item.append(el("p", s.note));
      list.append(item);
    }
    host.append(list.children.length ? list : el("p", "尚未记录计划"), el("h3", "候选方案 · 按排名"));
    const table = el("table", null, "md-table");
    [columns, ...rows].forEach((row, i) => {
      const tr = el("tr");
      row.forEach((v,j) => {
        const cell = el(i ? "td" : "th");
        cell.append(i && j === 4 ? badge(v, v === "通过") : v);
        tr.append(cell);
      });
      table.append(tr);
    });
    host.append(rows.length ? table : el("p", "尚未记录候选方案"));
    const project = activeProject;
    download.onclick = () => perform(async () => {
      const query = project ? "?project_id=" + encodeURIComponent(project.id) : "";
      const runs = (await api("/traces" + query)).filter(r => r.session_id === id).slice(0, 10);
      const clean = v => String(v).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/[|\\*`_\[\]]/g, "\\$&").replace(/[\r\n]+/g, " · ");
      const line = r => "| " + r.map(clean).join(" | ") + " |";
      const report = ["# 设计报告", "", "工程 " + clean(project?.name || "本机") + " · 会话 " + clean(id),
        "", "## 设计计划", "", ...ledger.steps.map((s,i) => (i+1) + ". " + clean([s.status,s.title,s.note].filter(Boolean).join(" · "))),
        ledger.steps.length ? "" : "暂无计划", "", "## 候选方案", "", line(columns), line(columns.map(() => "---")), ...rows.map(line),
        "", "## 最近追踪", "", ...runs.map(r => "- " + new Date(r.started_at/1e6).toISOString() + " · " + clean(r.status) + " · " + r.duration_ms + " ms"),
        runs.length ? "" : "暂无追踪"].join("\n");
      const link = el("a");
      link.href = URL.createObjectURL(new Blob([report], {type:"text/markdown;charset=utf-8"}));
      link.download = "design-report-" + id + ".md";
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    });
  } catch (e) { if (id === selected) host.textContent = e.message; }
};

// Boot
perform(async () => {
  const auth = await api("/auth/status");
  loginRequired = auth.auth_required && !auth.authenticated;
  if (loginRequired) return openModal("access-modal", byId("token"));
  byId("logout").hidden = !auth.auth_required;
  await connect();
  setInterval(refreshLive, 1000);
});
