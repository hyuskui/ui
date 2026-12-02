// registry/ui components the design file did not have yet. Each draws the component's default
// demo from registry/examples/<name>.rs; `variants` builds a component set instead of one component.

const UI = [
  { name: "Accordion", file: "accordion", desc: "Stacked headings that each reveal a section of content.", build: () =>
    col({ w: 400 }, [
      ["Is it accessible?", "Yes. It adheres to the WAI-ARIA design pattern.", true],
      ["Is it styled?", null, false],
      ["Is it animated?", null, false],
    ].map(([q, a, open]) => col({ name: "Item", w: "fill", stroke: "border", sides: "b" }, [
      row({ name: "Trigger", w: "fill", p: [16, 0], justify: "between" }, [text(q, { s: 14, wt: "Medium" }), icon(open ? "CHEVRON_UP" : "CHEVRON_DOWN", 16, "muted_foreground")]),
      a ? col({ name: "Content", w: "fill", p: [0, 0, 16, 0] }, [text(a, { s: 14, w: "fill" })]) : null,
    ].filter(Boolean)))) },

  { name: "Alert Dialog", file: "alert_dialog", desc: "A modal that interrupts with important content and waits for a response.", build: () =>
    col({ w: 512, fill: "background", stroke: "border", r: "radius", p: 24, gap: 16, effects: SHADOW_LG }, [
      col({ gap: 8, w: "fill" }, [
        text("Are you absolutely sure?", { s: 18, wt: "SemiBold" }),
        text("This action cannot be undone. This will permanently delete your account and remove your data from our servers.", { s: 14, c: "muted_foreground", w: "fill", lh: 20 }),
      ]),
      row({ w: "fill", justify: "end", gap: 8 }, [button("Cancel", { kind: "outline" }), button("Continue")]),
    ]) },

  { name: "Aspect Ratio", file: "aspect_ratio", desc: "Keeps content at a fixed width-to-height ratio, here 16:9.", build: () =>
    row({ w: 448, h: 252, fill: "muted", r: "radius-md", justify: "center" }, [icon("IMAGE", 32, "muted_foreground")]) },

  { name: "Attachment", file: "attachment", desc: "A file attached to a message, with a type icon, name, size and remove button.",
    variants: {
      "State=Default": () => row({ gap: 10, p: [8, 10], w: 260, stroke: "border", r: "radius-md", fill: "background" }, [
        row({ w: 36, h: 36, r: "radius-sm", fill: "muted", justify: "center" }, [icon("FILE_TEXT", 18, "muted_foreground")]),
        col({ gap: 2, grow: true }, [text("quarterly-report.pdf", { s: 14, wt: "Medium" }), text("PDF · 1.2 MB", { s: 12, c: "muted_foreground" })]),
        icon("X", 16, "muted_foreground")]),
      "State=Uploading": () => row({ gap: 10, p: [8, 10], w: 260, stroke: "border", r: "radius-md", fill: "background" }, [
        row({ w: 36, h: 36, r: "radius-sm", fill: "muted", justify: "center" }, [icon("LOADER_CIRCLE", 18, "muted_foreground")]),
        col({ gap: 6, grow: true }, [text("screenshot.png", { s: 14, wt: "Medium" }), progress(0.6, 160)]),
        icon("X", 16, "muted_foreground")]),
    } },

  { name: "Breadcrumb", file: "breadcrumb", desc: "A trail of links to the current page. The last item is the current page.", build: () =>
    row({ gap: 8 }, [text("Home", { s: 14, c: "muted_foreground" }), icon("CHEVRON_RIGHT", 14, "muted_foreground"), icon("ELLIPSIS", 16, "muted_foreground"), icon("CHEVRON_RIGHT", 14, "muted_foreground"),
      text("Components", { s: 14, c: "muted_foreground" }), icon("CHEVRON_RIGHT", 14, "muted_foreground"), text("Breadcrumb", { s: 14 })]) },

  { name: "Bubble", file: "bubble", desc: "A chat bubble. It sits on the start or end side of its row.",
    variants: {
      "Side=Start": () => row({ w: 360 }, [col({ fill: "muted", r: 16, p: [8, 14] }, [text("Did the deploy finish?", { s: 14 })])]),
      "Side=End": () => row({ w: 360, justify: "end" }, [col({ fill: "primary", r: 16, p: [8, 14] }, [text("Yes, it's live.", { s: 14, c: "primary_foreground" })])]),
    } },

  { name: "Button Group", file: "button_group", desc: "Buttons joined into one control with shared borders.", build: () =>
    row({ stroke: "border", r: "radius-md", clip: true, effects: SHADOW_SM }, [
      ...["Archive", "Report", "Snooze"].map((l, i) => row({ h: 36, p: [0, 12], fill: "background", stroke: "border", sides: i ? "l" : "", justify: "center" }, [text(l, { s: 14, wt: "Medium" })])),
      row({ h: 36, w: 36, fill: "background", stroke: "border", sides: "l", justify: "center" }, [icon("ELLIPSIS", 16)]),
    ]) },

  { name: "Calendar", file: "calendar", desc: "A month grid for picking a date.", build: () => {
    const cell = (d, o = {}) => row({ w: 32, h: 32, r: "radius-md", justify: "center", fill: o.sel ? "primary" : o.today ? "accent" : null },
      [text(d, { s: 14, c: o.sel ? "primary_foreground" : o.out ? "muted_foreground" : "foreground" })]);
    const weeks = [];
    let day = -1; // June 2025 starts on Sunday
    for (let w = 0; w < 5; w++) weeks.push(row({ gap: 0, w: "fill", justify: "between" }, Array.from({ length: 7 }, () => {
      day++; const d = day + 1;
      return d <= 30 ? cell(String(d), { sel: d === 12, today: d === 3 }) : cell(String(d - 30), { out: true });
    })));
    return col({ p: 12, gap: 16, stroke: "border", r: "radius-md", fill: "background", w: 252, effects: SHADOW_SM }, [
      row({ w: "fill", justify: "between" }, [button(null, { kind: "ghost", size: "xs", icon: "CHEVRON_LEFT" }), text("June 2025", { s: 14, wt: "Medium" }), button(null, { kind: "ghost", size: "xs", icon: "CHEVRON_RIGHT" })]),
      col({ w: "fill", gap: 8 }, [
        row({ w: "fill", justify: "between" }, ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map((d) => row({ w: 32, justify: "center" }, [text(d, { s: 12, c: "muted_foreground" })]))),
        ...weeks]),
    ]);
  } },

  { name: "Carousel", file: "carousel", desc: "Slides you move through with the arrow buttons.", build: () =>
    row({ gap: 16 }, [
      button(null, { kind: "outline", size: "sm", icon: "ARROW_LEFT", r: "radius-full" }),
      surface({ w: 240, h: 240, justify: "center", align: "center" }, [text("1", { s: 36, wt: "SemiBold" })]),
      button(null, { kind: "outline", size: "sm", icon: "ARROW_RIGHT", r: "radius-full" }),
    ]) },

  { name: "Chart", file: "chart", desc: "A bar chart drawn natively in GPUI, coloured with chart/1 and chart/2.", build: () => {
    const data = [[186, 80], [305, 200], [237, 120], [73, 190], [209, 130], [214, 140]];
    const months = ["January", "February", "March", "April", "May", "June"];
    return surface({ w: 420, p: 24, gap: 16 }, [
      col({ gap: 4 }, [text("Bar Chart - Multiple", { s: 16, wt: "SemiBold" }), text("January - June 2024", { s: 14, c: "muted_foreground" })]),
      row({ w: "fill", h: 180, align: "end", justify: "between", stroke: "border", sides: "b" }, data.map(([a, b], i) => col({ gap: 6, align: "center" }, [
        row({ gap: 4, align: "end" }, [rect(18, Math.round(a / 2), { fill: "chart/1", r: 4 }), rect(18, Math.round(b / 2), { fill: "chart/2", r: 4 })]),
      ]))),
      row({ w: "fill", justify: "between" }, months.map((m) => text(m.slice(0, 3), { s: 12, c: "muted_foreground" }))),
      row({ gap: 8 }, [text("Trending up by 5.2% this month", { s: 14, wt: "Medium" }), icon("TRENDING_UP", 16)]),
    ]);
  } },

  { name: "Code Block", file: "code_block", desc: "Highlighted code with line numbers and a copy button.", build: () =>
    col({ w: 440, stroke: "border", r: "radius-md", clip: true, fill: "background" }, [
      row({ w: "fill", p: [8, 12], fill: "muted", stroke: "border", sides: "b", justify: "between" }, [text("main.rs", { s: 12, mono: true, c: "muted_foreground" }), icon("COPY", 14, "muted_foreground")]),
      col({ w: "fill", p: [12, 12], gap: 2 }, ["fn main() {", "    let app = Application::new();", "    app.run(|cx| {", "        cx.open_window(Default::default(), |_, cx| cx.new(|_| Root));", "    });", "}"].map((l, i) =>
        row({ gap: 16 }, [text(String(i + 1), { s: 12, mono: true, c: "muted_foreground", lh: 20 }), text(l, { s: 12, mono: true, lh: 20 })]))),
    ]) },

  { name: "Collapsible", file: "collapsible", desc: "A section the user can open and close.", build: () =>
    col({ w: 350, gap: 8 }, [
      row({ w: "fill", justify: "between", p: [0, 16] }, [text("@peduarte starred 3 repositories", { s: 14, wt: "SemiBold" }), button(null, { kind: "ghost", size: "sm", icon: "CHEVRONS_UP_DOWN" })]),
      ...["@radix-ui/primitives", "@radix-ui/colors", "@stitches/react"].map((r) => row({ w: "fill", p: [8, 16], stroke: "border", r: "radius-md" }, [text(r, { s: 14, mono: true })])),
    ]) },

  { name: "Combobox", file: "combobox", desc: "A select whose list has a search box: a Popover holding a Command.", build: () =>
    col({ gap: 4 }, [
      row({ w: 200, h: 36, p: [0, 12], stroke: "input", r: "radius-md", justify: "between", fill: "background", effects: SHADOW_SM }, [text("Next.js", { s: 14 }), icon("CHEVRONS_UP_DOWN", 16, "muted_foreground")]),
      col({ w: 200, fill: "card", stroke: "border", r: "radius-md", effects: SHADOW_MD, clip: true }, [
        row({ w: "fill", gap: 8, p: [0, 12], h: 36, stroke: "border", sides: "b" }, [icon("SEARCH", 16, "muted_foreground"), text("Search framework...", { s: 14, c: "muted_foreground" })]),
        menu([{ label: "Next.js", check: true }, { label: "SvelteKit", check: false, active: true }, { label: "Nuxt.js", check: false }, { label: "Remix", check: false }, { label: "Astro", check: false }], { w: 200 }),
      ]),
    ]) },

  { name: "Command", file: "command", desc: "A searchable list of actions, like cmdk. Typing filters the groups.", build: () =>
    col({ w: 450, fill: "card", stroke: "border", r: "radius", effects: SHADOW_MD, clip: true }, [
      row({ w: "fill", gap: 8, p: [0, 12], h: 44, stroke: "border", sides: "b" }, [icon("SEARCH", 16, "muted_foreground"), text("Type a command or search...", { s: 14, c: "muted_foreground" })]),
      col({ w: "fill", p: 4 }, [
        row({ p: [6, 8] }, [text("Suggestions", { s: 12, wt: "Medium", c: "muted_foreground" })]),
        menu([{ label: "Calendar", icon: "CALENDAR", active: true }, { label: "Search Emoji", icon: "SMILE" }, { label: "Calculator", icon: "CALCULATOR" }], { w: 440 }),
        row({ p: [6, 8] }, [text("Settings", { s: 12, wt: "Medium", c: "muted_foreground" })]),
        menu([{ label: "Profile", icon: "USER", kbd: "⌘P" }, { label: "Billing", icon: "CREDIT_CARD", kbd: "⌘B" }, { label: "Settings", icon: "SETTINGS", kbd: "⌘S" }], { w: 440 }),
      ]),
    ]) },

  { name: "Context Menu", file: "context_menu", desc: "A menu that opens at the pointer when the trigger area is right-clicked.", build: () =>
    row({ gap: 0, align: "start" }, [
      row({ w: 300, h: 150, stroke: "border", dashed: true, r: "radius-md", justify: "center" }, [text("Right click here", { s: 14 })]),
      menu([{ label: "Back", kbd: "⌘[" }, { label: "Forward", kbd: "⌘]", muted: true }, { label: "Reload", kbd: "⌘R" }, { label: "More Tools", sub: true }, "-", { label: "Show Bookmarks", check: true }, { label: "Show Full URLs", check: false }], { w: 224 }),
    ]) },

  { name: "Data Table", file: "data_table", desc: "Sortable columns, a text filter, row selection and pagination.", build: () => {
    const rows = [["success", "ken99@example.com", "$316.00"], ["success", "abe45@example.com", "$242.00"], ["processing", "monserrat44@example.com", "$837.00"], ["failed", "carmella@example.com", "$721.00"]];
    const tr = (cells, head) => row({ w: "fill", h: head ? 40 : 48, p: [0, 8], stroke: "border", sides: "b", gap: 0 }, [
      row({ w: 32 }, [checkbox(false)]),
      row({ w: 110 }, [text(cells[0], { s: 14, c: head ? "muted_foreground" : "foreground", wt: head ? "Medium" : "Regular" })]),
      row({ grow: true, gap: 4 }, [text(cells[1], { s: 14, c: head ? "muted_foreground" : "foreground", wt: head ? "Medium" : "Regular" }), head ? icon("ARROW_UP_DOWN", 14, "muted_foreground") : null].filter(Boolean)),
      row({ w: 90, justify: "end" }, [text(cells[2], { s: 14, wt: "Medium", c: head ? "muted_foreground" : "foreground" })]),
      row({ w: 40, justify: "end" }, head ? [] : [icon("ELLIPSIS", 16)])]);
    return col({ w: 600, gap: 16 }, [
      row({ w: "fill", gap: 8 }, [field("Filter emails...", { placeholder: true, w: 280 }), spacer(), button("Columns", { kind: "outline", trail: "CHEVRON_DOWN" })]),
      col({ w: "fill", stroke: "border", r: "radius-md", clip: true }, [tr(["Status", "Email", "Amount"], true), ...rows.map((r) => tr(r))]),
      row({ w: "fill", gap: 8 }, [text("0 of 4 row(s) selected.", { s: 14, c: "muted_foreground", grow: true }), button("Previous", { kind: "outline", size: "sm", disabled: true }), button("Next", { kind: "outline", size: "sm" })]),
    ]);
  } },

  { name: "Date Picker", file: "date_picker", desc: "A button showing the chosen date that opens a calendar in a popover.", build: () =>
    row({ w: 240, h: 36, p: [0, 12], gap: 8, stroke: "input", r: "radius-md", fill: "background", effects: SHADOW_SM }, [icon("CALENDAR", 16, "muted_foreground"), text("June 12th, 2025", { s: 14 })]) },

  { name: "Dialog", file: "dialog", desc: "A window over the page, with a title, description, content and footer.", build: () =>
    col({ w: 425, fill: "background", stroke: "border", r: "radius", p: 24, gap: 16, effects: SHADOW_LG }, [
      row({ w: "fill", align: "start" }, [col({ gap: 6, grow: true }, [text("Edit profile", { s: 18, wt: "SemiBold" }), text("Make changes to your profile here. Click save when you're done.", { s: 14, c: "muted_foreground", w: "fill" })]), icon("X", 16, "muted_foreground")]),
      col({ w: "fill", gap: 12 }, [
        col({ w: "fill", gap: 8 }, [text("Name", { s: 14, wt: "Medium" }), field("Pedro Duarte")]),
        col({ w: "fill", gap: 8 }, [text("Username", { s: 14, wt: "Medium" }), field("@peduarte")]),
      ]),
      row({ w: "fill", justify: "end", gap: 8 }, [button("Cancel", { kind: "outline" }), button("Save changes")]),
    ]) },

  { name: "Drawer", file: "drawer", desc: "A panel that slides up from the bottom edge.", build: () =>
    col({ w: 480, fill: "background", stroke: "border", r: 12, p: [16, 24, 24, 24], gap: 16, align: "center", effects: SHADOW_LG }, [
      rect(100, 6, { fill: "muted", r: 999, name: "Handle" }),
      col({ gap: 6, align: "center" }, [text("Move Goal", { s: 18, wt: "SemiBold" }), text("Set your daily activity goal.", { s: 14, c: "muted_foreground" })]),
      row({ gap: 16 }, [button(null, { kind: "outline", icon: "MINUS", r: "radius-full" }), col({ align: "center" }, [text("350", { s: 56, wt: "Bold" }), text("CALORIES/DAY", { s: 12, c: "muted_foreground" })]), button(null, { kind: "outline", icon: "PLUS", r: "radius-full" })]),
      col({ w: 380, gap: 8 }, [button("Submit", { w: "fill" }), button("Cancel", { kind: "outline", w: "fill" })]),
    ]) },

  { name: "Dropdown Menu", file: "dropdown_menu", desc: "A menu opened from a button.", build: () =>
    col({ gap: 4 }, [button("Open", { kind: "outline" }), menu([{ heading: "My Account" }, "-", { label: "Profile", kbd: "⇧⌘P" }, { label: "Billing", kbd: "⌘B" }, { label: "Settings", kbd: "⌘S" }, { label: "Keyboard shortcuts", kbd: "⌘K" }, "-", { label: "Team" }, { label: "Invite users", sub: true }, "-", { label: "Log out", kbd: "⇧⌘Q", destructive: true }])]) },

  { name: "Empty", file: "empty", desc: "A placeholder for a view with nothing to show yet.", build: () =>
    col({ w: 420, p: 40, gap: 16, align: "center", stroke: "border", dashed: true, r: "radius" }, [
      row({ w: 40, h: 40, r: "radius-md", fill: "muted", justify: "center" }, [icon("FOLDER", 20)]),
      col({ gap: 6, align: "center" }, [text("No Projects Yet", { s: 18, wt: "Medium" }), text("You haven't created any projects yet. Get started by creating your first project.", { s: 14, c: "muted_foreground", w: 320, align: "CENTER" })]),
      row({ gap: 8 }, [button("Create Project"), button("Import Project", { kind: "outline" })]),
    ]) },

  { name: "Field", file: "field", desc: "A label, a control, helper text and an error message.",
    variants: {
      "State=Default": () => col({ w: 320, gap: 8 }, [text("Username", { s: 14, wt: "Medium" }), field("hyuskui"), text("Choose a unique username for your account.", { s: 14, c: "muted_foreground", w: "fill" })]),
      "State=Invalid": () => col({ w: 320, gap: 8 }, [text("Username", { s: 14, wt: "Medium", c: "destructive" }), row({ w: "fill", h: 36, p: [0, 12], r: "radius-md", stroke: "destructive", fill: "background" }, [text("a", { s: 14 })]), text("Username must be at least 3 characters.", { s: 14, c: "destructive", w: "fill" })]),
    } },

  { name: "Form", file: "form", desc: "Typed values, a schema of rules, validation timing and field bindings.", build: () =>
    col({ w: 380, gap: 20 }, [
      col({ w: "fill", gap: 8 }, [text("Email", { s: 14, wt: "Medium" }), field("m@example.com", { placeholder: true }), text("We'll never share your email.", { s: 14, c: "muted_foreground" })]),
      col({ w: "fill", gap: 8 }, [text("Password", { s: 14, wt: "Medium", c: "destructive" }), row({ w: "fill", h: 36, p: [0, 12], r: "radius-md", stroke: "destructive", fill: "background" }, [text("••••", { s: 14 })]), text("Password must be at least 8 characters.", { s: 14, c: "destructive" })]),
      row({ gap: 8 }, [checkbox(true), text("Remember me", { s: 14, wt: "Medium" })]),
      button("Submit"),
    ]) },

  { name: "Hover Card", file: "hover_card", desc: "A card that previews content when the pointer rests on a link.", build: () =>
    col({ gap: 4, align: "center" }, [button("@nextjs", { kind: "link" }), row({ w: 320, p: 16, gap: 16, align: "start", fill: "card", stroke: "border", r: "radius-md", effects: SHADOW_MD }, [
      avatar("VC", 40),
      col({ gap: 4, grow: true }, [text("@nextjs", { s: 14, wt: "SemiBold" }), text("The React Framework – created and maintained by @vercel.", { s: 14, w: "fill" }), row({ gap: 6, p: [4, 0, 0, 0] }, [icon("CALENDAR", 14, "muted_foreground"), text("Joined December 2021", { s: 12, c: "muted_foreground" })])]),
    ])]) },

  { name: "Input Group", file: "input_group", desc: "An input with addons: icons, text or buttons inside its border.", build: () =>
    col({ w: 320, gap: 12 }, [
      field("Search...", { placeholder: true, icon: "SEARCH", trail: text("12 results", { s: 12, c: "muted_foreground" }) }),
      row({ w: "fill", h: 36, r: "radius-md", stroke: "input", fill: "background", clip: true, effects: SHADOW_SM }, [
        row({ h: 36, p: [0, 12], fill: "muted", stroke: "input", sides: "r" }, [text("https://", { s: 14, c: "muted_foreground" })]),
        row({ grow: true, p: [0, 12] }, [text("example.com", { s: 14 })]),
        row({ p: [0, 4] }, [button(null, { kind: "ghost", size: "xs", icon: "COPY" })])]),
    ]) },

  { name: "Input OTP", file: "input_otp", desc: "A one-time-code field: N single-character slots that fill left to right.", build: () => {
    const group = (chars, first) => row({ stroke: "input", r: "radius-md", clip: true, effects: SHADOW_SM }, chars.map((c, i) =>
      row({ w: 36, h: 36, justify: "center", stroke: c === "|" ? "ring" : "input", sides: c === "|" ? "tlrb" : i ? "l" : "", sw: c === "|" ? 2 : 1, fill: "background" }, c && c !== "|" ? [text(c, { s: 14 })] : [])));
    return row({ gap: 8 }, [group(["4", "2", "|"]), rect(8, 2, { fill: "muted_foreground", r: 1 }), group(["", "", ""])]);
  } },

  { name: "Item", file: "item", desc: "A list row: media, a title and description, and actions.",
    variants: {
      "Variant=Default": () => row({ w: 380, p: 16, gap: 16, r: "radius-md" }, [col({ gap: 4, grow: true }, [text("Basic Item", { s: 14, wt: "Medium" }), text("A simple item with title and description.", { s: 14, c: "muted_foreground" })]), button("Action", { kind: "outline", size: "sm" })]),
      "Variant=Outline": () => row({ w: 380, p: 16, gap: 16, r: "radius-md", stroke: "border" }, [icon("BADGE_CHECK", 20), text("Your profile has been verified.", { s: 14, wt: "Medium", grow: true }), icon("CHEVRON_RIGHT", 16)]),
      "Variant=Muted": () => row({ w: 380, p: 16, gap: 16, r: "radius-md", fill: "muted", fillO: 0.5 }, [avatar("CN", 40), col({ gap: 4, grow: true }, [text("shadcn", { s: 14, wt: "Medium" }), text("Last seen 5 months ago", { s: 14, c: "muted_foreground" })]), button(null, { kind: "outline", size: "sm", icon: "PLUS", r: "radius-full" })]),
    } },

  { name: "Kbd", file: "kbd", desc: "A keyboard key hint.", build: () =>
    row({ gap: 16 }, [row({ gap: 4 }, [kbd("⌘"), kbd("⇧"), kbd("⌥"), kbd("⌃")]), row({ gap: 4 }, [kbd("Ctrl"), text("+", { s: 14, c: "muted_foreground" }), kbd("B")])]) },

  { name: "Label", file: "label", desc: "Text that names a form control.", build: () =>
    row({ gap: 8 }, [checkbox(false), text("Accept terms and conditions", { s: 14, wt: "Medium" })]) },

  { name: "Marker", file: "marker", desc: "An inline status marker that shimmers while its work runs.",
    variants: {
      "State=Running": () => row({ gap: 6 }, [icon("LOADER_CIRCLE", 14, "muted_foreground"), text("Generating", { s: 14, c: "muted_foreground", wt: "Medium" })]),
      "State=Done": () => row({ gap: 6 }, [icon("CHECK", 14, "muted_foreground"), text("Generated", { s: 14, c: "muted_foreground" })]),
    } },

  { name: "Menubar", file: "menubar", desc: "A row of top-level menus, as in a desktop app.", build: () =>
    col({ gap: 4 }, [
      row({ p: 4, gap: 4, stroke: "border", r: "radius-md", fill: "background", effects: SHADOW_SM }, ["File", "Edit", "View", "Profiles"].map((m, i) => row({ p: [4, 8], r: "radius-sm", fill: i === 0 ? "accent" : null }, [text(m, { s: 14, wt: "Medium" })]))),
      menu([{ label: "New Tab", kbd: "⌘T" }, { label: "New Window", kbd: "⌘N" }, { label: "New Incognito Window", muted: true }, "-", { label: "Share", sub: true }, "-", { label: "Print...", kbd: "⌘P" }]),
    ]) },

  { name: "Message Scroller", file: "message_scroller", desc: "A message list that keeps your place and offers a jump to the latest message.", build: () =>
    col({ w: 420, h: 300, p: 16, gap: 12, stroke: "border", r: "radius", clip: true, align: "center" }, [
      userMsg("Can you summarise the release notes?", 388),
      agentMsg("Version 2.4 adds offline sync, a new command palette and faster startup on large projects.", 388, false),
      userMsg("Which one matters most for us?", 388),
      spacer(),
      button(null, { kind: "outline", size: "sm", icon: "ARROW_DOWN", r: "radius-full" }),
    ]) },

  { name: "Message", file: "message", desc: "One chat turn: avatar, name and the message body.",
    variants: {
      "From=User": () => row({ w: 420, gap: 12, align: "start" }, [avatar("JD", 32), col({ gap: 4, grow: true }, [row({ gap: 8 }, [text("Jane Doe", { s: 14, wt: "SemiBold" }), text("2:14 PM", { s: 12, c: "muted_foreground" })]), text("Could you review the pull request when you have a minute?", { s: 14, w: "fill" })])]),
      "From=Assistant": () => row({ w: 420, gap: 12, align: "start" }, [row({ w: 32, h: 32, r: "radius-full", fill: "primary", justify: "center" }, [icon("SPARKLES", 16, "primary_foreground")]), col({ gap: 4, grow: true }, [row({ gap: 8 }, [text("Assistant", { s: 14, wt: "SemiBold" }), text("2:15 PM", { s: 12, c: "muted_foreground" })]), text("Done. I left two comments on the migration file.", { s: 14, w: "fill" })])]),
    } },

  { name: "Navigation Menu", file: "navigation_menu", desc: "Site navigation whose items open panels of links.", build: () =>
    col({ gap: 6 }, [
      row({ gap: 4 }, [
        row({ p: [8, 16], r: "radius-md", fill: "accent", gap: 4 }, [text("Getting started", { s: 14, wt: "Medium" }), icon("CHEVRON_UP", 12)]),
        row({ p: [8, 16], gap: 4 }, [text("Components", { s: 14, wt: "Medium" }), icon("CHEVRON_DOWN", 12)]),
        row({ p: [8, 16] }, [text("Docs", { s: 14, wt: "Medium" })])]),
      row({ p: 8, gap: 8, w: 500, fill: "card", stroke: "border", r: "radius-md", effects: SHADOW_MD, align: "start" }, [
        col({ w: 170, h: 200, p: 24, r: "radius-md", fill: "muted", justify: "end", gap: 8 }, [text("hyuskui", { s: 18, wt: "Medium" }), text("Beautifully designed components for GPUI.", { s: 14, c: "muted_foreground", w: "fill" })]),
        col({ grow: true, gap: 4 }, [["Introduction", "Re-usable components for GPUI."], ["Installation", "How to install the CLI and theme."], ["Typography", "Styles for headings and lists."]].map(([t, d]) =>
          col({ p: 12, gap: 4, w: "fill", r: "radius-md" }, [text(t, { s: 14, wt: "Medium" }), text(d, { s: 14, c: "muted_foreground", w: "fill" })]))),
      ]),
    ]) },

  { name: "Pagination", file: "pagination", desc: "Previous, page numbers and next.", build: () =>
    row({ gap: 4 }, [
      button("Previous", { kind: "ghost", icon: "CHEVRON_LEFT" }),
      ...["1", "2", "3"].map((n) => button(n, { kind: n === "2" ? "outline" : "ghost", w: 36 })),
      button(null, { kind: "ghost", icon: "ELLIPSIS" }),
      button("Next", { kind: "ghost", trail: "CHEVRON_RIGHT" }),
    ]) },

  { name: "Popover", file: "popover", desc: "Rich content in a panel, opened from a button.", build: () =>
    col({ gap: 4 }, [button("Open popover", { kind: "outline" }), col({ w: 320, p: 16, gap: 16, fill: "card", stroke: "border", r: "radius-md", effects: SHADOW_MD }, [
      col({ gap: 6 }, [text("Dimensions", { s: 14, wt: "Medium" }), text("Set the dimensions for the layer.", { s: 14, c: "muted_foreground" })]),
      ...[["Width", "100%"], ["Max. width", "300px"], ["Height", "25px"]].map(([l, v]) => row({ w: "fill", gap: 16 }, [text(l, { s: 14, wt: "Medium", w: 90 }), field(v, { h: 32 })])),
    ])]) },

  { name: "Progress", file: "progress", desc: "How far a task has got.",
    variants: { "Value=33": () => progress(0.33, 240), "Value=66": () => progress(0.66, 240), "Value=100": () => progress(1, 240) } },

  { name: "Questionnaire", file: "questionnaire", desc: "A multi-step form: one question at a time, with a step counter.", build: () =>
    surface({ w: 420, p: 24, gap: 20 }, [
      row({ w: "fill", justify: "between" }, [text("Question 2 of 4", { s: 12, c: "muted_foreground", wt: "Medium" }), progress(0.5, 120)]),
      text("How big is your team?", { s: 18, wt: "SemiBold" }),
      col({ w: "fill", gap: 8 }, ["Just me", "2 to 10", "11 to 50", "More than 50"].map((o, i) => row({ w: "fill", p: [12, 14], gap: 10, r: "radius-md", stroke: i === 1 ? "primary" : "border", sw: i === 1 ? 2 : 1 }, [
        i === 1 ? row({ w: 16, h: 16, r: 999, stroke: "primary", justify: "center" }, [dot(8, "primary")]) : dot(16, null, { stroke: "input" }), text(o, { s: 14 })]))),
      row({ w: "fill", justify: "between" }, [button("Back", { kind: "ghost", icon: "ARROW_LEFT" }), button("Next", { trail: "ARROW_RIGHT" })]),
    ]) },

  { name: "Radio Group", file: "radio_group", desc: "A set of options where only one can be chosen.", build: () =>
    col({ gap: 12 }, ["Default", "Comfortable", "Compact"].map((l, i) => row({ gap: 12 }, [
      i === 1 ? row({ w: 16, h: 16, r: 999, stroke: "primary", justify: "center" }, [dot(8, "primary")]) : dot(16, "background", { stroke: "input" }),
      text(l, { s: 14, wt: "Medium" })]))) },

  { name: "Resizable", file: "resizable", desc: "Panels separated by draggable handles.", build: () =>
    row({ w: 480, h: 220, stroke: "border", r: "radius", clip: true, align: "start" }, [
      row({ w: 240, h: "fill", justify: "center", align: "center" }, [text("One", { s: 14, wt: "SemiBold" })]),
      row({ w: 1, h: "fill", fill: "border", justify: "center", align: "center" }, [row({ w: 12, h: 16, r: 3, fill: "border", justify: "center", abs: [-6, 102] }, [icon("GRIP_VERTICAL", 10)])]),
      col({ grow: true, h: "fill" }, [
        row({ w: "fill", h: 80, justify: "center" }, [text("Two", { s: 14, wt: "SemiBold" })]), hr(),
        row({ w: "fill", grow: true, justify: "center" }, [text("Three", { s: 14, wt: "SemiBold" })])]),
    ]) },

  { name: "Scroll Area", file: "scroll_area", desc: "Scrollable content with a thin custom scrollbar.", build: () =>
    row({ w: 200, h: 288, stroke: "border", r: "radius-md", clip: true, align: "start" }, [
      col({ grow: true, p: 16, gap: 8 }, [text("Tags", { s: 14, wt: "Medium" }), ...Array.from({ length: 9 }, (_, i) => col({ w: "fill", gap: 8 }, [text(`v1.2.0-beta.${50 - i}`, { s: 14 }), hr()]))]),
      col({ w: 10, h: "fill", p: [2, 1] }, [rect(8, 80, { fill: "border", r: 999, name: "Thumb" })]),
    ]) },

  { name: "Scroll Fade", file: "scroll_fade", desc: "Fades the edges of a scroll area toward the content left to scroll to.",
    // The code fades to the background with a gradient; a gradient can't bind to a theme
    // variable, so here the edge rows fade with their own opacity, which follows any theme.
    variants: {
      "Scroll=Top": () => scrollFadeList(0, [1, 1, 1, 1, 1, 0.6, 0.25]),
      "Scroll=Middle": () => scrollFadeList(3, [0.25, 0.6, 1, 1, 1, 0.6, 0.25]),
      "Scroll=End": () => scrollFadeList(5, [0.25, 0.6, 1, 1, 1, 1, 1]),
    } },

  { name: "Select", file: "select", desc: "Pick one option from a list.",
    variants: {
      "State=Closed": () => row({ w: 180, h: 36, p: [0, 12], r: "radius-md", stroke: "input", fill: "background", justify: "between", effects: SHADOW_SM }, [text("Select a fruit", { s: 14, c: "muted_foreground" }), icon("CHEVRON_DOWN", 16, "muted_foreground")]),
      "State=Open": () => col({ gap: 4 }, [
        row({ w: 180, h: 36, p: [0, 12], r: "radius-md", stroke: "ring", fill: "background", justify: "between" }, [text("Banana", { s: 14 }), icon("CHEVRON_DOWN", 16, "muted_foreground")]),
        menu([{ heading: "Fruits" }, { label: "Apple" }, { label: "Banana", check: true, active: true }, { label: "Blueberry" }, { label: "Grapes" }], { w: 180 })]),
    } },

  { name: "Separator", file: "separator", desc: "A thin line between content.", build: () =>
    col({ w: 300, gap: 16 }, [
      col({ gap: 4 }, [text("hyuskui", { s: 14, wt: "Medium" }), text("Components for GPUI.", { s: 14, c: "muted_foreground" })]), hr(),
      row({ gap: 16, h: 20 }, [text("Blog", { s: 14 }), line(20, "border", true), text("Docs", { s: 14 }), line(20, "border", true), text("Source", { s: 14 })]),
    ]) },

  { name: "Sheet", file: "sheet", desc: "A panel that slides in from a window edge.", build: () =>
    col({ w: 380, h: 480, p: 24, gap: 20, fill: "background", stroke: "border", sides: "l", effects: SHADOW_LG }, [
      row({ w: "fill", align: "start" }, [col({ gap: 6, grow: true }, [text("Edit profile", { s: 18, wt: "SemiBold" }), text("Make changes to your profile here.", { s: 14, c: "muted_foreground" })]), icon("X", 16, "muted_foreground")]),
      col({ w: "fill", gap: 8 }, [text("Name", { s: 14, wt: "Medium" }), field("Pedro Duarte")]),
      col({ w: "fill", gap: 8 }, [text("Username", { s: 14, wt: "Medium" }), field("@peduarte")]),
      spacer(), button("Save changes", { w: "fill" }),
    ]) },

  { name: "Sidebar", file: "sidebar", desc: "A collapsible app sidebar with groups of navigation items.", build: () =>
    col({ w: 256, h: 520, p: 8, gap: 8, fill: "muted", fillO: 0.4, stroke: "border", sides: "r" }, [
      row({ w: "fill", p: 8, gap: 8 }, [row({ w: 32, h: 32, r: "radius-md", fill: "primary", justify: "center" }, [icon("GALLERY_VERTICAL_END", 16, "primary_foreground")]), col({ grow: true }, [text("Acme Inc", { s: 14, wt: "SemiBold" }), text("Enterprise", { s: 12, c: "muted_foreground" })]), icon("CHEVRONS_UP_DOWN", 16, "muted_foreground")]),
      col({ w: "fill", gap: 2 }, [
        row({ p: [0, 8], h: 32 }, [text("Platform", { s: 12, wt: "Medium", c: "muted_foreground" })]),
        ...[["SQUARE_TERMINAL", "Playground", true], ["BOT", "Models"], ["BOOK_OPEN", "Documentation"], ["SETTINGS_2", "Settings"]].map(([ic, l, a]) =>
          row({ w: "fill", h: 32, p: [0, 8], gap: 8, r: "radius-md", fill: a ? "accent" : null }, [icon(ic, 16), text(l, { s: 14, grow: true, wt: a ? "Medium" : "Regular" }), icon("CHEVRON_RIGHT", 16, "muted_foreground")])),
        row({ p: [0, 8], h: 32 }, [text("Projects", { s: 12, wt: "Medium", c: "muted_foreground" })]),
        ...[["FRAME", "Design Engineering"], ["CHART_PIE", "Sales & Marketing"], ["MAP", "Travel"]].map(([ic, l]) => row({ w: "fill", h: 32, p: [0, 8], gap: 8 }, [icon(ic, 16), text(l, { s: 14 })])),
      ]),
      spacer(),
      row({ w: "fill", p: 8, gap: 8 }, [avatar("CN", 32), col({ grow: true }, [text("shadcn", { s: 14, wt: "SemiBold" }), text("m@example.com", { s: 12, c: "muted_foreground" })]), icon("CHEVRONS_UP_DOWN", 16, "muted_foreground")]),
    ]) },

  { name: "Shimmer", file: "shimmer", desc: "A highlight that sweeps across text while something is still working.",
    // A frame of the sweep at three points; each letter takes the band's alpha, as in the code.
    variants: {
      "Sweep=Start": () => shimmerText("Generating response…", 0.2),
      "Sweep=Middle": () => shimmerText("Generating response…", 0.5),
      "Sweep=End": () => shimmerText("Generating response…", 0.8),
    } },

  { name: "Skeleton", file: "skeleton", desc: "A pulsing placeholder while content loads.", build: () =>
    row({ gap: 16 }, [rect(48, 48, { fill: "accent", r: 999, name: "Skeleton" }), col({ gap: 8 }, [skeletonBar(250, 16), skeletonBar(200, 16)])]) },

  { name: "Slider", file: "slider", desc: "Pick a value by dragging a thumb along a track.", build: () => {
    const s = box("N", { w: 240, h: 16, name: "Slider" });
    const track = rect(240, 6, { fill: "muted", r: 999, name: "Track" }); s.appendChild(track); track.y = 5;
    const range = rect(120, 6, { fill: "primary", r: 999, name: "Range" }); s.appendChild(range); range.y = 5;
    const thumb = dot(16, "background", { stroke: "primary", name: "Thumb" }); s.appendChild(thumb); thumb.x = 112;
    return s;
  } },

  { name: "Spinner", file: "spinner", desc: "A rotating loading indicator.", build: () =>
    row({ gap: 16 }, [icon("LOADER_CIRCLE", 16), icon("LOADER_CIRCLE", 24), button("Loading...", { icon: "LOADER_CIRCLE", disabled: true })]) },

  { name: "Table", file: "table", desc: "Rows and columns of data.", build: () => {
    const data = [["INV001", "Paid", "Credit Card", "$250.00"], ["INV002", "Pending", "PayPal", "$150.00"], ["INV003", "Unpaid", "Bank Transfer", "$350.00"]];
    const widths = [100, 100, 150, 100];
    const tr = (cells, o = {}) => row({ w: "fill", h: o.head ? 40 : 48, p: [0, 8], stroke: "border", sides: o.last ? "" : "b", fill: o.foot ? "muted" : null, fillO: 0.5 }, cells.map((c, i) =>
      row({ w: widths[i], justify: i === 3 ? "end" : "start" }, [text(c, { s: 14, wt: o.head || o.foot || i === 0 ? "Medium" : "Regular", c: o.head ? "muted_foreground" : "foreground" })])));
    return col({ w: 466, gap: 16 }, [
      col({ w: "fill" }, [tr(["Invoice", "Status", "Method", "Amount"], { head: true }), ...data.map((d) => tr(d)), tr(["Total", "", "", "$750.00"], { foot: true, last: true })]),
      row({ w: "fill", justify: "center" }, [text("A list of your recent invoices.", { s: 14, c: "muted_foreground" })]),
    ]);
  } },

  { name: "Tabs", file: "tabs", desc: "Views you switch between with a row of tabs.",
    variants: {
      "Variant=Default": () => row({ p: 3, r: "radius", fill: "muted", gap: 0 }, [
        row({ p: [6, 12], r: "radius-md", fill: "background", effects: SHADOW_SM }, [text("Account", { s: 14, wt: "Medium" })]),
        row({ p: [6, 12] }, [text("Password", { s: 14, wt: "Medium", c: "muted_foreground" })])]),
      "Variant=Line": () => row({ gap: 16, stroke: "border", sides: "b" }, [
        col({ gap: 0 }, [row({ p: [8, 2] }, [text("Overview", { s: 14, wt: "Medium" })]), rect(10, 2, { fill: "foreground", fw: true })]),
        row({ p: [8, 2, 10, 2] }, [text("Analytics", { s: 14, wt: "Medium", c: "muted_foreground" })]),
        row({ p: [8, 2, 10, 2] }, [text("Reports", { s: 14, wt: "Medium", c: "muted_foreground" })])]),
    } },

  { name: "Textarea", file: "textarea", desc: "A multi-line text field.",
    variants: {
      "State=Default": () => col({ w: 320, h: 80, p: [8, 12], r: "radius-md", stroke: "input", fill: "background", effects: SHADOW_SM }, [text("Type your message here.", { s: 14, c: "muted_foreground" })]),
      "State=Focus": () => col({ w: 320, h: 80, p: [8, 12], r: "radius-md", stroke: "ring", sw: 2, fill: "background" }, [text("Ship it on Friday.", { s: 14 })]),
    } },

  { name: "Toast", file: "toast", desc: "A short message that appears in a corner and dismisses itself.",
    variants: {
      "Type=Default": () => row({ w: 356, p: 16, gap: 12, fill: "background", stroke: "border", r: "radius-md", effects: SHADOW_LG }, [col({ gap: 2, grow: true }, [text("Event has been created", { s: 14, wt: "Medium" }), text("Sunday, December 03, 2023 at 9:00 AM", { s: 13, c: "muted_foreground" })]), button("Undo", { size: "xs" })]),
      "Type=Success": () => row({ w: 356, p: 16, gap: 10, fill: "background", stroke: "border", r: "radius-md", effects: SHADOW_LG }, [icon("CIRCLE_CHECK", 18), text("Changes saved", { s: 14, wt: "Medium" })]),
      "Type=Error": () => row({ w: 356, p: 16, gap: 10, fill: "background", stroke: "border", r: "radius-md", effects: SHADOW_LG }, [icon("CIRCLE_X", 18, "destructive"), text("Couldn't reach the server", { s: 14, wt: "Medium", c: "destructive" })]),
    } },

  { name: "Toggle Group", file: "toggle_group", desc: "A set of toggles; one or several can be on.", build: () =>
    row({ stroke: "input", r: "radius-md", clip: true, effects: SHADOW_SM }, [["BOLD", true], ["ITALIC", false], ["UNDERLINE", false]].map(([ic, on], i) =>
      row({ w: 36, h: 36, justify: "center", fill: on ? "accent" : "background", stroke: "input", sides: i ? "l" : "" }, [icon(ic, 16)]))) },

  { name: "Toggle", file: "toggle", desc: "A two-state button.",
    variants: {
      "Pressed=false": () => row({ w: 36, h: 36, r: "radius-md", justify: "center" }, [icon("BOLD", 16)]),
      "Pressed=true": () => row({ w: 36, h: 36, r: "radius-md", justify: "center", fill: "accent" }, [icon("BOLD", 16, "accent_foreground")]),
    } },

  { name: "Tooltip", file: "tooltip", desc: "A short label shown next to its trigger while the pointer is over it.", build: () =>
    col({ gap: 6, align: "center" }, [row({ p: [6, 12], r: "radius-md", fill: "primary" }, [text("Add to library", { s: 12, c: "primary_foreground" })]), button("Hover", { kind: "outline" })]) },

  { name: "Trace", file: "trace", desc: "A row for a step of work: a status icon and a title that shimmers while it runs.",
    variants: {
      "Status=Running": () => col({ w: 320 }, [traceRow("Searching the code for cacheKey", { status: "running", open: false })]),
      "Status=Done": () => col({ w: 320 }, [traceRow("Searched the code for cacheKey", { open: false })]),
      "Status=Failed": () => col({ w: 320 }, [traceRow("Failed to run pnpm build", { status: "failed", open: false })]),
    } },

  { name: "Typography", file: "typography", desc: "Headings, body text, quotes, lists and inline code.", build: () =>
    col({ w: 560, gap: 16 }, [
      text("The Joke Tax Chronicles", { s: 36, wt: "Bold", ls: -0.9 }),
      text("Once upon a time, in a far-off land, there was a very lazy king who spent all day lounging on his throne.", { s: 20, c: "muted_foreground", w: "fill", lh: 28 }),
      col({ w: "fill", gap: 8, stroke: "border", sides: "b", p: [0, 0, 8, 0] }, [text("The King's Plan", { s: 30, wt: "SemiBold", ls: -0.75 })]),
      text("The king thought long and hard, and finally came up with a brilliant plan: he would tax the jokes in the kingdom.", { s: 16, w: "fill", lh: 28 }),
      row({ w: "fill", p: [0, 0, 0, 24], stroke: "border", sides: "l", sw: 2 }, [text("\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\"", { s: 16, w: "fill", lh: 28 })]),
      row({ gap: 4 }, [text("Run", { s: 16 }), row({ fill: "muted", r: 4, p: [2, 5] }, [text("cargo hyuskui add button", { s: 14, mono: true, wt: "Medium" })]), text("to get started.", { s: 16 })]),
    ]) },
];

