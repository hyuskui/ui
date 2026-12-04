//! Transaction Scanner
//!
//! A block explorer in one panel. Search an address, name, block number or transaction hash;
//! the chip shows what the query was read as. Rows decode the method, and clicking one opens its
//! decoded inputs and token transfers. Solana rows list their instructions, and Bitcoin rows show
//! inputs and outputs with the change marked. New transactions queue behind a pill.
//! @order 24
//! @height 900

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, Entity, FontWeight, SharedString, Subscription, Task, Window, div,
    ease_out_quint, prelude::*, px,
};

use crate::icons::{ARROW_RIGHT, ARROW_UP, CHEVRON_DOWN, CHEVRON_RIGHT, SEARCH, icon};
use crate::theme::ActiveTheme;
use crate::ui::address::{Address, AddressSize, identicon};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::chain_icon::ChainIcon;
use crate::ui::chains::{AddressKind, Chain, ChainFamily, detect_address, truncate};
use crate::ui::collapsible::Collapsible;
use crate::ui::empty::Empty;
use crate::ui::hover_card::HoverCard;
use crate::ui::input::{InputEvent, TextInput};
use crate::ui::input_group::InputGroup;
use crate::ui::onchain::{format_amount, group_thousands};
use crate::ui::pagination::Pagination;
use crate::ui::skeleton::Skeleton;
use crate::ui::tabs::Tabs;
use crate::ui::toggle::ToggleSize;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};
use crate::ui::tx_hash::{TxHash, TxStatus, TxStatusBadge};

const MONO: &str = "Geist Mono";
/// How long the demo pretends a search or page load takes.
const LOADING: Duration = Duration::from_millis(800);
/// How often a new transaction arrives while the panel is open.
const LIVE_EVERY: Duration = Duration::from_secs(3);
const SLIDE_IN: Duration = Duration::from_millis(320);
const SLIDE_IN_RISE: f32 = 12.0;
const PAGE_SIZE: usize = 5;
const ROW_HEIGHT: f32 = 52.0;

// Column widths. GPUI has no table layout, so the header and every row take them from here;
// From → To takes what is left.
const HASH_W: f32 = 186.0;
const METHOD_W: f32 = 96.0;
const VALUE_W: f32 = 132.0;
const FEE_W: f32 = 118.0;
const AGE_W: f32 = 84.0;
const STATUS_W: f32 = 112.0;

const CHAINS: [Chain; 3] = [Chain::Ethereum, Chain::Solana, Chain::Bitcoin];
const TABS: [&str; 3] = ["All", "Tokens", "NFTs"];

// Sample data. Every address, hash and signature here is fake and belongs to no one: EVM
// addresses are zeros with a readable tail (EIP-55 checksummed), Solana ones are base58 with a
// label at both ends, Bitcoin ones are valid bech32 over zero-filled witness programs, and hashes
// are zeros with a counter.

const EVM_OWNER: &str = "0x00000000000000000000000000000000000A11cE";
const EVM_FRIEND: &str = "0x0000000000000000000000000000000000000B0b";
const EVM_ROUTER: &str = "0x000000000000000000000000000000000000c0DE";
const EVM_TOKEN: &str = "0x00000000000000000000000000000000000f00D5";
const EVM_NFT: &str = "0x00000000000000000000000000000000000BA5E0";
/// A sample name that resolves to `EVM_OWNER` inside the demo. It is not looked up anywhere.
const EVM_OWNER_NAME: &str = "sample-a11ce.eth";

const SOL_OWNER: &str = "Wa11etxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxWa11et";
const SOL_FRIEND: &str = "Fr1endxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxFr1end";
const SOL_SENDER: &str = "SenderxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxSender";
const SOL_POOL: &str = "Poo1xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxPoo1";

const BTC_OWNER: &str = "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqpc02p7z";
/// Where the owner's wallet sends change. Wallets use a fresh address for it.
const BTC_OWNER_CHANGE: &str = "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqzkulhsa";
const BTC_OWNER_OLD: &str = "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqrt2tzd0";
const BTC_SENDER: &str = "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq9pzasgsu";
const BTC_SENDER_CHANGE: &str = "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq9zvw977r";
const BTC_FRIEND: &str = "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq93hucs90";
const BTC_EXCHANGE: &str = "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqxpnnp0dk";

/// An amount in base units with its decimals and symbol.
type Amount = (u128, u8, &'static str);

const UNLIMITED: u128 = u128::MAX;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Native,
    Token,
    Nft,
}

