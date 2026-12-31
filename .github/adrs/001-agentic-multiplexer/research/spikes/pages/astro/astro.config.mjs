import { defineConfig } from "astro/config";
import mdx from "@astrojs/mdx";
// smartypants would change quotes, and with them the text his tick hangs on.
export default defineConfig({ integrations: [mdx()], build: { format: "file" }, markdown: { smartypants: false, syntaxHighlight: false } });
