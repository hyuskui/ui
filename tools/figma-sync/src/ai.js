// The AI Elements patterns from registry/examples/ai, each drawn at the state its demo settles in.

const W = 520;
const thread = (...kids) => col({ w: W, gap: 16 }, kids.filter(Boolean));
const replay = () => row({ w: W, justify: "end" }, [button("Replay", { kind: "ghost", size: "sm", icon: "REFRESH_CCW" })]);
const nested = (kids) => row({ w: "fill", gap: 0, p: [0, 0, 0, 7] }, [
  col({ w: "fill", gap: 8, p: [4, 0, 4, 16], stroke: "border", sides: "l" }, kids),
]);

const AI = [
  { name: "Chain of Thought", file: "chain_of_thought", desc: "The steps an agent took to reach an answer, with the sources each step used.", build: () =>
    thread(userMsg("Why is the checkout deploy so slow?", W),
      col({ w: W, gap: 8 }, [traceRow("Researched in 3 steps", { icon: "ROUTE", open: true }), nested([
        traceRow("Read the build log for dpl_8Kx2"),
        traceRow("Searched the web for next.js image cache key"),
        row({ gap: 6, p: [0, 0, 0, 24] }, [badge("nextjs.org", "secondary"), badge("vercel.com", "secondary")]),
        traceRow("Searched the code for cacheKey")])]),
      agentMsg("The image optimizer re-encodes every image on each deploy because the cache key includes the build ID. Pin the key to the image hash and the step drops from 4 minutes to 20 seconds.", W)) },

  { name: "Chat", file: "chat", desc: "The whole thread: messages, the composer, and a new-thread button.", build: () =>
    col({ w: 600, h: 560, stroke: "border", r: "radius", clip: true }, [
      row({ w: "fill", p: [10, 16], stroke: "border", sides: "b", justify: "between" }, [text("Settings dark mode", { s: 14, wt: "Medium" }), button("New Thread", { kind: "ghost", size: "sm", icon: "PLUS" })]),
      col({ w: "fill", grow: true, p: 24, gap: 16, align: "center" }, [
        userMsg("Add a dark mode toggle to the settings page.", 552),
        agentMsg("Added a ThemeProvider and a toggle under Settings, Appearance. It stores the choice in a cookie.", 552),
        userMsg("Make it follow the system setting by default.", 552)]),
      col({ w: "fill", p: [0, 24, 24, 24] }, [composer("Ask the agent...", { w: 552 })]),
    ]) },

  { name: "Checkpoint", file: "checkpoint", desc: "Marks a point in the conversation you can return to.", build: () =>
    thread(userMsg("Rename the button component to action.", W),
      agentMsg("Renamed Button to Action in components/ui/button.tsx.", W, false),
      row({ w: W, gap: 8 }, [icon("BOOKMARK", 14, "muted_foreground"), text("Button renamed", { s: 12, c: "muted_foreground", wt: "Medium" }), hr(), button("Restore", { kind: "ghost", size: "xs" })]),
      userMsg("Update the docs to match.", W),
      agentMsg("Updated the Button page to say Action.", W, false)) },

  { name: "Confirmation", file: "confirmation", desc: "Asks the user to approve a tool call before the agent runs it.", build: () =>
    thread(userMsg("Clean up the build folder.", W),
      traceRow("Thought", { icon: "SPARKLES", open: false }),
      surface({ w: W, p: 16, gap: 12 }, [
        row({ gap: 8 }, [icon("SHIELD_ALERT", 16), text("Run rm -rf dist?", { s: 14, wt: "Medium" })]),
        codePanel(["$ rm -rf dist"]),
        text("The command runs in this project.", { s: 14, c: "muted_foreground" }),
        row({ w: "fill", justify: "end", gap: 8 }, [button("Deny", { kind: "outline", size: "sm" }), button("Approve", { size: "sm" })])])) },

  { name: "Context", file: "context", desc: "How much of the context window the conversation has used.", build: () =>
    col({ gap: 6, align: "start" }, [
      row({ p: [4, 10], gap: 6, r: "radius-full", stroke: "border" }, [box("N", { w: 16, h: 16 }, [dot(16, null, { stroke: "muted" }), arc(16, 2, "foreground", 0.42)]), text("42%", { s: 12, wt: "Medium" })]),
      surface({ w: 260, p: 0, gap: 0 }, [
        col({ w: "fill", p: 12, gap: 8 }, [row({ w: "fill", justify: "between" }, [text("Context", { s: 14, wt: "Medium" }), text("84K / 200K", { s: 12, mono: true, c: "muted_foreground" })]), progress(0.42, 236)]),
        hr(),
        col({ w: "fill", p: 12, gap: 6 }, [["Input", "61K"], ["Output", "15K"], ["Reasoning", "8K"]].map(([k, v]) => row({ w: "fill", justify: "between" }, [text(k, { s: 12, c: "muted_foreground" }), text(v, { s: 12, mono: true })]))),
      ])]) },

  { name: "File Tree", file: "file_tree", desc: "A project's files as a folder tree.", build: () => {
    const node = (name, depth, o = {}) => row({ w: "fill", h: 28, p: [0, 8, 0, 8 + depth * 16], gap: 6, r: "radius-sm", fill: o.sel ? "accent" : null }, [
      o.folder ? icon(o.open ? "CHEVRON_DOWN" : "CHEVRON_RIGHT", 14, "muted_foreground") : box("H", { w: 14, h: 14 }),
      icon(o.folder ? (o.open ? "FOLDER_OPEN" : "FOLDER") : name.endsWith(".rs") ? "FILE_CODE" : "FILE", 16, o.folder ? "foreground" : "muted_foreground"),
      text(name, { s: 14, mono: !o.folder, wt: o.sel ? "Medium" : "Regular" })]);
    return col({ w: 280, p: 6, stroke: "border", r: "radius", fill: "background" }, [
      node("src", 0, { folder: true, open: true }), node("ui", 1, { folder: true, open: true }), node("button.rs", 2, { sel: true }), node("card.rs", 2), node("mod.rs", 2),
      node("theme.rs", 1), node("main.rs", 1), node("assets", 0, { folder: true }), node("Cargo.toml", 0)]);
  } },

  { name: "Inline Citation", file: "inline_citation", desc: "Sources cited right where a claim is made.", build: () =>
    col({ w: W, gap: 8 }, [
      row({ w: "fill", wrap: true, gap: 4, rowGap: 6 }, [
        ..."The App Router streams a route to the browser as it renders.".split(" ").map((w) => text(w, { s: 14 })),
        badge("nextjs.org +1", "secondary"),
        ..."Wrap slow parts in Suspense to show a fallback until they load.".split(" ").map((w) => text(w, { s: 14 })),
        badge("react.dev", "secondary")]),
      surface({ w: 320, p: 12, gap: 6 }, [row({ gap: 6 }, [icon("GLOBE", 14, "muted_foreground"), text("nextjs.org", { s: 12, c: "muted_foreground" })]), text("Linking and Navigating", { s: 14, wt: "Medium" }), text("How the App Router streams a route to the browser.", { s: 14, c: "muted_foreground", w: "fill" })]),
    ]) },

  { name: "Message", file: "message", desc: "One turn: the person's message, and the agent's reply with its actions.", build: () =>
    thread(userMsg("How do I center a div?", W),
      agentMsg("Use flexbox on the parent: display: flex, then justify-content and align-items set to center.", W)) },

  { name: "Model Selector", file: "model_selector", desc: "Two menus in the composer: the model, and how hard it thinks.", build: () =>
    row({ gap: 16, align: "start" }, [
      composer("Ask the agent to change your code...", { w: 420, tools: [button("GPT-5", { kind: "ghost", size: "sm", trail: "CHEVRON_DOWN" }), button("Medium", { kind: "ghost", size: "sm", icon: "SPARKLES", trail: "CHEVRON_DOWN" })] }),
      menu([{ heading: "OpenAI" }, { label: "GPT-5", check: true, active: true }, { label: "GPT-5 mini", check: false }, "-", { heading: "Anthropic" }, { label: "Claude Sonnet 4.5", check: false }, { label: "Claude Haiku 4.5", check: false }], { w: 220 }),
    ]) },

  { name: "Plan", file: "plan", desc: "The steps an agent plans to take, ticked off as it works.", build: () =>
    thread(userMsg("Migrate the dialog components to Base UI.", W),
      surface({ w: W, p: 16, gap: 10 }, [
        row({ w: "fill", gap: 8 }, [icon("LIST_TODO", 16), text("Plan: migrate to Base UI", { s: 14, wt: "Medium", grow: true }), text("4 of 4", { s: 12, c: "muted_foreground" })]),
        ...["Install @base-ui/react", "Replace the Radix imports", "Rename asChild to render", "Run the type checker"].map((s) => row({ gap: 8 }, [icon("CIRCLE_CHECK", 16, "muted_foreground"), text(s, { s: 14, c: "muted_foreground", strike: true })]))]),
      agentMsg("Migrated Dialog and AlertDialog. The type checker passes.", W)) },

  { name: "Prompt Input", file: "prompt_input", desc: "A message field with attachments and a send button.", build: () =>
    col({ gap: 8 }, [
      row({ gap: 8 }, [row({ gap: 6, p: [4, 8], r: "radius-md", stroke: "border" }, [icon("IMAGE", 14, "muted_foreground"), text("mockup.png", { s: 12 }), icon("X", 12, "muted_foreground")])]),
      composer("Ask the agent to change your code...", { tools: [button("GPT-5", { kind: "ghost", size: "sm", trail: "CHEVRON_DOWN" })] })]) },

  { name: "Queue", file: "queue", desc: "The agent's todo list, split into what is left and what is done.", build: () =>
    thread(userMsg("Add dark mode to the settings page.", W),
      surface({ w: W, p: 0, gap: 0 }, [
        col({ w: "fill", p: 14, gap: 8 }, [row({ gap: 8 }, [icon("LIST_TODO", 16, "muted_foreground"), text("Up next · 2", { s: 12, wt: "Medium", c: "muted_foreground" })]),
          ...["Add a toggle to the settings page", "Check contrast on the charts"].map((s) => row({ gap: 8 }, [icon("CIRCLE", 16, "muted_foreground"), text(s, { s: 14 })]))]),
        hr(),
        col({ w: "fill", p: 14, gap: 8 }, [row({ gap: 8 }, [icon("LIST_CHECKS", 16, "muted_foreground"), text("Done · 2", { s: 12, wt: "Medium", c: "muted_foreground" })]),
          ...["Add a dark variant to the theme tokens", "Read the theme from a cookie"].map((s) => row({ gap: 8 }, [icon("CIRCLE_CHECK", 16, "muted_foreground"), text(s, { s: 14, c: "muted_foreground", strike: true })]))])])) },

  { name: "Reasoning", file: "reasoning", desc: "A model's reasoning, folded to a one-line summary when it finishes.", build: () =>
    thread(userMsg("Why is the checkout deploy so slow?", W),
      col({ w: W, gap: 8 }, [traceRow("Thought for 5s", { icon: "SPARKLES", open: true }), nested([text("The build log shows the image step taking most of the time. Each deploy gets a new build ID, and the optimizer keys its cache on it, so nothing carries over.", { s: 14, c: "muted_foreground", w: "fill", lh: 22 })])]),
      agentMsg("The image cache is keyed on the build ID, so every deploy starts cold.", W)) },

  { name: "Sources", file: "sources", desc: "The pages the agent read to write a reply.", build: () =>
    thread(userMsg("How do I start an Astro project with pnpm?", W),
      col({ w: W, gap: 8 }, [traceRow("Used 3 sources", { icon: "BOOK_OPEN", open: true }), nested(["Install Astro | docs.astro.build", "pnpm create | pnpm.io", "Project structure | docs.astro.build"].map((s) => row({ gap: 8 }, [icon("GLOBE", 14, "muted_foreground"), text(s, { s: 14, under: true })])))]),
      agentMsg("Run pnpm create astro@latest, pick a template, then pnpm dev to start the dev server.", W)) },

  { name: "Stack Trace", file: "stack_trace", desc: "A failed command and where it broke.", build: () =>
    thread(userMsg("Reset the database and seed it.", W),
      col({ w: W, gap: 8 }, [traceRow("Failed: relation \"users\" does not exist", { status: "failed", open: true }),
        nested([codePanel(["$ pnpm db:seed", "error: relation \"users\" does not exist", "    at seed (scripts/seed.ts:14:9)", "    at main (scripts/seed.ts:42:3)"])])]),
      agentMsg("The seed ran before the migrations. Run pnpm db:migrate first, then seed again.", W)) },

  { name: "Subagent", file: "subagent", desc: "The work of a subagent the agent hands a task to.", build: () =>
    thread(userMsg("Why does image optimization rerun on every deploy?", W),
      col({ w: W, gap: 8 }, [traceRow("Ran the research subagent", { icon: "BOT", open: true }), nested([
        traceRow("Ran rg cacheKey --type ts", { icon: "TERMINAL" }),
        traceRow("Ran cat next.config.ts", { icon: "TERMINAL" }),
        text("The cache key includes BUILD_ID, which changes each deploy.", { s: 14, c: "muted_foreground", w: "fill" })])]),
      agentMsg("Because next.config.ts adds the build ID to the image cache key.", W)) },

  { name: "Suggestion", file: "suggestion", desc: "Short prompts you can send to the agent in one click.", build: () =>
    col({ w: W, gap: 12 }, [
      row({ w: "fill", wrap: true, gap: 8, rowGap: 8 }, ["Add a dark mode toggle", "Fix the failing build", "Write tests for the form", "Upgrade to Next.js 16", "Add a loading state", "Find unused dependencies"].map((s) => button(s, { kind: "outline", size: "sm", r: "radius-full" }))),
      composer()]) },

  { name: "Task", file: "task", desc: "A task an agent works through, step by step.", build: () =>
    thread(userMsg("Add Open Graph metadata to the home page.", W),
      col({ w: W, gap: 8 }, [traceRow("Updating the page metadata", { status: "running", open: true }), nested([
        traceRow("Found the project files"), traceRow("Searched for generateMetadata"), traceRow("Read app/layout.tsx"),
        traceRow("Editing app/layout.tsx", { status: "running" })])])) },

  { name: "Terminal", file: "terminal", desc: "A command the agent runs, with its output as it streams.", build: () =>
    thread(userMsg("Run the checks, then build the app.", W),
      col({ w: W, gap: 8 }, [traceRow("Ran pnpm build", { icon: "TERMINAL", open: true }), nested([codePanel(["$ pnpm build", "▲ Next.js 16.0.0", "✓ Compiled successfully in 4.2s", "Route (app)                Size  First Load JS", "┌ ○ /                     5.1 kB        108 kB", "└ ○ /settings             2.3 kB        105 kB"])])]),
      agentMsg("Lint and tests pass, and the build compiled both routes.", W)) },

  { name: "Test Results", file: "test_results", desc: "A test run grouped by file, opened down to the failed test.", build: () =>
    thread(userMsg("Run the checkout tests.", W),
      col({ w: W, gap: 8 }, [traceRow("Ran pnpm test checkout", { icon: "FLASK_CONICAL", open: true }), nested([
        row({ gap: 8 }, [badge("7 passed", "secondary"), badge("1 failed", "destructive"), badge("Skipped 1", "outline")]),
        traceRow("cart.test.ts · 4 passed"),
        traceRow("checkout.test.ts · 1 failed", { status: "failed", open: true }),
        codePanel(["✕ applies the discount code", "  Expected: 90", "  Received: 100"])])])) },

  { name: "Tool", file: "tool", desc: "A tool call: a trace row that runs, then opens on its input and output.", build: () =>
    thread(userMsg("Which package managers are installed?", W),
      col({ w: W, gap: 8 }, [traceRow("Ran which node npm pnpm", { icon: "TERMINAL", open: true }), nested([codePanel(["$ which node npm pnpm", "/usr/local/bin/node", "/usr/local/bin/npm", "pnpm not found"])])]),
      agentMsg("Node 24 and npm 11 are installed. pnpm is not.", W)) },
];
