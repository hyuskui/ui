// The blocks from registry/examples/blocks, each one frame at the block's desktop width: the
// site's preview is 1336px wide (max-w-[1400px] less its padding) and 800px tall.

const BLOCKS_A = (() => {
  const W = 1336, H = 800;

  // ---- The new-york form pieces the login and signup blocks share ----
  const label = (t) => text(t, { s: 14, wt: "Medium", lh: 19.25 });
  /** A Field: label, control and help text, 12px apart. */
  const fld = (name, control, help) => col({ name: `Field / ${name}`, w: "fill", gap: 12 }, [
    label(name), control, help ? text(help, { s: 14, c: "muted_foreground", lh: 21, w: "fill" }) : null,
  ].filter(Boolean));
  const input = (placeholder) => field(placeholder, { placeholder: true });
  const password = () => col({ name: "Field / Password", w: "fill", gap: 12 }, [
    row({ w: "fill", h: 20 }, [label("Password"), spacer(), text("Forgot your password?", { s: 14 })]),
    field(""),
  ]);
  /** FieldDescription: muted, centered, its links underlined. parts: [text, link?][] */
  const note = (parts) => row({ name: "Description", w: "fill", wrap: true, justify: "center", gap: 4, rowGap: 0 },
    parts.flatMap(([t, link]) => t.trim().split(" ").map((w) => text(w, { s: 14, lh: 21, c: "muted_foreground", under: !!link }))));
  const signUp = () => note([["Don't have an account?"], ["Sign up", true]]);
  const signIn = () => note([["Already have an account?"], ["Sign in", true]]);
  const terms = () => col({ w: "fill", p: [0, 24] }, [note([["By clicking continue, you agree to our"], ["Terms of Service", true], ["and"], ["Privacy Policy.", true]])]);
  const separator = (t) => row({ name: "Separator", w: "fill", gap: 8 }, [hr(), text(t, { s: 14, c: "muted_foreground" }), hr()]);
  /** An outline button with a brand mark (APPLE, GITHUB, GOOGLE, META); label null leaves the mark alone. */
  const social = (label, mark) => row({
    name: `Button / ${label ?? mark}`, w: "fill", h: 36, gap: 8, p: [0, 16], justify: "center",
    fill: "background", stroke: "border", r: "radius-md", effects: SHADOW_SM,
  }, [icon(mark, 16), label ? text(label, { s: 14, wt: "Medium" }) : null].filter(Boolean));
  const brand = () => row({ name: "Brand", gap: 8 }, [
    row({ w: 24, h: 24, r: "radius-md", fill: "primary", justify: "center" }, [icon("GALLERY_VERTICAL_END", 16, "primary_foreground")]),
    text("Acme Inc.", { s: 16, wt: "Medium" }),
  ]);
  const heading = (title, sub, o = {}) => col({ w: "fill", gap: o.gap ?? 4, align: "center" }, [
    text(title, { s: o.s ?? 24, wt: o.wt ?? "Bold", lh: o.s === 20 ? 28 : 32 }),
    text(sub, { s: o.subS ?? 14, c: "muted_foreground", align: "CENTER" }),
  ]);
  /** A new-york Card: 24px inset and gaps, an optional title and description. */
  const card = (o, kids) => surface({ w: o.w ?? "fill", p: o.p ?? 24, gap: 24, clip: o.clip }, [
    o.title ? col({ w: "fill", gap: 8 }, [text(o.title, { s: 16, wt: "SemiBold" }), text(o.desc, { s: 14, c: "muted_foreground", w: "fill" })]) : null,
    ...kids,
  ].filter(Boolean));
  const group = (kids, w = "fill") => col({ name: "Field Group", w, gap: 28 }, kids);
  const actions = (kids) => col({ w: "fill", gap: 12 }, kids);
  /** shadcn's /placeholder.svg, drawn as a muted panel; no image is uploaded. */
  const cover = (w) => col({ name: "Cover image", w, h: "fill", fill: "muted" }, []);
  /** A page that centers its content, like the blocks' min-h-svh wrappers. */
  const page = (o, kids) => col({ name: "Page", w: W, h: o.h ?? H, fill: o.bg ?? "background", p: 40, gap: o.gap ?? 0, align: "center", justify: "center" }, kids);
  const wide = (o, kids) => col({ w: o.w ?? 384, gap: o.gap ?? 24 }, kids);

  // ---- The crypto blocks' pieces ----
  const card2 = (o, kids) => col({ fill: "card", stroke: "border", r: "radius-card", ...o }, kids);
  /** A Nova card: 16px inset, a 16px medium title and a description 4px under it. */
  const nova = (o, kids) => surface({ w: o.w ?? "fill", p: 16, gap: 16 }, [
    col({ w: "fill", gap: 4 }, [text(o.title, { s: 16, wt: "Medium" }), o.desc ? text(o.desc, { s: 14, c: "muted_foreground" }) : null].filter(Boolean)),
    ...kids,
  ]);
  const small = (t, c = "muted_foreground") => text(t, { s: 12, c });
  const iconBtn = (name, o = {}) => row({ name: `Button / ${name}`, w: 32, h: 32, r: "radius-md", justify: "center" }, [icon(name, 16, o.c || "muted_foreground")]);

  return [
    { name: "crypto-01", file: "crypto_01", desc: "A swap page with a price chart, on sample data.", build: () => {
      const closes = [2812, 2790, 2855, 2901, 2874, 2930, 2968, 2944, 2989, 3021, 2978, 3006, 3047, 3000];
      const nav = (t, on) => text(t, { s: 14, wt: "Medium", c: on ? "foreground" : "muted_foreground" });
      const pill = (sym) => row({ name: "Token", p: [4, 12, 4, 4], gap: 6, r: "radius-full", stroke: "border", fill: "background" }, [avatar(sym[0], 22), text(sym, { s: 14, wt: "Medium" })]);
      const panel = (lbl, sym, bal, max) => col({ name: lbl, w: "fill", p: 16, gap: 4, r: "radius", fill: "muted" }, [
        small(lbl),
        row({ w: "fill", h: 44, gap: 12 }, [text("0", { s: 28, c: "muted_foreground" }), spacer(), pill(sym)]),
        row({ w: "fill", justify: "between" }, [small("$0.00"), row({ gap: 4 }, [small(bal), max ? button("Max", { kind: "ghost", size: "xs" }) : null].filter(Boolean))]),
      ]);
      const swap = col({ name: "Swap", w: 420, p: 16, gap: 12, r: "radius-card", stroke: "border", fill: "card" }, [
        row({ w: "fill", justify: "between" }, [text("Swap", { s: 16, wt: "SemiBold" }), iconBtn("SETTINGS_2")]),
        col({ w: "fill", gap: 4 }, [
          panel("You pay", "ETH", "1.2345 ETH · Ether", true),
          panel("You receive", "USDC", "2,500.12 USDC · USD Coin", false),
          // The flip button straddles the two panels, ringed in the card's colour.
          row({ name: "Flip", w: 40, h: 40, r: "radius", fill: "muted", stroke: "card", sw: 4, justify: "center", abs: [174, 98] }, [icon("ARROW_UP_DOWN", 16)]),
        ]),
        button("Enter an amount", { size: "lg", w: "fill", disabled: true }),
      ]);
      const stat = (l, v) => col({ grow: true }, [small(l), text(v, { s: 14, wt: "Medium" })]);
      const market = nova({ w: 440, title: "ETH / USD", desc: "Last 14 days · sample prices" }, [col({ w: "fill", gap: 16 }, [
        row({ gap: 8, align: "end" }, [text("$3,000.00", { s: 30, wt: "SemiBold" }),
          row({ name: "Badge / +6.68%", fill: "secondary", r: "radius-full", p: [2, 8], gap: 4 }, [icon("TRENDING_UP", 12, "secondary_foreground"), text("+6.68%", { s: 12, wt: "Medium", c: "secondary_foreground" })])]),
        plot({ kind: "area", w: 408, h: 200, categories: closes.map((_, i) => `Nov ${i + 17}`), series: [{ label: "ETH", values: closes }], yAxis: false, legend: false, format: (v) => `$${v.toFixed(0)}` }),
        row({ w: "fill", gap: 16 }, [stat("24h volume", "$48.2M"), stat("Pool depth", "$4.0M"), stat("Fee tier", "0.30%")]),
      ])]);
      return col({ name: "Page", w: W, h: H, fill: "background" }, [
        row({ name: "Header", w: "fill", h: 56, p: [0, 24], justify: "between", stroke: "border", sides: "b" }, [
          row({ gap: 24 }, [
            row({ gap: 8 }, [row({ w: 28, h: 28, r: "radius", fill: "primary", justify: "center" }, [text("S", { s: 14, wt: "SemiBold", c: "primary_foreground" })]), text("Sample Exchange", { s: 16, wt: "SemiBold" })]),
            nav("Swap", true), nav("Pool"), nav("Portfolio"),
          ]),
          row({ gap: 8 }, [
            row({ name: "Button / Mainnet", h: 32, p: [0, 12], gap: 6, fill: "background", stroke: "border", r: "radius-md", effects: SHADOW_SM }, [avatar("M", 16), text("Mainnet", { s: 14, wt: "Medium" }), icon("CHEVRON_DOWN", 12, "muted_foreground")]),
            button("0x0000…11cE", { kind: "secondary", size: "sm" }),
          ]),
        ]),
        row({ name: "Body", w: "fill", grow: true, gap: 32, p: 32, justify: "center", align: "center" }, [swap, market]),
      ]);
    } },

    { name: "crypto-02", file: "crypto_02", desc: "A portfolio dashboard with holdings, value history, a lending position and activity, on sample data.", build: () => {
      // Values computed from the block's sample holdings with registry/ui/onchain.rs' formatting.
      const holdings = [
        ["ETH", "Ether", "4.2345", "$12,703.70", "+2.14%", "41.58%", 0.4158],
        ["WBTC", "Wrapped Bitcoin", "0.1421", "$8,526.20", "−0.87%", "27.90%", 0.279],
        ["USDC", "USD Coin", "6,500.12", "$6,500.12", "+0.01%", "21.27%", 0.2127],
        ["DAI", "Dai Stablecoin", "2,820.5", "$2,819.93", "−0.02%", "9.23%", 0.0923],
      ];
      const history = [30120, 30480, 29910, 30260, 31050, 30870, 31420, 31980, 31610, 32240, 32700, 32380, 33150, 33420, 33871];
      const activity = [
        ["ARROW_UP_DOWN", "Swapped 1 ETH for 2,991 USDC", "Today, 14:32", "Pending"],
        ["ARROW_UP_RIGHT", "Sent 250 USDC to 0x0000…0B0b", "Today, 11:05", ""],
        ["ARROW_DOWN", "Received 0.05 WBTC", "Yesterday, 18:02", ""],
        ["ARROW_UP_DOWN", "Swapped 2 ETH for USDC", "Yesterday, 09:47", "Failed"],
      ];
      const statCard = (l, v, sub, trend) => card2({ name: l, grow: true, p: [12, 16], gap: 4 }, [
        small(l), text(v, { s: 20, wt: "SemiBold" }),
        row({ gap: 4 }, [trend ? icon("TRENDING_UP", 12, "muted_foreground") : null, small(sub)].filter(Boolean)),
      ]);
      const cols = [[null, "start"], [null, "end"], [110, "end"], [80, "end"]];
      const tr = (cells, head, last) => row({ w: "fill", h: head ? 40 : 44, stroke: "border", sides: last ? "" : "b" }, cells.map((c, i) =>
        row({ w: cols[i][0] ?? undefined, grow: !cols[i][0], justify: cols[i][1], p: [0, 8] }, [c])));
      const th = (t) => text(t, { s: 14, wt: "Medium", c: "muted_foreground" });
      const table = col({ name: "Holdings", w: "fill", r: "radius-card", stroke: "border", p: [0, 8] }, [
        tr(["Asset", "Balance", "Value", "24h"].map(th), true),
        ...holdings.map(([sym, name, bal, val, ch], i) => tr([
          row({ gap: 8 }, [avatar(sym[0], 22), text(sym, { s: 14, wt: "Medium" }), text(name, { s: 14, c: "muted_foreground" })]),
          text(bal, { s: 14 }), text(val, { s: 14, wt: "Medium" }), text(ch, { s: 14, c: ch.startsWith("−") ? "destructive" : "muted_foreground" }),
        ], false, i === holdings.length - 1)),
      ]);
      const alloc = nova({ title: "Allocation" }, [col({ w: "fill", gap: 12 }, holdings.map(([sym, , , , , share, f]) => {
        const track = box("N", { name: "Track", w: 308, h: 6, r: "radius-full", fill: "muted", clip: true });
        track.appendChild(rect(Math.round(308 * f), 6, { fill: "foreground", r: "radius-full", name: "Share" }));
        return col({ w: "fill", gap: 4 }, [row({ w: "fill", justify: "between" }, [text(sym, { s: 12, wt: "Medium" }), small(share)]), track]);
      }))]);
      const feed = nova({ title: "Activity" }, [col({ w: "fill", gap: 12 }, activity.map(([g, t, time, status]) => row({ w: "fill", gap: 12 }, [
        row({ w: 28, h: 28, r: "radius-full", fill: "muted", justify: "center" }, [icon(g, 12)]),
        col({ grow: true }, [text(t, { s: 14, w: "fill" }), small(time)]),
        status ? badge(status, status === "Failed" ? "destructive" : "outline") : null,
      ].filter(Boolean))))]);
      return col({ name: "Page", w: W, h: H, fill: "background", p: 16, gap: 16 }, [
        row({ name: "Header", w: "fill", justify: "between" }, [
          row({ gap: 12 }, [avatar("A", 40), col({}, [text("alice.eth", { s: 18, wt: "SemiBold" }), row({ gap: 4 }, [text("0x0000…11cE", { s: 12, mono: true, c: "muted_foreground" }), icon("COPY", 12, "muted_foreground")])])]),
          row({ gap: 8 }, [badge("Sample data", "outline"), button("Send", { kind: "outline", size: "sm" }), button("Receive", { size: "sm" })]),
        ]),
        row({ name: "Stats", w: "fill", gap: 16, align: "start" }, [
          statCard("Net worth", "$30,549.95", "+0.63% today", true),
          statCard("Change today", "+$191.43", "Across 4 assets"),
          statCard("Lending", "$6,000.00 borrowed", "Against $15,000.00 supplied"),
          statCard("Health factor", "2.06", "Liquidation below 1.00"),
        ]),
        row({ w: "fill", grow: true, gap: 16, align: "start" }, [
          col({ grow: true, gap: 16 }, [
            nova({ title: "Net worth", desc: "Last 15 days · sample history" }, [plot({ kind: "area", w: 916, h: 120, categories: history.map((_, i) => `Nov ${16 + i}`), series: [{ label: "Net worth", values: history }], yAxis: false, legend: false, format: (v) => `$${v.toFixed(0)}` })]),
            table,
          ]),
          col({ w: 340, gap: 16 }, [alloc, feed]),
        ]),
      ]);
    } },

    { name: "crypto-03", file: "crypto_03", desc: "A staking page with APY, rewards history and a stake and unstake card, on sample data.", build: () => {
      const weekly = [4.1, 4.3, 4.0, 4.6, 4.4, 4.8, 4.7, 5.1];
      const stat = (l, v, sub) => card2({ name: l, grow: true, p: 16, gap: 2 }, [small(l), text(v, { s: 20, wt: "SemiBold" }), small(sub)]);
      const line = (l, v) => row({ w: "fill", justify: "between" }, [text(l, { s: 14, c: "muted_foreground" }), text(v, { s: 14 })]);
      const left = col({ grow: true, gap: 24 }, [
        col({ w: "fill", gap: 16 }, [
          row({ gap: 12 }, [avatar("E", 40), col({}, [text("Stake ETH", { s: 24, wt: "SemiBold" }), text("Earn rewards on ETH and receive stSMPL, a receipt token you can unstake.", { s: 14, c: "muted_foreground" })])]),
          row({ w: "fill", gap: 16 }, [stat("APY", "3.82%", "Variable, sample"), stat("Total staked", "84,250 ETH", "$252,750,000.00"), stat("Your stake", "12.6217 ETH", "$37,865.16")]),
        ]),
        nova({ title: "Your weekly rewards", desc: "Sample history, in milli-ETH" }, [plot({ kind: "bar", w: 592, h: 170, categories: weekly.map((_, i) => `W${i + 1}`), series: [{ label: "Rewards", values: weekly }], yAxis: false, legend: false, format: (v) => `${v.toFixed(1)} mETH` })]),
        card2({ name: "Claim", w: "fill", p: 16, gap: 0 }, [row({ w: "fill", justify: "between" }, [
          col({}, [small("Unclaimed rewards"), text("0.04125 ETH", { s: 18, wt: "SemiBold" }), small("$123.75")]),
          button("Claim", { kind: "outline" }),
        ])]),
      ]);
      const stake = card2({ name: "Stake", w: "fill", p: 20, gap: 16 }, [
        row({ name: "Tabs", p: 3, r: "radius", fill: "muted" }, [
          row({ p: [6, 12], r: "radius-md", fill: "background", effects: SHADOW_SM }, [text("Stake", { s: 14, wt: "Medium" })]),
          row({ p: [6, 12] }, [text("Unstake", { s: 14, wt: "Medium", c: "muted_foreground" })]),
        ]),
        col({ w: "fill", gap: 8 }, [label("Amount to stake"), row({ name: "Input Group", w: "fill", h: 36, p: [0, 8, 0, 12], gap: 8, r: "radius-md", stroke: "input", fill: "background", effects: SHADOW_SM }, [
          text("0.0", { s: 20, c: "muted_foreground", grow: true }), button("Max", { kind: "secondary", size: "xs" }), text("ETH", { s: 14, c: "muted_foreground" }),
        ])]),
        col({ w: "fill", gap: 8 }, [line("Available", "4.2345 ETH"), line("You receive", "0 stSMPL"), line("Exchange rate", "1 stSMPL = 1.05181 ETH"), line("Est. yearly rewards", "0 ETH")]),
        button("Stake", { size: "lg", w: "fill" }),
        row({ gap: 6 }, [icon("INFO", 12, "muted_foreground"), small("Sample pool. Rewards are not guaranteed.")]),
      ]);
      return row({ name: "Page", w: W, h: H, fill: "background", justify: "center", align: "start" }, [
        row({ w: 1100, gap: 32, p: 32, align: "start" }, [
          left,
          col({ w: 380, gap: 12 }, [row({ w: "fill", justify: "between" }, [text("Your position", { s: 16, wt: "SemiBold" }), badge("3.82% APY", "secondary")]), stake]),
        ]),
      ]);
    } },

    { name: "login-01", file: "login_01", desc: "A simple login form.", build: () =>
      page({}, [card({ w: 384, title: "Login to your account", desc: "Enter your email below to login to your account" }, [group([
        fld("Email", input("m@example.com")), password(),
        actions([button("Login", { w: "fill" }), button("Login with Google", { kind: "outline", w: "fill" }), signUp()]),
      ])])]) },

    { name: "login-02", file: "login_02", desc: "A two column login page with a cover image.", build: () =>
      row({ name: "Page", w: W, h: H, fill: "background", align: "start" }, [
        col({ w: W / 2, h: "fill", p: 40, gap: 16 }, [brand(), col({ w: "fill", grow: true, justify: "center", align: "center" }, [group([
          heading("Login to your account", "Enter your email below to login to your account"),
          fld("Email", input("m@example.com")), password(), button("Login", { w: "fill" }), separator("Or continue with"),
          actions([social("Login with GitHub", "GITHUB"), signUp()]),
        ], 320)])]),
        cover(W / 2),
      ]) },

    { name: "login-03", file: "login_03", desc: "A login page with a muted background color.", build: () =>
      page({ bg: "muted" }, [wide({}, [row({ w: "fill", justify: "center" }, [brand()]), card({ w: "fill" }, [
        heading("Welcome back", "Login with your Apple or Google account", { s: 20, wt: "SemiBold", gap: 8 }),
        group([
          actions([social("Login with Apple", "APPLE"), social("Login with Google", "GOOGLE")]),
          separator("Or continue with"), fld("Email", input("m@example.com")), password(),
          actions([button("Login", { w: "fill" }), signUp()]),
        ]),
      ]), terms()])]) },

    { name: "login-04", file: "login_04", desc: "A login page with form and image.", build: () =>
      page({ bg: "muted" }, [wide({ w: 896 }, [card({ w: "fill", p: 0, clip: true }, [row({ w: "fill", align: "start" }, [
        col({ w: 448, p: 32 }, [group([
          heading("Welcome back", "Login to your Acme Inc account", { gap: 8, subS: 16 }),
          fld("Email", input("m@example.com")), password(), button("Login", { w: "fill" }), separator("Or continue with"),
          row({ w: "fill", gap: 16 }, [social(null, "APPLE"), social(null, "GOOGLE"), social(null, "META")]),
          signUp(),
        ])]),
        cover(446),
      ])]), terms()])]) },

    { name: "login-05", file: "login_05", desc: "A simple email-only login page.", build: () =>
      page({}, [wide({}, [group([
        col({ w: "fill", gap: 8, align: "center" }, [row({ w: 32, h: 32, justify: "center" }, [icon("GALLERY_VERTICAL_END", 24)]), text("Welcome to Acme Inc.", { s: 20, wt: "Bold", lh: 28 }), signUp()]),
        fld("Email", input("m@example.com")), button("Login", { w: "fill" }), separator("Or"),
        row({ w: "fill", gap: 16 }, [social("Continue with Apple", "APPLE"), social("Continue with Google", "GOOGLE")]),
      ]), terms()])]) },

    { name: "signup-01", file: "signup_01", desc: "A simple signup form.", build: () =>
      page({ h: 900 }, [card({ w: 384, title: "Create an account", desc: "Enter your information below to create your account" }, [group([
        fld("Full Name", input("John Doe")),
        fld("Email", input("m@example.com"), "We'll use this to contact you. We will not share your email with anyone else."),
        fld("Password", field(""), "Must be at least 8 characters long."),
        fld("Confirm Password", field(""), "Please confirm your password."),
        actions([button("Create Account", { w: "fill" }), button("Sign up with Google", { kind: "outline", w: "fill" }), col({ w: "fill", p: [0, 24] }, [signIn()])]),
      ])])]) },

    { name: "signup-02", file: "signup_02", desc: "A two column signup page with a cover image.", build: () =>
      row({ name: "Page", w: W, h: 900, fill: "background", align: "start" }, [
        col({ w: W / 2, h: "fill", p: 40, gap: 16 }, [brand(), col({ w: "fill", grow: true, justify: "center", align: "center" }, [group([
          heading("Create your account", "Fill in the form below to create your account"),
          fld("Full Name", input("John Doe")),
          fld("Email", input("m@example.com"), "We'll use this to contact you. We will not share your email with anyone else."),
          fld("Password", field(""), "Must be at least 8 characters long."),
          fld("Confirm Password", field(""), "Please confirm your password."),
          button("Create Account", { w: "fill" }), separator("Or continue with"),
          actions([social("Sign up with GitHub", "GITHUB"), col({ w: "fill", p: [0, 24] }, [signIn()])]),
        ], 320)])]),
        cover(W / 2),
      ]) },

    { name: "signup-03", file: "signup_03", desc: "A signup page with a muted background color.", build: () =>
      page({ bg: "muted" }, [wide({}, [row({ w: "fill", justify: "center" }, [brand()]), card({ w: "fill" }, [
        heading("Create your account", "Enter your email below to create your account", { s: 20, wt: "SemiBold", gap: 8 }),
        group([
          fld("Full Name", input("John Doe")), fld("Email", input("m@example.com")),
          col({ w: "fill", gap: 12 }, [row({ w: "fill", gap: 16, align: "start" }, [col({ grow: true }, [fld("Password", field(""))]), col({ grow: true }, [fld("Confirm Password", field(""))])]), text("Must be at least 8 characters long.", { s: 14, lh: 21, c: "muted_foreground" })]),
          actions([button("Create Account", { w: "fill" }), signIn()]),
        ]),
      ]), terms()])]) },

    { name: "signup-04", file: "signup_04", desc: "A signup page with form and image.", build: () =>
      page({ bg: "muted" }, [wide({ w: 896 }, [card({ w: "fill", p: 0, clip: true }, [row({ w: "fill", align: "start" }, [
        col({ w: 448, p: 32 }, [group([
          heading("Create your account", "Enter your email below to create your account", { gap: 8 }),
          fld("Email", input("m@example.com"), "We'll use this to contact you. We will not share your email with anyone else."),
          col({ w: "fill", gap: 12 }, [row({ w: "fill", gap: 16, align: "start" }, [col({ grow: true }, [fld("Password", field(""))]), col({ grow: true }, [fld("Confirm Password", field(""))])]), text("Must be at least 8 characters long.", { s: 14, lh: 21, c: "muted_foreground" })]),
          button("Create Account", { w: "fill" }), separator("Or continue with"),
          row({ w: "fill", gap: 16 }, [social(null, "APPLE"), social(null, "GOOGLE"), social(null, "META")]),
          signIn(),
        ])]),
        cover(446),
      ])]), terms()])]) },

    { name: "signup-05", file: "signup_05", desc: "A simple signup form with social providers.", build: () =>
      page({}, [wide({}, [group([
        col({ w: "fill", gap: 8, align: "center" }, [row({ w: 32, h: 32, r: "radius-md", justify: "center" }, [icon("GALLERY_VERTICAL_END", 24)]), text("Welcome to Acme Inc.", { s: 20, wt: "Bold", lh: 28 }), signIn()]),
        fld("Email", input("m@example.com")), button("Create Account", { w: "fill" }), separator("Or"),
        row({ w: "fill", gap: 16 }, [social("Continue with Apple", "APPLE"), social("Continue with Google", "GOOGLE")]),
      ]), terms()])]) },
  ];
})();

