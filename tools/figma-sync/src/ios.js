// The iOS set from registry/ios, as iPhone 15 Pro mockups (393 × 852) of each demo in
// registry/examples/ios. Layers stay editable: rows, switches and bars are auto layout, and every
// color is a theme variable or one of the iOS system colors added as ios/* variables.

const IOS = (() => {
  const W = 393, H = 852, TOP = 59, BOTTOM = 34;
  const body = (s, o = {}) => text(s, { s: 17, ...o });
  const foot = (s, o = {}) => text(s, { s: 13, c: "muted_foreground", ...o });

  /** The status bar, Dynamic Island and home indicator around `content`, on `bg`. */
  const phone = (name, bg, content, overlays = []) => {
    if (sizing.get(content)) sizing.get(content).grow = true;
    const screen = col({ name: "Screen", w: W, h: H, fill: bg, r: 55, clip: true }, [
      row({ name: "Status Bar", w: "fill", h: TOP, p: [6, 32, 0, 42], justify: "between" }, [
        text("9:41", { s: 17, wt: "SemiBold" }),
        row({ gap: 6 }, [icon("WIFI", 17), rect(25, 12, { fill: "foreground", r: 3, name: "Battery" })]),
      ]),
      content,
      ...overlays,
      rect(125, 37, { fill: "ios/black", r: 999, name: "Dynamic Island", abs: [134, 11] }),
      rect(139, 5, { fill: "foreground", r: 999, name: "Home Indicator", abs: [127, H - 13] }),
    ]);
    return col({ name, p: 12, r: 67, fill: "ios/bezel" }, [screen]);
  };

  /** A rounded tile with a white icon, as in Settings. */
  const tile = (ic, color) => row({ name: "Icon", w: 29, h: 29, r: 7, fill: color, justify: "center" }, [icon(ic, 18, "ios/white")]);
  const chevron = () => icon("CHEVRON_RIGHT", 17, "muted_foreground");

  /** ios::switch::Switch: 51 × 31, a white 27pt thumb. */
  const iosSwitch = (on, color = "ios/green", disabled = false) => {
    const track = row({ name: `Switch / ${on ? "On" : "Off"}`, w: 51, h: 31, p: 2, r: 999, justify: on ? "end" : "start",
      fill: on ? color : "foreground", fillO: on ? undefined : 0.09, opacity: disabled ? 0.4 : undefined }, [
      dot(27, "ios/white", { name: "Thumb" }),
    ]);
    track.children[0].effects = SHADOW_MD;
    return track;
  };

  /** ios::list::ListRow. o: icon [name, color], value, chevron, trailing, subtitle, destructive, tinted */
  const listRow = (title, o = {}) => row({ name: `Row / ${title}`, w: "fill", h: o.subtitle ? 60 : 44, p: [0, o.chevron ? 14 : 16, 0, 16], gap: 12 }, [
    o.icon ? tile(...o.icon) : null,
    col({ grow: true, gap: 0 }, [
      body(title, { c: o.destructive ? "destructive" : o.tinted ? "ios/blue" : "foreground" }),
      o.subtitle ? text(o.subtitle, { s: 15, c: "muted_foreground" }) : null,
    ].filter(Boolean)),
    o.value ? body(o.value, { c: "muted_foreground" }) : null,
    o.trailing || null,
    o.chevron ? chevron() : null,
  ].filter(Boolean));

  /** ios::list::ListSection: a rounded cell of rows with inset hairlines. */
  const section = (rows, o = {}) => {
    const kids = [];
    rows.forEach((r, i) => {
      kids.push(r);
      if (i < rows.length - 1) {
        const inset = r.children.some((n) => n.name === "Icon") ? 57 : 16;
        kids.push(row({ name: "Separator", w: "fill", p: [0, 0, 0, inset] }, [hr()]));
      }
    });
    return col({ name: o.header ? `Section / ${o.header}` : "Section", w: "fill", p: [0, 16], gap: 7 }, [
      o.header ? row({ p: [0, 16] }, [foot(o.header.toUpperCase())]) : null,
      col({ name: "Cell", w: "fill", r: 10, fill: "background", clip: true }, kids),
      o.footer ? row({ w: "fill", p: [0, 16] }, [foot(o.footer, { w: "fill", lh: 18 })]) : null,
    ].filter(Boolean));
  };
  const list = (sections, o = {}) => col({ name: "List", w: "fill", gap: 35, p: [o.top ?? 20, 0, 20, 0], fill: "muted" }, sections);
  const largeTitle = (s) => row({ w: "fill", p: [3, 16, 8, 16] }, [text(s, { s: 34, wt: "Bold" })]);

  /** ios::nav_stack's bar: back button, centered title, trailing item. */
  const navBar = (title, back, trailing) => {
    const bar = row({ name: "Navigation Bar", w: "fill", h: 44, p: [0, 16, 0, 8], justify: "between" }, [
      row({ w: 110, gap: 2 }, back ? [icon("CHEVRON_LEFT", 26, "ios/blue"), body(back, { c: "ios/blue" })] : []),
      text(title, { s: 17, wt: "SemiBold" }),
      row({ w: 110, justify: "end" }, trailing ? [body(trailing, { c: "ios/blue" })] : []),
    ]);
    return bar;
  };

  const connectivity = () => section([
    listRow("Airplane Mode", { icon: ["PLANE", "ios/orange"], trailing: iosSwitch(false) }),
    listRow("Wi-Fi", { icon: ["WIFI", "ios/blue"], value: "Home", chevron: true }),
    listRow("Bluetooth", { icon: ["BLUETOOTH", "ios/blue"], value: "On", chevron: true }),
  ]);
  const settingsRows = () => [
    connectivity(),
    section([
      listRow("General", { icon: ["SETTINGS", "ios/gray"], chevron: true }),
      listRow("Display & Brightness", { icon: ["SUN", "ios/blue"], chevron: true }),
    ]),
    section([
      listRow("Notifications", { icon: ["BELL", "ios/red"], chevron: true }),
      listRow("Focus", { icon: ["MOON", "ios/indigo"], chevron: true }),
      listRow("Screen Time", { icon: ["CLOCK", "ios/indigo"], chevron: true }),
    ]),
  ];

  const tabBar = (selected) => row({ name: "Tab Bar", w: "fill", p: [7, 0, BOTTOM, 0], fill: "background", stroke: "border", sides: "t", sw: 0.5, align: "start" },
    [["HOUSE", "Home"], ["INBOX", "Inbox", "3"], ["SEARCH", "Search"], ["USER", "Profile"]].map(([ic, label, badge], i) => {
      const c = i === selected ? "ios/blue" : "muted_foreground";
      const glyph = box("N", { name: "Icon", w: 24, h: 24 }, []);
      const g = icon(ic, 24, c); glyph.appendChild(g);
      if (badge) {
        const b = row({ name: "Badge", h: 18, p: [0, 5], r: 999, fill: "ios/red", justify: "center" }, [text(badge, { s: 13, c: "ios/white" })]);
        glyph.appendChild(b); b.x = 14; b.y = -3;
      }
      return col({ name: `Tab / ${label}`, grow: true, gap: 3, align: "center" }, [glyph, text(label, { s: 10, wt: "Medium", c })]);
    }));

  const message = (from, time, subject, preview) => col({ name: `Message / ${from}`, w: "fill", p: [11, 16], gap: 1, fill: "background" }, [
    row({ w: "fill", justify: "between" }, [body(from, { wt: "SemiBold" }), text(time, { s: 15, c: "muted_foreground" })]),
    text(subject, { s: 15 }),
    text(preview, { s: 15, c: "muted_foreground" }),
  ]);

  const dim = (o = {}) => rect(W, H, { fill: "ios/black", fillO: 0.4, name: "Scrim", abs: [0, 0], ...o });

  return [
    { name: "List", file: "list", desc: "An inset grouped list like Settings: sections of rows with icon tiles, values, a switch and disclosure chevrons.", build: () =>
      phone("List", "muted", list([
        section([listRow("Jordan Lee", { icon: ["USER", "ios/gray"], subtitle: "Apple Account, iCloud and more", chevron: true })]),
        connectivity(),
        section([listRow("Notifications", { icon: ["BELL", "ios/red"], chevron: true }), listRow("Focus", { icon: ["MOON", "ios/indigo"], chevron: true })],
          { header: "Alerts", footer: "Focus silences notifications while you work or sleep." }),
        section([listRow("Sign Out", { destructive: true })]),
      ], { top: 0 })) },

    { name: "Navigation Stack", file: "nav_stack", desc: "Settings → General: a large title that scrolls into the bar, then a pushed page with a back button.", variants: {
      "Page=Root": () => phone("Navigation Stack / Root", "muted", col({ w: "fill", fill: "muted", gap: 0 }, [
        row({ name: "Navigation Bar", w: "fill", h: 44 }, []), largeTitle("Settings"), list(settingsRows(), { top: 0 })])),
      "Page=Pushed": () => phone("Navigation Stack / Pushed", "muted", col({ w: "fill", fill: "muted" }, [
        navBar("General", "Settings"),
        list([
          section([listRow("About", { icon: ["INFO", "ios/gray"], chevron: true })]),
          section([listRow("Keyboard", { icon: ["KEYBOARD", "ios/gray"], chevron: true }), listRow("Language & Region", { icon: ["LANGUAGES", "ios/blue"], chevron: true })]),
        ])])),
    } },

    { name: "Tab Bar", file: "tab_bar", desc: "Four tabs with a badge on Inbox, above the home indicator.", build: () =>
      phone("Tab Bar", "background", col({ w: "fill", h: H - TOP, justify: "between" }, [
        row({ w: "fill", p: [52, 16, 0, 16] }, [text("Inbox", { s: 34, wt: "Bold" })]), tabBar(1)])) },

    { name: "Sheet", file: "sheet", desc: "A New Event sheet resting at the medium detent: grabber, Cancel and Add, and a grouped form.", build: () => {
      const sheet = col({ name: "Sheet", w: W, h: H - 400, fill: "background", r: 10, clip: true, abs: [0, 400] }, [
        row({ name: "Grabber", w: "fill", h: 16, p: [5, 0, 0, 0], justify: "center", align: "start" }, [rect(36, 5, { fill: "muted_foreground", fillO: 0.35, r: 999, name: "Handle" })]),
        row({ name: "Header", w: "fill", h: 40, p: [0, 16], justify: "between" }, [
          body("Cancel", { c: "ios/blue" }), body("New Event", { wt: "SemiBold" }), body("Add", { c: "ios/blue", wt: "SemiBold" })]),
        list([
          section([listRow("Design review", { icon: ["CALENDAR", "ios/red"] }), listRow("Studio, 2nd floor", { icon: ["MAP", "ios/green"] })]),
          section([listRow("All-day", { trailing: iosSwitch(false) }), listRow("Starts", { icon: ["CLOCK", "ios/orange"], value: "Dec 3, 10:00" }), listRow("Ends", { value: "11:00" })]),
        ], { top: 12 }),
      ]);
      return phone("Sheet", "background", col({ w: "fill", h: H - TOP, p: [250, 0, 0, 0], align: "center" }, [
        row({ h: 50, p: [0, 20], r: 12, fill: "ios/blue" }, [body("New Event", { wt: "SemiBold", c: "ios/white" })])]), [dim(), sheet]);
    } },

    { name: "Switch", file: "switch", desc: "iOS toggles in list rows: green when on, one tinted blue, and a disabled one.", variants: {
      "State=Off": () => iosSwitch(false),
      "State=On": () => iosSwitch(true),
      "State=On, Tint=Blue": () => iosSwitch(true, "ios/blue"),
      "State=Disabled": () => iosSwitch(true, "ios/green", true),
      "Screen=Settings": () => phone("Switch", "muted", list([section([
        listRow("Wi-Fi Assist", { trailing: iosSwitch(false) }),
        listRow("Low Power Mode", { trailing: iosSwitch(true, "ios/blue") }),
        listRow("Managed by Profile", { trailing: iosSwitch(true, "ios/green", true) }),
      ], { footer: "Wi-Fi Assist uses cellular data when Wi-Fi connectivity is poor." })], { top: 0 })),
    } },

    { name: "Swipe Row", file: "swipe_row", desc: "A Mail-style inbox with the first message swiped open to Archive and Delete.", build: () => {
      const open = row({ name: "Swipe Row / Open", w: W, clip: true }, [
        box("N", { name: "Content", w: W - 148, h: 82, fill: "background", clip: true }, []),
        col({ name: "Archive", w: 74, h: 82, fill: "ios/purple", justify: "center", align: "center", gap: 3 }, [icon("ARCHIVE", 20, "ios/white"), text("Archive", { s: 15, wt: "Medium", c: "ios/white" })]),
        col({ name: "Delete", w: 74, h: 82, fill: "ios/red", justify: "center", align: "center", gap: 3 }, [icon("TRASH_2", 20, "ios/white"), text("Delete", { s: 15, wt: "Medium", c: "ios/white" })]),
      ]);
      const slid = message("Maya Chen", "9:41", "Design review notes", "Thanks for walking us through the new sheet…");
      open.children[0].appendChild(slid); slid.layoutSizingHorizontal = "FIXED"; slid.resize(W, slid.height); slid.x = -148;
      return phone("Swipe Row", "background", col({ w: "fill", fill: "background" }, [
        row({ w: "fill", p: [12, 16, 8, 16] }, [text("Inbox", { s: 34, wt: "Bold" })]),
        open, hr(),
        message("GitHub", "9:12", "[hyuskui/ui] CI passed", "All checks have passed on main."), hr(),
        message("Sam Ortiz", "Yesterday", "Lunch Friday?", "There's a new ramen place by the office."), hr(),
        message("Figma", "Yesterday", "You were mentioned", "Alex commented on iOS Kit: \"Love the tab bar\""),
      ]));
    } },

    { name: "Action Sheet", file: "action_sheet", desc: "Save, Copy and a red Delete Photo, with Cancel on its own, over a dimmed page.", build: () => {
      const action = (label, c, bold) => row({ name: `Action / ${label}`, w: "fill", h: 57, justify: "center", stroke: "border", sides: "t", sw: 0.5 }, [text(label, { s: 20, c, wt: bold ? "SemiBold" : "Regular" })]);
      const sheet = col({ name: "Action Sheet", w: W, p: [0, 8, BOTTOM, 8], gap: 8, abs: [0, H - 346] }, [
        col({ name: "Group", w: "fill", r: 14, fill: "background", clip: true }, [
          col({ w: "fill", p: [14, 16], gap: 4, align: "center" }, [foot("Sunset.heic", { wt: "SemiBold" }), foot("Taken today at 6:42 PM")]),
          action("Save to Files", "ios/blue"), action("Copy", "ios/blue"), action("Delete Photo", "ios/red")]),
        col({ name: "Cancel", w: "fill", r: 14, fill: "background", clip: true }, [row({ w: "fill", h: 57, justify: "center" }, [text("Cancel", { s: 20, wt: "SemiBold", c: "ios/blue" })])]),
      ]);
      return phone("Action Sheet", "background", col({ w: "fill", h: H - TOP, justify: "center", align: "center", gap: 16 }, [
        rect(260, 200, { fill: "ios/orange", r: 16, name: "Photo" }),
        row({ gap: 6 }, [icon("SHARE", 20, "ios/blue"), body("Share", { c: "ios/blue" })])]), [dim(), sheet]);
    } },
  ];
})();