#[derive(Clone, Copy)]
enum Value {
    Address(&'static str),
    Amount(Amount),
    /// `type(uint256).max`, which approvals use for "no limit".
    Max,
    Text(&'static str),
}

struct Arg {
    name: &'static str,
    ty: &'static str,
    value: Value,
}

struct Transfer {
    /// "Transfer", "Mint", "Swap"…
    verb: &'static str,
    amount: Amount,
    from: &'static str,
    to: &'static str,
}

struct Instruction {
    program: &'static str,
    name: &'static str,
    detail: &'static str,
}

struct Output {
    address: &'static str,
    sats: u128,
    /// Returns to the sender's own wallet.
    change: bool,
}

enum Detail {
    /// A plain transfer of the native coin: no input data to decode.
    Native,
    Call {
        signature: &'static str,
        args: &'static [Arg],
        transfers: &'static [Transfer],
    },
    Solana {
        instructions: &'static [Instruction],
        transfers: &'static [Transfer],
    },
    Bitcoin {
        inputs: &'static [Output],
        outputs: &'static [Output],
    },
}

struct Tx {
    /// Seeds the fake hash.
    n: u32,
    method: &'static str,
    kind: Kind,
    from: &'static str,
    to: &'static str,
    value: Option<Amount>,
    /// In the chain's native coin, base units.
    fee: u128,
    age_secs: u32,
    status: TxStatus,
    detail: Detail,
}

const USDC: u8 = 6;
const ETH: u8 = 18;
const SOL: u8 = 9;
const BTC: u8 = 8;

const ETHEREUM_TXS: [Tx; 5] = [
    Tx {
        n: 0x7101,
        method: "Transfer",
        kind: Kind::Token,
        from: EVM_OWNER,
        to: EVM_TOKEN,
        value: Some((500_000_000, USDC, "USDC")),
        fee: 41_800_000_000_000,
        age_secs: 48,
        status: TxStatus::Success,
        detail: Detail::Call {
            signature: "transfer(address to, uint256 amount)",
            args: &[
                Arg {
                    name: "to",
                    ty: "address",
                    value: Value::Address(EVM_FRIEND),
                },
                Arg {
                    name: "amount",
                    ty: "uint256",
                    value: Value::Amount((500_000_000, USDC, "USDC")),
                },
            ],
            transfers: &[Transfer {
                verb: "Transfer",
                amount: (500_000_000, USDC, "USDC"),
                from: EVM_OWNER,
                to: EVM_FRIEND,
            }],
        },
    },
    Tx {
        n: 0x7102,
        method: "Swap",
        kind: Kind::Token,
        from: EVM_OWNER,
        to: EVM_ROUTER,
        value: Some((1_000_000_000, USDC, "USDC")),
        fee: 118_400_000_000_000,
        age_secs: 7 * 60,
        status: TxStatus::Success,
        detail: Detail::Call {
            signature: "swapExactTokensForTokens(uint256 amountIn, uint256 amountOutMin, address[] path, address to, uint256 deadline)",
            args: &[
                Arg {
                    name: "amountIn",
                    ty: "uint256",
                    value: Value::Amount((1_000_000_000, USDC, "USDC")),
                },
                Arg {
                    name: "amountOutMin",
                    ty: "uint256",
                    value: Value::Amount((329_000_000_000_000_000, ETH, "WETH")),
                },
                Arg {
                    name: "path",
                    ty: "address[]",
                    value: Value::Text("USDC → WETH"),
                },
                Arg {
                    name: "to",
                    ty: "address",
                    value: Value::Address(EVM_OWNER),
                },
                Arg {
                    name: "deadline",
                    ty: "uint256",
                    value: Value::Text("1796112000 (20 min after signing)"),
                },
            ],
            transfers: &[
                Transfer {
                    verb: "Transfer",
                    amount: (1_000_000_000, USDC, "USDC"),
                    from: EVM_OWNER,
                    to: EVM_ROUTER,
                },
                Transfer {
                    verb: "Transfer",
                    amount: (331_200_000_000_000_000, ETH, "WETH"),
                    from: EVM_ROUTER,
                    to: EVM_OWNER,
                },
            ],
        },
    },
    Tx {
        n: 0x7103,
        method: "Approve",
        kind: Kind::Token,
        from: EVM_OWNER,
        to: EVM_TOKEN,
        value: None,
        fee: 27_900_000_000_000,
        age_secs: 9 * 60,
        status: TxStatus::Success,
        detail: Detail::Call {
            signature: "approve(address spender, uint256 amount)",
            args: &[
                Arg {
                    name: "spender",
                    ty: "address",
                    value: Value::Address(EVM_ROUTER),
                },
                Arg {
                    name: "amount",
                    ty: "uint256",
                    value: Value::Max,
                },
            ],
            transfers: &[],
        },
    },
    Tx {
        n: 0x7104,
        method: "Mint",
        kind: Kind::Nft,
        from: EVM_OWNER,
        to: EVM_NFT,
        value: Some((10_000_000_000_000_000, ETH, "ETH")),
        fee: 96_300_000_000_000,
        age_secs: 2 * 3600,
        status: TxStatus::Reverted,
        detail: Detail::Call {
            signature: "mint(uint256 quantity)",
            args: &[Arg {
                name: "quantity",
                ty: "uint256",
                value: Value::Text("1"),
            }],
            // A reverted transaction moves nothing; only the fee is spent.
            transfers: &[],
        },
    },
    Tx {
        n: 0x7105,
        method: "Send",
        kind: Kind::Native,
        from: EVM_OWNER,
        to: EVM_FRIEND,
        value: Some((500_000_000_000_000_000, ETH, "ETH")),
        fee: 21_000_000_000_000,
        age_secs: 26 * 3600,
        status: TxStatus::Success,
        detail: Detail::Native,
    },
];

/// Transactions that arrive while the panel is open, oldest first.
const ETHEREUM_LIVE: [Tx; 3] = [
    Tx {
        n: 0x7201,
        method: "Transfer",
        kind: Kind::Token,
        from: EVM_FRIEND,
        to: EVM_TOKEN,
        value: Some((120_000_000, USDC, "USDC")),
        fee: 39_600_000_000_000,
        age_secs: 0,
        status: TxStatus::Success,
        detail: Detail::Call {
            signature: "transfer(address to, uint256 amount)",
            args: &[
                Arg {
                    name: "to",
                    ty: "address",
                    value: Value::Address(EVM_OWNER),
                },
                Arg {
                    name: "amount",
                    ty: "uint256",
                    value: Value::Amount((120_000_000, USDC, "USDC")),
                },
            ],
            transfers: &[Transfer {
                verb: "Transfer",
                amount: (120_000_000, USDC, "USDC"),
                from: EVM_FRIEND,
                to: EVM_OWNER,
            }],
        },
    },
    Tx {
        n: 0x7202,
        method: "Mint",
        kind: Kind::Nft,
        from: EVM_OWNER,
        to: EVM_NFT,
        value: Some((10_000_000_000_000_000, ETH, "ETH")),
        fee: 88_100_000_000_000,
        age_secs: 0,
        status: TxStatus::Success,
        detail: Detail::Call {
            signature: "mint(uint256 quantity)",
            args: &[Arg {
                name: "quantity",
                ty: "uint256",
                value: Value::Text("1"),
            }],
            transfers: &[Transfer {
                verb: "Mint",
                amount: (1, 0, "SAMPLE #1042"),
                from: EVM_NFT,
                to: EVM_OWNER,
            }],
        },
    },
    Tx {
        n: 0x7203,
        method: "Send",
        kind: Kind::Native,
        from: EVM_OWNER,
        to: EVM_FRIEND,
        value: Some((50_000_000_000_000_000, ETH, "ETH")),
        fee: 21_000_000_000_000,
        age_secs: 0,
        status: TxStatus::Pending,
        detail: Detail::Native,
    },
];

const SOLANA_TXS: [Tx; 4] = [
    Tx {
        n: 0x31,
        method: "Transfer",
        kind: Kind::Token,
        from: SOL_OWNER,
        to: SOL_FRIEND,
        value: Some((25_000_000, USDC, "USDC")),
        fee: 15_000,
        age_secs: 35,
        status: TxStatus::Success,
        detail: Detail::Solana {
            instructions: &[
                Instruction {
                    program: "Compute Budget",
                    name: "SetComputeUnitPrice",
                    detail: "10,000 micro-lamports",
                },
                Instruction {
                    program: "Token Program",
                    name: "TransferChecked",
                    detail: "25 USDC, 6 decimals",
                },
                Instruction {
                    program: "Memo Program",
                    name: "Memo",
                    detail: "\"invoice 42\"",
                },
            ],
            transfers: &[Transfer {
                verb: "Transfer",
                amount: (25_000_000, USDC, "USDC"),
                from: SOL_OWNER,
                to: SOL_FRIEND,
            }],
        },
    },
    Tx {
        n: 0x32,
        method: "Swap",
        kind: Kind::Token,
        from: SOL_OWNER,
        to: SOL_POOL,
        value: Some((2_000_000_000, SOL, "SOL")),
        fee: 25_000,
        age_secs: 14 * 60,
        status: TxStatus::Success,
        detail: Detail::Solana {
            instructions: &[
                Instruction {
                    program: "Compute Budget",
                    name: "SetComputeUnitLimit",
                    detail: "200,000 units",
                },
                Instruction {
                    program: "System Program",
                    name: "Transfer",
                    detail: "2 SOL to a wrapped SOL account",
                },
                Instruction {
                    program: "Token Program",
                    name: "SyncNative",
                    detail: "",
                },
                Instruction {
                    program: "Sample Swap Program",
                    name: "Swap",
                    detail: "2 SOL for at least 298 USDC",
                },
            ],
            transfers: &[
                Transfer {
                    verb: "Transfer",
                    amount: (2_000_000_000, SOL, "SOL"),
                    from: SOL_OWNER,
                    to: SOL_POOL,
                },
                Transfer {
                    verb: "Transfer",
                    amount: (301_420_000, USDC, "USDC"),
                    from: SOL_POOL,
                    to: SOL_OWNER,
                },
            ],
        },
    },
    Tx {
        n: 0x33,
        method: "Transfer",
        kind: Kind::Nft,
        from: SOL_SENDER,
        to: SOL_OWNER,
        value: Some((1, 0, "SAMPLE #77")),
        fee: 5_000,
        age_secs: 3 * 3600,
        status: TxStatus::Success,
        detail: Detail::Solana {
            instructions: &[Instruction {
                program: "Token Program",
                name: "TransferChecked",
                detail: "1 SAMPLE #77, 0 decimals",
            }],
            transfers: &[Transfer {
                verb: "Transfer",
                amount: (1, 0, "SAMPLE #77"),
                from: SOL_SENDER,
                to: SOL_OWNER,
            }],
        },
    },
    Tx {
        n: 0x34,
        method: "Send",
        kind: Kind::Native,
        from: SOL_SENDER,
        to: SOL_OWNER,
        value: Some((1_500_000_000, SOL, "SOL")),
        fee: 5_000,
        age_secs: 30 * 3600,
        status: TxStatus::Success,
        detail: Detail::Solana {
            instructions: &[Instruction {
                program: "System Program",
                name: "Transfer",
                detail: "1.5 SOL",
            }],
            transfers: &[],
        },
    },
];

const BITCOIN_TXS: [Tx; 3] = [
    Tx {
        n: 0xb1,
        method: "Receive",
        kind: Kind::Native,
        from: BTC_EXCHANGE,
        to: BTC_OWNER,
        value: Some((25_000_000, BTC, "BTC")),
        fee: 3_200,
        age_secs: 4 * 60,
        status: TxStatus::Pending,
        detail: Detail::Bitcoin {
            inputs: &[Output {
                address: BTC_EXCHANGE,
                sats: 61_003_200,
                change: false,
            }],
            outputs: &[
                Output {
                    address: BTC_OWNER,
                    sats: 25_000_000,
                    change: false,
                },
                Output {
                    address: BTC_EXCHANGE,
                    sats: 36_000_000,
                    change: true,
                },
            ],
        },
    },
    // Two of the owner's coins pay a friend; what's left over comes back as change.
    Tx {
        n: 0xb2,
        method: "Send",
        kind: Kind::Native,
        from: BTC_OWNER,
        to: BTC_FRIEND,
        value: Some((1_000_000, BTC, "BTC")),
        fee: 15_000,
        age_secs: 5 * 3600,
        status: TxStatus::Success,
        detail: Detail::Bitcoin {
            inputs: &[
                Output {
                    address: BTC_OWNER,
                    sats: 800_000,
                    change: false,
                },
                Output {
                    address: BTC_OWNER_OLD,
                    sats: 650_000,
                    change: false,
                },
            ],
            outputs: &[
                Output {
                    address: BTC_FRIEND,
                    sats: 1_000_000,
                    change: false,
                },
                Output {
                    address: BTC_OWNER_CHANGE,
                    sats: 435_000,
                    change: true,
                },
            ],
        },
    },
    Tx {
        n: 0xb3,
        method: "Receive",
        kind: Kind::Native,
        from: BTC_SENDER,
        to: BTC_OWNER,
        value: Some((1_500_000, BTC, "BTC")),
        fee: 2_000,
        age_secs: 50 * 3600,
        status: TxStatus::Success,
        detail: Detail::Bitcoin {
            inputs: &[Output {
                address: BTC_SENDER,
                sats: 2_000_000,
                change: false,
            }],
            outputs: &[
                Output {
                    address: BTC_OWNER,
                    sats: 1_500_000,
                    change: false,
                },
                Output {
                    address: BTC_SENDER_CHANGE,
                    sats: 498_000,
                    change: true,
                },
            ],
        },
    },
];

/// The searched account on each chain and how many transactions the sample says it has.
fn sample_account(chain: Chain) -> (&'static str, usize) {
    match chain {
        // Solana and Bitcoin show their whole sample, so they have one page.
        Chain::Solana => (SOL_OWNER, SOLANA_TXS.len()),
        Chain::Bitcoin => (BTC_OWNER, BITCOIN_TXS.len()),
        _ => (EVM_OWNER, 1_284),
    }
}

fn sample_txs(chain: Chain) -> &'static [Tx] {
    match chain {
        Chain::Solana => &SOLANA_TXS,
        Chain::Bitcoin => &BITCOIN_TXS,
        _ => &ETHEREUM_TXS,
    }
}

/// A fake hash in the chain's own format, patterned from `n` so it is obviously not real.
fn fake_hash(chain: Chain, n: u32) -> String {
    match chain.family() {
        // A 64-byte base58 signature, 88 characters.
        Some(ChainFamily::Solana) => {
            const ALPHABET: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
            let mut counter = [b'1'; 4];
            let mut rest = n as usize;
            for slot in counter.iter_mut().rev() {
                *slot = ALPHABET[rest % 58];
                rest /= 58;
            }
            format!("5amp1eSignature{}{}", "x".repeat(69), String::from_utf8_lossy(&counter))
        }
        // Bitcoin txids are shown without `0x`.
        Some(ChainFamily::Bitcoin) => format!("{n:064x}"),
        _ => format!("0x{n:064x}"),
    }
}

fn format_age(secs: u32) -> String {
    match secs {
        0..=4 => "Just now".into(),
        5..=59 => format!("{secs} sec ago"),
        60..=3_599 => format!("{} min ago", secs / 60),
        3_600..=86_399 => format!("{} hr ago", secs / 3600),
        86_400..=172_799 => "1 day ago".into(),
        _ => format!("{} days ago", secs / 86_400),
    }
}

fn amount((units, decimals, symbol): Amount) -> String {
    format!("{} {symbol}", format_amount(units, decimals, 6))
}

/// What the search box was read as.
#[derive(Clone, PartialEq)]
enum Query {
    Address(AddressKind),
    Name,
    Block(u64),
    Transaction,
}

impl Query {
    fn detect(text: &str) -> Option<Query> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        if let Some(kind) = detect_address(text) {
            return Some(Query::Address(kind));
        }
        let hex = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
        if text.strip_prefix("0x").is_some_and(hex) || hex(text) {
            return Some(Query::Transaction);
        }
        // A Solana signature: base58, about 88 characters.
        if (80..=90).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_alphanumeric() && !b"0OIl".contains(&b)) {
            return Some(Query::Transaction);
        }
        if text.bytes().all(|b| b.is_ascii_digit()) {
            return text.parse().ok().map(Query::Block);
        }
        // An ENS-style name: labels separated by dots, ending in a top-level name.
        let labels: Vec<&str> = text.split('.').collect();
        if labels.len() >= 2
            && labels
                .iter()
                .all(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        {
            return Some(Query::Name);
        }
        None
    }

