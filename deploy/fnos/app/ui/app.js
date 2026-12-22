"use strict";
const $ = selector => document.querySelector(selector);
const editor = $("#editor"), settings = $("#settings"), form = $("#form");
let state, neighbors = [], editing, timer;

async function api(path, method = "GET", data) {
  const headers = { "X-Wakey-UI": "1" };
  if (data) headers["Content-Type"] = "application/json";
  const response = await fetch("/app/wakey/api/" + path, {
    method, headers, body: JSON.stringify(data), cache: "no-store", redirect: "error",
    signal: AbortSignal.timeout?.(10000)
  }).catch(() => { throw new Error("连接中断，请检查 Wakey 服务并刷新页面。"); });
  if (!response.ok) {
    if (response.status === 429) throw new Error("刚刚发送过唤醒包，请稍后再试。");
    if (response.status === 404) throw new Error("找不到设备，请刷新页面。");
    if (response.status === 422) throw new Error("请检查 IPv4 地址和端口格式，例如 192.168.1.255:9。");
    if ([400, 403, 409, 500, 503].includes(response.status) &&
        response.headers.get("Content-Type")?.startsWith("text/plain")) {
      throw new Error(await response.text());
    }
    throw new Error("操作失败，请重新打开 Wakey 后重试。");
  }
  if (response.status !== 204) return response.json();
}

function message(node, text) {
  node.textContent = text;
  node.hidden = !text;
}

function toast(text) {
  clearTimeout(timer);
  message($("#toast"), text);
  timer = setTimeout(() => { $("#toast").hidden = true; }, 3500);
}

function normalize(mac) {
  return mac.trim().replaceAll("-", ":").toUpperCase();
}

function render(next) {
  state = next;
  $("#count").hidden = false;
  $("#count").textContent = state.devices.length;
  $("#empty").hidden = state.devices.length !== 0;
  $("#devices").replaceChildren();
  for (const device of state.devices) {
    const card = $("#device").content.firstElementChild.cloneNode(true);
    card.querySelector("h3").textContent = device.id;
    const [mac, dest, control] = card.querySelectorAll("dd");
    mac.textContent = normalize(device.mac);
    dest.textContent = device.destination;
    control.textContent = device.control || "未设置";
    const edit = card.querySelector(".edit"), wake = card.querySelector(".wake");
    edit.setAttribute("aria-label", "编辑 " + device.id);
    edit.onclick = () => openEditor(device);
    wake.setAttribute("aria-label", "唤醒 " + device.id);
    wake.onclick = async () => {
      wake.disabled = true;
      try {
        await api("devices/" + encodeURIComponent(device.id) + "/wake", "POST");
        toast("已向 " + device.id + " 发送唤醒包");
      } catch (err) {
        toast(err.message);
      } finally {
        wake.disabled = false;
      }
    };
    $("#devices").append(card);
  }
  showNeighbors();
}

function showNeighbors() {
  $("#neighbors").replaceChildren();
  for (const item of neighbors) {
    const row = $("#neighbor").content.firstElementChild.cloneNode(true);
    row.querySelector("b").textContent = item.ip;
    row.querySelector("code").textContent = item.mac;
    row.querySelector(".nic").textContent = item.interface;
    if (state.devices.some(device => normalize(device.mac) === item.mac)) {
      row.disabled = true;
      row.querySelector(".choose").textContent = "已添加";
    }
    row.onclick = () => openEditor(null, item);
    $("#neighbors").append(row);
  }
}

async function refresh() {
  $("#refresh").disabled = true;
  $("#neighbors").replaceChildren();
  message($("#message"), "正在读取设备…");
  try {
    neighbors = await api("neighbors");
    message($("#message"), neighbors.length ? "" : "暂无记录。让电脑通过有线网络访问一次 NAS 后刷新，或手动添加。");
  } catch (err) {
    neighbors = [];
    message($("#message"), err.message);
  } finally {
    showNeighbors();
    $("#refresh").disabled = false;
  }
}

function suggestId(mac) {
  const base = "pc-" + mac.replaceAll(":", "").slice(-6).toLowerCase();
  let id = base, index = 2;
  while (state.devices.some(d => d.id === id)) id = base + "-" + index++;
  return id;
}

function choose(item) {
  const id = $("#id"), ctrl = $("#control");
  if (!editing && (!id.value || id.value === id.dataset.suggested)) {
    id.value = id.dataset.suggested = item ? suggestId(item.mac) : "";
  }
  $("#mac").value = item?.mac || "";
  $("#destination").value = (item?.broadcast || "255.255.255.255") + ":9";
  ctrl.placeholder = (item?.ip || "192.168.1.20") + ":8788";
  // A previous computer's agent must not follow a newly selected network card.
  ctrl.value = "";
}

