import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export const siteConfig = {
  name: "hyuskui",
  description:
    "Beautifully crafted, copy-and-own components for GPUI, the GPU-accelerated Rust UI framework.",
  github: "https://github.com/hyuskui",
  repo: "https://github.com/hyuskui/hyuskui",
};