    fn label(&self) -> String {
        match self {
            Query::Address(kind) => match kind.family() {
                ChainFamily::Evm => "EVM address".into(),
                ChainFamily::Solana => "Solana address".into(),
                ChainFamily::Bitcoin => "Bitcoin address".into(),
            },
            Query::Name => "Name".into(),
            Query::Block(n) => format!("Block {}", group_thousands(&n.to_string())),
            Query::Transaction => "Transaction".into(),
        }
    }
}

#[derive(Clone, PartialEq)]
enum Outcome {
    Results,
    /// One transaction found by its hash.
    Single(String),
    Empty(&'static str, &'static str),
}

pub struct TxScannerPattern {
    chain: usize,
    tab: usize,
    /// 1-based.
    page: usize,
    loading: bool,
    outcome: Outcome,
    /// What the last search was read as, shown in the header.
    searched: Option<Query>,
    /// The text of the last search.
    searched_text: String,
    /// The hash of the open row.
    expanded: Option<String>,
    /// Live transactions that have arrived, and how many of them are merged into the list.
    arrived: usize,
    merged: usize,
    search: Option<Entity<TextInput>>,
    _search_events: Option<Subscription>,
    load_task: Option<Task<()>>,
    live_task: Option<Task<()>>,
}

impl Default for TxScannerPattern {
    fn default() -> Self {
        Self {
            chain: 0,
            tab: 0,
            page: 1,
            loading: false,
            outcome: Outcome::Results,
            searched: Some(Query::Address(AddressKind::Evm)),
            searched_text: EVM_OWNER.to_string(),
            expanded: Some(fake_hash(Chain::Ethereum, ETHEREUM_TXS[0].n)),
            arrived: 0,
            merged: 0,
            search: None,
            _search_events: None,
            load_task: None,
            live_task: None,
        }
    }
}

