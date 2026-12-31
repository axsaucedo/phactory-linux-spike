// Turns the Markdown in <script type="text/markdown"> into the page, before pages.js looks at it.
document.addEventListener("DOMContentLoaded", () => {
  const s = document.querySelector('script[type="text/markdown"]'), t = document.createElement("template");
  t.innerHTML = marked.parse(s.textContent); s.remove();
  document.body.append(t.content); // the script itself lands in <head>, where nothing shows
});