/** Scroll Fade's demo list, scrolled `first` rows down, with each visible row's opacity. */
function scrollFadeList(first, opacities) {
  return col({ name: "Scroll Fade", w: 240, h: 256, stroke: "border", r: "radius-card", clip: true, align: "start" },
    opacities.map((o, i) => col({ w: "fill", opacity: o < 1 ? o : undefined }, [
      row({ w: "fill", h: 36, p: [0, 16] }, [text(`Item ${first + i + 1}`, { s: 14 })]), hr(),
    ])));
}

/**
 * Shimmer's text with the band centered `at` (0 to 1) along it: within the band each letter fades
 * toward 20% alpha, in steps of 10% so the tints stay a handful of theme variables.
 */
function shimmerText(str, at, c = "muted_foreground") {
  const t = text(str, { s: 14, c });
  const chars = [...str], spread = 6, center = at * chars.length;
  let index = 0;
  chars.forEach((ch, i) => {
    const d = Math.abs(i + 0.5 - center);
    if (d < spread) {
      const alpha = Math.round((0.2 + 0.8 * d / spread) * 10) / 10;
      if (alpha < 1) t.setRangeFills(index, index + ch.length, [paint(c, alpha)]);
    }
    index += ch.length;
  });
  t.name = "Text";
  return row({ name: "Shimmer" }, [t]);
}
