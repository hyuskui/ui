"use client";

import { Check, Copy } from "lucide-react";
import { useState } from "react";

import { cn } from "@/lib/utils";

export type AgentPrompt = { agent: string; prompt: string };

/** One button per assistant; each copies a prompt written for that assistant. */
export function CopyPrompt({ prompts, className }: { prompts: AgentPrompt[]; className?: string }) {
  const [copied, setCopied] = useState<string | null>(null);
  return (
    <div className={cn("flex flex-wrap items-center gap-2", className)}>
      <span className="mr-1 text-sm text-muted-foreground">Copy prompt for</span>
      {prompts.map(({ agent, prompt }) => (
        <button
          key={agent}
          type="button"
          onClick={async () => {
            await navigator.clipboard.writeText(prompt);
            setCopied(agent);
            setTimeout(() => setCopied((c) => (c === agent ? null : c)), 1500);
          }}
          className="inline-flex h-8 items-center gap-1.5 rounded-md border bg-background px-3 text-sm font-medium shadow-xs transition-colors hover:bg-accent"
        >
          {copied === agent ? <Check className="size-3.5" /> : <Copy className="size-3.5" />}
          {copied === agent ? "Copied" : agent}
        </button>
      ))}
    </div>
  );
}
