"""The derived state machine, and a screen classifier used only as ground truth.

States: working, waiting_permission, waiting_user, idle, gone.
Background work is a separate flag (a count), since it can run while the session is idle.
"""

WORKING = {"UserPromptSubmit", "PreToolUse", "PostToolUse", "PostToolUseFailure", "PostToolBatch",
           "SubagentStart", "PreCompact", "PostCompact", "PermissionDenied"}
IDLE = {"Stop", "StopFailure", "Interrupt"}
ASK_TOOLS = {"AskUserQuestion", "request_user_input"}


class Tracker:
    def __init__(self):
        self.state = {}   # session key -> state
        self.bg = {}      # session key -> set of running background things

    def feed(self, r):
        src = r["src"]
        if src == "hook":
            # A headless child (claude -p) inherits the hooks and the pane: it is not the parent.
            if r.get("entrypoint") not in (None, "cli"):
                return f"ignored child {r.get('entrypoint')}"
            key = r["harness"] + ":" + str(r.get("session_id"))[:8]
            ev = r["hook_event_name"]
            bg = self.bg.setdefault(key, set())
            if r.get("agent_id"):
                # Subagent events. Claude also runs an internal helper agent (no agent_type) after every turn: ignore it.
                if ev == "SubagentStart" and r.get("agent_type"):
                    bg.add(r["agent_id"])
                elif ev == "SubagentStop":
                    bg.discard(r["agent_id"])
                return self._show(key)
            if ev in WORKING:
                new = "waiting_user" if (ev == "PreToolUse" and r.get("tool_name") in ASK_TOOLS) else "working"
            elif ev == "PermissionRequest":
                # Claude fires PermissionRequest for AskUserQuestion too, about 5 s late: it is a question.
                new = "waiting_user" if r.get("tool_name") in ASK_TOOLS else "waiting_permission"
            elif ev == "Notification":
                nt = r.get("notification_type")
                new = {"permission_prompt": "waiting_permission", "elicitation_dialog": "waiting_user",
                       "agent_needs_input": "waiting_user", "idle_prompt": "idle"}.get(nt, self.state.get(key))
                if self.state.get(key) == "waiting_user" and new == "waiting_permission":
                    new = "waiting_user"   # the late permission_prompt notification also fires for questions
            elif ev in IDLE:
                new = "idle"
            elif ev == "SessionEnd":
                new = "gone"
            elif ev == "SessionStart":
                new = "idle"
            else:
                new = self.state.get(key)
            self.state[key] = new
            return self._show(key)
        if src == "claude_session":
            status, alive = r["value"].split("|")
            if alive == "alive=False":
                key = "claude:" + str(r.get("session_id"))[:8]
                self.state[key] = "gone"
                return self._show(key)
        return None

    def _show(self, key):
        b = len(self.bg.get(key, ()))
        return f"{self.state.get(key)}" + (f" +bg{b}" if b else "")


def screen_state(tail):
    """Classify the visible bottom of a pane. Ground truth for the spike only, labels checked by eye."""
    text = "\n".join(tail)
    low = text.lower()
    if "do you want to" in low or "would you like to run" in low or "allow command" in low or "approve" in low and "❯" in text:
        return "waiting_permission"
    if "enter to select" in low or "to navigate" in low and "?" in text:
        return "waiting_user"
    if "esc to interrupt" in low or "esc to cancel" in low and "working" in low:
        return "working"
    if "working (" in low or "thinking" in low:
        return "working"
    return "idle"
