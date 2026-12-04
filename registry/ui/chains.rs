//! The chains the crypto components share: names, families, CAIP-2 ids, native coins and
//! explorer links, plus address detection and display truncation for EVM, Solana and Bitcoin.
//! Plain Rust with no GPUI. EVM checksums and token amounts live in [`super::onchain`].
//!
//! ```ignore
//! use crate::ui::chains::{detect_address, truncate, Chain};
//!
//! truncate("0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045", 4, 4); // "0xd8dA…6045"
//! Chain::Base.tx_url("0x…"); // "https://basescan.org/tx/0x…"
//! ```
// Not every app uses every helper.
#![allow(dead_code)]

use std::fmt;

/// How a chain's accounts and transactions are shaped, which decides how addresses are
/// validated and displayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChainFamily {
    /// 20-byte hex accounts: Ethereum and its L2s and sidechains.
    Evm,
    Solana,
    /// UTXO chains with base58 and bech32 addresses.
    Bitcoin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Chain {
    Bitcoin,
    Ethereum,
    Solana,
    Base,
    Arbitrum,
    Optimism,
    Polygon,
    BnbChain,
    Avalanche,
    ZkSync,
    Linea,
    Scroll,
    Unichain,
    Celo,
    Gnosis,
    Tron,
    Ton,
    Sui,
}

/// A chain's native coin, the one fees are paid in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCoin {
    pub symbol: &'static str,
    pub name: &'static str,
    pub decimals: u8,
}

const ETH: NativeCoin = NativeCoin {
    symbol: "ETH",
    name: "Ether",
    decimals: 18,
};

impl Chain {
    pub const ALL: [Chain; 18] = [
        Chain::Bitcoin,
        Chain::Ethereum,
        Chain::Solana,
        Chain::Base,
        Chain::Arbitrum,
        Chain::Optimism,
        Chain::Polygon,
        Chain::BnbChain,
        Chain::Avalanche,
        Chain::ZkSync,
        Chain::Linea,
        Chain::Scroll,
        Chain::Unichain,
        Chain::Celo,
        Chain::Gnosis,
        Chain::Tron,
        Chain::Ton,
        Chain::Sui,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Chain::Bitcoin => "Bitcoin",
            Chain::Ethereum => "Ethereum",
            Chain::Solana => "Solana",
            Chain::Base => "Base",
            Chain::Arbitrum => "Arbitrum",
            Chain::Optimism => "Optimism",
            Chain::Polygon => "Polygon",
            Chain::BnbChain => "BNB Chain",
            Chain::Avalanche => "Avalanche",
            Chain::ZkSync => "ZKsync",
            Chain::Linea => "Linea",
            Chain::Scroll => "Scroll",
            Chain::Unichain => "Unichain",
            Chain::Celo => "Celo",
            Chain::Gnosis => "Gnosis",
            Chain::Tron => "Tron",
            Chain::Ton => "TON",
            Chain::Sui => "Sui",
        }
    }

    /// `None` for Tron, TON and Sui: each has its own address format that none of the three
    /// families describes.
    pub fn family(self) -> Option<ChainFamily> {
        match self {
            Chain::Bitcoin => Some(ChainFamily::Bitcoin),
            Chain::Solana => Some(ChainFamily::Solana),
            Chain::Tron | Chain::Ton | Chain::Sui => None,
            _ => Some(ChainFamily::Evm),
        }
    }

    /// The EIP-155 chain id of an EVM chain (Avalanche's is the C-Chain).
    pub fn evm_chain_id(self) -> Option<u64> {
        Some(match self {
            Chain::Ethereum => 1,
            Chain::Optimism => 10,
            Chain::BnbChain => 56,
            Chain::Gnosis => 100,
            Chain::Unichain => 130,
            Chain::Polygon => 137,
            Chain::ZkSync => 324,
            Chain::Base => 8453,
            Chain::Arbitrum => 42161,
            Chain::Celo => 42220,
            Chain::Avalanche => 43114,
            Chain::Linea => 59144,
            Chain::Scroll => 534352,
            _ => return None,
        })
    }

    /// The chain's CAIP-2 id, as wallets and WalletConnect name it. Bitcoin and Solana use the
    /// genesis-hash ids from the ChainAgnostic namespaces; TON has no CAIP-2 namespace, so `None`.
    pub fn caip2(self) -> Option<String> {
        if let Some(id) = self.evm_chain_id() {
            return Some(format!("eip155:{id}"));
        }
        let id = match self {
            Chain::Bitcoin => "bip122:000000000019d6689c085ae165831e93",
            Chain::Solana => "solana:5eykt4UsFv8P8NJdTREpY1vzqKqZKvdp",
            Chain::Tron => "tron:728126428",
            Chain::Sui => "sui:mainnet",
            _ => return None,
        };
        Some(id.to_string())
    }

    pub fn native(self) -> NativeCoin {
        match self {
            Chain::Bitcoin => NativeCoin {
                symbol: "BTC",
                name: "Bitcoin",
                decimals: 8,
            },
            Chain::Solana => NativeCoin {
                symbol: "SOL",
                name: "Solana",
                decimals: 9,
            },
            Chain::Polygon => NativeCoin {
                symbol: "POL",
                name: "POL",
                decimals: 18,
            },
            Chain::BnbChain => NativeCoin {
                symbol: "BNB",
                name: "BNB",
                decimals: 18,
            },
            Chain::Avalanche => NativeCoin {
                symbol: "AVAX",
                name: "Avalanche",
                decimals: 18,
            },
            Chain::Celo => NativeCoin {
                symbol: "CELO",
                name: "Celo",
                decimals: 18,
            },
            Chain::Gnosis => NativeCoin {
                symbol: "XDAI",
                name: "xDAI",
                decimals: 18,
            },
            Chain::Tron => NativeCoin {
                symbol: "TRX",
                name: "TRON",
                decimals: 6,
            },
            Chain::Ton => NativeCoin {
                symbol: "TON",
                name: "Toncoin",
                decimals: 9,
            },
            Chain::Sui => NativeCoin {
                symbol: "SUI",
                name: "Sui",
                decimals: 9,
            },
            _ => ETH,
        }
    }

    /// The block explorer's home page.
    pub fn explorer(self) -> &'static str {
        match self {
            Chain::Bitcoin => "https://mempool.space",
            Chain::Ethereum => "https://etherscan.io",
            Chain::Solana => "https://solscan.io",
            Chain::Base => "https://basescan.org",
            Chain::Arbitrum => "https://arbiscan.io",
            Chain::Optimism => "https://optimistic.etherscan.io",
            Chain::Polygon => "https://polygonscan.com",
            Chain::BnbChain => "https://bscscan.com",
            Chain::Avalanche => "https://snowtrace.io",
            Chain::ZkSync => "https://explorer.zksync.io",
            Chain::Linea => "https://lineascan.build",
            Chain::Scroll => "https://scrollscan.com",
            Chain::Unichain => "https://uniscan.xyz",
            Chain::Celo => "https://celoscan.io",
            Chain::Gnosis => "https://gnosisscan.io",
            Chain::Tron => "https://tronscan.org",
            Chain::Ton => "https://tonviewer.com",
            Chain::Sui => "https://suiscan.xyz",
        }
    }

    /// A transaction's page on the chain's explorer. Explorers disagree on paths, so each chain
    /// spells its own.
    pub fn tx_url(self, hash: &str) -> String {
        let base = self.explorer();
        match self {
            Chain::Tron => format!("{base}/#/transaction/{hash}"),
            Chain::Ton => format!("{base}/transaction/{hash}"),
            Chain::Sui => format!("{base}/mainnet/tx/{hash}"),
            _ => format!("{base}/tx/{hash}"),
        }
    }

    /// An account's page on the chain's explorer.
    pub fn address_url(self, address: &str) -> String {
        let base = self.explorer();
        match self {
            Chain::Solana => format!("{base}/account/{address}"),
            Chain::Tron => format!("{base}/#/address/{address}"),
            Chain::Ton => format!("{base}/{address}"),
            Chain::Sui => format!("{base}/mainnet/account/{address}"),
            _ => format!("{base}/address/{address}"),
        }
    }
}

