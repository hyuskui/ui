import { codeToHtml } from "shiki";

/** Shiki HTML with light and dark colors; globals.css switches between them. */
export async function highlight(code: string, lang: string) {
  "use cache";
  return codeToHtml(code, {
    lang,
    themes: { light: "github-light", dark: "github-dark-default" },
    defaultColor: "light",
  });
}
