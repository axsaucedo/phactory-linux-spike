/* ---------------------------------------------------------------------
   Scene 5: What gets installed in my configuration
   --------------------------------------------------------------------- */
scene((() => {
  const OPTS = [
    { id: "none", label: "Nothing in agent settings", rec: true,
      gain: "We don't touch your Claude and Codex settings. We add one condition to .zshrc, which we need anyway while you run tmux and phactory side by side.",
      lose: "You don't get tool names, session ids for sessions you started by hand or API errors, beyond what the agents report themselves (see scene 1).",
      from: "Zellij only reads OSC 7501 and doesn't install anything. Making it the default is new in phactory." },
    { id: "plugin", label: "Hooks, as one script file",
      gain: "You get every detail from scene 1's '+ hooks' option. We install one script file of our own that we list and version, and one command removes it by deleting only our lines.",
      lose: "We add lines to your ~/.claude/settings.json and ~/.codex/hooks.json, and Codex asks you to trust the hook again each time it changes. A slow hook also slows down the agent.",
      from: "tuios marks each entry, keeps a .bak copy and only removes its own entries on uninstall, but it repeats a 700-character inline script 14 times. herdr installs hooks too." },
    { id: "wrap", label: "A wrapper on PATH",
      gain: "We don't write anything in ~/.claude. Inside phactory panes 'claude' runs our wrapper, and it adds the hooks to each run with --settings.",
      lose: "cmux's wrapper is 2,400 lines. With a shell function that passes --settings there would be 2 layers fighting over one flag. Codex still needs its file.",
      from: "cmux's cmux-claude-wrapper injects 33 KB of hook settings on every launch." },
  ];
  const Z_BEFORE = `# An example: start every new shell in tmux.`;
  function files(o, phase, removed) {
    const add = s => `<span class="add">${esc(s)}</span>`, del = s => `<span class="del">${esc(s)}</span>`, cm = s => `<span class="cm">${esc(s)}</span>`;
    const installed = phase === "after";
    const F = [];
    // .zshrc
    let z = cm(Z_BEFORE) + "\n";
    if (installed) z += del("[[ -z $TMUX ]] && tmux new -A -s main") + add("[[ -z $TMUX && -z $PH_PANE ]] && tmux new -A -s main");
    else z += "[[ -z $TMUX ]] && tmux new -A -s main";
    F.push({ fn: "~/.zshrc", tag: installed ? "1 line changed" : "", body: z + (installed ? "\n" + cm("# phactory sets PH_PANE in its panes, so they no longer attach to tmux.\n# When you stop using tmux, this line becomes: ph attach") : "") });
    // claude settings
    let c = cm('{ …your existing keys and hooks… ,') + "\n";
    if (installed && o === "plugin") c += add('  "hooks": { "PermissionRequest": [ …yours…, { "hooks": [{ "type": "command",') + add('      "command": "~/.local/share/phactory/hook claude" }] } ],') + add('    …the same one line under PreToolUse, Stop, StopFailure, SessionStart } }');
    c += cm("}");
    F.push({ fn: "~/.claude/settings.json", tag: installed && o === "plugin" ? "5 entries added" : "unchanged", body: c, none: !(installed && o === "plugin") });
    // codex hooks
    let x = cm("{ …your existing Codex hooks… }");
    if (installed && o !== "none") x = cm('{ "hooks": [ …yours…,') + "\n" + add('  { "event": "permission_request", "command": "~/.local/share/phactory/hook codex" },') + add('  …the same line for session_start, stop, interrupt') + cm("] }") + "\n" + cm("Codex asks you to trust this once in /hooks.");
    F.push({ fn: "~/.codex/hooks.json", tag: installed && o !== "none" ? "4 entries added" : "unchanged", body: x, none: !(installed && o !== "none") });
    // ours
    let ours = installed ? (o === "none" ? add("~/.local/share/phactory/   the daemon's state, the session index, scratch folders") : o === "plugin" ? add("~/.local/share/phactory/hook     one small script: forwards the event to the socket, exits") + add("~/.local/share/phactory/         state, index, scratch") : add("~/.local/share/phactory/bin/claude   the wrapper, first on PATH inside phactory panes") + add("~/.local/share/phactory/hook        the hook it injects with --settings") + add("~/.local/share/phactory/            state, index, scratch")) : cm("(nothing yet)");
    F.push({ fn: "phactory's own files", tag: "", body: ours });
    // how to remove
    const rm = o === "none" ? "Delete the PH_PANE condition from .zshrc. Everything else we add lives in ~/.local/share/phactory." : o === "plugin" ? "ph integrations remove\n" + cm("It removes only the entries whose command is ~/.local/share/phactory/hook and keeps a .bak of each file. Then you remove the .zshrc condition as above.") : "Delete ~/.local/share/phactory/bin from PATH.\n" + cm("There's nothing in ~/.claude to undo, and you remove the Codex hooks as in the hooks option.");
    F.push({ fn: "How to remove it", tag: removed ? "done: back to before" : "", body: removed ? add(rm) : rm });
    return F;
  }
  function build(o) {
    const steps = [];
    steps.push({ t: 0, fn: S => S.phase = "before", cap: "These are example files, before you install phactory." });
    steps.push({ t: 3, fn: S => S.phase = "after", cap: { none: "After you install with nothing in agent settings, you have one changed line in .zshrc and phactory's own folder.", plugin: "After you install with hooks, our lines show up in 2 of your agent files.", wrap: "After you install with a wrapper, your agent files stay untouched, but 'claude' in a phactory pane is no longer the program you think it is." }[o] });
    steps.push({ t: 7, fn: S => S.phase = "removed", cap: "This is how you remove it again." });
    return { dur: 10, init: () => ({ P: {}, tabs: [], log: [] }), steps };
  }
  function render(S, o) {
    const F = files(o, S.phase === "removed" ? "before" : S.phase, S.phase === "removed");
    return `<div class="files">${F.map(f => `<div class="file ${f.none ? "none" : ""}"><div class="fn"><span>${esc(f.fn)}</span><span>${esc(f.tag || "")}</span></div><pre>${f.body}</pre></div>`).join("")}</div>`;
  }
  return {
    id: "s5", short: "What gets installed", title: "What gets installed in my configuration", adr: "ADR-003 section 7",
    lede: "We show your files before and after installing under each option, and how you remove each one again. Press play or step through before, after and removal. The .zshrc line is one that attaches every new shell to tmux, and the condition lets phactory panes start a shell without that. Without it every pane would show tmux inside itself.",
    optLabel: "Install", options: OPTS, build, render,
    notes: `<ul><li><b>Read</b> (codebases/*.md, spikes/agent-state.md): tuios's installer (one marker per entry, a .bak and an atomic replace), cmux's wrapper with its 33 KB of injected settings, and Codex's per-hash trust.</li>
      <li><b>Made up</b>: the .zshrc lines, phactory's own paths and the hook file name. We also shortened the hook entries.</li></ul>`,
  };
})());