impl TxScannerPattern {
    fn chain(&self) -> Chain {
        CHAINS[self.chain]
    }

    /// Shows skeleton rows for a moment, then `outcome`. A real app fetches here.
    fn load(&mut self, outcome: Outcome, cx: &mut Context<Self>) {
        self.loading = true;
        // Replacing the task drops, and so cancels, a load still in flight.
        self.load_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LOADING).await;
            this.update(cx, |this, cx| {
                this.loading = false;
                this.outcome = outcome;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn search(&mut self, text: &str, cx: &mut Context<Self>) {
        let text = text.trim();
        let Some(query) = Query::detect(text) else {
            return;
        };
        self.page = 1;
        self.tab = 0;
        self.expanded = None;
        let outcome = match &query {
            Query::Address(kind) => {
                self.chain = match kind.family() {
                    ChainFamily::Evm => 0,
                    ChainFamily::Solana => 1,
                    ChainFamily::Bitcoin => 2,
                };
                let (owner, _) = sample_account(self.chain());
                if text.eq_ignore_ascii_case(owner) {
                    Outcome::Results
                } else {
                    Outcome::Empty(
                        "No transactions for this address",
                        "It hasn't sent or received anything on this network yet.",
                    )
                }
            }
            Query::Name if text.eq_ignore_ascii_case(EVM_OWNER_NAME) => {
                self.chain = 0;
                Outcome::Results
            }
            Query::Name => Outcome::Empty("No address for this name", "Check the spelling, or paste the address."),
            // The sample has no blocks of its own, so a block shows the sample account's
            // transactions in it.
            Query::Block(_) => Outcome::Results,
            Query::Transaction => {
                let found = CHAINS.iter().enumerate().find_map(|(ix, &chain)| {
                    let live = if chain == Chain::Ethereum {
                        &ETHEREUM_LIVE[..]
                    } else {
                        &[]
                    };
                    sample_txs(chain)
                        .iter()
                        .chain(live)
                        .map(|tx| fake_hash(chain, tx.n))
                        .find(|hash| hash.eq_ignore_ascii_case(text))
                        .map(|hash| (ix, hash))
                });
                match found {
                    Some((chain, hash)) => {
                        self.chain = chain;
                        self.expanded = Some(hash.clone());
                        Outcome::Single(hash)
                    }
                    None => Outcome::Empty(
                        "No transaction with this hash",
                        "It may not be broadcast yet, or it is on another network.",
                    ),
                }
            }
        };
        self.searched = Some(query);
        self.searched_text = text.to_string();
        self.load(outcome, cx);
    }

    fn select_chain(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if ix == self.chain {
            return;
        }
        self.chain = ix;
        let (owner, _) = sample_account(self.chain());
        if let Some(search) = self.search.clone() {
            // Setting the text emits a change, not a submit, so search explicitly.
            search.update(cx, |input, cx| input.set_text(owner, window, cx));
        }
        self.search(owner, cx);
    }

    fn merge_live(&mut self, cx: &mut Context<Self>) {
        self.merged = self.arrived;
        self.page = 1;
        cx.notify();
    }

    /// Queues the sample's live transactions one by one, then stops.
    fn start_live(&mut self, cx: &mut Context<Self>) {
        self.live_task = Some(cx.spawn(async move |this, cx| {
            for _ in 0..ETHEREUM_LIVE.len() {
                cx.background_executor().timer(LIVE_EVERY).await;
                let alive = this
                    .update(cx, |this, cx| {
                        this.arrived += 1;
                        cx.notify();
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        }));
    }

    /// The rows on the current page, with their hashes and whether they just arrived, and the
    /// account's total count.
    fn rows(&self) -> (Vec<(&'static Tx, String, bool)>, usize) {
        let chain = self.chain();
        let (_, base_total) = sample_account(chain);
        let live: Vec<&'static Tx> = if chain == Chain::Ethereum {
            ETHEREUM_LIVE[..self.merged].iter().rev().collect()
        } else {
            Vec::new()
        };
        let total = base_total + live.len();
        let kind_matches = |tx: &&Tx| match self.tab {
            1 => tx.kind == Kind::Token,
            2 => tx.kind == Kind::Nft,
            _ => true,
        };

        if let Outcome::Single(hash) = &self.outcome {
            let rows = live
                .iter()
                .chain(sample_txs(chain).iter().collect::<Vec<_>>().iter())
                .map(|tx| (*tx, fake_hash(chain, tx.n), false))
                .filter(|(_, h, _)| h == hash)
                .take(1)
                .collect();
            return (rows, 1);
        }
        // Later pages reuse the sample shifted back in time with new hashes, since the demo
        // only has a page's worth of data.
        let rows = if self.page == 1 {
            live.into_iter()
                .map(|tx| (tx, fake_hash(chain, tx.n), true))
                .chain(sample_txs(chain).iter().map(|tx| (tx, fake_hash(chain, tx.n), false)))
                .filter(|(tx, _, _)| kind_matches(tx))
                .take(PAGE_SIZE)
                .collect()
        } else {
            sample_txs(chain)
                .iter()
                .filter(kind_matches)
                .map(|tx| (tx, fake_hash(chain, tx.n + (self.page as u32 - 1) * 0x1000), false))
                .collect()
        };
        (rows, total)
    }
}

impl Render for TxScannerPattern {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.search.is_none() {
            let search = cx.new(|cx| {
                TextInput::new(cx)
                    .placeholder("Address, name, block or transaction hash")
                    .default_value(EVM_OWNER)
                    .bare()
            });
            self._search_events = Some(cx.subscribe_in(&search, window, |this, _, event, _, cx| match event {
                InputEvent::Submit(text) => this.search(text, cx),
                // The chip follows the text as it is typed.
                InputEvent::Change(_) => cx.notify(),
            }));
            self.search = Some(search);
        }
        if self.live_task.is_none() {
            self.start_live(cx);
        }
        let Some(search) = self.search.clone() else {
            return div();
        };

        let theme = cx.theme().clone();
        let chain = self.chain();
        let typed = Query::detect(&search.read(cx).text());

        let chains = CHAINS.iter().fold(
            ToggleGroup::new("scanner-chain", ToggleGroupMode::Single)
                .size(ToggleSize::Sm)
                .spacing(px(4.0))
                .selected([self.chain])
                .on_change(cx.listener(|this, selected: &Vec<usize>, window, cx| {
                    if let Some(&ix) = selected.first() {
                        this.select_chain(ix, window, cx);
                    }
                })),
            |group, &chain| {
                group.item(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .child(ChainIcon::new(chain).size(px(16.0)))
                        .child(chain.name()),
                )
            },
        );

        let chip = typed
            .as_ref()
            .map(|query| Badge::new(query.label()).variant(BadgeVariant::Secondary));
        let search_box = InputGroup::new(search.clone())
            .leading(icon(SEARCH).size(px(16.0)).text_color(theme.muted_foreground))
            .trailing(
                div().flex().items_center().gap_2().children(chip).child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(if typed.is_some() {
                            "Enter to search"
                        } else {
                            "Not an address, name, block or hash"
                        }),
                ),
            );

        let tabs = TABS.iter().fold(
            Tabs::new("scanner-tabs", self.tab).on_select(cx.listener(|this, ix: &usize, _, cx| {
                this.tab = *ix;
                this.expanded = None;
                cx.notify();
            })),
            |tabs, label| tabs.tab(*label),
        );

        let (owner, _) = sample_account(chain);
        let context = match (&self.searched, &self.outcome) {
            (_, Outcome::Single(_)) => "1 transaction".to_string(),
            (Some(Query::Name), Outcome::Empty(..)) => self.searched_text.clone(),
            (_, Outcome::Empty(..)) => truncate(&self.searched_text, 6, 6),
            (Some(Query::Name), _) => format!("{} \u{2192} {}", self.searched_text, truncate(owner, 6, 6)),
            (Some(Query::Block(n)), _) => format!(
                "Sample account's transactions in block {}",
                group_thousands(&n.to_string())
            ),
            _ => format!("Account {}", truncate(owner, 6, 6)),
        };
        let live_note = (chain == Chain::Ethereum
            && self.merged < ETHEREUM_LIVE.len()
            && !self.loading
            && self.outcome == Outcome::Results)
            .then(|| {
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(div().size(px(6.0)).rounded_full().bg(theme.foreground))
                    .child("Live")
            });
        let waiting = self.arrived - self.merged;
        let pill = (waiting > 0
            && chain == Chain::Ethereum
            && self.page == 1
            && !self.loading
            && self.outcome == Outcome::Results)
            .then(|| {
                // In the toolbar, not over the table, so it never covers a row.
                div().child(
                    div()
                        .id("new-transactions")
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px_3()
                        .py_1()
                        .rounded_full()
                        .bg(theme.primary)
                        .text_color(theme.primary_foreground)
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.merge_live(cx)))
                        .child(icon(ARROW_UP).size(px(12.0)).text_color(theme.primary_foreground))
                        .child(if waiting == 1 {
                            "1 new transaction".to_string()
                        } else {
                            format!("{waiting} new transactions")
                        }),
                )
            });

        let toolbar = div().flex().items_center().justify_between().child(tabs).child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .children(pill)
                .children(live_note)
                .child(div().text_xs().text_color(theme.muted_foreground).child(context)),
        );

        // The table.
        let header_cell = |label: &'static str, width: Option<f32>, end: bool| {
            div()
                .px_2()
                .flex()
                .items_center()
                .map(|this| match width {
                    Some(w) => this.flex_none().w(px(w)),
                    None => this.flex_1().min_w_0(),
                })
                .when(end, |this| this.justify_end())
                .child(label)
        };
        let header = div()
            .flex()
            .h(px(40.0))
            .border_b_1()
            .border_color(theme.border)
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .child(header_cell("Hash", Some(HASH_W), false))
            .child(header_cell("Method", Some(METHOD_W), false))
            .child(header_cell("From → To", None, false))
            .child(header_cell("Value", Some(VALUE_W), true))
            .child(header_cell("Fee", Some(FEE_W), true))
            .child(header_cell("Age", Some(AGE_W), false))
            .child(header_cell("Status", Some(STATUS_W), false));

