// The "Create" page: ui.hyuskui.com/create's preview, registry/examples/create/dashboard.rs, in
// the state it opens in. It is the page to look at after re-theming the file (the hyuskui create
// plugin opens it after Apply): its stat tiles, savings panels, icon tiles and balance box are
// filled with `muted`, which is where a base color shows on /create.

const CREATE_DASHBOARD = (() => {
  const CARD_W = 340;
  // Nova cards: 16px inset and gaps, a 16px medium title with a 14px description 4px under it.
  const INSET = 16;
  const CONTENT_W = CARD_W - 2 * (INSET + 1);

  const muted = (t, s = 14, o = {}) => text(t, { s, c: "muted_foreground", ...o });
  const titleBlock = (title, desc) => col({ name: "Header", w: "fill", gap: 4 }, [
    text(title, { s: 16, wt: "Medium", lh: 22 }),
    muted(desc, 14, { lh: 20, w: "fill" }),
  ]);
  /** A card. o.title/o.desc for Card's own header, or o.header for a header with an action. */
  const card = (name, o, kids) => surface({ name: `Card / ${name}`, w: CARD_W, p: INSET, gap: o.gap ?? 16 }, [
    o.title ? titleBlock(o.title, o.desc) : null,
    o.header || null,
    ...kids,
  ].filter(Boolean));
  /** dashboard.rs's header(): title and description, an action at the end. */
  const header = (title, desc, action) => row({ name: "Header", w: "fill", align: "start", gap: 16 }, [
    col({ w: "fill", gap: 6 }, [text(title, { s: 16, wt: "SemiBold" }), muted(desc, 14, { w: "fill" })]),
    action,
  ]);
  const label = (t) => text(t, { s: 14, wt: "Medium" });
  const fieldOf = (name, control) => col({ name: `Field / ${name}`, w: "fill", gap: 8 }, [label(name), control]);
  const select = (value) => field(value, { name: "Select", trail: icon("CHEVRON_DOWN", 16, "muted_foreground") });
  // dashboard.rs's usd(): whole dollars with thousands separators. Figma's sandbox has no Intl.
  const usd = (v) => "$" + String(Math.round(v)).replace(/\B(?=(\d{3})+(?!\d))/g, ",");

  function contributionHistory() {
    const values = [620, 840, 710, 1120, 960, 1000];
    const months = ["Dec", "Jan", "Feb", "Mar", "Apr", "May"];
    // The same Chart the gallery draws: Recharts' nice ticks (0..1200), grid lines and rounded tops.
    // dashboard.rs gives the whole chart 160px, 30 of which are the x-axis.
    const bars = plot({ w: CONTENT_W, h: 130, kind: "bar", categories: months, series: [{ label: "Contributions", values }], yAxis: false, legend: false });
    const tile = (l, v, d) => col({ name: `Stat / ${l}`, w: "fill", gap: 4, p: 12, r: "radius", fill: "muted" }, [
      muted(l, 12), text(v, { s: 14, wt: "SemiBold" }), muted(d, 12),
    ]);
    const tiles = row({ name: "Stats", w: "fill", gap: 12, align: "start" }, [
      tile("Upcoming", "May 25, 2024", "$1,000 scheduled"),
      tile("Auto-save plan", "Accelerated", "Recurring weekly"),
    ]);
    return card("Contribution History", { title: "Contribution History", desc: "Last 6 months of activity" }, [
      bars, tiles, button("View Full Report", { w: "fill" }),
    ]);
  }

  function recentTransactions() {
    const item = (glyph, name, category, date) => row({ name: `Item / ${name}`, w: "fill", gap: 12, p: [6, 0] }, [
      row({ name: "Media", w: 32, h: 32, r: "radius", fill: "muted", justify: "center" }, [icon(glyph, 16)]),
      col({ w: "fill", gap: 2 }, [text(name, { s: 14, wt: "Medium" }), muted(category, 12)]),
      muted(date, 14),
    ]);
    return card("Recent Transactions", { title: "Recent Transactions", desc: "Your latest deposits and payouts." }, [
      col({ name: "Items", w: "fill", gap: 4 }, [
        item("AUDIO_LINES", "Streaming Royalties", "Income", "May 18"),
        item("LANDMARK", "Bank Transfer", "Payout", "May 15"),
        item("TRENDING_UP", "Index Fund Purchase", "Investment", "May 12"),
        item("CREDIT_CARD", "Studio Rental", "Expense", "May 09"),
        item("WALLET", "Sync License Fee", "Income", "May 02"),
      ]),
    ]);
  }

  function preferences() {
    const sw = (on, l, d) => row({ name: `Switch / ${l}`, w: "fill", gap: 12, align: "start" }, [
      switcher(on), col({ w: "fill", gap: 4 }, [label(l), muted(d, 14, { w: "fill" })]),
    ]);
    const freq = ["Daily", "Weekly", "Monthly"];
    const group = row({ name: "Toggle Group", stroke: "border", r: "radius-md", clip: true, effects: SHADOW_SM }, freq.flatMap((f, i) => [
      i ? line(32, "border", true) : null,
      row({ name: `Toggle / ${f}`, h: 32, p: [0, 16], justify: "center", fill: i === 1 ? "accent" : "background" }, [
        text(f, { s: 14, wt: "Medium", c: i === 1 ? "accent_foreground" : "foreground" }),
      ]),
    ].filter(Boolean)));
    return card("Preferences", { title: "Preferences", desc: "Choose how your account keeps you updated." }, [
      col({ name: "Content", w: "fill", gap: 20 }, [
        sw(true, "Email notifications", "Payouts, statements and alerts."),
        sw(false, "Auto-invest round-ups", "Round purchases up to the next dollar."),
        hr(),
        col({ name: "Statement frequency", w: "fill", gap: 12 }, [
          row({ w: "fill", justify: "between" }, [label("Statement frequency"), muted("Weekly")]),
          group,
        ]),
      ]),
    ]);
  }

  function payoutThreshold() {
    const value = 1250, max = 5000;
    const slider = box("N", { name: "Slider", w: CONTENT_W, h: 16 });
    const track = rect(CONTENT_W, 4, { fill: "muted", r: "radius-full", name: "Track" });
    const range = rect(Math.round(CONTENT_W * value / max), 4, { fill: "primary", r: "radius-full", name: "Range" });
    const thumb = box("N", { name: "Thumb", w: 16, h: 16, r: "radius-full", fill: "background", stroke: "primary", effects: SHADOW_SM });
    for (const [n, x, y] of [[track, 0, 6], [range, 0, 6], [thumb, Math.round(CONTENT_W * value / max) - 8, 0]]) { slider.appendChild(n); n.x = x; n.y = y; }
    const notes = row({ name: "Textarea", w: "fill", h: 64, p: [8, 12], align: "start", r: "radius-md", stroke: "input", fill: "background", effects: SHADOW_SM }, [
      muted("Add a note for this payout rule."),
    ]);
    return card("Payout Threshold", {
      gap: 24,
      header: header("Payout Threshold", "Set when earnings are sent to your bank.", button(null, { kind: "ghost", size: "sm", icon: "X" })),
    }, [
      fieldOf("Currency", select("USD - US Dollar")),
      col({ name: "Amount", w: "fill", gap: 12 }, [
        row({ w: "fill", align: "end", justify: "between" }, [label("Minimum Payout Amount"), text(usd(value), { s: 24, wt: "SemiBold" })]),
        slider,
        row({ w: "fill", justify: "between" }, [muted(usd(0), 12), muted(usd(max), 12)]),
      ]),
      fieldOf("Notes", notes),
      button("Save Threshold", { w: "fill" }),
    ]);
  }

  function distributeTrack() {
    return card("Distribute Track", {}, [
      col({ name: "Empty", w: "fill", p: [24, 16], gap: 16, align: "center" }, [
        row({ name: "Media", w: 40, h: 40, r: "radius", fill: "muted", justify: "center" }, [icon("PLUS", 20)]),
        col({ w: "fill", gap: 8, align: "center" }, [
          text("Distribute Track", { s: 16, wt: "Medium" }),
          muted("Upload your first release to send it to streaming stores and start earning.", 14, { w: 260, align: "CENTER" }),
        ]),
        button("Create Release", { size: "sm" }),
      ]),
    ]);
  }

  function savingsTargets() {
    const target = (l, saved, goal) => col({ name: `Target / ${l}`, w: "fill", gap: 12, p: 16, r: "radius", fill: "muted" }, [
      text(l, { s: 12, wt: "Medium", c: "muted_foreground" }),
      text(usd(saved), { s: 24, wt: "SemiBold" }),
      progress(saved / goal, CONTENT_W - 32),
      row({ w: "fill", justify: "between" }, [muted(`${Math.round((saved / goal) * 100)}% achieved`, 12), muted(`Target ${usd(goal)}`, 12)]),
    ]);
    return card("Savings Targets", {
      gap: 24,
      header: header("Savings Targets", "Track progress toward each goal.", button("New Goal", { kind: "outline", size: "sm", icon: "PLUS" })),
    }, [
      col({ name: "Targets", w: "fill", gap: 12 }, [target("EMERGENCY FUND", 8450, 10000), target("STUDIO UPGRADE", 2150, 6000)]),
      muted("Round-ups and recurring deposits are split across active goals.", 14, { w: "fill" }),
    ]);
  }

  function claimableBalance() {
    // dashboard.rs draws the "pending" dot in a fixed amber, the one color not from the theme.
    const amber = dot(6, "pending");
    const pending = row({ name: "Badge / Pending Setup", stroke: "border", r: "radius-full", p: [2, 8], gap: 6 }, [amber, text("Pending Setup", { s: 12, wt: "Medium" })]);
    const lineOf = (l, v, o = {}) => row({ name: l, w: "fill", justify: "between" }, [text(l, { s: 14, c: o.strong ? "foreground" : "muted_foreground", wt: o.strong ? "Medium" : "Regular" }), text(v, { s: 14, wt: o.strong ? "Medium" : "Regular" })]);
    return card("Claimable Balance", { title: "Claimable Balance", desc: "Royalties ready to withdraw." }, [
      row({ name: "Balance", w: "fill", justify: "between" }, [text("$0.00", { s: 30, wt: "SemiBold" }), pending]),
      col({ name: "Breakdown", w: "fill", gap: 8, p: 16, r: "radius", fill: "muted" }, [
        lineOf("Net Royalties", "$0.00"), lineOf("Processing Fee", "-$0.00"), hr(), lineOf("Total", "$0.00", { strong: true }),
      ]),
    ]);
  }

  function buyInvestment() {
    const amount = row({ name: "Input Group", w: "fill", h: 36, p: [0, 12], gap: 8, r: "radius-md", stroke: "input", fill: "background", effects: SHADOW_SM }, [
      muted("$"), text("0.00", { s: 14, c: "muted_foreground", grow: true }), muted("USD"),
    ]);
    return card("Buy Investment", { title: "Buy Investment", desc: "Add to your S&P 500 index position." }, [
      col({ name: "Content", w: "fill", gap: 24 }, [
        fieldOf("Amount", amount),
        fieldOf("Order Type", select("Market order")),
        col({ w: "fill", gap: 12 }, [
          button("Review Order", { w: "fill", disabled: true }),
          muted("Orders placed after 4pm ET fill the next trading day.", 12, { w: "fill", align: "CENTER" }),
        ]),
      ]),
    ]);
  }

  return function draw(page) {
    const column = (name, kids) => col({ name, w: CARD_W, gap: 24 }, kids);
    const f = row({ name: "Create / Dashboard", p: 32, gap: 24, align: "start", fill: "background" }, [
      column("Column 1", [contributionHistory(), recentTransactions(), preferences()]),
      column("Column 2", [payoutThreshold(), distributeTrack()]),
      column("Column 3", [savingsTargets(), claimableBalance(), buyInvestment()]),
    ]);
    page.appendChild(f);
    f.x = 0; f.y = 0;
    f.setPluginData(TAG, "1");
    f.setPluginData("key", "examples/create/dashboard");
    return f;
  };
})();
