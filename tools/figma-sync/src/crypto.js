// The Crypto Elements patterns from registry/examples/crypto, in the order of their @order tags,
// each drawn at the state its demo opens in. Addresses and amounts are the demos' sample data.

const CW = 400; // card width most patterns use
const muted = (s, o = {}) => text(s, { s: 12, c: "muted_foreground", ...o });
const mono = (s, o = {}) => text(s, { s: 14, mono: true, ...o });
/** A round token or chain mark with its first letter, standing in for the coin icon. */
const coin = (sym, d = 24) => row({ name: `Coin / ${sym}`, w: d, h: d, r: "radius-full", fill: "muted", stroke: "border", justify: "center" }, [text(sym.replace(/^st/, "")[0], { s: d <= 20 ? 10 : 11, wt: "SemiBold", c: "muted_foreground" })]);
const kv = (k, v, o = {}) => row({ w: "fill", justify: "between" }, [text(k, { s: 14, c: "muted_foreground" }), typeof v === "string" ? text(v, { s: 14, mono: o.mono, wt: o.wt || "Regular", c: o.c || "foreground" }) : v]);
const card = (title, sub, kids, o = {}) => surface({ w: o.w || CW, p: 24, gap: 16 }, [
  col({ w: "fill", gap: 4 }, [text(title, { s: 16, wt: "SemiBold" }), sub ? text(sub, { s: 14, c: "muted_foreground", w: "fill" }) : null].filter(Boolean)),
  ...kids]);
/** A segmented tab list; `active` is the selected label. */
const tabs = (labels, active, o = {}) => row({ name: "Tabs", w: o.w ?? "fill", h: 36, p: 3, r: "radius-md", fill: "muted" },
  labels.map((l) => row({ grow: true, h: 30, r: "radius-sm", justify: "center", fill: l === active ? "background" : null, effects: l === active ? SHADOW_SM : undefined }, [text(l, { s: 14, wt: "Medium", c: l === active ? "foreground" : "muted_foreground" })])));
const tokenButton = (sym) => button(sym, { kind: "outline", size: "sm", trail: "CHEVRON_DOWN", r: "radius-full" });
const amountBox = (label, value, sym, hint) => col({ w: "fill", p: 16, gap: 8, r: "radius-md", fill: "muted" }, [
  muted(label),
  row({ w: "fill", gap: 8 }, [text(value, { s: 28, wt: "Medium", grow: true, c: value === "0" || value === "0.0" ? "muted_foreground" : "foreground" }), tokenButton(sym)]),
  hint ? row({ w: "fill", justify: "between" }, hint.map((h) => muted(h))) : null].filter(Boolean));
const step = (n, title, sub, state) => row({ w: "fill", gap: 12, align: "start", opacity: state === "locked" ? 0.5 : undefined }, [
  row({ w: 24, h: 24, r: "radius-full", justify: "center", fill: state === "done" ? "primary" : null, stroke: state === "done" ? null : "border" },
    [state === "done" ? icon("CHECK", 14, "primary_foreground") : text(String(n), { s: 12, wt: "Medium" })]),
  col({ grow: true, gap: 2 }, [text(title, { s: 14, wt: "Medium" }), text(sub, { s: 12, c: "muted_foreground", w: "fill" })])]);
const up = (s) => row({ gap: 4 }, [icon("TRENDING_UP", 14, "muted_foreground"), text(s, { s: 12, c: "foreground" })]);
const down = (s) => row({ gap: 4 }, [icon("TRENDING_DOWN", 14, "destructive"), text(s, { s: 12, c: "destructive" })]);