        let (rows, total) = self.rows();
        let shown = rows.len();
        let body: gpui::AnyElement = if self.loading {
            div()
                .flex()
                .flex_col()
                .children((0..PAGE_SIZE).map(|ix| skeleton_row(ix, &theme)))
                .into_any_element()
        } else if let Outcome::Empty(title, description) = self.outcome {
            div()
                .py_10()
                .child(
                    Empty::new(title)
                        .description(description)
                        .media(icon(SEARCH).size(px(20.0))),
                )
                .into_any_element()
        } else if rows.is_empty() {
            div()
                .py_10()
                .child(
                    Empty::new(match self.tab {
                        2 => "No NFT transfers",
                        _ => "No token transfers",
                    })
                    .description(match chain.family() {
                        Some(ChainFamily::Bitcoin) => "Bitcoin moves only BTC.",
                        _ => "Nothing of this kind on this page.",
                    }),
                )
                .into_any_element()
        } else {
            let mut list = div().flex().flex_col();
            for (ix, (tx, hash, fresh)) in rows.into_iter().enumerate() {
                let open = self.expanded.as_deref() == Some(hash.as_str());
                let row = tx_row(ix, chain, tx, &hash, open, &theme, cx);
                list = list.child(if fresh {
                    div()
                        .relative()
                        .child(row)
                        .with_animation(
                            SharedString::from(format!("arrive-{hash}")),
                            Animation::new(SLIDE_IN).with_easing(ease_out_quint()),
                            |this, t| this.opacity(t).top(px(-SLIDE_IN_RISE * (1.0 - t))),
                        )
                        .into_any_element()
                } else {
                    row.into_any_element()
                });
            }
            list.into_any_element()
        };

