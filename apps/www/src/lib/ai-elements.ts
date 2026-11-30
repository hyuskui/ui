/** One AI Elements pattern, read from registry/examples/ai/<name>.rs. */
export type AiElement = {
  /** File name, e.g. prompt_input; also the preview route `ai/<name>`. */
  name: string;
  /** URL spelling, e.g. prompt-input. */
  slug: string;
  title: string;
  description: string;
  order: number;
  height?: number;
  code: string;
  /** Registry components the pattern imports from `crate::ui`. */
  uses: string[];
  /** Whether it draws icons from `crate::icons`. */
  icons: boolean;
};

export const aiElementHref = (slug: string) => `/docs/ai-elements/${slug}`;