// sidebar-01 to sidebar-16: registry/ui/sidebar.rs in its new-york style, beside the page each demo shows.
const BLOCKS_B = (() => {
  const BW = 1336, BH = 800; // the site's block preview: max-w-[1400px] less its padding, 800px tall
  const SW = 256; // sidebar.rs WIDTH

  const DOCS = [
    ["Getting Started", ["Installation", "Project Structure"]],
    ["Build Your Application", ["Routing", "Data Fetching", "Rendering", "Caching", "Styling", "Optimizing", "Configuring", "Testing", "Authentication", "Deploying", "Upgrading", "Examples"]],
    ["API Reference", ["Components", "File Conventions", "Functions", "next.config.js Options", "CLI", "Edge Runtime"]],
    ["Architecture", ["Accessibility", "Fast Refresh", "Next.js Compiler", "Supported Browsers", "Turbopack"]],
    ["Community", ["Contribution Guide"]],
  ];
  const CURRENT = "Data Fetching";
  const PLATFORM = [["Playground", "SQUARE_TERMINAL", ["History", "Starred", "Settings"]], ["Models", "BOT", ["Genesis", "Explorer", "Quantum"]],
    ["Documentation", "BOOK_OPEN", ["Introduction", "Get Started", "Tutorials", "Changelog"]], ["Settings", "SETTINGS_2", ["General", "Team", "Billing", "Limits"]]];
  const PROJECTS = [["Design Engineering", "FRAME"], ["Sales & Marketing", "CHART_PIE"], ["Travel", "MAP"]];
  const FAVORITES = [["📊", "Project Management & Task Tracking"], ["🍳", "Family Recipe Collection & Meal Planning"], ["💪", "Fitness Tracker & Workout Routines"],
    ["📚", "Book Notes & Reading List"], ["🌱", "Sustainable Gardening Tips & Plant Care"], ["🗣️", "Language Learning Progress & Resources"],
    ["🏠", "Home Renovation Ideas & Budget Tracker"], ["💰", "Personal Finance & Investment Portfolio"], ["🎬", "Movie & TV Show Watchlist with Reviews"],
    ["✅", "Daily Habit Tracker & Goal Setting"]];
  const WORKSPACES = [["🏠", "Personal Life Management"], ["💼", "Professional Development"], ["🎨", "Creative Projects"], ["🏡", "Home Management"], ["🧳", "Travel & Adventure"]];
  const CALENDARS = [["My Calendars", ["Personal", "Work", "Family"]], ["Favorites", ["Holidays", "Birthdays"]], ["Other", ["Travel", "Reminders", "Deadlines"]]];
  const CHECKED = [true, true, false, true, true, true, true, false];

  // Text cut to one line with an ellipsis, filling what's left of its row (`truncate`).
  // In a row it grows along the row; pass { w: "fill" } in a column.
  const trunc = (str, o = {}) => { const t = text(str, { s: 14, grow: o.w == null, ...o }); t.maxLines = 1; t.textTruncation = "ENDING"; return t; };

  /** A SidebarMenuButton. o: icon, emoji, active, medium, dimmed, sm, lg (with desc), badge, chevron ("open"|"closed"), toggle ("PLUS"|"MINUS"), iconOnly */
  function btn(label, o = {}) {
    const c = o.dimmed ? "muted_foreground" : "foreground";
    if (o.iconOnly) return row({ name: `Item / ${label}`, w: 32, h: 32, r: "radius-md", justify: "center", fill: o.active ? "accent" : null }, [icon(o.icon, 16)]);
    const lead = o.lg ? row({ w: 32, h: 32, r: "radius", fill: "primary", justify: "center" }, [icon(o.icon, 16, "primary_foreground")])
      : o.icon ? icon(o.icon, 16, c) : o.emoji ? text(o.emoji, { s: 14 }) : null;
    const body = o.lg ? col({ grow: true, gap: 0 }, [text(label, { s: 14, wt: "Medium", lh: 20 }), text(o.desc, { s: 12, lh: 15 })])
      : trunc(label, { s: o.sm ? 12 : 14, c, wt: o.active || o.medium ? "Medium" : "Regular" });
    const tail = o.badge ? text(o.badge, { s: 12, wt: "Medium" })
      : o.toggle ? icon(o.toggle, 16) : o.chevron ? icon(o.chevron === "open" ? "CHEVRON_DOWN" : "CHEVRON_RIGHT", 16) : null;
    return row({ name: `Item / ${label}`, w: "fill", h: o.lg ? 48 : o.sm ? 28 : 32, p: [0, 8], gap: 8, r: "radius-md", fill: o.active ? "accent" : null }, [lead, body, tail].filter(Boolean));
  }
  /** The sub-items under a menu button: a bordered indent, or flat (`flat_submenu`). */
  function sub(items, o = {}) {
    const rows = items.map((it) => {
      const [label, i] = Array.isArray(it) ? it : [it, {}];
      return row({ name: `Sub / ${label}`, w: "fill", h: 28, p: [0, 8], gap: 8, r: "radius-md", fill: label === CURRENT && !i.plain ? "accent" : null }, [
        i.emoji ? text(i.emoji, { s: 14 }) : null, trunc(label, { wt: label === CURRENT && !i.plain ? "Medium" : "Regular" })].filter(Boolean));
    });
    return row({ name: "Submenu", w: "fill", p: o.flat ? [0, 14, 0, 0] : [0, 13, 0, 15] }, [
      col({ w: "fill", gap: 4, p: o.flat ? [2, 6] : [2, 10], stroke: o.flat ? null : "border", sides: "l" }, rows)]);
  }
  const groupLabel = (label, chevron) => row({ name: `Label / ${label}`, w: "fill", h: 32, p: [0, 8], gap: 8, r: "radius-md" }, [
    text(label, { s: 12, wt: "Medium", o: 0.7, grow: true }), chevron ? icon(chevron === "open" ? "CHEVRON_DOWN" : "CHEVRON_RIGHT", 16) : null].filter(Boolean));
  /** A SidebarGroup: optional label over a 4px-gapped menu (new-york's menu_gap). */
  const group = (label, kids, o = {}) => col({ name: `Group / ${label || "Menu"}`, w: "fill", p: o.compact ? [0, 8] : 8 }, [
    label ? groupLabel(label, o.chevron) : null, col({ w: "fill", gap: o.gap ?? 4 }, kids)].filter(Boolean));
  const sepGroup = () => rect(SW, 1, { fill: "border", name: "Separator", fw: true });

  /**
   * The sidebar panel. o: w, side ("l"|"r"), header [], groups [], footer [], headerBorder, variant ("floating"|"inset"), h
   * Its colour is shadcn's --sidebar: half of muted over the page background.
   */
  function sidebar(o) {
    const w = o.w || SW;
    const kids = [];
    if (o.header) kids.push(col({ name: "Header", w: "fill", p: 8, gap: 8, h: o.headerBorder ? 64 : undefined, justify: o.headerBorder ? "center" : "start", stroke: o.headerBorder ? "border" : null, sides: "b" }, o.header));
    kids.push(col({ name: "Content", w: "fill", grow: true, clip: true }, o.groups));
    if (o.footer) kids.push(col({ name: "Footer", w: "fill", p: 8, gap: 8 }, o.footer));
    if (o.variant === "floating") return col({ name: "Sidebar", w, h: "fill", p: 8 }, [
      col({ name: "Panel", w: "fill", h: "fill", fill: "muted", fillO: 0.5, stroke: "border", r: "radius", clip: true, effects: SHADOW_SM }, kids)]);
    return col({ name: "Sidebar", w, h: "fill", p: o.variant === "inset" ? 8 : 0, fill: o.variant === "inset" ? null : "muted", fillO: 0.5,
      stroke: o.variant === "inset" ? null : "border", sides: o.side === "r" ? "l" : "r", clip: true }, kids);
  }

  const logoTile = (ic, d = 32, r = "radius") => row({ w: d, h: d, r, fill: "primary", justify: "center" }, [icon(ic, d === 32 ? 16 : 12, "primary_foreground")]);
  const userTile = () => row({ name: "Avatar", w: 32, h: 32, r: "radius", fill: "muted", justify: "center", clip: true }, [text("CN", { s: 14 })]);
  /** The 48px header and footer rows: a tile, a title over a subtitle, and chevrons-up-down. */
  const largeRow = (lead, title, subtitle, o = {}) => row({ name: `Row / ${title}`, w: "fill", h: 48, p: 8, gap: 8, r: "radius-md" }, [
    lead, col({ grow: true, gap: o.gap ?? 0 }, [trunc(title, { wt: "Medium", lh: o.lh ?? 17.5, w: "fill" }), trunc(subtitle, { s: o.subS ?? 12, lh: o.subLh ?? 15, w: "fill" })]),
    o.chevron === false ? null : icon("CHEVRONS_UP_DOWN", 16)].filter(Boolean));
  const docsHeader = (version, chevron) => largeRow(logoTile("GALLERY_VERTICAL_END"), "Documentation", version, { chevron, gap: 2, lh: 14, subS: 14, subLh: 14 });
  const account = () => largeRow(userTile(), "shadcn", "m@example.com");
  const search = (placeholder = "Search the docs...") => row({ w: "fill", p: [0, 8] }, [
    row({ name: "Search", w: "fill", h: 32, p: [0, 12, 0, 7], gap: 9, r: "radius-md", stroke: "input", fill: "background" }, [icon("SEARCH", 16, "muted_foreground"), text(placeholder, { s: 14, c: "muted_foreground" })])]);

  const trigger = (flip) => {
    const i = icon("PANEL_LEFT", 16);
    if (flip) i.rotation = 180; // the right sidebar's trigger: PANEL_LEFT turned around, as sidebar.rs draws it
    return row({ name: "Sidebar Trigger", w: 28, h: 28, r: "radius-md", justify: "center" }, [i]);
  };
  const vsep = () => line(16, "border", true);
  const crumbs = (items) => row({ name: "Breadcrumb", gap: 6 }, items.flatMap((it, i) => [
    i ? icon("CHEVRON_RIGHT", 14, "muted_foreground") : null, text(it, { s: 14, c: i === items.length - 1 ? "foreground" : "muted_foreground" })]).filter(Boolean));
  const header = (kids, o = {}) => row({ name: "Header", w: "fill", h: o.h || 64, p: [0, o.px ?? 16, 0, (o.px ?? 16) - (o.pull ?? 4)], gap: 8, stroke: o.border === false ? null : "border", sides: "b" }, kids);

  /** The demos' placeholder page: three 16:9 tiles over one that fills the rest. */
  function tiles(w, o = {}) {
    const tw = (w - 32 - 32) / 3;
    const tile = (h, grow) => rect(tw, h, { fill: "muted", fillO: 0.5, r: "radius-card", name: "Placeholder", fw: !!grow, grow: !!grow });
    const big = rect(w - 32, 10, { fill: "muted", fillO: 0.5, r: "radius-card", name: "Placeholder", fw: true, grow: true });
    return col({ name: "Content", w: "fill", grow: true, p: o.pt0 ? [0, 16, 16, 16] : 16, gap: 16 }, [
      row({ w: "fill", gap: 16 }, [0, 1, 2].map(() => tile(Math.round((tw * 9) / 16), true))), big]);
  }
  /** 24 bars, 48px tall, of which the frame shows what fits. */
  const bars = () => col({ name: "Content", w: "fill", grow: true, p: 16, gap: 16, clip: true }, Array.from({ length: 24 }, () => rect(10, 48, { fill: "muted", fillO: 0.5, r: "radius", fw: true, name: "Placeholder" })));
  const page = (w, kids) => col({ name: "Page", w, h: "fill" }, kids);
  const frame = (name, kids, o = {}) => (o.vertical ? col : row)({ name, w: BW, h: BH, fill: "background", align: "start", clip: true }, kids);

  // ---- Shared groups ----
  const docsGroups = (o = {}) => DOCS.slice(0, o.count || 5).map(([section, pages]) =>
    group(section, pages.map((p) => btn(p, { active: p === CURRENT })), { chevron: o.collapsible ? "open" : null }));
  const docsTree = (o = {}) => DOCS.flatMap(([section, pages]) => [btn(section, { medium: true }), sub(pages, o)]);
  const platform = (o = {}) => group("Platform", PLATFORM.flatMap(([name, ic, pages], i) => [
    btn(name, { icon: ic, chevron: i === 0 ? "open" : "closed" }), i === 0 ? sub(pages.map((p) => [p, { plain: true }])) : null].filter(Boolean)));
  const projects = (o = {}) => group("Projects", [...PROJECTS.map(([n, ic]) => btn(n, { icon: ic })), btn("More", { icon: "ELLIPSIS", dimmed: o.dimmed })]);
  const secondary = () => group(null, [btn("Support", { icon: "LIFE_BUOY", sm: true }), btn("Feedback", { icon: "SEND", sm: true })]);
  const acme = () => btn("Acme Inc", { icon: "COMMAND", lg: true, desc: "Enterprise" });

  // sidebar-10 and -15: the Notion-like workspace sidebar.
  const teamSwitcher = () => row({ name: "Team Switcher", w: "fill", p: [0, 0, 0, 0] }, [
    row({ h: 32, p: [0, 6], gap: 8, r: "radius-md" }, [logoTile("COMMAND", 20, "radius-md"), text("Acme Inc", { s: 14, wt: "Medium" }), icon("CHEVRON_DOWN", 16, "muted_foreground")])]);
  const notionSidebar = (side) => sidebar({
    side,
    header: [teamSwitcher(), col({ w: "fill", gap: 4 }, [btn("Search", { icon: "SEARCH" }), btn("Ask AI", { icon: "SPARKLES" }), btn("Home", { icon: "HOUSE", active: true }), btn("Inbox", { icon: "INBOX" })])],
    groups: [
      group("Favorites", [...FAVORITES.map(([e, n]) => btn(n, { emoji: e })), btn("More", { icon: "ELLIPSIS", dimmed: true })]),
      group("Workspaces", [...WORKSPACES.map(([e, n]) => btn(n, { emoji: e })), btn("More", { icon: "ELLIPSIS", dimmed: true })]),
      spacer(),
      group(null, [btn("Calendar", { icon: "CALENDAR" }), btn("Settings", { icon: "SETTINGS_2" }), btn("Templates", { icon: "BLOCKS" }), btn("Trash", { icon: "TRASH_2" }), btn("Help", { icon: "CIRCLE_HELP" })]),
    ],
  });

  // sidebar-12 and -15: a month calendar (the demo opens on today's month) and calendar checklists.
  function monthCalendar() {
    const now = new Date();
    const y = now.getFullYear(), m = now.getMonth(), today = now.getDate();
    const first = new Date(y, m, 1).getDay(), days = new Date(y, m + 1, 0).getDate(), prevDays = new Date(y, m, 0).getDate();
    const title = now.toLocaleString("en-US", { month: "long" }) + " " + y;
    const cells = [];
    for (let i = 0; i < Math.ceil((first + days) / 7) * 7; i++) {
      const d = i - first + 1;
      const out = d < 1 || d > days;
      const label = String(d < 1 ? prevDays + d : d > days ? d - days : d);
      const isToday = !out && d === today;
      cells.push(row({ w: 33, h: 33, r: "radius-md", justify: "center", fill: isToday ? "primary" : null }, [text(label, { s: 14, c: isToday ? "primary_foreground" : out ? "muted_foreground" : "foreground" })]));
    }
    const weeks = [];
    for (let i = 0; i < cells.length; i += 7) weeks.push(row({ gap: 0 }, cells.slice(i, i + 7)));
    return row({ w: "fill", justify: "center" }, [col({ name: "Calendar", p: 12, gap: 8 }, [
      row({ w: 231, h: 28, justify: "between" }, [button(null, { kind: "ghost", size: "xs", icon: "CHEVRON_LEFT" }), text(title, { s: 14, wt: "Medium" }), button(null, { kind: "ghost", size: "xs", icon: "CHEVRON_RIGHT" })]),
      row({ gap: 0 }, ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map((d) => row({ w: 33, h: 24, justify: "center" }, [text(d, { s: 12, c: "muted_foreground" })]))),
      col({ gap: 2 }, weeks)])]);
  }
  function calendarSidebar(side) {
    let n = 0;
    const lists = CALENDARS.flatMap(([name, cals], gi) => [group(name, cals.map((c) => {
      const on = CHECKED[n++];
      return row({ name: `Calendar / ${c}`, w: "fill", h: 32, p: 8, gap: 8, r: "radius-md" }, [
        row({ w: 16, h: 16, r: "radius-sm", fill: on ? "primary" : null, stroke: on ? "primary" : "border", justify: "center" }, on ? [icon("CHECK", 12, "primary_foreground")] : []), text(c, { s: 14 })]);
    }), { compact: true, chevron: gi === 0 ? "open" : null }), sepGroup()]);
    return sidebar({ side, headerBorder: true, header: [account()], groups: [group(null, [monthCalendar()]), sepGroup(), ...lists], footer: [btn("New Calendar", { icon: "PLUS" })] });
  }

  return [
    { name: "sidebar-01", file: "sidebar_01", desc: "A simple sidebar with navigation grouped by section.", build: () =>
      frame("sidebar-01", [sidebar({ header: [docsHeader("v1.0.1", true), search()], groups: docsGroups({ count: 4 }) }),
        page(BW - SW, [header([trigger(), vsep(), crumbs(["Build Your Application", CURRENT])]), tiles(BW - SW)])]) },

    { name: "sidebar-02", file: "sidebar_02", desc: "A sidebar with collapsible sections.", build: () =>
      frame("sidebar-02", [sidebar({ header: [docsHeader("v1.0.1", true), search()], groups: docsGroups({ collapsible: true }) }),
        page(BW - SW, [header([trigger(), vsep(), crumbs(["Build Your Application", CURRENT])]), bars()])]) },

    { name: "sidebar-03", file: "sidebar_03", desc: "A sidebar with submenus.", build: () =>
      frame("sidebar-03", [sidebar({ header: [docsHeader("v1.0.0", false)], groups: [group(null, docsTree())] }),
        page(BW - SW, [header([trigger(), vsep(), crumbs(["Build Your Application", CURRENT])], { px: 12, pull: 0 }), tiles(BW - SW)])]) },

    { name: "sidebar-04", file: "sidebar_04", desc: "A floating sidebar with submenus.", build: () =>
      frame("sidebar-04", [sidebar({ w: 304, variant: "floating", header: [docsHeader("v1.0.0", false)], groups: [group(null, docsTree({ flat: true }), { gap: 8 })] }),
        page(BW - 304, [header([trigger(), vsep(), crumbs(["Build Your Application", CURRENT])], { border: false }), tiles(BW - 304, { pt0: true })])]) },

    { name: "sidebar-05", file: "sidebar_05", desc: "A sidebar with collapsible submenus.", build: () =>
      frame("sidebar-05", [sidebar({ header: [docsHeader("v1.0.0", false), search()], groups: [group(null, DOCS.flatMap(([s, pages], i) =>
        [btn(s, { toggle: i === 1 ? "MINUS" : "PLUS" }), i === 1 ? sub(pages) : null].filter(Boolean)))] }),
        page(BW - SW, [header([trigger(), vsep(), crumbs(["Build Your Application", CURRENT])]), tiles(BW - SW)])]) },

    { name: "sidebar-06", file: "sidebar_06", desc: "A sidebar with submenus as dropdowns.", build: () =>
      frame("sidebar-06", [sidebar({
        header: [docsHeader("v1.0.0", false)],
        groups: [group(null, DOCS.slice(0, 4).map(([s]) => row({ name: `Item / ${s}`, w: "fill", h: 32, p: [0, 8], gap: 8, r: "radius-md" }, [trunc(s), icon("ELLIPSIS", 16)])))],
        footer: [col({ w: "fill", p: 4 }, [col({ name: "Newsletter", w: "fill", p: [16, 0], gap: 8, r: "radius-card", stroke: "border", fill: "card" }, [
          col({ w: "fill", p: [0, 16], gap: 6 }, [text("Subscribe to our newsletter", { s: 14, wt: "SemiBold", lh: 14 }), text("Opt-in to receive updates and news about the sidebar.", { s: 14, c: "muted_foreground", w: "fill" })]),
          col({ w: "fill", p: [0, 16], gap: 10 }, [row({ w: "fill", h: 32, p: [0, 12], r: "radius-md", stroke: "input", fill: "background" }, [text("Email", { s: 14, c: "muted_foreground" })]), button("Subscribe", { size: "sm", w: "fill" })])])])],
      }), page(BW - SW, [header([trigger(), vsep(), crumbs(["Build Your Application", CURRENT])]), tiles(BW - SW)])]) },

    { name: "sidebar-07", file: "sidebar_07", desc: "A sidebar that collapses to icons.", build: () =>
      frame("sidebar-07", [sidebar({ header: [largeRow(logoTile("GALLERY_VERTICAL_END"), "Acme Inc", "Enterprise")], groups: [platform(), projects({ dimmed: true })], footer: [account()] }),
        page(BW - SW, [header([trigger(), vsep(), crumbs(["Build Your Application", CURRENT])], { border: false }), tiles(BW - SW, { pt0: true })])]) },

    { name: "sidebar-08", file: "sidebar_08", desc: "An inset sidebar with secondary navigation.", build: () =>
      frame("sidebar-08", [row({ name: "Sidebar Wrapper", w: BW, h: "fill", fill: "muted", fillO: 0.5, align: "start" }, [
        sidebar({ variant: "inset", header: [acme()], groups: [platform(), projects(), spacer(), secondary()], footer: [account()] }),
        row({ name: "Inset", grow: true, h: "fill", p: [8, 8, 8, 0] }, [
          col({ name: "Sidebar Inset", w: "fill", h: "fill", r: "radius-card", fill: "background", clip: true, effects: SHADOW_SM }, [
            header([trigger(), vsep(), crumbs(["Build Your Application", CURRENT])], { border: false }), tiles(BW - SW - 8, { pt0: true })])])])]) },

    { name: "sidebar-09", file: "sidebar_09", desc: "Collapsible nested sidebars.", build: () => {
      const mails = [["William Smith", "Meeting Tomorrow", "09:34 AM", "Hi team, just a reminder about our meeting tomorrow at 10 AM. Please come prepared with your project updates."],
        ["Alice Smith", "Re: Project Update", "Yesterday", "Thanks for the update. The progress looks great so far. Let's schedule a call to discuss the next steps."],
        ["Bob Johnson", "Weekend Plans", "2 days ago", "Hey everyone! I'm thinking of organizing a team outing this weekend. Would you be interested in a hiking trip or a beach day?"],
        ["Emily Davis", "Re: Question about Budget", "2 days ago", "I've reviewed the budget numbers you sent over. Can we set up a quick call to discuss some potential adjustments?"],
        ["Michael Wilson", "Important Announcement", "1 week ago", "Please join us for an all-hands meeting this Friday at 3 PM. We have some exciting news to share about the company's future."],
        ["Sarah Brown", "Re: Feedback on Proposal", "1 week ago", "Thank you for sending over the proposal. I've reviewed it and have some thoughts. Could we schedule a meeting to discuss my feedback in detail?"],
        ["David Lee", "New Project Idea", "1 week ago", "I've been brainstorming and came up with an interesting project concept. Do you have time this week to discuss its potential impact and feasibility?"],
        ["Olivia Wilson", "Vacation Plans", "1 week ago", "Just a heads up that I'll be taking a two-week vacation next month. I'll make sure all my projects are up to date before I leave."],
        ["James Martin", "Re: Conference Registration", "1 week ago", "I've completed the registration for the upcoming tech conference. Let me know if you need any additional information from my end."],
        ["Sophia White", "Team Dinner", "1 week ago", "To celebrate our recent project success, I'd like to organize a team dinner. Are you available next Friday evening? Please let me know your preferences."]];
      const rail = col({ name: "Rail", w: 49, h: "fill", fill: "muted", fillO: 0.5, stroke: "border", sides: "r", p: [8, 8], gap: 8, align: "center" }, [
        logoTile("COMMAND"), col({ gap: 4, p: [8, 0] }, [["Inbox", "INBOX"], ["Drafts", "FILE"], ["Sent", "SEND"], ["Junk", "ARCHIVE_X"], ["Trash", "TRASH_2"]].map(([n, ic], i) => btn(n, { icon: ic, iconOnly: true, active: i === 0 }))),
        spacer(), userTile()]);
      const list = col({ name: "Mail List", w: 301, h: "fill", fill: "muted", fillO: 0.5, stroke: "border", sides: "r", clip: true }, [
        col({ w: "fill", p: 16, gap: 14, stroke: "border", sides: "b" }, [
          row({ w: "fill", justify: "between" }, [text("Inbox", { s: 16, wt: "Medium" }), row({ gap: 8 }, [text("Unreads", { s: 14 }), switcher(false)])]),
          row({ w: "fill", h: 32, p: [0, 12], r: "radius-md", stroke: "input", fill: "background" }, [text("Type to search...", { s: 14, c: "muted_foreground" })])]),
        col({ w: "fill", grow: true, clip: true }, mails.map(([from, subject, when, preview]) => col({ name: `Mail / ${subject}`, w: "fill", p: 16, gap: 8, stroke: "border", sides: "b" }, [
          row({ w: "fill", gap: 8 }, [text(from, { s: 14, grow: true }), text(when, { s: 12 })]),
          text(subject, { s: 14, wt: "Medium" }),
          (() => { const t = text(preview, { s: 12, lh: 15, w: 260 }); t.maxLines = 2; t.textTruncation = "ENDING"; return t; })()])))]);
      return frame("sidebar-09", [rail, list, page(BW - 49 - 301, [header([trigger(), vsep(), crumbs(["All Inboxes", "Inbox"])], { h: 61 }), bars()])]);
    } },

    { name: "sidebar-10", file: "sidebar_10", desc: "A sidebar in a popover.", build: () => {
      const mw = BW - SW;
      const actions = col({ name: "Actions Popover", w: 224, fill: "card", stroke: "border", r: "radius-md", effects: SHADOW_MD, clip: true, abs: [mw - 12 - 224, 46] },
        [["Customize Page", "Turn into wiki"], ["Copy Link", "Duplicate", "Move to", "Move to Trash"], ["Undo", "View analytics", "Version History", "Notifications"], ["Import", "Export"]].map((items, i) =>
          col({ w: "fill", p: 4, stroke: i ? "border" : null, sides: "t" }, items.map((it) => row({ w: "fill", h: 32, p: [0, 8] }, [text(it, { s: 14 })])))));
      const tile = (h) => rect(768, h, { fill: "muted", fillO: 0.5, r: 12, name: "Placeholder" });
      return frame("sidebar-10", [notionSidebar("l"), page(mw, [
        row({ name: "Header", w: "fill", h: 56, p: [0, 12], gap: 8 }, [trigger(), vsep(), crumbs(["Project Management & Task Tracking"]), spacer(),
          text("Edit Oct 08", { s: 14, wt: "Medium", c: "muted_foreground" }),
          row({ w: 28, h: 28, r: "radius-sm", justify: "center" }, [icon("STAR", 16)]),
          row({ w: 28, h: 28, r: "radius-sm", justify: "center", fill: "accent" }, [icon("ELLIPSIS", 16)])]),
        col({ name: "Content", w: "fill", grow: true, p: [40, 16], gap: 16, align: "center" }, [tile(96), tile(420)]),
        actions])]);
    } },

    { name: "sidebar-11", file: "sidebar_11", desc: "A sidebar with a collapsible file tree.", build: () => {
      const F = (n) => [n], D = (n, kids) => [n, kids];
      const TREE = [D("app", [D("api", [D("hello", [F("route.ts")])]), F("page.tsx"), F("layout.tsx"), D("blog", [F("page.tsx")])]),
        D("components", [D("ui", [F("button.tsx"), F("card.tsx")]), F("header.tsx"), F("footer.tsx")]), D("lib", [F("util.ts")]),
        D("public", [F("favicon.ico"), F("vercel.svg")]), F(".eslintrc.json"), F(".gitignore"), F("next.config.js"), F("tailwind.config.js"), F("package.json"), F("README.md")];
      const OPEN = ["components", "components/ui"], SELECTED = "components/ui/button.tsx";
      const tree = (nodes, parent) => nodes.map(([name, kids]) => {
        const path = parent ? `${parent}/${name}` : name, open = OPEN.includes(path);
        const r = row({ name: `Tree / ${path}`, w: "fill", h: 32, p: 8, gap: 8, r: "radius-md" }, [
          kids ? icon(open ? "CHEVRON_DOWN" : "CHEVRON_RIGHT", 16) : null, icon(kids ? "FOLDER" : "FILE", 16), trunc(name, { wt: path === SELECTED ? "Medium" : "Regular" })].filter(Boolean));
        if (!(kids && open)) return r;
        return col({ w: "fill" }, [r, row({ w: "fill", p: [0, 13, 0, 15] }, [col({ w: "fill", gap: 4, p: [2, 10], stroke: "border", sides: "l" }, tree(kids, path))])]);
      });
      return frame("sidebar-11", [sidebar({ groups: [
        group("Changes", [["README.md", "M"], ["api/hello/route.ts", "U"], ["app/layout.tsx", "M"]].map(([p, s]) => btn(p, { icon: "FILE", badge: s }))),
        group("Files", tree(TREE, "")),
      ] }), page(BW - SW, [header([trigger(), vsep(), crumbs(["components", "ui", "button.tsx"])]), tiles(BW - SW)])]);
    } },

    { name: "sidebar-12", file: "sidebar_12", desc: "A sidebar with a calendar.", build: () => {
      const tw = (BW - SW - 32 - 64) / 5;
      return frame("sidebar-12", [calendarSidebar("l"), page(BW - SW, [header([trigger(), vsep(), crumbs(["October 2024"])]),
        col({ name: "Content", w: "fill", grow: true, p: 16, gap: 16, clip: true }, [0, 1, 2, 3].map(() =>
          row({ w: "fill", gap: 16 }, [0, 1, 2, 3, 4].map(() => rect(tw, tw, { fill: "muted", fillO: 0.5, r: "radius-card", name: "Placeholder" })))))])]);
    } },

    { name: "sidebar-13", file: "sidebar_13", desc: "A sidebar in a dialog.", build: () => {
      const SECTIONS = [["Notifications", "BELL"], ["Navigation", "MAP"], ["Home", "HOUSE"], ["Appearance", "PAINTBRUSH"], ["Messages & media", "MESSAGE_CIRCLE"],
        ["Language & region", "GLOBE"], ["Accessibility", "KEYBOARD"], ["Mark as read", "CHECK"], ["Audio & video", "VIDEO"], ["Connected accounts", "LINK"],
        ["Privacy & visibility", "LOCK"], ["Advanced", "SETTINGS_2"]];
      const panel = row({ name: "Dialog", w: 800, h: 500, r: "radius", stroke: "border", fill: "background", clip: true, align: "start", effects: SHADOW_LG }, [
        sidebar({ groups: [group(null, SECTIONS.map(([n, ic], i) => btn(n, { icon: ic, active: i === 4 })))] }),
        col({ name: "Settings", grow: true, h: "fill" }, [
          row({ w: "fill", h: 64, p: [0, 16] }, [crumbs(["Settings", "Messages & media"])]),
          col({ w: "fill", grow: true, p: [0, 16, 16, 16], gap: 16, clip: true }, Array.from({ length: 10 }, () => rect(512, 288, { fill: "muted", fillO: 0.5, r: "radius-card", name: "Placeholder", fw: true })))]),
        row({ name: "Close", w: 16, h: 16, r: 2, justify: "center", abs: [800 - 16 - 16, 16] }, [icon("X", 16)])]);
      // The modal's scrim is black at 50%; foreground is black in the light theme.
      return frame("sidebar-13", [
        row({ name: "Trigger", w: "fill", h: "fill", justify: "center", align: "center" }, [button("Open Dialog", { size: "sm" })]),
        row({ name: "Scrim", w: BW, h: BH, fill: "foreground", fillO: 0.5, justify: "center", align: "center", abs: [0, 0] }, [panel])]);
    } },

    { name: "sidebar-14", file: "sidebar_14", desc: "A sidebar on the right.", build: () =>
      frame("sidebar-14", [page(BW - SW, [header([crumbs(["Build Your Application", CURRENT]), spacer(), trigger(true)], { pull: 0 }), tiles(BW - SW)]),
        sidebar({ side: "r", groups: [group("Table of Contents", docsTree())] })]) },

    { name: "sidebar-15", file: "sidebar_15", desc: "A left and right sidebar.", build: () => {
      const mw = BW - 2 * SW;
      return frame("sidebar-15", [notionSidebar("l"), page(mw, [
        row({ name: "Header", w: "fill", h: 56, p: [0, 12], gap: 8 }, [trigger(), vsep(), crumbs(["Project Management & Task Tracking"])]),
        col({ name: "Content", w: "fill", grow: true, p: 16, gap: 16 }, [rect(mw - 32, 96, { fill: "muted", fillO: 0.5, r: "radius-card", name: "Placeholder" }),
          rect(mw - 32, 10, { fill: "muted", fillO: 0.5, r: "radius-card", name: "Placeholder", grow: true })])]),
        calendarSidebar("r")]);
    } },

    { name: "sidebar-16", file: "sidebar_16", desc: "A sidebar with a sticky site header.", build: () =>
      frame("sidebar-16", [
        row({ name: "Site Header", w: "fill", h: 56, p: [0, 16], gap: 8, fill: "background", stroke: "border", sides: "b" }, [
          button(null, { kind: "ghost", size: "sm", icon: "PANEL_LEFT" }), vsep(), crumbs(["Build Your Application", CURRENT]), spacer(),
          row({ name: "Search", w: 220, h: 32, p: [0, 12, 0, 7], gap: 5, r: "radius-md", stroke: "input", fill: "background" }, [icon("SEARCH", 16, "muted_foreground"), text("Type to search...", { s: 14, c: "muted_foreground" })])]),
        row({ name: "Body", w: "fill", grow: true, align: "start" }, [
          sidebar({ header: [acme()], groups: [platform(), projects(), spacer(), secondary()], footer: [account()] }),
          col({ name: "Page", grow: true, h: "fill" }, [tiles(BW - SW)])]),
      ], { vertical: true }) },
  ];
})();

const BLOCKS = [...BLOCKS_A, ...BLOCKS_B];