        let total_pages = total.div_ceil(PAGE_SIZE);
        let first = (self.page - 1) * PAGE_SIZE + 1;
        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .pt_3()
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(match (&self.outcome, self.loading) {
                        (_, true) => "Loading\u{2026}".to_string(),
                        // The total counts every kind, so a filtered page only says what it holds.
                        (Outcome::Results, false) if self.tab != 0 => format!(
                            "{shown} {} {} on this page",
                            if self.tab == 1 { "token" } else { "NFT" },
                            if shown == 1 { "transaction" } else { "transactions" }
                        ),
                        (Outcome::Results, false) if shown > 0 => format!(
                            "Showing {}\u{2013}{} of {}",
                            group_thousands(&first.to_string()),
                            group_thousands(&(first + shown - 1).to_string()),
                            group_thousands(&total.to_string())
                        ),
                        (Outcome::Single(_), false) => "Showing 1 of 1".to_string(),
                        _ => "No results".to_string(),
                    }),
            )
            .when(matches!(self.outcome, Outcome::Results), |this| {
                this.child(
                    Pagination::new("scanner-pages", self.page, total_pages)
                        .page_numbers(false)
                        .on_change(cx.listener(move |this, page: &usize, _, cx| {
                            let page = (*page).clamp(1, total_pages);
                            if page != this.page {
                                this.page = page;
                                this.expanded = None;
                                this.load(Outcome::Results, cx);
                            }
                        })),
                )
            });

        div()
            .w(px(940.0))
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .rounded(theme.radius * 1.5)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child("Explorer"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(format!("Sample data on {}. Try {EVM_OWNER_NAME}.", chain.name())),
                            ),
                    )
                    .child(chains),
            )
            .child(search_box)
            .child(toolbar)
            .child(div().flex().flex_col().child(header).child(body).child(footer))
    }
}