function openEditor(device, item) {
  form.reset();
  editing = device;
  message($("#editor [role=alert]"), "");
  $("#editor-title").textContent = device ? "编辑设备" : "添加设备";
  $("#remove").hidden = !device;
  $("#advanced").open = !!device;
  $("#id").dataset.suggested = "";
  const select = $("#source");
  select.replaceChildren(new Option("手动填写", ""));
  const options = neighbors;
  select.onchange = () => choose(options[select.value]);
  options.forEach((n, i) => select.add(new Option(n.ip + " · " + n.mac + " · " + n.interface, i)));
  $("#source-label").hidden = !neighbors.length;
  if (device) {
    for (const key of ["id", "mac", "destination", "control"]) $("#" + key).value = device[key] || "";
    item = neighbors.find(n => n.mac === normalize(device.mac));
    $("#control").placeholder = (item?.ip || "192.168.1.20") + ":8788";
  } else {
    choose(item);
  }
  if (item) select.value = String(neighbors.indexOf(item));
  editor.showModal();
}

$("#mac").oninput = () => {
  const mac = normalize($("#mac").value);
  $("#source").value = "";
  if (!editing && !$("#advanced").open) {
    const match = neighbors.find(n => normalize(n.mac) === mac);
    if (match) choose(match);
  }
};
$("#destination").oninvalid = () => { $("#advanced").open = true; };

async function save(devices, result) {
  const buttons = form.querySelectorAll("button");
  buttons.forEach(b => { b.disabled = true; });
  try {
    render(await api("devices", "PUT", { revision: state.revision, devices }));
    editor.close();
    toast(result);
  } catch (err) {
    $("#advanced").open = true;
    message($("#editor [role=alert]"), err.message);
  } finally {
    buttons.forEach(b => { b.disabled = false; });
  }
}

form.onsubmit = event => {
  event.preventDefault();
  const id = $("#id").value, mac = normalize($("#mac").value);
  const error = $("#editor [role=alert]");
  if (state.devices.some(d => d !== editing && d.id === id)) return message(error, "设备 ID 已被使用。");
  if (!/^[0-9A-F][02468ACE](:[0-9A-F]{2}){5}$/.test(mac) || mac === "00:00:00:00:00:00") {
    return message(error, "请输入有效的单播 MAC 地址，例如 02:AB:CD:EF:01:23。");
  }
  if (state.devices.some(d => d !== editing && normalize(d.mac) === mac) && normalize(editing?.mac || "") !== mac) {
    return message(error, "该 MAC 地址已添加，请编辑原设备。");
  }
  const entry = { id, mac, destination: $("#destination").value.trim() };
  if ($("#control").value.trim()) entry.control = $("#control").value.trim();
  const devices = editing ? state.devices.map(d => d === editing ? entry : d) : [...state.devices, entry];
  save(devices, editing ? "设备设置已保存" : "已添加 " + id);
};

$("#remove").onclick = () => {
  if (confirm("从 Wakey 移除 " + editing.id + "？手机将无法再通过此桥接控制它。")) {
    save(state.devices.filter(d => d !== editing), "设备已移除");
  }
};

function hideToken() {
  $("#token").value = "";
  $("#reveal").textContent = "显示";
  message($("#settings [role=alert]"), "");
}

async function tokenAction(action) {
  const buttons = settings.querySelectorAll("button");
  buttons.forEach(b => { b.disabled = true; });
  try {
    hideToken();
    if (action === "rotate") {
      render(await api("token/rotate", "POST", { revision: state.revision }));
      settings.close();
      toast("已重新生成，请在所有客户端更新令牌");
      return;
    }
    const { token } = await api("token", "POST");
    if (!settings.open) return;
    if (action === "copy") {
      try {
        await navigator.clipboard.writeText(token);
        settings.close();
        toast("已复制桥接令牌");
        return;
      } catch {
        message($("#settings [role=alert]"), "浏览器不允许自动复制。已选中令牌，请手动复制。");
      }
    }
    $("#token").value = token;
    $("#reveal").textContent = "隐藏";
    if (action === "copy") $("#token").select();
  } catch (err) {
    message($("#settings [role=alert]"), err.message);
  } finally {
    buttons.forEach(b => { b.disabled = false; });
  }
}

document.querySelectorAll(".close").forEach(b => { b.onclick = () => b.closest("dialog").close(); });
for (const dialog of [settings, editor]) {
  dialog.oncancel = event => { if (dialog.querySelector("button:disabled")) event.preventDefault(); };
}
settings.onclose = hideToken;
$("#pair").onclick = () => settings.showModal();
$("#reveal").onclick = () => $("#token").value ? hideToken() : tokenAction("reveal");
$("#copy").onclick = () => tokenAction("copy");
$("#rotate").onclick = () => {
  if (confirm("重新生成后，所有使用旧令牌的客户端都会立即断开。确定继续？")) tokenAction("rotate");
};
$("#refresh").onclick = refresh;
$("#manual").onclick = () => openEditor(null);

api("state").then(data => {
  render(data);
  $("#status").hidden = false;
  $("#manual").disabled = $("#pair").disabled = false;
  refresh();
}).catch(err => message($("#error"), err.message));