impl fmt::Display for Chain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

// Addresses

/// What an address looks like. Detection reads the shape only (alphabet, length, prefix,
/// decoded size): it does not verify base58 or bech32 checksums, so a typo can still pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressKind {
    /// `0x` and 40 hex digits.
    Evm,
    /// Base58 that decodes to a 32-byte public key.
    Solana,
    /// Base58 P2PKH (`1…`) or P2SH (`3…`) that decodes to 25 bytes.
    BitcoinLegacy,
    /// Bech32 SegWit v0 (`bc1q…`).
    BitcoinSegwit,
    /// Bech32m Taproot (`bc1p…`).
    BitcoinTaproot,
}

impl AddressKind {
    pub fn family(self) -> ChainFamily {
        match self {
            AddressKind::Evm => ChainFamily::Evm,
            AddressKind::Solana => ChainFamily::Solana,
            _ => ChainFamily::Bitcoin,
        }
    }
}

const BECH32_CHARSET: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
const BASE58_ALPHABET: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

pub fn detect_address(address: &str) -> Option<AddressKind> {
    let address = address.trim();
    if let Some(hex) = address.strip_prefix("0x").or_else(|| address.strip_prefix("0X")) {
        return (hex.len() == 40 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then_some(AddressKind::Evm);
    }
    // Bech32 is case-insensitive but never mixed case.
    let lower = address.to_ascii_lowercase();
    if lower.starts_with("bc1") {
        let mixed = address != lower && address != address.to_ascii_uppercase();
        let data = &lower[3..];
        if mixed || !data.chars().all(|c| BECH32_CHARSET.contains(c)) {
            return None;
        }
        // P2WPKH is 42 characters, P2WSH and P2TR 62.
        return match (data.as_bytes().first(), address.len()) {
            (Some(b'q'), 42 | 62) => Some(AddressKind::BitcoinSegwit),
            (Some(b'p'), 62) => Some(AddressKind::BitcoinTaproot),
            _ => None,
        };
    }
    // Both use base58 and their lengths overlap, so tell them apart by decoded size.
    match decode_base58(address)?.len() {
        32 => Some(AddressKind::Solana),
        25 if address.starts_with(['1', '3']) => Some(AddressKind::BitcoinLegacy),
        _ => None,
    }
}

/// Base58 (Bitcoin alphabet) to bytes; `None` on any character outside the alphabet.
fn decode_base58(text: &str) -> Option<Vec<u8>> {
    if text.is_empty() {
        return None;
    }
    let mut bytes: Vec<u8> = Vec::with_capacity(text.len());
    for c in text.bytes() {
        let mut carry = BASE58_ALPHABET.iter().position(|&a| a == c)? as u32;
        for byte in bytes.iter_mut().rev() {
            carry += *byte as u32 * 58;
            *byte = carry as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.insert(0, carry as u8);
            carry >>= 8;
        }
    }
    // Each leading '1' is a leading zero byte.
    let zeros = text.bytes().take_while(|&c| c == b'1').count();
    let mut out = vec![0; zeros];
    out.extend(bytes);
    Some(out)
}

/// Shortens an address to `head` characters, an ellipsis and `tail` characters. A `0x`, `bc1q`
/// or `bc1p` prefix is kept outside the head, since it is the same on every address and tells
/// the reader nothing: `truncate(vitalik, 4, 4)` is `0xd8dA…6045`. Addresses short enough to
/// show whole are returned as they are.
pub fn truncate(address: &str, head: usize, tail: usize) -> String {
    let lower = address.get(..4).map(str::to_ascii_lowercase).unwrap_or_default();
    let prefix_len = if lower == "bc1q" || lower == "bc1p" {
        4
    } else if lower.starts_with("0x") {
        2
    } else {
        0
    };
    let chars: Vec<char> = address.chars().collect();
    // Only shorten when it saves more than the ellipsis costs.
    if chars.len() <= prefix_len + head + tail + 1 {
        return address.to_string();
    }
    let start: String = chars[..prefix_len + head].iter().collect();
    let end: String = chars[chars.len() - tail..].iter().collect();
    format!("{start}…{end}")
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_address_kinds() {
        let cases = [
            ("0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045", Some(AddressKind::Evm)),
            ("0xd8dA6BF26964aF9D7eEd9e03E53415D37aA9604", None),
            // Solana's System Program and Token Program ids.
            ("11111111111111111111111111111111", Some(AddressKind::Solana)),
            ("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA", Some(AddressKind::Solana)),
            // The genesis block's coinbase address, and BIP-173 / BIP-350 examples.
            ("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", Some(AddressKind::BitcoinLegacy)),
            (
                "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
                Some(AddressKind::BitcoinSegwit),
            ),
            (
                "BC1QW508D6QEJXTDG4Y5R3ZARVARY0C5XW7KV8F3T4",
                Some(AddressKind::BitcoinSegwit),
            ),
            (
                "bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqzk5jj0",
                Some(AddressKind::BitcoinTaproot),
            ),
            ("bc1qW508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4", None),
            ("bc1qb508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4", None),
            ("hello", None),
            ("", None),
        ];
        for (address, kind) in cases {
            assert_eq!(detect_address(address), kind, "{address}");
        }
    }

    #[test]
    fn truncates_after_the_prefix() {
        let vitalik = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
        assert_eq!(truncate(vitalik, 4, 4), "0xd8dA…6045");
        assert_eq!(truncate(vitalik, 6, 4), "0xd8dA6B…6045");
        assert_eq!(
            truncate("bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4", 4, 4),
            "bc1qw508…f3t4"
        );
        assert_eq!(
            truncate("bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqzk5jj0", 4, 4),
            "bc1p0xlx…5jj0"
        );
        assert_eq!(
            truncate("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA", 4, 4),
            "Toke…Q5DA"
        );
        assert_eq!(truncate("0x1234abcd", 4, 4), "0x1234abcd");
    }


    #[test]
    fn chain_facts() {
        assert_eq!(Chain::Base.caip2().as_deref(), Some("eip155:8453"));
        assert_eq!(
            Chain::Bitcoin.caip2().as_deref(),
            Some("bip122:000000000019d6689c085ae165831e93")
        );
        assert_eq!(Chain::Ton.caip2(), None);
        assert_eq!(Chain::Polygon.native().symbol, "POL");
        assert_eq!(Chain::Tron.family(), None);
        assert_eq!(Chain::Arbitrum.family(), Some(ChainFamily::Evm));
        assert_eq!(Chain::Solana.address_url("abc"), "https://solscan.io/account/abc");
        assert_eq!(Chain::Ethereum.tx_url("0x1"), "https://etherscan.io/tx/0x1");
        assert_eq!(Chain::ALL.len(), 18);
    }
}