fn cell(width: Option<f32>, end: bool) -> gpui::Div {
    div()
        .px_2()
        .flex()
        .items_center()
        .min_w_0()
        .map(|this| match width {
            Some(w) => this.flex_none().w(px(w)),
            None => this.flex_1(),
        })
        .when(end, |this| this.justify_end())
}

fn skeleton_row(ix: usize, theme: &crate::theme::Theme) -> impl IntoElement {
    let bar = |name: &str, w: f32| {
        Skeleton::new(SharedString::from(format!("skeleton-{name}-{ix}")))
            .h(px(14.0))
            .w(px(w))
    };
    div()
        .flex()
        .h(px(ROW_HEIGHT))
        .border_b_1()
        .border_color(theme.border)
        .child(cell(Some(HASH_W), false).child(bar("hash", 112.0)))
        .child(cell(Some(METHOD_W), false).child(bar("method", 64.0)))
        .child(cell(None, false).child(bar("parties", 180.0)))
        .child(cell(Some(VALUE_W), true).child(bar("value", 84.0)))
        .child(cell(Some(FEE_W), true).child(bar("fee", 72.0)))
        .child(cell(Some(AGE_W), false).child(bar("age", 56.0)))
        .child(cell(Some(STATUS_W), false).child(bar("status", 76.0)))
}

/// An address that shows itself in full in a hover card.
fn party(id: String, address: &'static str, theme: &crate::theme::Theme) -> impl IntoElement {
    let role = match address {
        EVM_ROUTER => "Contract: sample swap router",
        EVM_TOKEN => "Contract: sample USDC token",
        EVM_NFT => "Contract: sample NFT collection",
        SOL_POOL => "Program account: sample pool",
        EVM_OWNER | SOL_OWNER | BTC_OWNER | BTC_OWNER_CHANGE | BTC_OWNER_OLD => "The searched account",
        _ => "Account",
    };
    HoverCard::new(SharedString::from(format!("{id}-card")))
        .width(px(400.0))
        .trigger(
            Address::new(SharedString::from(id), address)
                .size(AddressSize::Sm)
                .identicon(false)
                .copyable(false)
                .tooltip(false),
        )
        .child(
            div().flex().gap_3().child(identicon(address, px(32.0))).child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .min_w_0()
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(role))
                    .child(
                        div()
                            .font_family(MONO)
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(address),
                    ),
            ),
        )
}

fn tx_row(
    ix: usize,
    chain: Chain,
    tx: &'static Tx,
    hash: &str,
    open: bool,
    theme: &crate::theme::Theme,
    cx: &mut Context<TxScannerPattern>,
) -> impl IntoElement {
    let native = chain.native();
    let row_hover = theme.muted.opacity(0.5);
    let key = format!("{ix}-{hash}");
    let cells = div()
        .flex()
        .h(px(ROW_HEIGHT))
        .text_sm()
        .when(open, |this| this.bg(theme.muted.opacity(0.5)))
        .hover(move |style| style.bg(row_hover))
        .child(
            cell(Some(HASH_W), false)
                .gap_1()
                .child(
                    icon(if open { CHEVRON_DOWN } else { CHEVRON_RIGHT })
                        .size(px(14.0))
                        .text_color(theme.muted_foreground),
                )
                // The hash's copy and explorer buttons shouldn't also open the row.
                .child(
                    div()
                        .id(SharedString::from(format!("hash-wrap-{key}")))
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            TxHash::new(SharedString::from(format!("hash-{key}")), hash.to_string())
                                .chain(chain)
                                .truncate(4, 4),
                        ),
                ),
        )
        .child(cell(Some(METHOD_W), false).child(Badge::new(tx.method).variant(BadgeVariant::Outline)))
        .child(
            cell(None, false)
                .gap_1p5()
                .child(party(format!("from-{key}"), tx.from, theme))
                .child(icon(ARROW_RIGHT).size(px(12.0)).text_color(theme.muted_foreground))
                .child(party(format!("to-{key}"), tx.to, theme)),
        )
        .child(cell(Some(VALUE_W), true).child(div().truncate().child(tx.value.map_or("\u{2014}".to_string(), amount))))
        .child(
            cell(Some(FEE_W), true).child(div().truncate().text_color(theme.muted_foreground).child(format!(
                "{} {}",
                format_amount(tx.fee, native.decimals, 6),
                native.symbol
            ))),
        )
        .child(cell(Some(AGE_W), false).child(div().text_color(theme.muted_foreground).child(format_age(tx.age_secs))))
        .child(cell(Some(STATUS_W), false).child(TxStatusBadge::new(tx.status)));

    let hash_owned = hash.to_string();
    Collapsible::new(SharedString::from(format!("row-{key}")), open)
        .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
            this.expanded = open.then(|| hash_owned.clone());
            cx.notify();
        }))
        .trigger(cells)
        .content(details(&key, chain, tx, hash, theme))
        .child(div().border_b_1().border_color(theme.border))
}