const CRYPTO = [
  { name: "Wallet Connect", file: "wallet_connect", desc: "A connect button that opens a wallet-choice dialog, then becomes an account menu with the address and balance.", variants: {
    "State=Disconnected": () => col({ gap: 8, align: "start" }, [button("Connect wallet", { icon: "WALLET" }), muted("Not connected")]),
    "State=Choosing": () => surface({ w: 420, p: 24, gap: 16, effects: SHADOW_LG }, [
      col({ w: "fill", gap: 6 }, [text("Connect a wallet", { s: 18, wt: "SemiBold" }), text("Choose how to connect. You approve the connection in your wallet.", { s: 14, c: "muted_foreground", w: "fill" })]),
      col({ w: "fill", gap: 8 }, [["APP_WINDOW", "Browser wallet", "An extension in this browser"], ["QR_CODE", "WalletConnect-style QR", "Scan with a wallet on your phone"], ["USB", "Hardware wallet", "Plug in and unlock your device"]].map(([ic, t, s]) =>
        row({ w: "fill", p: 12, gap: 12, r: "radius-md", stroke: "border" }, [icon(ic, 20), col({ grow: true, gap: 2 }, [text(t, { s: 14, wt: "Medium" }), muted(s)]), icon("CHEVRON_RIGHT", 16, "muted_foreground")]))),
      text("Connecting shares your address. It never moves funds or reveals keys.", { s: 12, c: "muted_foreground", w: "fill" })]),
    "State=Connected": () => col({ gap: 8, align: "start" }, [
      button("0x0000…A11cE · 1.25 ETH", { kind: "outline", trail: "CHEVRON_DOWN" }),
      menu([{ label: "Copy address", icon: "COPY" }, { label: "View on explorer", icon: "ARROW_UP_RIGHT" }, "-", { label: "Disconnect", destructive: true }], { w: 220 })]),
  } },

  { name: "Address", file: "address", desc: "An account as its name when it has one, the address truncated to 0x1234…abcd, and a copy button.", build: () =>
    col({ w: 360, gap: 4 }, [
      ...[["alice.eth", "0x0000…A11cE"], ["bob.eth", "0x0000…00B0b"], [null, "0x0000…0c0DE"]].map(([n, a]) => row({ w: "fill", p: [8, 0], gap: 10 }, [
        dot(24, "muted", { stroke: "border" }),
        col({ grow: true, gap: 0 }, [text(n || a, { s: 14, wt: "Medium", mono: !n }), n ? text(a, { s: 12, mono: true, c: "muted_foreground" }) : muted("No name")]),
        button(null, { kind: "ghost", size: "sm", icon: "COPY" })])),
      muted("Sample data. These addresses belong to no one.")]) },

  { name: "Token Amount Input", file: "token_amount_input", desc: "An amount field that knows its token's decimals, with Max and the balance and USD value under it.", build: () =>
    card("Send", "Sample balances. Decimals: USDC 6, WBTC 8, ETH 18.", [
      col({ w: "fill", gap: 8 }, [text("Amount", { s: 14, wt: "Medium" }),
        row({ w: "fill", gap: 8 }, [field("0.00", { placeholder: true, trail: button("Max", { kind: "ghost", size: "xs" }) }), tokenButton("USDC")]),
        row({ w: "fill", justify: "between" }, [muted("Balance 2,500.00 USDC"), muted("≈ $0.00")])]),
      button("Continue", { w: "fill", disabled: true })]) },

  { name: "Token Picker", file: "token_picker", desc: "A token button that opens a searchable dialog: common tokens as chips, then every token with its balance.", variants: {
    "State=Closed": () => col({ gap: 6, align: "start" }, [muted("Pay with"), tokenButton("ETH")]),
    "State=Open": () => surface({ w: 400, p: 0, gap: 0, effects: SHADOW_LG }, [
      col({ w: "fill", p: 16, gap: 12 }, [text("Select a token", { s: 16, wt: "SemiBold" }), field("Search name or paste address", { placeholder: true, icon: "SEARCH" }),
        row({ gap: 8 }, ["ETH", "USDC", "WBTC", "DAI"].map((s) => row({ gap: 6, p: [4, 10, 4, 4], r: "radius-full", stroke: "border" }, [coin(s, 20), text(s, { s: 14, wt: "Medium" })])))]),
      hr(),
      col({ w: "fill", p: 8, gap: 2 }, [["ETH", "Ether", "1.25"], ["USDC", "USD Coin", "2,500.00"], ["WBTC", "Wrapped Bitcoin", "0.042"], ["DAI", "Dai Stablecoin", "310.00"], ["SMPL", "Sample Governance", "120.00"]].map(([s, n, b], i) =>
        row({ w: "fill", p: [8, 8], gap: 12, r: "radius-md", fill: i === 0 ? "accent" : null }, [coin(s, 32), col({ grow: true, gap: 0 }, [text(s, { s: 14, wt: "Medium" }), muted(n)]), text(b, { s: 14, mono: true })]))),
      row({ w: "fill", p: [8, 16, 12, 16] }, [muted("Sample token list and balances.")])]),
  } },

  { name: "Swap Card", file: "swap_card", desc: "Two token amounts with a flip button, the quote's rate, price impact and minimum received, and slippage settings.", build: () =>
    surface({ w: 420, p: 16, gap: 4 }, [
      row({ w: "fill", p: [0, 4, 8, 4], justify: "between" }, [text("Swap", { s: 16, wt: "SemiBold" }), button(null, { kind: "ghost", size: "sm", icon: "SETTINGS" })]),
      amountBox("You pay", "1.0", "ETH", ["$3,412.50", "Balance 1.25 · Max"]),
      row({ w: "fill", justify: "center" }, [button(null, { kind: "outline", size: "sm", icon: "ARROW_UP_DOWN" })]),
      amountBox("You receive", "3,402.26", "USDC", ["$3,402.26", "Balance 2,500.00"]),
      col({ w: "fill", p: [12, 4], gap: 8 }, [kv("Rate", "1 ETH = 3,402.26 USDC"), kv("Price impact", "<0.01%"), kv("Max slippage", "0.5%"), kv("Minimum received", "3,385.25 USDC")]),
      button("Swap", { w: "fill", size: "lg" })]) },

  { name: "Network Switcher", file: "network_switcher", desc: "A menu of networks with the current one checked; an unsupported network is disabled.", build: () =>
    col({ gap: 8, align: "start" }, [
      button("Mainnet", { kind: "outline", trail: "CHEVRON_DOWN" }),
      col({ name: "Menu", p: 4, w: 240, fill: "card", stroke: "border", r: "radius-md", effects: SHADOW_MD }, [
        row({ w: "fill", p: [6, 8] }, [text("Select a network", { s: 12, wt: "Medium", c: "muted_foreground" })]),
        ...[["Mainnet", "L1", true], ["Rollup One", "L2"], ["Rollup Two", "L2"], ["Testnet", "Test"], ["Rollup Three", "Soon", false, true]].map(([n, tag, on, off]) =>
          row({ w: "fill", p: [6, 8], gap: 8, r: "radius-sm", fill: on ? "accent" : null, opacity: off ? 0.5 : undefined }, [
            on ? icon("CHECK", 16) : box("H", { w: 16, h: 16 }), coin(n, 20), text(n, { s: 14, grow: true }), badge(tag, "outline")])),
        row({ w: "fill", p: [6, 8] }, [muted("Sample networks")])])]) },

  { name: "Balance List", file: "balance_list", desc: "Token balances with their USD value and 24h change, largest first, under the account's total.", build: () =>
    card("Balances", "Sample account on Mainnet", [
      text("$7,412.38", { s: 30, wt: "SemiBold" }),
      col({ w: "fill", gap: 0 }, [["ETH", "Ether", "1.25 ETH", "$4,265.63", "+2.4%"], ["USDC", "USD Coin", "2,500.00 USDC", "$2,500.00", "0.0%"], ["WBTC", "Wrapped Bitcoin", "0.0067 WBTC", "$436.22", "-1.2%"], ["DAI", "Dai Stablecoin", "210.00 DAI", "$210.00", "0.0%"]].map(([s, n, b, v, ch]) =>
        row({ w: "fill", p: [10, 0], gap: 12 }, [coin(s, 32), col({ grow: true, gap: 0 }, [text(n, { s: 14, wt: "Medium" }), muted(b)]),
          col({ gap: 0, align: "end" }, [text(v, { s: 14, wt: "Medium" }), ch.startsWith("-") ? down(ch) : up(ch)])]))),
      row({ w: "fill", gap: 8 }, [checkbox(true), text("Hide balances under $1 (2)", { s: 14 })])]) },

  { name: "Gas Estimate", file: "gas_estimate", desc: "The network fee at three speeds: fee per gas in gwei, the total in ETH and USD, and the expected wait.", build: () =>
    card("Network fee", "Paid to the network, not to this app. Sample estimate.", [
      row({ w: "fill", gap: 8 }, [["Slow", "~1 min", "$0.08"], ["Standard", "~24 sec", "$0.11", true], ["Fast", "~12 sec", "$0.15"]].map(([n, t, usd, on]) =>
        col({ grow: true, p: 12, gap: 2, r: "radius-md", stroke: on ? "primary" : "border", sw: on ? 2 : 1 }, [text(n, { s: 14, wt: "Medium" }), muted(t), text(usd, { s: 14, mono: true })]))),
      col({ w: "fill", gap: 8 }, [kv("Gas limit", "21,000", { mono: true }), kv("Max fee per gas", "1.6 gwei", { mono: true })]),
      hr(),
      kv("Max network fee", row({ gap: 6 }, [icon("FUEL", 14, "muted_foreground"), text("0.000034 ETH · $0.11", { s: 14, wt: "Medium" })]))]) },

  { name: "Transaction Status", file: "transaction_status", desc: "A submitted transaction as pending, confirmed or failed, with its hash, confirmations and an explorer link.", variants: {
    "State=Pending": () => surface({ w: CW, p: 16, gap: 12 }, [
      row({ w: "fill", gap: 10 }, [icon("LOADER_CIRCLE", 20), col({ grow: true, gap: 0 }, [text("Transaction pending", { s: 14, wt: "Medium" }), muted("Swap 1 ETH for USDC")])]),
      progress(0.33, 352), row({ w: "fill", justify: "between" }, [muted("Confirming"), muted("1 of 3 confirmations")])]),
    "State=Confirmed": () => surface({ w: CW, p: 16, gap: 12 }, [
      row({ w: "fill", gap: 10 }, [icon("CIRCLE_CHECK", 20), col({ grow: true, gap: 0 }, [text("Transaction confirmed", { s: 14, wt: "Medium" }), muted("Confirmed in block 21,480,113")])]),
      row({ w: "fill", justify: "between" }, [mono("0x0000…0a11ce", { s: 12, c: "muted_foreground" }), button("View on explorer", { kind: "link", size: "xs", trail: "ARROW_UP_RIGHT" })])]),
    "State=Failed": () => surface({ w: CW, p: 16, gap: 12 }, [
      row({ w: "fill", gap: 10 }, [icon("CIRCLE_X", 20, "destructive"), col({ grow: true, gap: 0 }, [text("Transaction failed", { s: 14, wt: "Medium", c: "destructive" }), text("Reverted: price moved beyond your slippage.", { s: 12, c: "muted_foreground", w: "fill" })])]),
      row({ w: "fill", justify: "between" }, [mono("0x0000…000b0b", { s: 12, c: "muted_foreground" }), button("View on explorer", { kind: "link", size: "xs", trail: "ARROW_UP_RIGHT" })])]),
  } },

  { name: "Transaction History", file: "transaction_history", desc: "Recent transactions grouped by day, in plain words, with pending and failed marked and an explorer link.", build: () => {
    const tx = (ic, what, who, time, status) => row({ w: "fill", p: [10, 0], gap: 12 }, [
      row({ w: 32, h: 32, r: "radius-full", fill: "muted", justify: "center" }, [icon(ic, 16)]),
      col({ grow: true, gap: 0 }, [text(what, { s: 14, wt: "Medium" }), muted(who)]),
      status ? badge(status, status === "Failed" ? "destructive" : "secondary") : null,
      muted(time), button(null, { kind: "ghost", size: "xs", icon: "ARROW_UP_RIGHT" })].filter(Boolean));
    const day = (d) => row({ w: "fill", p: [8, 0, 0, 0] }, [text(d, { s: 12, wt: "Medium", c: "muted_foreground" })]);
    return surface({ w: 460, p: 24, gap: 8 }, [tabs(["All", "Swaps", "Transfers"], "All"),
      day("Today"), tx("ARROW_UP_DOWN", "Swap 1 ETH", "for 3,402.26 USDC", "14:32", "Pending"), tx("ARROW_UP_RIGHT", "Send 250 USDC", "to bob.eth", "11:05"), tx("CHECK", "Approve USDC", "for 0x0000…0c0DE", "09:47"),
      day("Yesterday"), tx("ARROW_DOWN", "Receive 0.5 ETH", "from 0x0000…00B0b", "22:18"), tx("ARROW_UP_DOWN", "Swap 0.01 WBTC", "for 0.19 ETH", "18:02", "Failed")]);
  } },

  { name: "Approve Then Swap", file: "approve_swap", desc: "The two transactions a swap can need, as numbered steps: approve the router for the amount, then swap.", build: () =>
    card("Swap in two steps", "Sample amounts and a fake router address.", [
      step(1, "Approve 250 USDC", "Lets the router spend your tokens for this swap.", "current"),
      col({ w: "fill", gap: 6, p: [0, 0, 0, 36] }, [kv("Current allowance", "0 USDC", { mono: true }), kv("Spender (router)", "0x0000…0c0DE", { mono: true })]),
      row({ w: "fill", gap: 8, p: [0, 0, 0, 36], align: "start" }, [checkbox(false), col({ grow: true, gap: 2 }, [text("Unlimited approval", { s: 14, wt: "Medium" }), text("Skips this step next time, but the router can spend any amount.", { s: 12, c: "muted_foreground", w: "fill" })])]),
      row({ w: "fill", p: [0, 0, 0, 36] }, [button("Approve 250 USDC", { w: "fill" })]),
      hr(),
      step(2, "Swap 250 USDC for ETH", "Unlocks after the approval confirms.", "locked")]) },

  { name: "Signing Request", file: "signing_request", desc: "A dialog that previews an EIP-712 typed-data signature: who is asking, on which chain and contract, and every field.", build: () =>
    surface({ w: 440, p: 24, gap: 16, effects: SHADOW_LG }, [
      row({ w: "fill", gap: 10 }, [row({ w: 36, h: 36, r: "radius-full", fill: "muted", justify: "center" }, [icon("PENCIL", 16)]), col({ grow: true, gap: 0 }, [text("Signature request", { s: 18, wt: "SemiBold" }), muted("Sample Exchange wants you to sign an Order")])]),
      col({ w: "fill", gap: 8 }, [text("Domain", { s: 12, wt: "Medium", c: "muted_foreground" }), kv("Name", "Sample Exchange"), kv("Version", "1"), kv("Chain", "Mainnet"), kv("Verifying contract", "0x0000…0c0DE", { mono: true })]),
      hr(),
      col({ w: "fill", gap: 8 }, [text("Message · Order", { s: 12, wt: "Medium", c: "muted_foreground" }), kv("maker", "0x0000…A11cE", { mono: true }), kv("sellAmount", "250 USDC"), kv("buyAmount", "0.0735 ETH"), kv("expiry", "Jan 1, 2027 00:00 UTC")]),
      row({ w: "fill", p: 12, gap: 8, r: "radius-md", stroke: "border", align: "start" }, [icon("TRIANGLE_ALERT", 16), text("Only sign messages from sites you trust. A signature can move tokens without a transaction.", { s: 12, c: "muted_foreground", w: "fill", grow: true })]),
      row({ w: "fill", gap: 8, justify: "end" }, [button("Reject", { kind: "outline" }), button("Sign")])]) },

  { name: "Vault Deposit", file: "vault_deposit", desc: "A vault card: APY, deposit and withdraw tabs, an amount checked against the wallet, and a preview of the shares.", build: () =>
    card("Sample ETH Vault", "Sample data. Shares: vSMPL", [
      row({ w: "fill", gap: 12 }, [["APY", "4.20%"], ["Total deposited", "1,284.6 ETH"], ["Your position", "0.80 ETH"]].map(([k, v]) => col({ grow: true, gap: 2 }, [muted(k), text(v, { s: 16, wt: "SemiBold" })]))),
      tabs(["Deposit", "Withdraw"], "Deposit"),
      col({ w: "fill", gap: 8 }, [text("Amount to deposit", { s: 14, wt: "Medium" }), field("0.0", { placeholder: true, trail: button("Max", { kind: "ghost", size: "xs" }) }), muted("Wallet balance 1.25 ETH")]),
      col({ w: "fill", gap: 6 }, [kv("You receive", "0 vSMPL"), kv("Share price", "1 vSMPL = 1.0384 ETH"), kv("Est. yearly yield", "$0.00")]),
      button("Deposit", { w: "fill", disabled: true })]) },

  { name: "LP Position Range", file: "lp_range", desc: "A concentrated-liquidity range: min and max price over a histogram of the pool's liquidity, with the current price.", build: () => {
    const heights = [8, 14, 22, 34, 48, 62, 74, 80, 72, 58, 44, 30, 20, 12, 8, 6];
    const bars = row({ w: "fill", h: 90, gap: 3, align: "end" }, heights.map((h, i) => rect(18, h, { fill: i >= 4 && i <= 11 ? "primary" : "muted", r: 2, fillO: i >= 4 && i <= 11 ? 0.8 : undefined })));
    const bound = (k, v) => col({ grow: true, p: 12, gap: 6, r: "radius-md", stroke: "border", align: "center" }, [muted(k), row({ w: "fill", justify: "between" }, [button(null, { kind: "outline", size: "xs", icon: "MINUS" }), text(v, { s: 16, wt: "SemiBold" }), button(null, { kind: "outline", size: "xs", icon: "PLUS" })]), muted("USDC per ETH")]);
    return card("ETH / USDC", null, [
      row({ w: "fill", justify: "between" }, [badge("0.30%", "secondary"), badge("In range", "outline")]),
      bars, row({ w: "fill", justify: "between" }, [muted("Current price"), text("3,402.26 USDC per ETH", { s: 12, wt: "Medium" })]),
      row({ w: "fill", gap: 8 }, [bound("Min price", "2,900"), bound("Max price", "3,900")]),
      text("Earning fees while the price stays in range.", { s: 14, c: "muted_foreground", w: "fill" })], { w: 420 });
  } },

  { name: "Lending Health Factor", file: "health_factor", desc: "A lending position's health factor on a meter marked at the liquidation line, over what is supplied and borrowed.", build: () =>
    card("Health factor", null, [
      row({ w: "fill", justify: "between", align: "end" }, [text("1.84", { s: 36, wt: "SemiBold" }), badge("Moderate", "secondary")]),
      col({ w: "fill", gap: 4 }, [progress(0.42, 352), row({ w: "fill", justify: "between" }, [muted("1.00"), muted("3.00+")])]),
      muted("Liquidation at 82.5% of value"),
      col({ w: "fill", gap: 8 }, [text("Supplied", { s: 12, wt: "Medium", c: "muted_foreground" }), kv("ETH", "2.00 · $6,825.00"), kv("WBTC", "0.05 · $3,255.00"),
        text("Borrowed", { s: 12, wt: "Medium", c: "muted_foreground" }), kv("USDC", "4,500.00 · $4,500.00")]),
      muted("Sample position and prices.")]) },

  { name: "Bridge Card", file: "bridge_card", desc: "Moves a token between networks: from and to chains, an amount, and the route's time, fee and the amount that arrives.", build: () => {
    const chain = (k, n) => col({ grow: true, gap: 6 }, [muted(k), row({ w: "fill", h: 40, p: [0, 12], gap: 8, r: "radius-md", stroke: "input" }, [coin(n, 20), text(n, { s: 14, wt: "Medium", grow: true }), icon("CHEVRON_DOWN", 16, "muted_foreground")])]);
    return card("Bridge", "Move USDC between networks. Sample route.", [
      row({ w: "fill", gap: 8, align: "end" }, [chain("From", "Mainnet"), button(null, { kind: "outline", size: "sm", icon: "ARROW_RIGHT" }), chain("To", "Rollup One")]),
      col({ w: "fill", gap: 8 }, [text("Amount", { s: 14, wt: "Medium" }), field("500.00", { trail: button("Max", { kind: "ghost", size: "xs" }) }), muted("Balance on Mainnet 2,500.00 USDC")]),
      col({ w: "fill", gap: 6 }, [kv("Estimated time", "~2 min"), kv("Bridge fee", "0.55 USDC"), kv("You receive on Rollup One", "499.45 USDC", { wt: "Medium" })]),
      button("Bridge to Rollup One", { w: "fill" })], { w: 440 });
  } },

  { name: "Portfolio Table", file: "portfolio_table", desc: "Holdings in a Data Table: asset, price, balance, value, 24h change and share, sortable and filterable.", build: () => {
    const widths = [200, 100, 110, 110, 70, 70];
    const cell = (c, i, o = {}) => row({ w: widths[i], h: o.h || 48, p: [0, 12], justify: i ? "end" : "start", gap: 8 }, Array.isArray(c) ? c : [text(c, { s: 14, wt: o.wt || "Regular", c: o.c || "foreground" })]);
    const rows = [["ETH", "Ether", "$3,412.50", "1.25", "$4,265.63", "+2.4%", "57.5%"], ["USDC", "USD Coin", "$1.00", "2,500.00", "$2,500.00", "0.0%", "33.7%"], ["WBTC", "Wrapped Bitcoin", "$65,107", "0.0067", "$436.22", "−1.2%", "5.9%"], ["DAI", "Dai Stablecoin", "$1.00", "210.00", "$210.00", "0.0%", "2.8%"]];
    return col({ gap: 12 }, [
      row({ w: 660, justify: "between" }, [field("Filter assets...", { placeholder: true, w: 240 }), col({ gap: 0, align: "end" }, [muted("Portfolio value"), text("$7,412.38", { s: 16, wt: "SemiBold" })])]),
      col({ w: 660, r: "radius-md", stroke: "border", clip: true }, [
        row({ w: "fill", stroke: "border", sides: "b" }, ["Asset", "Price", "Balance", "Value", "24h", "Share"].map((h, i) => cell(h, i, { h: 40, wt: "Medium", c: "muted_foreground" }))),
        ...rows.map(([s, n, p, b, v, ch, sh], r) => row({ w: "fill", stroke: r < rows.length - 1 ? "border" : null, sides: "b" }, [
          cell([coin(s, 24), col({ gap: 0 }, [text(s, { s: 14, wt: "Medium" }), muted(n)])], 0), cell(p, 1), cell(b, 2), cell(v, 3, { wt: "Medium" }), cell(ch, 4, { c: ch.startsWith("−") ? "destructive" : "foreground" }), cell(sh, 5)]))]),
      muted("Sample holdings and prices")]);
  } },
];
