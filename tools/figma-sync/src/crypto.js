// The Crypto Elements patterns from registry/examples/crypto, each drawn in the state its demo shows.
// Amounts, prices and identicons are the demos' sample data run through registry/ui/onchain.rs
// (format_amount, usd_cents, keccak256), so the numbers match the live previews.

const CRYPTO = (() => {
  const xs = (s, o = {}) => text(s, { s: 12, c: "muted_foreground", ...o });
  const sm = (s, o = {}) => text(s, { s: 14, ...o });
  const between = (a, b, o = {}) => row({ w: "fill", justify: "between", ...o }, [a, b]);
  const kv = (label, value, s = 14) => between(text(label, { s, c: "muted_foreground" }), text(value, { s }));

  /** The bordered card most patterns sit in: `rounded(radius * 1.5)`, bound to radius-card. */
  const panel = (o, kids) => col({ fill: "card", stroke: "border", r: "radius-card", p: 20, gap: 16, ...o }, kids);

  /** registry/ui Card (base-nova): a 1px ring, 16px inset, a medium title and a top-bordered footer. */
  const card = ({ w, title, desc, footer }, kids) => col({ name: "Card", w, fill: "card", stroke: "foreground", strokeO: 0.1, r: "radius-card", p: [16, 0, footer ? 0 : 16, 0], gap: 16, clip: true }, [
    col({ name: "Header", w: "fill", p: [0, 16], gap: 4 }, [text(title, { s: 16, wt: "Medium" }), desc ? text(desc, { s: 14, c: "muted_foreground", w: "fill", lh: 20 }) : null].filter(Boolean)),
    col({ name: "Content", w: "fill", p: [0, 16], gap: 12 }, kids),
    footer ? row({ name: "Footer", w: "fill", p: 16, fill: "muted", fillO: 0.5, stroke: "border", sides: "t" }, footer) : null,
  ].filter(Boolean));

  /** An icon-only ghost Button, size Sm, with the 14px muted icon the demos pass in. */
  const ghostIcon = (ic, size = 14) => row({ name: `Button / ${ic}`, w: 32, h: 32, r: "radius-md", justify: "center" }, [icon(ic, size, "muted_foreground")]);

  /** registry/ui DropdownMenu: labels are 12px muted headings, checks sit on the right.
   *  items: "-", { label }, or { text, icon, kbd, check, disabled, destructive } */
  const dmenu = (items, w) => col({ name: "Menu", w, p: 4, fill: "card", stroke: "border", r: "radius-md", effects: SHADOW_MD }, items.map((it) => {
    if (it === "-") return col({ name: "Separator", w: "fill", p: [4, 0] }, [hr()]);
    if (it.label) return row({ name: "Label", w: "fill", p: [6, 8] }, [text(it.label, { s: 12, wt: "Medium", c: "muted_foreground" })]);
    return row({ name: `Item / ${it.text}`, w: "fill", p: [6, 8], gap: 6, r: "radius-sm", opacity: it.disabled ? 0.5 : undefined }, [
      it.icon || null,
      text(it.text, { s: 14, c: it.destructive ? "destructive" : "foreground", grow: true }),
      it.kbd ? text(it.kbd, { s: 12, c: "muted_foreground", ls: 1 }) : null,
      it.check != null ? (it.check ? icon("CHECK", 16) : box("H", { w: 16, h: 16 })) : null,
    ].filter(Boolean));
  }));

  /** registry/ui Dialog (nova): 384px, 16px padding, a close button, and a muted footer band. */
  const dialog = ({ title, desc, footer, w = 384 }, kids) => col({ name: "Dialog", w, fill: "card", stroke: "foreground", strokeO: 0.1, r: "radius-card", clip: true, effects: SHADOW_LG }, [
    col({ w: "fill", p: 16, gap: 16 }, [
      row({ w: "fill", align: "start", gap: 8 }, [
        col({ grow: true, gap: 8 }, [text(title, { s: 16, wt: "Medium" }), desc ? text(desc, { s: 14, c: "muted_foreground", w: "fill", lh: 20 }) : null].filter(Boolean)),
        button(null, { kind: "ghost", size: "xs", icon: "X" })]),
      ...kids]),
    footer ? row({ name: "Footer", w: "fill", p: 16, gap: 8, justify: "end", fill: "muted", fillO: 0.5, stroke: "border", sides: "t" }, footer) : null,
  ].filter(Boolean));

  /** registry/ui Tabs: a muted track with the active tab raised. */
  const tabs = (labels, active) => row({ name: "Tabs", p: 3, r: "radius", fill: "muted" }, labels.map((l, i) =>
    row({ p: [6, 12], r: "radius-md", fill: i === active ? "background" : null, effects: i === active ? SHADOW_SM : undefined }, [text(l, { s: 14, wt: "Medium", c: i === active ? "foreground" : "muted_foreground" })])));

  /** A bare input inside an InputGroup with trailing addons. */
  const inputGroup = (placeholder, trail = [], o = {}) => row({ name: "Input Group", w: "fill", h: 36, p: [0, 6, 0, 12], gap: 8, r: "radius-md", stroke: "input", fill: "background", effects: SHADOW_SM }, [
    ...(o.lead ? [o.lead] : []), text(placeholder, { s: 14, c: o.value ? "foreground" : "muted_foreground", grow: true }), ...trail]);
  const labeled = (label, control) => col({ w: "fill", gap: 8 }, [text(label, { s: 14, wt: "Medium" }), control]);
  const max = () => button("Max", { kind: "secondary", size: "xs" });

  /** A token or chain logo: the Avatar fallback with the symbol's first letter. */
  const logo = (symbol, d) => avatar(symbol[0], d);
  const tokenButton = (symbol) => row({ name: `Token / ${symbol}`, h: 36, p: [0, 12, 0, 8], gap: 8, r: "radius-full", stroke: "border", fill: "background", effects: SHADOW_SM }, [
    logo(symbol, 20), text(symbol, { s: 14, wt: "Medium" }), icon("CHEVRON_DOWN", 14, "muted_foreground")]);
  const spinner = (size = 16, c = "foreground") => icon("LOADER_CIRCLE", size, c);

  /** registry/ui Switch with a label and, optionally, a description under it. */
  const switchRow = (on, label, desc) => row({ w: "fill", gap: 8, align: "start" }, [
    switcher(on), col({ grow: true, gap: 2 }, [text(label, { s: 14, wt: "Medium" }), desc ? text(desc, { s: 14, c: "muted_foreground", w: "fill", lh: 20 }) : null].filter(Boolean))]);

  /** registry/ui Slider: a muted track, the primary range, and a thumb per value (0..1). */
  const slider = (w, values) => {
    const s = box("N", { name: "Slider", w, h: 16 });
    const put = (n, x, y) => { s.appendChild(n); n.x = x; n.y = y; };
    put(rect(w, 6, { fill: "muted", r: "radius-full", name: "Track" }), 0, 5);
    const [a, b] = values.length > 1 ? values : [0, values[0]];
    if (b > a) put(rect(Math.max((b - a) * w, 1), 6, { fill: "primary", r: "radius-full", name: "Range" }), a * w, 5);
    for (const v of values) put(dot(16, "background", { stroke: "primary", name: "Thumb" }), Math.min(Math.max(v * w - 8, 0), w - 16), 0);
    return s;
  };

  /** A toast like registry/ui Toast: icon, title, description, optional action. */
  const toastCard = ({ title, desc, lead, action, c }) => row({ name: "Toast", w: 356, p: 16, gap: 10, align: "start", fill: "background", stroke: "border", r: "radius-md", effects: SHADOW_LG }, [
    lead, col({ gap: 2, grow: true }, [text(title, { s: 14, wt: "Medium", c: c || "foreground" }), desc ? text(desc, { s: 13, c: "muted_foreground", w: "fill" }) : null].filter(Boolean)), action].filter(Boolean));

  /** The 5x5 identicon from address.rs. Rows are precomputed from keccak256 of the address bytes. */
  const identicon = (rows, d = 36) => col({ name: "Identicon", w: d, h: d, r: "radius", fill: "muted", clip: true }, rows.map((bits) =>
    row({ gap: 0 }, [...bits].map((b) => b === "1" ? rect(d / 5, d / 5, { fill: "foreground", fillO: 0.8, name: "Cell" }) : rect(d / 5, d / 5, { name: "Cell" })))));

  // ---- Wallet Connect ----
  const WALLETS = [["APP_WINDOW", "Browser wallet", "An extension in this browser"], ["QR_CODE", "WalletConnect-style QR", "Scan with a wallet on your phone"], ["USB", "Hardware wallet", "Plug in and unlock your device"]];
  const walletRow = ([ic, name, desc], busy, dimmed) => row({ name: `Wallet / ${name}`, w: "fill", p: [10, 12], gap: 12, r: "radius", stroke: busy ? "ring" : "border", opacity: dimmed ? 0.5 : undefined }, [
    row({ w: 36, h: 36, r: "radius", fill: "muted", justify: "center" }, [icon(ic, 18)]),
    col({ grow: true }, [text(name, { s: 14, wt: "Medium" }), xs(busy ? "Approve the request in your wallet…" : desc)]),
    busy ? spinner(16) : icon("CHEVRON_RIGHT", 16, "muted_foreground")]);

  return [
    { name: "Onchain", file: "onchain", desc: "EIP-55 checksummed addresses, token amounts as integer base units with their decimals, and basis points.", build: () =>
      col({ w: 420, fill: "card", stroke: "border", r: "radius-card", p: 24, gap: 16 }, [
        col({ w: "fill", gap: 8 }, [
          text("Address", { s: 14, wt: "Medium" }),
          field("0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed", { mono: true }),
          row({ gap: 8 }, [badge("Valid EIP-55 checksum", "secondary")]),
        ]),
        col({ w: "fill", gap: 8 }, [
          text("Amount", { s: 14, wt: "Medium" }),
          row({ w: "fill", p: 3, gap: 2, r: "radius-md", fill: "muted" }, ["ETH", "USDC", "WBTC"].map((t, i) =>
            row({ grow: true, h: 28, justify: "center", r: "radius-sm", fill: i === 0 ? "background" : null }, [text(t, { s: 14, wt: "Medium", c: i === 0 ? "foreground" : "muted_foreground" })]))),
          field("1.5", { trail: text("ETH", { s: 14, c: "muted_foreground" }) }),
          xs("1500000000000000000 base units (18 decimals)"),
        ]),
      ]) },

    { name: "Wallet Connect", file: "wallet_connect", desc: "A connect button that opens a wallet-choice dialog, waits on the wallet, then becomes an account menu.",
      variants: {
        "State=Disconnected": () => col({ w: 420, gap: 12, align: "center" }, [button("Connect wallet", { icon: "WALLET" }), xs("Not connected")]),
        "State=Approving": () => col({ w: 420, gap: 12, align: "center" }, [
          button("Connecting…", { icon: "LOADER_CIRCLE", disabled: true }), xs("Waiting for the wallet"),
          dialog({ title: "Connect a wallet", desc: "Choose how to connect. You approve the connection in your wallet." }, [
            col({ w: "fill", gap: 8 }, WALLETS.map((wl, i) => walletRow(wl, i === 0, i > 0))),
            xs("Connecting shares your address. It never moves funds or reveals keys.", { w: "fill" })])]),
        "State=Connected": () => col({ w: 420, gap: 4, align: "center" }, [
          row({ name: "Button / account", h: 36, p: [0, 16], gap: 8, r: "radius-md", stroke: "border", fill: "background", effects: SHADOW_SM }, [
            dot(8, "foreground", { o: 0.8 }), text("0x0000…11cE", { s: 14, wt: "Medium" }), icon("CHEVRON_DOWN", 14, "muted_foreground")]),
          dmenu([{ label: "1.2345 ETH · Browser wallet" }, "-", { text: "Copy address" }, { text: "View on explorer" }, "-", { text: "Disconnect", destructive: true }], 280),
          xs("Connected · sample account")]),
      } },

    { name: "Address", file: "address", desc: "An account as its name or truncated address, with an identicon from the address hash and a copy button.", build: () =>
      col({ w: 360, fill: "card", stroke: "border", r: "radius-card", clip: true }, [
        ...[
          [["01010", "00100", "00000", "01110", "10101"], "alice.eth", "0x0000…11cE", true],
          [["00100", "10001", "01110", "11011", "00100"], "bob.eth", "0x0000…0B0b", true],
          [["10101", "11011", "00100", "11111", "00100"], "0x0000…c0DE", "No name", false],
        ].map(([bits, title, sub, named], i) => row({ name: `Account / ${title}`, w: "fill", p: [12, 16], gap: 12, stroke: i ? "border" : null, sides: "t" }, [
          identicon(bits),
          col({ grow: true }, [text(title, { s: 14, wt: "Medium", mono: !named }), text(sub, { s: 12, c: "muted_foreground", mono: named })]),
          ghostIcon("COPY")])),
        row({ w: "fill", p: [8, 16], stroke: "border", sides: "t" }, [xs("Sample data. These addresses belong to no one.")]),
      ]) },

    { name: "Token Amount Input", file: "token_amount_input", desc: "An amount field that knows its token's decimals, with Max, the balance and the amount's value.", build: () =>
      card({ w: 400, title: "Send", desc: "Sample balances. Decimals: USDC 6, WBTC 8, ETH 18.", footer: [button("Continue")] }, [
        tabs(["USDC", "WBTC", "ETH"], 0),
        labeled("Amount", inputGroup("0.00", [max(), row({ p: [2, 8, 2, 4], gap: 6, r: "radius-full", stroke: "border" }, [logo("USDC", 20), text("USDC", { s: 14, wt: "Medium" })])])),
        between(xs("Balance 2,500.12 USDC"), xs("≈ $0.00")),
      ]) },

    { name: "Token Picker", file: "token_picker", desc: "A token button that opens a searchable dialog of common tokens and every token with its balance.", build: () =>
      row({ gap: 32, align: "start" }, [
        col({ gap: 8, align: "center" }, [text("Pay with", { s: 14, wt: "Medium" }), tokenButton("ETH"), xs("Balance 1.2345 ETH")]),
        dialog({ title: "Select a token" }, [
          inputGroup("Search name or paste address", [], { lead: icon("SEARCH", 16, "muted_foreground") }),
          row({ w: "fill", wrap: true, gap: 8, rowGap: 8 }, ["ETH", "USDC", "WBTC", "DAI"].map((s, i) =>
            row({ p: [4, 10, 4, 4], gap: 6, r: "radius-full", stroke: "border", fill: i === 0 ? "accent" : null }, [logo(s, 20), text(s, { s: 14, wt: "Medium" })]))),
          hr(),
          col({ w: "fill", h: 240, gap: 2, clip: true }, [
            ["ETH", "Ether", "1.2345"], ["USDC", "USD Coin", "2,500.12"], ["WBTC", "Wrapped Bitcoin", "0.0421"], ["DAI", "Dai Stablecoin", "820.5"], ["SMPL", "Sample Governance", "0"], ["stSMPL", "Sample Staked Ether", "0.5"],
          ].map(([s, n, b], i) => row({ name: `Token / ${s}`, w: "fill", p: 8, gap: 12, r: "radius", fill: i === 0 ? "accent" : null }, [
            logo(s, 32), col({ grow: true }, [text(s, { s: 14, wt: "Medium" }), xs(n)]), sm(b, { c: b === "0" ? "muted_foreground" : "foreground" })]))),
          xs("Sample token list and balances."),
        ])]) },

    { name: "Swap Card", file: "swap_card", desc: "Two token amounts with a flip button, the quote's rate, price impact and minimum received, and slippage settings.",
      variants: (() => {
        const side = (label, amount, symbol, value, balance, o = {}) => col({ name: label, w: "fill", p: 16, gap: 4, r: "radius", fill: "muted" }, [
          xs(label),
          row({ w: "fill", h: 40, gap: 12 }, [text(amount, { s: 24, c: o.muted ? "muted_foreground" : "foreground", grow: true }), tokenButton(symbol)]),
          between(xs(value), row({ gap: 4 }, [xs(balance), o.max ? button("Max", { kind: "ghost", size: "xs" }) : null].filter(Boolean)))]);
        const build = (quoted) => col({ w: 400, p: 16, gap: 12, fill: "card", stroke: "border", r: "radius-card" }, [
          between(text("Swap", { s: 16, wt: "SemiBold" }), ghostIcon("SETTINGS_2", 16)),
          col({ w: "fill", gap: 4 }, [
            side("You pay", quoted ? "1" : "0", "ETH", quoted ? "$3,000.00" : "$0.00", "1.2345 ETH", { max: true, muted: !quoted }),
            side("You receive", quoted ? "2,986.533638" : "0", "USDC", quoted ? "$2,986.53" : "$0.00", "2,500.12 USDC", { muted: !quoted }),
            row({ name: "Flip", w: 40, h: 40, r: "radius", fill: "muted", stroke: "card", sw: 4, justify: "center", abs: [164, 94] }, [icon("ARROW_UP_DOWN", 16)])]),
          quoted ? col({ w: "fill", gap: 6, p: [0, 4] }, [kv("Rate", "1 ETH = 3,000 USDC", 12), kv("Price impact", "0.15%", 12), kv("Minimum received", "2,971.600969 USDC", 12), kv("Max slippage", "0.50%", 12)]) : null,
          button(quoted ? "Swap" : "Enter an amount", { size: "lg", w: "fill", disabled: !quoted }),
        ].filter(Boolean));
        return { "State=Empty": () => build(false), "State=Quoted": () => build(true) };
      })() },

    { name: "Network Switcher", file: "network_switcher", desc: "A menu of networks with the current one checked; an unsupported network is disabled.", build: () =>
      // The demo opens closed: the trigger over a status line. The open menu is drawn beside it.
      row({ gap: 32, align: "start" }, [
        col({ gap: 12, align: "center" }, [
          row({ name: "Button / network", h: 36, p: [0, 16], gap: 8, r: "radius-md", stroke: "border", fill: "background", effects: SHADOW_SM }, [
            logo("Mainnet", 18), text("Mainnet", { s: 14, wt: "Medium" }), icon("CHEVRON_DOWN", 14, "muted_foreground")]),
          row({ gap: 6 }, [xs("Mainnet · L1", { wt: "Medium", c: "foreground" }), xs("Sample networks")])]),
        dmenu([{ label: "Select a network" },
          ...[["Mainnet", "L1"], ["Rollup One", "L2"], ["Rollup Two", "L2"], ["Testnet", "Test"], ["Rollup Three", "Soon"]].map(([n, k], i) =>
            ({ text: n, icon: logo(n, 18), kbd: k, check: i === 0, disabled: i === 4 }))], 240),
      ]) },

    { name: "Balance List", file: "balance_list", desc: "Token balances with their USD value and 24h change, largest first, under the account's total.", build: () =>
      card({ w: 400, title: "Balances", desc: "Sample account on Mainnet" }, [
        col({ w: "fill", gap: 0 }, [
          row({ p: [0, 0, 8, 0] }, [text("$9,555.39", { s: 30, wt: "SemiBold" })]),
          ...[
            ["Ether", "1.2345 ETH", "$3,703.70", "+2.14%"], ["Wrapped Bitcoin", "0.0421 WBTC", "$2,526.20", "−0.87%"], ["USD Coin", "2,500.12 USDC", "$2,500.12", "+0.01%"],
            ["Dai Stablecoin", "820.5 DAI", "$820.33", "−0.02%"], ["Sample Governance", "0.12 SMPL", "$5.04", "+5.12%"], ["Sample Dust", "0.003 SMPD", "<$0.01", "−12.40%"],
          ].map(([name, amount, value, change]) => {
            const up = change.startsWith("+");
            const c = up ? "muted_foreground" : "destructive";
            return row({ name: `Holding / ${name}`, w: "fill", p: [10, 0], gap: 12 }, [
              logo(amount.split(" ")[1], 32),
              col({ grow: true }, [text(name, { s: 14, wt: "Medium" }), xs(amount)]),
              col({ align: "end" }, [text(value, { s: 14, wt: "Medium" }), row({ gap: 4 }, [icon(up ? "TRENDING_UP" : "TRENDING_DOWN", 12, c), text(change, { s: 12, c })])])]);
          }),
          col({ w: "fill", p: [8, 0] }, [hr()]),
          switchRow(false, "Hide balances under $1 (1)"),
        ])]) },

    { name: "Gas Estimate", file: "gas_estimate", desc: "The network fee at three speeds: fee per gas in gwei, the total in ETH and USD, and the wait.", build: () =>
      card({ w: 440, title: "Network fee", desc: "Paid to the network, not to this app. Sample estimate." }, [
        col({ w: "fill", gap: 16 }, [
          row({ w: "fill", gap: 8, align: "start" }, [["Slow", "$0.22", "0.41 gwei · ~1 min"], ["Standard", "$0.28", "0.52 gwei · ~24 sec"], ["Fast", "$0.63", "1.15 gwei · ~12 sec"]].map(([n, usd, sub], i) =>
            col({ name: `Speed / ${n}`, grow: true, p: 12, gap: 4, r: "radius", stroke: i === 1 ? "foreground" : "border", fill: i === 1 ? "accent" : null }, [text(n, { s: 14, wt: "Medium" }), text(usd, { s: 18, wt: "SemiBold" }), xs(sub)]))),
          col({ w: "fill", gap: 8 }, [
            kv("Gas limit", "184,000"), kv("Max fee per gas", "0.52 gwei"),
            row({ w: "fill", p: [8, 0, 0, 0], justify: "between", stroke: "border", sides: "t" }, [
              row({ gap: 8 }, [icon("FUEL", 14), text("Max network fee", { s: 14, wt: "Medium" })]),
              row({ gap: 8 }, [badge("0.000095 ETH", "secondary"), text("$0.28", { s: 14, wt: "Medium" })])]),
          ])])]) },

    { name: "Transaction Status", file: "transaction_status", desc: "A submitted transaction as pending, confirmed or failed, with its hash and an explorer link, mirrored by a toast.",
      variants: (() => {
        const build = (state) => {
          const failed = state === "failed", pending = state === "pending";
          const label = failed ? "Swap 2 ETH for USDC" : "Swap 1 ETH for USDC";
          // Functions, so only this state's nodes are made: Figma leaves an unused node on the page.
          const head = {
            pending: () => [spinner(20), "Confirming", badge("1 of 3", "outline")],
            confirmed: () => [icon("CIRCLE_CHECK", 20), "Confirmed in block 1,048,576", badge("Confirmed", "secondary")],
            failed: () => [icon("CIRCLE_X", 20, "destructive"), "Reverted: price moved beyond your slippage", badge("Failed", "destructive")],
          }[state]();
          const toast = {
            pending: () => toastCard({ title: "Transaction pending", desc: label, lead: spinner(16) }),
            confirmed: () => toastCard({ title: "Transaction confirmed", desc: label, lead: icon("CIRCLE_CHECK", 16), action: button("View", { size: "xs" }) }),
            failed: () => toastCard({ title: "Transaction failed", desc: "Reverted: price moved beyond your slippage.", lead: icon("CIRCLE_X", 16, "destructive"), c: "destructive" }),
          }[state]();
          return col({ w: 420, gap: 16, align: "center" }, [
            col({ w: "fill", p: 16, gap: 12, fill: "card", stroke: "border", r: "radius-card" }, [
              row({ w: "fill", gap: 12 }, [row({ w: 20, h: 20, justify: "center" }, [head[0]]), col({ grow: true }, [text(label, { s: 14, wt: "Medium" }), xs(head[1])]), head[2]]),
              pending ? progress(1 / 3, 388) : null,
              row({ w: "fill", p: [12, 0, 0, 0], justify: "between", stroke: "border", sides: "t" }, [
                text(failed ? "0x00000000…00000b0b" : "0x00000000…000a11ce", { s: 12, mono: true, c: "muted_foreground" }),
                button("View on explorer", { kind: "link", size: "sm", trail: "ARROW_UP_RIGHT" })]),
            ].filter(Boolean)),
            row({ gap: 8 }, [button("Send sample", { size: "sm", disabled: pending }), button("Send failing sample", { kind: "outline", size: "sm", disabled: pending })]),
            toast,
          ]);
        };
        // The demo opens with no transaction: a placeholder line and both send buttons enabled.
        const idle = () => col({ w: 420, gap: 16, align: "center" }, [
          col({ w: "fill", p: 16, fill: "card", stroke: "border", r: "radius-card" }, [
            row({ w: "fill", p: [24, 0], justify: "center" }, [text("No transaction yet. Send a sample to watch it confirm.", { s: 14, c: "muted_foreground" })])]),
          row({ gap: 8 }, [button("Send sample", { size: "sm" }), button("Send failing sample", { kind: "outline", size: "sm" })]),
        ]);
        return { "State=Idle": idle, "State=Pending": () => build("pending"), "State=Confirmed": () => build("confirmed"), "State=Failed": () => build("failed") };
      })() },

    { name: "Transaction History", file: "transaction_history", desc: "Recent transactions grouped by day, with status and an explorer link, filtered by tabs.", build: () => {
      const tx = (glyph, title, detail, status) => row({ name: `Tx / ${title}`, w: "fill", p: [8, 0], gap: 12 }, [
        row({ w: 32, h: 32, r: "radius-full", fill: "muted", justify: "center" }, [icon(glyph, 14)]),
        col({ grow: true }, [
          row({ gap: 8 }, [text(title, { s: 14, wt: "Medium", c: status === "failed" ? "muted_foreground" : "foreground", strike: status === "failed" }),
            status === "pending" ? badge("Pending", "outline") : status === "failed" ? badge("Failed", "destructive") : null].filter(Boolean)),
          xs(detail)]),
        ghostIcon("ARROW_UP_RIGHT")]);
      const day = (d) => row({ w: "fill", p: [12, 0, 4, 0] }, [xs(d, { wt: "Medium" })]);
      return col({ w: 440, p: 16, gap: 8, fill: "card", stroke: "border", r: "radius-card" }, [
        between(col({}, [text("Activity", { s: 16, wt: "SemiBold" }), xs("Sample transactions")]), tabs(["All", "Swaps", "Transfers"], 0)),
        col({ name: "Scroll Area", w: "fill", h: 380, clip: true, p: [0, 12, 0, 0] }, [
          day("Today"),
          tx("ARROW_UP_DOWN", "Swap 1 ETH", "14:32 · for 2,991 USDC", "pending"),
          tx("ARROW_UP_RIGHT", "Send 250 USDC", "11:05 · to 0x0000…0B0b"),
          tx("ARROW_UP_DOWN", "Swap 2 ETH", "09:47 · for 5,900 USDC", "failed"),
          day("Yesterday"),
          tx("CHECK", "Approve 500 USDC", "22:18 · for 0x0000…c0DE"),
          tx("ARROW_DOWN", "Receive 0.05 WBTC", "18:02 · from 0x0000…A5E0"),
          day("Nov 28"),
          tx("ARROW_DOWN", "Receive 1.5 ETH", "08:40 · from 0x0000…A5E0"),
          tx("ARROW_UP_RIGHT", "Send 100 DAI", "08:12 · to 0x0000…0B0b"),
        ])]);
    } },

    { name: "Approve Then Swap", file: "approve_swap", desc: "The two transactions a swap can need, as numbered steps: approve the router, then swap.", build: () => {
      const marker = (n, active) => row({ w: 28, h: 28, r: "radius-full", stroke: active ? "foreground" : "border", justify: "center" }, [text(String(n), { s: 12, wt: "SemiBold", c: active ? "foreground" : "muted_foreground" })]);
      return panel({ w: 420 }, [
        text("Swap in two steps", { s: 16, wt: "SemiBold" }),
        row({ name: "Step 1", w: "fill", gap: 12, align: "start" }, [marker(1, true), col({ grow: true, gap: 4 }, [
          text("Approve USDC", { s: 14, wt: "Medium" }), xs("Lets the router spend your tokens for this swap.", { w: "fill" }),
          col({ w: "fill", gap: 8, p: [8, 0, 0, 0] }, [
            between(xs("Current allowance"), text("120 USDC", { s: 12 })),
            col({ w: "fill", gap: 2 }, [xs("Spender (router)"), text("0x000000000000000000000000000000000000c0DE", { s: 12, mono: true })]),
            switchRow(false, "Unlimited approval", "Skips this step next time, but the router can spend any amount."),
            row({ p: [4, 0, 0, 0] }, [button("Approve 500 USDC")])])])]),
        row({ name: "Connector", p: [0, 0, 0, 13] }, [line(12, "border", true)]),
        row({ name: "Step 2", w: "fill", gap: 12, align: "start" }, [marker(2, false), col({ grow: true, gap: 4, opacity: 0.5 }, [
          text("Swap 500 USDC for ETH", { s: 14, wt: "Medium" }), xs("Unlocks after the approval confirms."),
          row({ p: [8, 0, 0, 0] }, [button("Swap", { disabled: true })])])]),
        xs("Sample amounts and a fake router address."),
      ]);
    } },

    { name: "Signing Request", file: "signing_request", desc: "A dialog that previews an EIP-712 typed-data signature: who asks, on which chain and contract, and every field.", build: () => {
      const section = (t) => row({ p: [4, 0, 0, 0] }, [xs(t, { wt: "Medium" })]);
      const pair = (k, v) => row({ w: "fill", p: [6, 0], justify: "between", align: "start", gap: 16 }, [xs(k), text(v, { s: 12 })]);
      const field = (name, type, value) => col({ name: `Field / ${name}`, w: "fill", p: [8, 0], gap: 2, stroke: "border", sides: "b" }, [
        row({ gap: 8 }, [text(name, { s: 12, wt: "Medium" }), text(type, { s: 12, mono: true, c: "muted_foreground" })]), value]);
      const addr = (a) => text(a, { s: 12, mono: true });
      const amount = (v, units) => col({ w: "fill", align: "end" }, [text(v, { s: 12, wt: "Medium" }), text(units, { s: 12, mono: true, c: "muted_foreground" })]);
      return row({ gap: 32, align: "start" }, [
        col({ gap: 12, align: "center" }, [button("Review signature request", { kind: "outline", icon: "PENCIL" }), xs("Sample EIP-712 order with fake addresses.")]),
        dialog({ title: "Signature request", desc: "app.example wants you to sign this message. Signing is free, but it can authorize a trade.", footer: [button("Reject", { kind: "outline" }), button("Sign")] }, [
          col({ name: "Scroll Area", w: "fill", h: 330, clip: true, p: [0, 12, 0, 0] }, [
            section("Domain"), pair("Name", "Sample Exchange"), pair("Version", "1"), pair("Chain", "Mainnet"),
            col({ w: "fill", p: [6, 0], gap: 2 }, [xs("Verifying contract"), addr("0x000000000000000000000000000000000000c0DE")]),
            row({ gap: 8, p: [12, 0, 0, 0] }, [section("Message"), badge("Order", "secondary")]),
            field("maker", "address", addr("0x00000000000000000000000000000000000A11cE")),
            field("sellToken", "address", addr("0x0000000000000000000000000000000000001006")),
            field("sellAmount", "uint256", amount("1500 USDC", "1500000000")),
            field("buyToken", "address", addr("0x0000000000000000000000000000000000001001")),
            field("buyAmount", "uint256", amount("0.499 ETH", "499000000000000000")),
            field("expiry", "uint256", text("1798761600 (Jan 1, 2027 00:00 UTC)", { s: 12 })),
          ]),
          row({ w: "fill", p: 12, gap: 8, align: "start", r: "radius", fill: "muted" }, [icon("TRIANGLE_ALERT", 14),
            text("Check the contract and amounts. Anyone holding this signature can submit the order until it expires.", { s: 12, grow: true, w: "fill" })]),
        ])]);
    } },

    { name: "Vault Deposit", file: "vault_deposit", desc: "A vault card with APY, deposit and withdraw tabs, an amount, and a preview of the shares minted.", build: () =>
      panel({ w: 400 }, [
        row({ w: "fill", gap: 12 }, [logo("E", 40), col({ grow: true }, [text("Sample ETH Vault", { s: 16, wt: "SemiBold" }), xs("Sample data. Shares: vSMPL")]), badge("4.20% APY", "secondary")]),
        row({ w: "fill", gap: 16 }, [["Total deposited", "1,250 ETH"], ["Your position", "2.0833 ETH"]].map(([l, v]) => col({ grow: true, gap: 2 }, [xs(l), text(v, { s: 16, wt: "SemiBold" })]))),
        tabs(["Deposit", "Withdraw"], 0),
        labeled("Amount to deposit", inputGroup("0.0", [max(), text("ETH", { s: 14, c: "muted_foreground" })])),
        col({ w: "fill", gap: 8 }, [kv("Wallet balance", "1.2345 ETH"), kv("You receive", "0 vSMPL"), kv("Share price", "1 vSMPL = 1.041666 ETH"), kv("Est. yearly yield", "$0.00")]),
        button("Deposit", { size: "lg", w: "fill" }),
      ]) },

    { name: "LP Position Range", file: "lp_range", desc: "A concentrated-liquidity range over a histogram of the pool's liquidity, with the current price marked.", build: () => {
      const LIQ = [4, 5, 6, 6, 8, 9, 11, 13, 16, 18, 22, 27, 33, 41, 52, 64, 78, 90, 97, 100, 96, 88, 76, 63, 51, 42, 34, 28, 23, 19, 15, 13, 11, 9, 8, 7, 6, 5, 4, 4];
      const W = 400, H = 140, bw = (W - 2 * (LIQ.length - 1)) / LIQ.length;
      const hist = box("N", { name: "Histogram", w: W, h: H });
      LIQ.forEach((l, i) => {
        const inside = i >= 12 && i < 28;
        const b = rect(bw, (l / 100) * H, { fill: inside ? "foreground" : "muted_foreground", fillO: inside ? 0.75 : 0.3, name: "Bucket" });
        b.topLeftRadius = 2; b.topRightRadius = 2;
        hist.appendChild(b); b.x = i * (bw + 2); b.y = H - (l / 100) * H;
      });
      const mark = rect(2, H, { fill: "ring", name: "Current price" }); hist.appendChild(mark); mark.x = W / 2; mark.y = 0;
      const stepper = (label, value) => col({ grow: true, p: 12, gap: 4, align: "center", r: "radius", stroke: "border" }, [
        xs(label),
        row({ gap: 8 }, [button(null, { kind: "outline", size: "xs", icon: "MINUS" }), row({ w: 84, justify: "center" }, [text(value, { s: 16, wt: "SemiBold" })]), button(null, { kind: "outline", size: "xs", icon: "PLUS" })]),
        xs("USDC per ETH")]);
      return panel({ w: 440 }, [
        between(col({}, [text("ETH / USDC", { s: 16, wt: "SemiBold" }), xs("0.30% fee tier · sample pool")]), badge("In range", "secondary")),
        between(xs("Current price"), text("$3,000.00 USDC per ETH", { s: 12, wt: "Medium" })),
        hist,
        slider(W, [12 / 40, 28 / 40]),
        row({ w: "fill", gap: 12 }, [stepper("Min price", "$2,600.00"), stepper("Max price", "$3,400.00")]),
        between(xs("Earning fees while the price stays in range."), button("Move price", { kind: "ghost", size: "xs" })),
      ]);
    } },

    { name: "Lending Health Factor", file: "health_factor", desc: "A position's health factor on a meter marked at the liquidation line, over what is supplied and borrowed.", build: () => {
      const W = 380, MARK = W / 3;
      const meter = box("N", { name: "Meter", w: W, h: 10 });
      const put = (p, n, x, y) => { p.appendChild(n); n.x = x; n.y = y; };
      put(meter, rect(W, 10, { fill: "muted", r: "radius-full", name: "Track" }), 0, 0);
      put(meter, rect(Math.round(W * (21093 / 30000)), 10, { fill: "foreground", r: "radius-full", name: "Fill" }), 0, 0);
      put(meter, rect(2, 16, { fill: "destructive", name: "Liquidation" }), MARK, -3);
      const scale = box("N", { name: "Scale", w: W, h: 14 });
      const one = xs("1.00"), top = xs("3.00+");
      put(scale, one, MARK - 10, 0); put(scale, top, W - top.width, 0);
      const asset = (sym, sub, right) => row({ w: "fill", p: [6, 0], gap: 12 }, [logo(sym, 28), col({ grow: true }, [text(sym, { s: 14, wt: "Medium" }), xs(sub)]), right]);
      const section = (t, v) => between(xs(t, { wt: "Medium" }), xs(v, { wt: "Medium" }));
      return panel({ w: 420 }, [
        row({ w: "fill", justify: "between", align: "end" }, [col({}, [xs("Health factor"), text("2.10", { s: 30, wt: "SemiBold" })]), badge("Healthy", "secondary")]),
        col({ gap: 4 }, [meter, scale]),
        col({ w: "fill", gap: 4 }, [
          section("Supplied", "$21,000.00"),
          asset("ETH", "Liquidation at 82.50% of value", col({ align: "end" }, [sm("5 ETH"), xs("$15,000.00")])),
          asset("WBTC", "Liquidation at 75.00% of value", col({ align: "end" }, [sm("0.1 WBTC"), xs("$6,000.00")])),
          col({ w: "fill", p: [8, 0] }, [hr()]),
          section("Borrowed", "$8,000.00"),
          asset("USDC", "49.38% of borrow limit used", sm("8,000 USDC"))]),
        col({ w: "fill", gap: 8 }, [between(xs("Borrow more (preview)"), text("+$0.00", { s: 12 })), slider(W, [0])]),
        xs("Sample position and prices."),
      ]);
    } },

    { name: "Bridge Card", file: "bridge_card", desc: "Moves a token between networks: from and to chains, an amount, and the route's time, fee and amount that arrives.", build: () => {
      const select = (v) => row({ name: "Select", w: "fill", h: 36, p: [0, 12], r: "radius-md", stroke: "input", fill: "background", justify: "between", effects: SHADOW_SM }, [sm(v), icon("CHEVRON_DOWN", 16, "muted_foreground")]);
      const chain = (label, v) => col({ gap: 6, grow: true }, [xs(label, { wt: "Medium" }), select(v)]);
      return panel({ w: 420 }, [
        col({}, [text("Bridge", { s: 16, wt: "SemiBold" }), xs("Move USDC between networks. Sample route.")]),
        row({ w: "fill", gap: 8, align: "end" }, [chain("From", "Mainnet"), button(null, { kind: "ghost", icon: "ARROW_RIGHT" }), chain("To", "Rollup One")]),
        labeled("Amount", inputGroup("0.00", [max(), text("USDC", { s: 14, c: "muted_foreground" })])),
        col({ w: "fill", gap: 8 }, [
          kv("Balance on Mainnet", "2,500.12 USDC"), kv("Estimated time", "~2 min"), kv("Bridge fee", "— (0.05% + 0.50 USDC)"),
          row({ w: "fill", p: [8, 0, 0, 0], justify: "between", stroke: "border", sides: "t" }, [text("You receive on Rollup One", { s: 14, wt: "Medium" }), text("—", { s: 14, wt: "Medium" })])]),
        button("Bridge to Rollup One", { size: "lg", w: "fill" }),
      ]);
    } },

    { name: "Portfolio Table", file: "portfolio_table", desc: "Holdings in a Data Table: asset, price, balance, value, 24h change and share of the portfolio.", build: () => {
      const COLS = [96, 100, 110, 80, 130];
      const sortHead = (l) => row({ gap: 8, p: [0, 8] }, [text(l, { s: 14, wt: "Medium" }), icon("ARROW_UP_DOWN", 16)]);
      const cell = (w, kid) => row({ w, justify: "end" }, [kid]);
      const head = row({ name: "Header", w: "fill", h: 40, p: [0, 8], stroke: "border", sides: "b" }, [
        row({ grow: true }, [sortHead("Asset")]), cell(COLS[0], sortHead("Price")), cell(COLS[1], text("Balance", { s: 14, wt: "Medium" })),
        cell(COLS[2], sortHead("Value")), cell(COLS[3], sortHead("24h")), cell(COLS[4], sortHead("Share"))]);
      const rows = [
        ["ETH", "Ether", "$3,000.00", "1.2345", "$3,703.70", "+2.14%", 0.3038, "30.38%"],
        ["USDC", "USD Coin", "$1.00", "2,500.12", "$2,500.12", "+0.01%", 0.205, "20.50%"],
        ["WBTC", "Wrapped Bitcoin", "$60,000.00", "0.0421", "$2,526.20", "−0.87%", 0.2072, "20.72%"],
        ["DAI", "Dai Stablecoin", "$0.99", "820.5", "$820.33", "−0.02%", 0.0672, "6.72%"],
        ["stSMPL", "Sample Staked Ether", "$3,012.00", "0.5", "$1,506.00", "+1.98%", 0.1235, "12.35%"],
      ].map(([sym, name, price, bal, value, change, share, pct], i) => {
        const track = box("N", { name: "Share", w: 44, h: 6, r: "radius-full", fill: "muted", clip: true });
        const fill = rect(Math.max(Math.round(44 * share), 1), 6, { fill: "foreground", r: "radius-full", name: "Fill" }); track.appendChild(fill);
        return row({ name: `Row / ${sym}`, w: "fill", h: 52, p: [0, 8], stroke: i < 4 ? "border" : null, sides: "b" }, [
          row({ grow: true, gap: 8, p: [0, 8] }, [logo(sym, 24), col({}, [text(sym, { s: 14, wt: "Medium" }), xs(name)])]),
          cell(COLS[0], sm(price)), cell(COLS[1], sm(bal)), cell(COLS[2], sm(value, { wt: "Medium" })),
          cell(COLS[3], sm(change, { c: change.startsWith("−") ? "destructive" : "muted_foreground" })),
          cell(COLS[4], row({ gap: 8 }, [track, row({ w: 56, justify: "end" }, [sm(pct)])]))]);
      });
      return col({ w: 680, gap: 8 }, [
        row({ w: "fill", justify: "between", align: "end" }, [col({}, [xs("Portfolio value"), text("$12,190.35", { s: 24, wt: "SemiBold" })]), xs("Sample holdings and prices")]),
        col({ name: "Data Table", w: "fill" }, [
          row({ w: "fill", p: [16, 0] }, [field("Filter assets...", { placeholder: true, w: 384 })]),
          col({ w: "fill", stroke: "border", r: "radius-md", clip: true }, [head, ...rows]),
          row({ w: "fill", p: [16, 0], gap: 8 }, [spacer(), button("Previous", { kind: "outline", size: "sm", disabled: true }), button("Next", { kind: "outline", size: "sm" })]),
        ])]);
    } },
  ];
})();
