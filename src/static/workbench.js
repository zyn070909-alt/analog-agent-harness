"use strict";

const byId = id => document.getElementById(id);
let token = "";
let selected = "";
let pending = false;
let marketPending = false;
let desktopConfig = null;
let currentHistory = "";
let refreshing = false;

function status(message, error = false) {
  byId("status").textContent = message;
  byId("status").classList.toggle("error", error);
}

async function api(path, body) {
  const headers = {};
  if (token) headers.Authorization = "Bearer " + token;
  if (body !== undefined) headers["Content-Type"] = "application/json";
  const response = await fetch("/api" + path, {
    headers,
    method: body === undefined ? "GET" : "POST",
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (response.status === 401) byId("access").hidden = false;
  const value = await response.json();
  if (!response.ok) throw new Error(value.error || "请求失败");
  return value;
}

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

function details(label, data) {
  const node = element("details");
  node.append(element("summary", label), element("pre", JSON.stringify(data, null, 2)));
  return node;
}

function targetLabel(session) {
  return [session.ssh || "本机", session.project].filter(Boolean).join(" · ");
}

function setPending(value) {
  pending = value;
  document.querySelectorAll("#create button, #refresh, #sessions button").forEach(button => {
    button.disabled = value;
  });
  byId("message").disabled = value || !selected;
  byId("send-button").disabled = value || !selected;
}

function display(history) {
  const serialized = JSON.stringify(history);
  if (serialized === currentHistory) return;
  currentHistory = serialized;
  const transcript = byId("history");
  const wasAtEnd = transcript.scrollHeight - transcript.scrollTop - transcript.clientHeight < 48;
  const previousScroll = transcript.scrollTop;
  const expanded = new Map([...transcript.querySelectorAll("details[open][data-receipt]")]
    .map(panel => [panel.dataset.receipt, panel]));
  byId("target").textContent = targetLabel(history);
  updateDesktop(history);
  const nodes = [];
  for (const message of history.messages || []) {
    const node = element("article");
    const labels = { user: "你", assistant: "Agent", tool: "工具回执", system: "系统" };
    node.append(element("h3", labels[message.role] || message.role));
    if (message.role === "tool" && message.content) {
      node.append(details("工具输出", message.content));
    } else if (typeof message.content === "string" && message.content) {
      node.append(element("p", message.content));
    }
    if (message.tool_calls) {
      const names = message.tool_calls.map(call => call.function?.name).filter(Boolean);
      node.append(details(`工具调用 · ${names.join("、")}`, message.tool_calls));
    }
    if (message.tool_call_id) node.append(element("p", message.tool_call_id, "session-id"));
    nodes.push(node);
  }
  for (const [index, receipt] of (history.tool_observations || []).entries()) {
    const sequence = index + 1;
    const key = history.id + ":" + sequence;
    if (expanded.has(key)) {
      nodes.push(expanded.get(key));
      continue;
    }
    const panel = element("details");
    panel.dataset.receipt = key;
    const contents = element("pre");
    panel.append(element("summary", `回执 ${sequence} · ${receipt.tool} · ${receipt.status}`), contents);
    let loaded = false;
    panel.ontoggle = async () => {
      if (!panel.open || loaded) return;
      loaded = true;
      contents.textContent = "正在读取完整回执";
      try {
        const result = await api(`/sessions/${encodeURIComponent(history.id)}/observations/${sequence}`);
        contents.textContent = JSON.stringify(result, null, 2);
      } catch (error) {
        contents.textContent = error.message;
        loaded = false;
      }
    };
    nodes.push(panel);
  }
  if (nodes.length === 0) nodes.push(element("p", "此会话尚无消息。"));
  nodes.push(details("完整会话记录", history));
  transcript.replaceChildren(...nodes);
  transcript.scrollTop = wasAtEnd ? transcript.scrollHeight : previousScroll;
}

function updateDesktop(history) {
  const matches = desktopConfig?.project === history.project &&
    (desktopConfig?.ssh || null) === (history.ssh || null);
  byId("desktop-connect").hidden = !matches;
  if (!matches) {
    const frame = byId("desktop-view");
    frame.hidden = true;
    frame.removeAttribute("src");
    byId("desktop-status").hidden = false;
  }
  byId("desktop-status").textContent = matches
    ? "此会话有对应的实时 VNC 画面。"
    : "这个会话没有绑定 Virtuoso VNC。";
}

byId("desktop-connect").onclick = () => {
  const frame = byId("desktop-view");
  if (!frame.hasAttribute("src")) frame.src = desktopConfig.url;
  frame.hidden = false;
  byId("desktop-status").hidden = true;
};

async function refreshLive() {
  const id = selected;
  if (!id || refreshing || document.hidden) return;
  refreshing = true;
  try {
    const history = await api("/sessions/" + encodeURIComponent(id));
    if (selected !== id) return;
    display(history);
  } catch {
    // A transient read can be retried without interrupting the turn.
  } finally {
    refreshing = false;
  }
}

async function loadHistory(id) {
  const history = await api("/sessions/" + encodeURIComponent(id));
  selected = id;
  byId("sessions").querySelectorAll("button").forEach(button => {
    button.setAttribute("aria-current", String(button.dataset.id === selected));
  });
  display(history);
  return history;
}

async function listSessions() {
  const sessions = await api("/sessions");
  const buttons = sessions.map(session => {
    const button = element("button", undefined, "session");
    button.type = "button";
    button.dataset.id = session.id;
    button.setAttribute("aria-current", String(session.id === selected));
    button.append(element("span", session.id, "session-id"), element("span", targetLabel(session), "session-target"));
    button.onclick = () => perform(async () => {
      await loadHistory(session.id);
      status("");
    });
    return button;
  });
  byId("sessions").replaceChildren(...buttons);
  if (selected && sessions.some(session => session.id === selected)) {
    await loadHistory(selected);
  } else if (sessions.length) {
    await loadHistory(sessions[0].id);
  } else {
    selected = "";
    byId("history").replaceChildren();
    byId("target").textContent = "";
    status("创建会话以开始对话。");
  }
}

async function perform(action) {
  if (pending) return;
  setPending(true);
  try {
    await action();
  } catch (error) {
    status(error.message, true);
  } finally {
    setPending(false);
  }
}

function marketStatus(message, error = false) {
  byId("market-status").textContent = message;
  byId("market-status").classList.toggle("error", error);
}

async function listSkills() {
  const skills = await api("/skills");
  const cards = skills.map(skill => {
    const card = element("article");
    const source = skill.source === "bundled" ? "内置" : "本地";
    const state = skill.installed ? "已安装" : "未安装";
    card.append(
      element("h3", skill.name),
      element("p", skill.description),
      element("p", `${source} · ${state}`, "skill-source"),
    );
    if (skill.installed || skill.source === "bundled") {
      const label = skill.installed ? "卸载" : "安装";
      const button = element("button", label);
      button.type = "button";
      button.setAttribute("aria-label", `${label} ${skill.name}`);
      button.onclick = () => updateMarket({ name: skill.name, installed: skill.installed });
      card.append(button);
    }
    return card;
  });
  byId("market-skills").replaceChildren(...cards);
  return cards.length;
}

async function updateMarket(skill) {
  if (marketPending) return;
  marketPending = true;
  const buttons = byId("market").querySelectorAll("button");
  buttons.forEach(button => { button.disabled = true; });
  marketStatus("正在更新技能市场");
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
    buttons.forEach(button => { button.disabled = false; });
    marketPending = false;
  }
}

async function connect() {
  const defaults = await api("/defaults");
  desktopConfig = defaults.desktop;
  byId("ssh").value = defaults.ssh || "";
  byId("project").value = defaults.project || "";
  byId("access").hidden = true;
  byId("token").value = "";
  status("");
  byId("market").hidden = false;
  await Promise.all([listSessions(), updateMarket()]);
}

byId("access").onsubmit = event => {
  event.preventDefault();
  token = byId("token").value.trim();
  perform(connect);
};
byId("refresh").onclick = () => perform(async () => {
  status("");
  await listSessions();
});
byId("refresh-market").onclick = () => updateMarket();
byId("create").onsubmit = event => {
  event.preventDefault();
  perform(async () => {
    const created = await api("/sessions", { ssh: byId("ssh").value.trim(), project: byId("project").value.trim() });
    selected = created.id;
    await listSessions();
    status("");
    byId("message").disabled = false;
    byId("message").focus();
  });
};
byId("send").onsubmit = event => {
  event.preventDefault();
  perform(async () => {
    const message = byId("message").value.trim();
    if (!message) return;
    status("Agent 正在处理");
    const path = "/sessions/" + encodeURIComponent(selected) + "/messages";
    let reply;
    let failure;
    try {
      const result = await api(path, { message });
      reply = result.reply;
      byId("message").value = "";
    } catch (error) {
      failure = error;
    }
    try {
      await loadHistory(selected);
    } catch (error) {
      if (reply !== undefined) {
        const resultPanel = element("article");
        resultPanel.append(element("h3", "本轮结果"), element("p", reply));
        byId("history").append(resultPanel);
      }
      throw new Error(
        [failure?.message, "历史刷新失败：" + error.message].filter(Boolean).join("。")
      );
    }
    if (failure) throw failure;
    status("");
  });
};

perform(connect);
setInterval(refreshLive, 1000);
