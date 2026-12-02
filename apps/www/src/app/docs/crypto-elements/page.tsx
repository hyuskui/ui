import type { Metadata } from "next";
import Link from "next/link";

import { cryptoElements } from "@/__registry__/crypto";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
import { cryptoElementHref } from "@/lib/crypto-elements";
import { pageMetadata } from "@/lib/metadata";

const description =
  "Wallet, token and DeFi patterns, built from hyuskui components. Each is a GPUI view you copy into your project.";

export const metadata: Metadata = pageMetadata({ title: "Crypto Elements", description, path: "/docs/crypto-elements" });

const link = "font-medium underline underline-offset-4";

export default function CryptoElementsPage() {
  return (
    <DocsPage href="/docs/crypto-elements" title="Crypto Elements" description={description}>
      <P>
        Wallet connection, addresses, token amounts, swaps, transaction status, signing requests and DeFi positions:
        the pieces an onchain app&apos;s interface is made of. There is no hyuskui crate to depend on. A pattern is a single
        Rust file that composes components such as <Link href="/docs/components/dialog" className={link}>Dialog</Link>,{" "}
        <Link href="/docs/components/form" className={link}>Form</Link> and{" "}
        <Link href="/docs/components/data-table" className={link}>Data Table</Link>, so you own every line.
      </P>

      <H2>UI only</H2>
      <P>
        These are presentational, controlled views. They never hold a key, sign, or call an RPC node. The host app
        connects the wallet, reads balances and quotes, and sends transactions; the pattern shows what it is given
        and calls your handlers when the user clicks Connect, Approve, Swap or Sign. Every demo runs on sample data
        with obviously fake addresses such as <Code>0x0000…11cE</Code>. Tokens use generic symbols such as ETH and
        USDC with their real decimals; there are no real addresses, chains or protocols.
      </P>

      <H2>Amounts and addresses</H2>
      <P>
        Mistakes here cost money, so the patterns share one small module,{" "}
        <Link href="/docs/crypto-elements/onchain" className={link}>Onchain</Link>, with no floating point in it:
      </P>
      <ul className="my-4 ml-6 list-disc text-sm leading-7 [&>li]:mt-1">
        <li>
          Amounts are <Code>u128</Code> counts of base units. <Code>parse_units</Code> rejects more decimals than
          the token has instead of rounding, and display formatting rounds down so a balance never looks larger
          than it is. Max fills the exact balance. <Code>u128</Code> is smaller than Solidity&apos;s{" "}
          <Code>uint256</Code>; values that don&apos;t fit are errors, never wrapped.
        </li>
        <li>
          Addresses are EIP-55 checksummed. A mixed-case address with a wrong checksum is rejected as a likely
          typo. <Code>0x1234…abcd</Code> is for display only: copy, compare and send the full address.
        </li>
        <li>Rates, slippage, price impact, vault shares and health factors are integer math in basis points.</li>
      </ul>

      <H2>Patterns</H2>
      <div className="grid gap-3 sm:grid-cols-2">
        {cryptoElements.map((element) => (
          <Link
            key={element.slug}
            href={cryptoElementHref(element.slug)}
            className="flex flex-col gap-1 rounded-lg border p-4 transition-colors hover:bg-muted/50"
          >
            <span className="text-sm font-medium">{element.title}</span>
            <span className="line-clamp-2 text-sm text-muted-foreground">{element.description}</span>
          </Link>
        ))}
      </div>
      <P>
        Full pages built from these patterns, a swap page, a portfolio dashboard and a staking page, are on the{" "}
        <Link href="/blocks/crypto#blocks" className={link}>Crypto blocks</Link> tab.
      </P>

      <H2>Installation</H2>
      <Steps>
        <Step title="Add the components">
          <P>Each pattern lists the components it uses. Most build on Onchain, Button and Card:</P>
          <InlineCommand command="cargo hyuskui add onchain button card" />
        </Step>
        <Step title="Add the crates">
          <P>Onchain hashes addresses with Keccak-256. The CLI copies files only, so add the crate yourself:</P>
          <InlineCommand command="cargo add sha3@0.10" />
        </Step>
        <Step title="Copy a pattern">
          <P>
            Open a pattern, copy its code into your project, for example <Code>src/crypto/swap_card.rs</Code>, and
            render the view like any other. Replace the sample data with what your wallet and RPC layer report, and
            call <Code>cx.notify()</Code> when it changes.
          </P>
          <CodeBlock code={`// src/main.rs\nmod crypto {\n    pub mod swap_card;\n}`} />
        </Step>
      </Steps>
    </DocsPage>
  );
}
