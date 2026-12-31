# Banners on macOS

Last read: 2026-12-23 (macOS 27.2, cmux's `docs/notifications.md` on its main branch). The longer study is `research/notifications.md` in the design record.

## What macOS asks of an app

- **A bundle with an identifier.** Without one `UNUserNotificationCenter` throws. The name comes from the bundle, the icon is kept from the first time macOS sees it, so it has to be there from the start. `[study]`
- **LaunchServices has to know the bundle.** A new bundle whose program is run directly gets "not allowed for this application" and no question is asked. Started once through `open` it is known, and from then on running the program directly works, from a hidden folder too. `[run]`
- **A signature, but any.** Ad hoc is enough for an app made on the same Mac. `[run]`
- **The owner's yes, once per identifier.** The question is a banner itself, and closing it is a no that stays. The first answer the app gets can be a no while the question is still up, so ask for the settings instead. `[study]`
- **Quiet delivery needs no yes** (`UNAuthorizationOptionProvisional`): banners go to Notification Centre and never on the screen. Good for trying things out, wrong for something that should interrupt. `[run]`

## Showing, replacing, clicking

- The same identifier replaces a banner, and it can be taken away later by another process of the same app. Both take about 30 ms. `[run]`
- `targetContentIdentifier` is lost on the way: the delivered banner does not have it. `userInfo` comes back whole. `[run]`
- Taking away has no answer. Asking for the list afterwards does, and comes after it. `[run]`
- A click starts the app again if it is not running. `[study]`
- How long a banner stays is the owner's setting for the app, not the app's. `[src]`

## Bringing one Ghostty window to the front after a click

Read in the source of Ghostty 1.4.0 and tried on macOS 27.2, 2026-12-23. `open -b com.mitchellh.ghostty` activates the app and leaves its windows in their order, so with Ghostty in front already it does nothing. `[run]`

| Way | Works | Costs |
|---|---|---|
| Escape sequence from the program inside (`CSI 5 t`, OSC 99) | no: 1.4 knows only 8, 14, 16, 18, 19, 21, 22 and 23 of `CSI t`, and reads OSC 99 without acting on it `[src]` | |
| Command line, link or key binding from outside | no: no such command on macOS, and no link scheme. A global key would need Accessibility for Ghostty and a made-up key press `[src]` | |
| The window server's private `_SLPSSetFrontProcessWithOptions` with a window's number | no: the app becomes the active one and its windows stay where they are, three times of three, also with the key event yabai adds `[run]` | |
| Ghostty's own notification (OSC 9, OSC 777) | yes, a click focuses the very split `[src]` | our icon, title of two parts and button; one notification per pane (they pile up, none can be replaced or taken back); none is kept while that window is in front; and nothing tells ph which one was clicked, so not the pane |
| Ghostty's scripting interface: `focus` on the terminal with our tty (1.4 tells a terminal's `tty`) | should, window, tab and split; built, a real click not yet tried `[src]` | macOS asks once whether φactory may control Ghostty |
| A Shortcut that he makes, with Ghostty's Focus Terminal action, run by `shortcuts run` | should; not tried `[src]` | made by hand on each Mac, and Ghostty asks once |
| The Accessibility interface (raise a window) | should; not tried | φactory may then read and control every app; the window has to be found by its title |
| ph in a Ghostty of its own (`open -n`) | the app is then the window; not tried | a second Ghostty in the Dock, and another way to start ph |

**What Ghostty 1.4's dictionary has for it** (`sdef /Applications/Ghostty.app`, `macos/Sources/Features/AppleScript/ScriptTerminal.swift` in 1.4.0): the application's `terminals`, each with `id`, `name`, `working directory`, `pid` and `tty` (`/dev/ttys016`), and the command `focus`, which moves the focus to that split, orders its window to the front and activates Ghostty if it is not. `macos-applescript = false` in Ghostty's config switches all of it off. `[src]`

- An event reaches an application by its bundle identifier: with two Ghosttys running (`open -n`) nobody says which one gets it, so never try a script on a machine where someone works in Ghostty.
- An app without the hardened runtime needs only `NSAppleEventsUsageDescription`; with it also the entitlement `com.apple.security.automation.apple-events`. `[docs]`
- A refusal is error -1743, and macOS does not ask again; the switch is in System Settings, Privacy & Security, Automation. `[docs]`
- A program started by a terminal asks in the terminal's name, so only the app that macOS started itself can ask, or be told how it stands. That is why the click reports to the daemon. `[docs]`
- `NSAppleScript` returns nil after an error, though its header says it never does. A binding made from the header crashes on it. `[docs]`

## How others keep the number down

- **cmux** shows none for the pane in front, and has an option for none while its app is in front at all. It takes a banner away when its pane is looked at. For text from other machines it strips control and direction characters, allows a burst of 5 and then 1 a second, and drops the same text within 5 seconds. `[src]`
- **Claude Code's own** `permission_prompt` comes 6 s after the prompt, for questions too, and `idle_prompt` 60 s after every end, however short the work was. `[study]`

## In phactory

Decided in [adrs/agents.md](../../adrs/agents.md).
