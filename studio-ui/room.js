// Device credentials are never included in Studio projects or Stream Deck status.
export function lightingControl({ send, esc, ic, modal, dialog, toast, get }) {
  const call = (op, extra = {}) => send("room", { op, ...extra });
  const current = () => get()?.items[get().selected];
  const button = (op, label, cls = "") =>
    '<button type="button" class="' +
    cls +
    '" data-room="' +
    op +
    '">' +
    label +
    "</button>";
  const dot = (c) =>
    '<i class="lampDot" style="background:' + colour(c) + '"></i>';
  const colour = (c) => (/^#[\da-f]{6}$/i.test(c) ? c : "#ed4059");
  const options = (list, value) =>
    list
      .map(
        (x) =>
          "<option " +
          (x == value ? "selected" : "") +
          ">" +
          esc(x) +
          "</option>",
      )
      .join("");
  const input = (name, value, label, attrs = "") =>
    '<label class="field">' +
    label +
    '<input autocomplete="off" name="' +
    name +
    '" value="' +
    esc(value) +
    '" ' +
    attrs +
    "></label>";
  const check = (name, value, label) =>
    '<label class="toggle"><input type="checkbox" name="' +
    name +
    '" ' +
    (value ? "checked" : "") +
    ">" +
    label +
    "</label>";
  const effects = [
    "Static",
    "Rainbow",
    "Colour Cycle",
    "Breathing",
    "Pulse",
    "Ocean",
    "Sunset",
    "Aurora",
    "Strobe (slow)",
    "Strip pattern",
    "Device built-in scene",
  ];
  const range = (name, label, n) =>
    '<label class="field"><div class="row">' +
    label +
    '<span class="spacer"></span><output>' +
    Math.round(n) +
    '%</output></div><input type="range" min="1" max="100" value="' +
    Math.round(n) +
    '" data-lamp="' +
    name +
    '"></label>';
  function render() {
    const r = get(),
      d = current();
    if (!d)
      return '<div class="card"><h2>Genio lighting</h2><p>Open XXII ARGB Studio on Windows to manage Wi-Fi bulbs and strips. Offline preview keeps these devices disconnected.</p></div>';
    const choice =
      d.patternOn && d.effect === "Static" ? "Strip pattern" : d.effect;
    return (
      (r.warning ? '<div class="note bad">' + esc(r.warning) + "</div>" : "") +
      '<div class="row wrap">' +
      r.items
        .map((l, i) =>
          button(
            "select:" + i,
            dot(l.ready && l.power ? l.color : "#555560") +
              esc(l.name) +
              (l.error ? " · !" : ""),
            (i === r.selected ? "active " : "") + "lampTab",
          ),
        )
        .join("") +
      button("add", ic("Plus") + " Add light") +
      "</div>" +
      (!d.ready
        ? '<div class="card hero"><h1>Connect a Genio light</h1><p>' +
          esc(
            d.status ||
              "Add your bulb or strip using its local device details, or import it from TinyTuya.",
          ) +
          '</p><div class="row">' +
          button("edit", "Set up light", "primary") +
          (r.items.length > 1 ? button("remove", "Remove") : "") +
          "</div></div>"
        : '<div class="lampGrid"><div class="card lampMain" style="--lamp:' +
          colour(d.power ? d.color : "#454550") +
          '">' +
          '<div class="row"><h2 class="grow clip">' +
          esc(d.name) +
          "</h2>" +
          button(
            "power",
            ic("Power") + (d.power ? " On" : " Off"),
            d.power ? "primary" : "",
          ) +
          "</div>" +
          '<div class="row"><input aria-label="Light colour" type="color" data-lamp="color" value="' +
          colour(d.color) +
          '">' +
          range("brightness", "Brightness", d.brightness) +
          "</div>" +
          '<label class="field">Effect<select data-lamp="effect">' +
          options(effects, choice) +
          "</select></label>" +
          (choice === "Strip pattern"
            ? button("pattern", "Edit " + esc(d.pattern) + " pattern") +
              "<small>The strip follows one sampled colour at a time.</small>"
            : "") +
          (["Static", "Device built-in scene"].includes(choice)
            ? ""
            : range("speed", "Speed", d.speed) +
              '<label class="toggle"><input type="checkbox" data-lamp="smooth" ' +
              (d.smooth ? "checked" : "") +
              ">Smooth transitions</label>") +
          '<div class="row"><h2 class="grow">Presets</h2>' +
          button("store", "Save current") +
          '</div><div class="row wrap">' +
          d.presets
            .map((p, i) =>
              button("preset:" + i, dot(p.color) + esc(p.name), "grow"),
            )
            .join("") +
          "</div></div>" +
          '<div class="fxStack"><div class="card"><div class="row"><h2 class="grow">Connection</h2>' +
          button("test", "Test") +
          "</div><small>" +
          esc(d.ip) +
          " · Tuya " +
          Number(d.version).toFixed(1) +
          '</small><div class="note ' +
          (d.error ? "bad" : "") +
          '">' +
          esc(d.status || "Ready") +
          '</div><div class="row">' +
          button("edit", "Edit connection", "grow") +
          button("remove", "Remove") +
          "</div></div>" +
          '<div class="card"><h2>Sleep timer</h2><div class="row wrap">' +
          [15, 30, 60]
            .map((n) => button("timer:" + n, n + " min", "grow"))
            .join("") +
          button("custom", "Custom") +
          "</div>" +
          (d.timer
            ? '<div class="row"><span class="grow">' +
              d.timer +
              " min left</span>" +
              button("timer:0", "Cancel") +
              "</div>"
            : "") +
          "</div>" +
          button("options", "Shortcuts & legacy controls") +
          "</div></div>") +
      "<small>Toggle All Lights controls PC Lights and PC Backlight together. If any are on, one press switches everything off. Use Test to refresh a light after changing it elsewhere.</small>"
    );
  }
  let scanning = false;
  function edit(d) {
    scanning = false;
    modal(
      "Genio connection",
      '<div id="genioForm">' +
        input("name", d.name, "Name", 'maxlength="64" required') +
        input("id", d.id, "Device ID", 'maxlength="128" required') +
        input(
          "key",
          "",
          "Local key",
          'type="password" autocomplete="new-password" maxlength="16" placeholder="' +
            (d.hasKey ? "Leave blank to keep saved key" : "16-byte local key") +
            '"',
        ) +
        '<div class="row">' +
        input("ip", d.ip, "Local IP", 'placeholder="192.168.1.10" required') +
        '<label class="field">Protocol<select name="version">' +
        options(["3.3", "3.4", "3.5"], Number(d.version).toFixed(1)) +
        "</select></label></div>" +
        '<div class="row">' +
        button("scan", "Find IP") +
        button("import", "Import devices.json") +
        '</div><small id="genioInfo">Import reads devices.json from your Windows user folder. Enter an ID if it contains multiple devices. Saved keys stay in the local lighting settings file.</small>' +
        '<details><summary>Native scene</summary><div class="row">' +
        input("dps", d.dps ?? "", "DPS", 'type="number" min="1" max="255"') +
        input("scene", d.scene, "Scene value") +
        "</div></details></div>",
      "Save & test",
      (v) => {
        call("save", { ...v, version: +v.version, dps: +v.dps });
        return false;
      },
    );
  }
  function reply(v) {
    const info = dialog.open && dialog.querySelector("#genioInfo");
    if (v?.error) {
      if (info) info.textContent = v.error;
      else toast(v.error);
      return;
    }
    if (info && ["save", "import"].includes(v?.ok)) {
      dialog.close();
      return;
    }
    if (info && v?.scanning) {
      scanning = true;
      info.textContent = "Searching your local network…";
    }
    const found = get()?.scan;
    if (info && scanning && found) {
      scanning = false;
      const fields = dialog.querySelector("form").elements;
      if (found.id === fields.id.value.trim()) {
        if (found.ip) fields.ip.value = found.ip;
        info.textContent = found.message;
      }
    }
  }
  dialog.addEventListener("close", () => {
    const field = dialog.querySelector('#genioForm input[name="key"]');
    if (field) field.value = "";
  });
  document.addEventListener("input", (e) => {
    if (e.target.dataset.lamp && e.target.type === "range")
      e.target.closest("label").querySelector("output").textContent =
        e.target.value + "%";
  });
  document.addEventListener("change", (e) => {
    const t = e.target,
      k = t.dataset.lamp;
    if (k)
      call("set", {
        [k]:
          t.type === "range"
            ? +t.value
            : t.type === "checkbox"
              ? t.checked
              : t.value,
      });
  });
  document.addEventListener("click", (e) => {
    const b = e.target.closest("[data-room]");
    if (!b) return;
    const [op, n] = b.dataset.room.split(":"),
      r = get(),
      d = current();
    if (op === "edit") return edit(d);
    if (op === "power") return call(op, { on: !d.power });
    if (op === "timer") return call(op, { minutes: +n });
    if (op === "custom")
      return modal(
        "Sleep timer",
        input(
          "minutes",
          45,
          "Minutes",
          'type="number" min="1" max="1440" required',
        ),
        "Start",
        (v) => call("timer", { minutes: +v.minutes }),
      );
    if (op === "remove")
      return modal(
        "Remove " + d.name + "?",
        "<p>Remove this light and its saved key from Studio. This leaves its current power unchanged.</p>",
        "Remove",
        () => call(op),
      );
    if (op === "scan" || op === "import") {
      const fields = dialog.querySelector("form").elements;
      return call(op, { id: fields.id.value, ip: fields.ip.value });
    }
    if (op === "store")
      return modal(
        "Save preset",
        '<label class="field">Replace<select name="index">' +
          d.presets
            .map(
              (p, i) =>
                '<option value="' + i + '">' + esc(p.name) + "</option>",
            )
            .join("") +
          "</select></label>" +
          input("name", "", "Preset name", 'required maxlength="32"'),
        "Save",
        (v) => call(op, { index: +v.index, name: v.name }),
      );
    if (op === "pattern")
      return modal(
        "Strip pattern",
        '<select name="pattern">' +
          options(
            ["Rainbow", "Gradient", "Wave", "Chase", "Comet"],
            d.pattern,
          ) +
          "</select>" +
          input(
            "pixels",
            d.pixels,
            "LED count",
            'type="number" min="1" max="300" required',
          ) +
          '<div class="row">' +
          [0, 1, 2]
            .map((i) =>
              input(
                "p" + i,
                colour(d.palette[i]),
                "Colour " + (i + 1),
                'type="color"',
              ),
            )
            .join("") +
          "</div>",
        "Apply",
        (v) =>
          call("set", {
            pattern: v.pattern,
            pixels: +v.pixels,
            palette: [v.p0, v.p1, v.p2],
          }),
      );
    if (op === "options")
      return modal(
        "Shortcuts & legacy controls",
        "<p>These controls follow the selected light.</p>" +
          check("keys", r.keys, "Enable global hotkeys") +
          "<details><summary>Edit hotkeys</summary>" +
          d.shortcuts
            .map((s) =>
              input(
                "binding-" + esc(s.action),
                s.keys,
                esc(s.action.replaceAll("_", " ")),
              ),
            )
            .join("") +
          "</details>" +
          check("bridge", r.bridge, "Legacy Stream Deck bridge") +
          "<small>Optional localhost service on port 18765 for older XXII keys. Local apps can control this light while it is enabled.</small>",
        "Save",
        (v) =>
          call(op, {
            keys: !!v.keys,
            bridge: !!v.bridge,
            bindings: Object.fromEntries(
              d.shortcuts.map((s) => [s.action, v["binding-" + s.action]]),
            ),
          }),
      );
    call(op, { index: +n });
  });
  return { render, reply };
}