/// The decoded transaction under an open row.
fn details(key: &str, chain: Chain, tx: &'static Tx, hash: &str, theme: &crate::theme::Theme) -> impl IntoElement {
    let section = |title: &'static str| {
        div()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.muted_foreground)
            .child(title)
    };
    let mono = |text: String| div().font_family(MONO).text_xs().child(text);
    let short = |address: &str| truncate(address, 4, 4);
    let transfers_list = |transfers: &'static [Transfer]| {
        div().flex().flex_col().gap_1p5().children(transfers.iter().map(|t| {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .text_sm()
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(format!("{} {}", t.verb, amount(t.amount))),
                )
                .child(div().text_color(theme.muted_foreground).child("from"))
                .child(mono(short(t.from)))
                .child(div().text_color(theme.muted_foreground).child("to"))
                .child(mono(short(t.to)))
        }))
    };

    let mut body = div().flex().flex_col().gap_3();
    match &tx.detail {
        Detail::Native => {
            body = body.child(div().text_sm().text_color(theme.muted_foreground).child(format!(
                "A plain {} transfer, with no input data to decode.",
                chain.native().symbol
            )));
        }
        Detail::Call {
            signature,
            args,
            transfers,
        } => {
            let params = div().flex().flex_col().children(args.iter().map(|arg| {
                let value: gpui::AnyElement = match arg.value {
                    Value::Address(a) => mono(a.to_string()).into_any_element(),
                    Value::Amount(a) => div()
                        .flex()
                        .gap_2()
                        .child(mono(a.0.to_string()))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(format!("= {}", amount(a))),
                        )
                        .into_any_element(),
                    Value::Max => div()
                        .flex()
                        .gap_2()
                        .child(mono("2^256 \u{2212} 1".into()))
                        .child(Badge::new("Unlimited").variant(BadgeVariant::Destructive))
                        .into_any_element(),
                    Value::Text(t) => mono(t.to_string()).into_any_element(),
                };
                div()
                    .flex()
                    .items_center()
                    .min_h(px(24.0))
                    .child(div().w(px(120.0)).flex_none().child(mono(arg.name.to_string())))
                    .child(
                        div()
                            .w(px(90.0))
                            .flex_none()
                            .text_xs()
                            .font_family(MONO)
                            .text_color(theme.muted_foreground)
                            .child(arg.ty),
                    )
                    .child(value)
            }));
            body = body
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(section("Input"))
                        .child(mono(signature.to_string()).text_color(theme.foreground))
                        .child(params),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(section("Token transfers"))
                        .child(if transfers.is_empty() {
                            div()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(if tx.status == TxStatus::Reverted {
                                    "None. The transaction reverted, so only the fee was spent."
                                } else {
                                    "None. An approval moves no tokens."
                                })
                                .into_any_element()
                        } else {
                            transfers_list(transfers).into_any_element()
                        }),
                );
        }
        Detail::Solana {
            instructions,
            transfers,
        } => {
            body = body
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(section("Instructions"))
                        .children(instructions.iter().enumerate().map(|(n, ix)| {
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_sm()
                                .child(
                                    div()
                                        .w(px(16.0))
                                        .text_color(theme.muted_foreground)
                                        .child(format!("{}", n + 1)),
                                )
                                .child(Badge::new(ix.program).variant(BadgeVariant::Secondary))
                                .child(mono(ix.name.to_string()))
                                .child(div().text_color(theme.muted_foreground).child(ix.detail))
                        })),
                )
                .when(!transfers.is_empty(), |this| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(section("Token transfers"))
                            .child(transfers_list(transfers)),
                    )
                });
        }
        Detail::Bitcoin { inputs, outputs } => {
            let side = |title: &'static str, items: &'static [Output]| {
                let sum: u128 = items.iter().map(|o| o.sats).sum();
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(section(title))
                    .children(items.iter().map(|o| {
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_2()
                            .h(px(36.0))
                            .rounded(theme.radius)
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.card)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(mono(truncate(o.address, 6, 6)))
                                    .when(o.change, |this| {
                                        this.child(Badge::new("Change").variant(BadgeVariant::Secondary))
                                    }),
                            )
                            .child(div().text_sm().child(amount((o.sats, BTC, "BTC"))))
                    }))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(format!("Total {}", amount((sum, BTC, "BTC")))),
                    )
            };
            body = body
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(side("Inputs", inputs))
                        .child(
                            div()
                                .pt_6()
                                .child(icon(ARROW_RIGHT).size(px(16.0)).text_color(theme.muted_foreground)),
                        )
                        .child(side("Outputs", outputs)),
                )
                .child(div().text_xs().text_color(theme.muted_foreground).child(format!(
                    "The fee is what the inputs hold beyond the outputs: {}.",
                    amount((tx.fee, BTC, "BTC"))
                )));
        }
    }

    div()
        .flex()
        .flex_col()
        .gap_3()
        .px_4()
        .py_3()
        .bg(theme.muted.opacity(0.5))
        .border_t_1()
        .border_color(theme.border)
        .child(body)
        .child(
            div().flex().items_center().gap_2().child(section("Hash")).child(
                TxHash::new(SharedString::from(format!("full-hash-{key}")), hash.to_string())
                    .chain(chain)
                    .full(),
            ),
        )
}
