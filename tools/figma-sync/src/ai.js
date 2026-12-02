// The AI Elements patterns from registry/examples/ai, each drawn at the state its demo settles in.
// Shapes follow the shared components the demos use: Trace rows (registry/ui/trace.rs), muted
// Bubbles at 22px, nova Buttons, and the borderless composer at input/50.

const AI = (() => {
  const W = 384; // most demos are a 384px column
  const est = (s, size = 14) => s.length * size * 0.53; // rough Geist advance, for wrapping and truncation

  /** The person's message: a muted bubble on the right, up to 80% of the row. */
  const bubble = (str, w = W) => {
    const max = Math.round(w * 0.8) - 24;
    return row({ name: "Message / user", w: "fill", justify: "end" }, [
      col({ name: "Bubble", fill: "muted", r: 22, p: [10, 12] }, [text(str, { s: 14, lh: 20, ...(est(str) > max ? { w: max } : {}) })]),
    ]);
  };

  /**
   * A TraceLine: icon, title and optional indicator or description, all muted (destructive on
   * error). o.open true/false makes it a collapsible trigger with a chevron right after the title.
   * o: icon, status ("done"|"running"|"error"|"pending"), open, ind, desc, max (truncate past this width)
   */
  const trace = (title, o = {}) => {
    const c = o.status === "error" ? "destructive" : "muted_foreground";
    const t = text(title, { s: 14, lh: 20, c });
    if (o.max && est(title) > o.max) { t.resize(o.max, 20); t.textAutoResize = "HEIGHT"; t.maxLines = 1; t.textTruncation = "ENDING"; }
    const line = row({ name: `Trace / ${title}`, gap: 8, opacity: o.status === "pending" ? 0.6 : undefined }, [
      o.icon ? icon(o.icon, 16, c) : null,
      o.ind ? row({ gap: 4 }, [t, icon(o.ind, 16, c)]) : t,
      o.desc ? text(o.desc, { s: 14, lh: 20, c: "muted_foreground", o: 0.7 }) : null,
    ].filter(Boolean));
    if (o.open == null) return line;
    return row({ name: "Trigger", gap: 4 }, [line, icon(o.open ? "CHEVRON_DOWN" : "CHEVRON_RIGHT", 16, c)]);
  };
  /** A collapsible trace row and, when open, its content indented behind a left rule. */
  const coll = (title, o, kids) => col({ name: `Collapsible / ${title}`, w: "fill" }, [
    trace(title, o),
    o.open && kids ? row({ name: "Content", w: "fill", p: [8, 0, 4, 7] }, [
      col({ w: "fill", gap: 8, p: [0, 4, 0, 16], stroke: "border", sides: "l" }, kids),
    ]) : null,
  ].filter(Boolean));
  const group = (kids) => col({ name: "Trace", w: "fill", gap: 8 }, kids);
  const muted = (str) => text(str, { s: 14, lh: 22.75, c: "muted_foreground", w: "fill" });
  const answer = (str) => text(str, { s: 14, lh: 20, w: "fill" });
  const reply = (kids, gap = 16) => col({ name: "Message / assistant", w: "fill", gap }, kids);
  const demo = (kids, o = {}) => col({ name: "Demo", w: o.w || W, gap: o.gap ?? 16, p: [24, 0] }, kids);

  /** nova's outline Button at the compact size, as a pill: Replay, Continue, suggestions. */
  const pill = (label, o = {}) => row({ name: `Button / ${label}`, h: o.h || 28, p: [0, o.h === 24 ? 10 : 12], r: "radius-full", justify: "center",
    fill: o.primary ? "primary" : "background", stroke: o.primary ? null : "border" },
  [text(label, { s: o.h === 24 ? 12 : 14, wt: "Medium", c: o.primary ? "primary_foreground" : o.muted ? "muted_foreground" : "foreground" })]);
  const replay = (label = "Replay") => row({ w: "fill" }, [pill(label)]);
  const round = (name, o = {}) => row({ name: `Button / ${name}`, w: o.d || 32, h: o.d || 32, r: "radius-full", justify: "center",
    fill: o.fill || (o.ghost ? null : "background"), stroke: o.fill || o.ghost ? null : "border", opacity: o.disabled ? 0.5 : undefined },
  [icon(name, 16, o.c || "muted_foreground")]);
  const actions = (names) => row({ name: "Actions" }, names.map((n) => round(n, { d: 28, ghost: true })));

  /** Inline markdown as the demos render it: words, **bold** and `code` chips on muted. */
  const rich = (src) => {
    const atoms = [];
    let style = "plain";
    for (const part of src.split(/(`|\*\*)/)) {
      if (part === "`") { style = style === "code" ? "plain" : "code"; continue; }
      if (part === "**" && style !== "code") { style = style === "bold" ? "plain" : "bold"; continue; }
      if (!part) continue;
      if (style === "code") atoms.push([style, part]);
      else for (const w of part.match(/[^ ]+ *| +/g)) atoms.push([style, w]);
    }
    const units = [];
    for (const a of atoms) {
      const prev = units[units.length - 1];
      if (prev && !prev[prev.length - 1][1].endsWith(" ")) prev.push(a); else units.push([a]);
    }
    const node = ([s, t]) => s === "code"
      ? row({ name: "Code", h: 20, p: [0, 4], r: "radius-sm", fill: "muted" }, [text(t, { mono: true, s: 12.6 })])
      // Figma drops a text's trailing space from its auto width, so the space becomes padding.
      : t.endsWith(" ")
        ? row({ gap: 0, p: [0, 3.9, 0, 0] }, [text(t.trimEnd(), { s: 14, lh: 20, wt: s === "bold" ? "SemiBold" : "Regular" })])
        : text(t, { s: 14, lh: 20, wt: s === "bold" ? "SemiBold" : "Regular" });
    return row({ name: "Paragraph", w: "fill", wrap: true, gap: 0, rowGap: 0, align: "start" },
      units.map((u) => (u.length === 1 ? node(u[0]) : row({ gap: 0 }, u.map(node)))));
  };
  const bullets = (items) => col({ name: "List", w: "fill" }, items.map((it) => row({ w: "fill", p: [4, 0], align: "start" }, [
    row({ w: 20, h: 20 }, [dot(5, "foreground")]), rich(it)])));
  /** The markdown code block: muted panel, language and copy button, numbered 14px mono lines. */
  const codeBlock = (lang, lines) => col({ name: "Code Block", w: "fill", r: 18, fill: "muted", stroke: "foreground", strokeO: 0.05 }, [
    row({ w: "fill", p: [15, 15, 0, 15], gap: 8 }, [text(lang, { s: 14, wt: "Medium", grow: true }), icon("COPY", 12, "muted_foreground")]),
    row({ w: "fill", p: [8, 15, 15, 15], gap: 12, align: "start" }, [
      col({ w: 24, align: "end" }, lines.map((_, i) => text(String(i + 1), { mono: true, s: 14, lh: 22.75, c: "muted_foreground" }))),
      col({}, lines.map((l) => text(l, { mono: true, s: 14, lh: 22.75 })))]),
  ]);
  /** A command's log: muted panel of 12px mono lines; ✓ marks are the check icon, as in the demos. */
  const log = (lines) => col({ name: "Output", w: "fill", p: 12, r: "radius-card", fill: "muted" }, lines.map((l) => {
    const ix = l.indexOf("✓");
    if (ix < 0) return text(l || " ", { mono: true, s: 12, lh: 19.5, w: "fill" });
    return row({ h: 19.5 }, [ix ? text(l.slice(0, ix), { mono: true, s: 12, lh: 19.5 }) : null, row({ w: 7.2, justify: "center" }, [icon("CHECK", 10)]),
      text(l.slice(ix + 1), { mono: true, s: 12, lh: 19.5 })].filter(Boolean));
  }));
  /** The prompt composer: input/50, no border, 18px corners; + on the left, then tools and send. */
  const composer = (str, o = {}) => col({ name: "Prompt Input", w: "fill", r: 18, fill: "input", fillO: 0.5 }, [
    col({ w: "fill", h: o.h || 64, p: o.pad || 12 }, [text(str, { s: 14, lh: 20, c: o.value ? "foreground" : "muted_foreground", w: "fill" })]),
    row({ w: "fill", gap: 8, p: o.bar || [6, 10, 8, 10] }, [round("PLUS"), spacer(), ...(o.tools || []),
      o.send || round("ARROW_UP", { fill: "primary", c: "primary_foreground", disabled: !o.value })]),
  ]);
  const menuPill = (kids) => row({ name: "Menu Trigger", h: 32, p: [0, 12], gap: 8, r: "radius-full", stroke: "border", fill: "background" },
    [...kids, icon("CHEVRON_DOWN", 16, "muted_foreground")]);
  const pillText = (s, c = "muted_foreground") => text(s, { s: 14, wt: "Medium", c });

  return [
    { name: "Chain of Thought", file: "chain_of_thought", desc: "The steps an agent took to reach an answer, folded behind a one-line summary once the answer starts.", build: () =>
      demo([bubble("Why is the checkout deploy so slow?"),
        reply([group([trace("Researched in 3 steps", { icon: "CIRCLE_CHECK", open: false })]),
          answer("Image optimization takes almost four minutes because its cache key includes the commit hash. Key it on the image directory instead.")]),
        replay()]) },

    { name: "Chat", file: "chat", desc: "The thread: a header with a reset button, the messages with their trace rows, and the composer.", build: () =>
      col({ name: "Chat", w: 640, h: 800, gap: 16, fill: "background", clip: true }, [
        row({ name: "Header", w: "fill", p: [32, 32, 16, 32], gap: 16, align: "start", justify: "between" }, [
          col({ gap: 4 }, [text("New Thread", { s: 15, wt: "Medium", lh: 26.25 }), text("Ask the agent to change your code.", { s: 14, lh: 20, c: "muted_foreground" })]),
          round("ROTATE_CW", { c: "foreground" })]),
        col({ name: "Thread", w: "fill", grow: true, gap: 24, p: [0, 32] }, [
          bubble("Add a dark mode toggle to the settings page.", 576),
          reply([
            group([trace("Thought", { icon: "CIRCLE_CHECK", open: false }), trace("Ran rg -l ThemeProvider app", { icon: "TERMINAL", open: false })]),
            col({ w: "fill", gap: 16 }, [
              rich("next-themes is already set up in `app/layout.tsx`, so the toggle only has to call `setTheme`."),
              rich("**Changes**"),
              bullets(["Added `components/mode-toggle.tsx` with a Light and Dark option.", "Put `<ModeToggle />` next to the Appearance heading in `app/settings/page.tsx`."]),
              codeBlock("tsx", ["const { setTheme } = useTheme()"]),
            ])], 12)]),
        col({ name: "Composer", w: "fill", p: [0, 32, 32, 32] }, [
          composer("Make it follow the system setting by default.", { value: true, h: 56, pad: [8, 10], bar: [4, 10, 8, 10],
            send: round("ARROW_UP", { fill: "send", c: "primary_foreground" }) })]),
      ]) },

    { name: "Checkpoint", file: "checkpoint", desc: "Marks a point in the conversation you can return to.", build: () =>
      demo([bubble("Rename the button component to action."),
        answer("Renamed Button to Action in components/ui/button.tsx."),
        row({ name: "Marker", w: "fill", gap: 12 }, [hr(), row({ gap: 8 }, [text("Button renamed", { s: 14, lh: 20, c: "muted_foreground" }), pill("Restore", { h: 24, muted: true })]), hr()]),
        bubble("Update the docs to match."),
        answer("Updated the Button page to say Action.")]) },

    { name: "Confirmation", file: "confirmation", desc: "Asks the user to approve a tool call before the agent runs it; drawn while the request waits.", build: () =>
      demo([bubble("Clean up the build folder."),
        reply([group([trace("Thought", { icon: "CIRCLE_CHECK", open: false })]),
          row({ name: "Item", w: "fill", p: [12, 14], gap: 14, r: 18, stroke: "border" }, [
            icon("TERMINAL", 16),
            col({ grow: true, gap: 4 }, [text("Run rm -rf dist?", { s: 14, wt: "Medium" }), text("The command runs in this project.", { s: 14, lh: 20, c: "muted_foreground", w: "fill" })]),
            row({ gap: 8 }, [pill("Deny"), pill("Approve", { primary: true })])])]),
        replay("Reset")]) },

    { name: "Context", file: "context", desc: "How much of the context window the conversation has used; the card opens on hover.", build: () => {
      const usage = (k, v) => row({ w: "fill", justify: "between" }, [text(k, { s: 14, lh: 20, c: "muted_foreground" }), text(v, { s: 14, lh: 20 })]);
      const bar = box("N", { name: "Progress", w: 224, h: 8, r: "radius-full", fill: "muted", clip: true });
      bar.appendChild(rect(Math.round(224 * 0.08), 8, { fill: "primary", name: "Indicator" }));
      return col({ name: "Demo", w: W, gap: 4, p: [48, 0], align: "center" }, [
        pill("8% context"),
        col({ name: "Hover Card", w: 256, p: 16, gap: 12, r: 22, fill: "background", stroke: "foreground", strokeO: 0.05, effects: SHADOW_LG }, [
          row({ w: "fill", justify: "between" }, [text("Context", { s: 14, lh: 20, wt: "Medium" }), text("10.7k / 128k", { s: 14, lh: 20, c: "muted_foreground" })]),
          bar,
          col({ w: "fill", gap: 4 }, [usage("Input", "8.4k"), usage("Output", "1.3k"), usage("Reasoning", "980")])]),
      ]);
    } },

    { name: "File Tree", file: "file_tree", desc: "A project's files as a folder tree; folders fold, and clicking a file selects it.", build: () => {
      const r = (kids, sel) => row({ w: "fill", h: 28, p: [0, 13], gap: 4, r: "radius-full", fill: sel ? "accent" : null }, kids);
      const folder = (name, kids) => col({ name: `Folder / ${name}`, w: "fill" }, [
        r([icon("CHEVRON_DOWN", 16), icon("FOLDER", 16), text(name, { s: 14, lh: 20 })]),
        col({ w: "fill", p: [0, 0, 0, 16] }, kids)]);
      const file = (name, sel) => r([icon("FILE", 16, sel ? "accent_foreground" : "foreground"), text(name, { s: 14, lh: 20, c: sel ? "accent_foreground" : "foreground" })], sel);
      return col({ name: "Demo", w: 320, p: [24, 0] }, [
        folder("app", [file("layout.tsx"), file("page.tsx")]),
        folder("components", [folder("ui", [file("button.tsx", true)]), file("login-form.tsx")])]);
    } },

    { name: "Inline Citation", file: "inline_citation", desc: "Sources cited right where a claim is made, as pills naming each source's site.", build: () => {
      const cite = (host) => row({ name: `Citation / ${host}`, h: 24, p: [0, 11], r: "radius-full", fill: "secondary" }, [text(host, { s: 12, lh: 16, wt: "Medium", c: "secondary_foreground" })]);
      const para = (parts) => row({ name: "Paragraph", w: "fill", wrap: true, gap: 3.5, rowGap: 0, align: "start" },
        parts.flatMap((p) => (p.startsWith("@") ? [cite(p.slice(1))] : p.split(" ").map((w) => text(w, { s: 14, lh: 22.75 })))));
      return col({ name: "Demo", w: W, gap: 12, p: [24, 0] }, [
        para(["Next.js streams a route in chunks, so the page shows up before every request finishes.", "@nextjs.org"]),
        para(["Wrap a slow part of the page in a Suspense boundary and React sends the fallback first. When the data resolves, the finished HTML streams into the same response and replaces the fallback, with no extra request from the browser.", "@react.dev",
          "Server Components help here, because their code never ships to the browser.", "@react.dev"]),
        para(["A loading.tsx file does the same for a whole route segment.", "@nextjs.org",
          "It all runs over chunked transfer encoding, so there is nothing extra to set up.", "@developer.mozilla.org"]),
      ]);
    } },

    { name: "Message", file: "message", desc: "One turn: the person's message, and the agent's reply with its actions.", build: () =>
      demo([
        col({ w: "fill", gap: 8, align: "end" }, [bubble("How do I add a settings dialog? It should open from the gear icon in the header.", 448), actions(["COPY", "PENCIL"])]),
        col({ w: "fill", gap: 8 }, [
          col({ w: "fill", gap: 16 }, [
            rich("Install Dialog, then open it from the gear button in `site-header.tsx`."),
            codeBlock("bash", ["npx shadcn@latest add dialog"]),
            rich("Wrap the button in a `DialogTrigger` and put the settings form in `DialogContent`. Focus moves into the dialog when it opens, and **Esc** closes it.")]),
          actions(["COPY", "THUMBS_UP", "THUMBS_DOWN", "REFRESH_CCW"])]),
      ], { w: 448, gap: 32 }) },

    { name: "Model Selector", file: "model_selector", desc: "Two menus in the prompt composer: the model the agent runs, and how hard it thinks.", build: () =>
      col({ name: "Demo", w: 512 }, [composer("Ask the agent to change your code...", {
        tools: [menuPill([pillText("GPT-5")]), menuPill([pillText("Effort"), pillText("Medium", "foreground")])] })]) },

    { name: "Plan", file: "plan", desc: "The steps an agent plans to take, ticked off as it works, with a count of what's done.", build: () =>
      demo([bubble("Migrate the dialog components to Base UI."),
        reply([group([coll("Plan: migrate to Base UI", { icon: "ROUTE", desc: "4 of 4 done", open: true }, [
          group(["Install @base-ui/react", "Replace the Radix imports", "Rename asChild to render", "Run the type checker"].map((s) => trace(s, { icon: "CIRCLE_CHECK" })))])]),
        answer("Migrated Dialog and AlertDialog. The type checker passes.")]),
        replay()]) },

    { name: "Prompt Input", file: "prompt_input", desc: "A message field with attachments, model and effort menus, and a send button.", build: () =>
      col({ name: "Demo", w: 512, p: [24, 0] }, [composer("Ask the agent to change your code...", {
        tools: [menuPill([pillText("GPT-5")]), menuPill([pillText("Effort"), pillText("Medium")])] })]) },

    { name: "Queue", file: "queue", desc: "The agent's todo list, split into what is left and what is done.", build: () =>
      demo([bubble("Add dark mode to the settings page."),
        reply([group([coll("4 completed", { icon: "LIST_CHECKS", open: true }, [
          group(["Add a dark variant to the theme tokens", "Read the theme from a cookie", "Add a toggle to the settings page", "Check contrast on the charts"].map((s) => trace(s, { icon: "CIRCLE_CHECK" })))])]),
        answer("Dark mode is in. The toggle is under Settings, Appearance.")]),
        replay()]) },

    { name: "Reasoning", file: "reasoning", desc: "A model's reasoning, folded behind how long it took once the model finishes.", build: () =>
      demo([bubble("Why is the checkout deploy so slow?"),
        reply([group([coll("Thought for 5s", { open: true }, [col({ w: "fill" }, [
          muted("The deploy log has three phases. Install takes 38s and next build takes 52s, both normal for this repo."),
          text(" ", { s: 14, lh: 22.75 }),
          muted("Image optimization takes 3m 50s. It reruns on every deploy because its cache key includes the commit hash, so the cache never hits.")])])]),
        answer("Image optimization is the bottleneck. Key its cache on the lockfile and the image directory instead of the commit hash, and the deploy should take under two minutes.")]),
        replay()]) },

    { name: "Sources", file: "sources", desc: "The pages the agent read to write a reply, counted in a trace row that opens on a link to each.", build: () =>
      demo([bubble("How do I start an Astro project with pnpm?"),
        reply([answer("Run pnpm create astro@latest and follow the prompts. It scaffolds the project and installs the dependencies."),
          group([coll("Used 3 sources", { icon: "GLOBE", open: true }, [
            group(["Install Astro | docs.astro.build", "create-astro | npmjs.com", "pnpm create | pnpm.io"].map((s) => trace(s, { ind: "ARROW_UP_RIGHT" })))])])]),
        replay()]) },

    { name: "Stack Trace", file: "stack_trace", desc: "A failed command and where it broke: the error, your code's frames, and the framework's frames folded under one row.", build: () =>
      demo([bubble("Reset the database and seed it."),
        reply([group([
          trace("Ran pnpm prisma migrate reset --skip-seed", { icon: "TERMINAL", open: false, max: 340 }),
          coll("Failed: TypeError: Cannot read properties of undefined (reading 'email')", { icon: "TERMINAL", status: "error", open: true, max: 340 }, [
            col({ w: "fill", gap: 8 }, [
              text("TypeError: Cannot read properties of undefined (reading 'email')", { mono: true, s: 12, lh: 16, c: "destructive", w: "fill" }),
              group([trace("seedUsers in prisma/seed.ts:27", { icon: "FILE_CODE" }), trace("main in prisma/seed.ts:51", { icon: "FILE_CODE" }),
                trace("4 framework frames", { icon: "LAYERS", open: false })])])])]),
        answer("The migrations ran, but the seed failed in seedUsers. One fixture has no profile, so profile.email is undefined.")]),
        replay()]) },

    { name: "Subagent", file: "subagent", desc: "The work of a subagent the agent hands a task to: its commands, then the report it sends back.", build: () =>
      demo([bubble("Why does image optimization rerun on every deploy?"),
        reply([group([coll("Ran the research subagent", { icon: "CIRCLE_CHECK", open: true }, [col({ w: "fill", gap: 12 }, [
          group(["grep -rn cacheKey scripts", "sed -n 13,15p scripts/optimize-images.ts", "ls public/images | wc -l"].map((c) => trace(`Ran ${c}`, { icon: "CIRCLE_CHECK", open: false, max: 316 }))),
          muted("The cache is keyed on the commit SHA, so every deploy misses it and optimizes all 1,240 images again.")])])]),
        answer("Image optimization reruns because its cache is keyed on the commit SHA, which changes on every deploy. Key the cache on a hash of public/images instead, and unchanged images will be skipped.")]),
        replay()]) },

    { name: "Suggestion", file: "suggestion", desc: "Short prompts above the composer that you can send to the agent in one click.", build: () =>
      col({ name: "Demo", w: 512, gap: 8, p: [24, 0] }, [
        row({ name: "Suggestions", w: "fill", gap: 8, clip: true }, ["Add a dark mode toggle", "Fix the failing build", "Write tests for the form", "Upgrade to Next.js 16", "Add a loading state", "Find unused dependencies"].map((s) => pill(s))),
        composer("Ask the agent to change your code...")]) },

    { name: "Task", file: "task", desc: "Tasks an agent works through, each open on its steps while it runs and folded when it finishes.", build: () =>
      demo([bubble("Add Open Graph metadata to the home page."),
        reply([group([trace("Found the project files", { icon: "CIRCLE_CHECK", open: false }), trace("Updated the page metadata", { icon: "CIRCLE_CHECK", open: false })]),
          answer("Added Open Graph defaults to app/layout.tsx and a title, description and image for the home page in app/page.tsx.")]),
        replay()]) },

    { name: "Terminal", file: "terminal", desc: "The commands the agent runs, each a trace row that opens on its log.", build: () =>
      demo([bubble("Run the checks, then build the app."),
        reply([group([trace("Ran pnpm lint", { icon: "TERMINAL", open: false }), trace("Ran pnpm test", { icon: "TERMINAL", open: false }),
          coll("Ran pnpm build", { icon: "TERMINAL", open: true }, [log(["> acme-chat@0.1.0 build", "> next build", "", "   ▲ Next.js 16.3.0", "   Creating an optimized production build ...",
            " ✓ Compiled successfully in 4.2s", " ✓ Generating static pages (12/12)", "", "Route (app)                Size  First Load JS",
            "┌ ○ /                     1.9 kB       112 kB", "└ ƒ /api/chat              141 B       102 kB"])])]),
        answer("Lint and tests pass, and the build compiled both routes.")]),
        replay()]) },

    { name: "Test Results", file: "test_results", desc: "A test run grouped by file, opened down to the failed test and its error.", build: () =>
      demo([bubble("Run the checkout tests."),
        reply([group([coll("Ran 5 tests, 1 failed", { icon: "FLASK_CONICAL", status: "error", open: true }, [group([
          trace("cart.test.ts, 3 tests", { icon: "FILE_CODE", open: false }),
          coll("payment.test.ts, 2 tests, 1 failed", { icon: "FILE_CODE", status: "error", open: true }, [group([
            trace("charges the saved card", { icon: "CHECK" }),
            coll("retries a declined card", { icon: "X", status: "error", open: true }, [log(["Expected 2 charge attempts, received 1", "", "  at Object.<anonymous> (src/payment.test.ts:58:22)"])])])])])])]),
        answer("One test failed. The payment client does not retry a declined card, so the second charge attempt never happens.")]),
        replay()]) },

    { name: "Tool", file: "tool", desc: "The tool calls an agent makes, each a trace row that opens on its output; a failed call shows its error.", build: () =>
      demo([bubble("Which package managers are installed?"),
        reply([group([trace("Ran node --version", { icon: "TERMINAL", open: false }), trace("Ran npm --version", { icon: "TERMINAL", open: false }),
          coll("Failed to run pnpm --version", { icon: "TERMINAL", status: "error", open: true }, [log(["command not found: pnpm"])])]),
        answer("Node 24 and npm 11 are installed. pnpm is not.")]),
        replay()]) },
  ];
})();
