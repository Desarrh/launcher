# Launcher

**[⬇ Télécharger Launcher.exe](https://github.com/Desarrh/launcher/releases/latest/download/Launcher.exe)** · **[⬇ Download Launcher.exe](https://github.com/Desarrh/launcher/releases/latest/download/Launcher.exe)**

Part of [Copper](https://github.com/Desarrh/copper), a set of small Windows apps · [Launcher page with screenshots](https://github.com/Desarrh/copper/blob/main/docs/lanceur.md)

<p align="center"><img src="docs/capture.png" width="800" alt="Launcher"><br><sub>Wallpaper: David Revoy, CC BY 4.0, peppercarrot.com</sub></p>

Keyboard launcher bar for Windows (formerly Lanceur): press **Alt+Space**, type two letters, press Enter.
Rust + egui, CPU rendering, single portable exe, runs in the background (tray icon; starting with Windows is a checkbox, off by default), ~0 % CPU at rest.

What it finds and does:
- **Apps** (Start menu, Microsoft Store apps, and the other Copper apps wherever their folder is), **games** (Steam, Epic, GOG via the Ultimate launcher's library, or Steam/Epic directly), **files and folders** (the Explorateur index if present, otherwise its own light index). Enter opens, Shift+Enter opens the containing folder. An app that is already open is brought to the front; **Ctrl+Enter** starts another instance. **Ctrl+1…9** opens the n-th line (hold Ctrl to see the numbers). **Up** on the empty bar brings back previous searches, **Down** goes back to a more recent one.
- Learned ranking (frequency + recency, and your last pick for the exact same query). Everyday names work too (`cmd`, `regedit`, `task manager`…), and you can give an app a short name of your own (Ctrl+K → *Short name…*).
- **Calculator and conversions**: `2,5*4`, `1 000 x 3`, `200 + 10%`, `sin(90°)`, `10 km en mi`, `100 usd en eur` (ECB rates cached daily), `#2E5E9E` (color preview). The copied result keeps ten digits; **Tab** puts it back in the bar to go on calculating. Dates too: `12/05/2026` gives the weekday and how far it is, `in 45 days` gives the date.
- **Windows settings pages**: `bluetooth`, `display`, `windows update`, `default apps`… (English and French words both work).
- **Windows commands**: lock, sleep, shut down, restart and sign out (two separate Enters; apps can still ask to save), empty/open recycle bin, `vol 30`, mute, `sortie` (switch audio output).
- **Searches and commands of your own** (home screen → *Settings*): a word, then either a web address with `{query}` or a program and its separate arguments. Google (`g`), YouTube (`yt`) and GitHub (`gh`) are there to start with and can be changed or removed.
- **Open windows**: `f <title>` lists them, Enter shows one, Shift+Enter twice closes it (politely: the app can ask to save).
- **Actions on a result**: Ctrl+K, or → at the end of the text: new instance, run as administrator, show in Files, copy path, open with, pin, short name, don't suggest again (hidden results can be shown again in the settings).
- **Prefixes** (the letter, then a space; a letter alone searches your apps): `y` Tube, `v` Mémoire search, `t` add, find or check off a task (Tâches), `k <name|:port>` stop a dev server (Vigie), `ram`, `mode jeu`, `p <game>`, `bilan`, `d <project> [t|gh]` (VS Code, terminal, GitHub), `;snippet`, `:3000` (what listens on a port: open or kill), `c` (resume a Claude Code session), `!` (repeat last action).
- **Selected text** in the foreground app (read through UI Automation, never by simulating Ctrl+C): translate, web search, format/compact JSON, compute/convert, open link or path. Nothing is sent online unless you name the action (`trans…`, `search…`).
- **Plain words** (French or English), same as the letters, and they never hide a normal result (an app whose name has every word you typed comes first): `clip wifi password`, `+ buy milk tomorrow`, `play elden` / `jouer elden`, `convert video.mov to mp4`, `mode night`, `micro off`, `vol 30`. Type `?` (or open an empty bar) for one example per installed app; an app that is not installed has no word. Games from Ultimate start through `Ultimate --play <id>` (game mode and tracking), `what should I play` runs `Ultimate --pick`; scenes, microphone, volume and audio output go through `Control`; conversions through `Viewer --convert` (never over the original; the result can be shown in Files). Every app is called as a program with separate arguments, never a shell string; nothing is started while you type except the app lookups of `v` and `t`, as before.
- **Snippets**: `;name` lists the snippets of Clip (names and fields only, read when the bar opens) and then your own `snippets` from `settings.json`; Clip first on the same name, nothing is removed. A snippet with fields: choose it, then type the values separated by `|` (`;signature Lea | Lyon`); Clip fills and copies it. Without a recent Clip, only your own list is shown.
- **Workspaces** (`workspace` / `espace`): open, pause or close a whole working context at once. `workspace` → *Save what's open*: tick the windows to keep, paste web addresses (browser tabs can't be read), add a dev-server command, give it a name (from `d <project>` it starts on that project). `open <name>` reuses what already runs, waits for each window and puts it back on its screen (unplugged screens and mixed DPI handled); a step that fails never stops the others. `close <name>` pauses the project through Lookout (frees RAM) or, as you choose, closes only that workspace's windows, politely, so each app can ask to save. `workspace game` / `workspace work`: pause the project, Lookout game mode, Control scene, then Ultimate, and back (steps are remembered, so you can always go back). A server command is shown in full and needs two Enters the first time; an imported file (`workspace import <file>`) lists every program it would start and runs nothing before you agree; it never replaces a workspace you already have. No injection, no admin rights, nothing is ever force-closed.
- The global shortcuts stay quiet while a game covers the whole screen, and in any app you choose (right-click the tray icon → *Stay quiet in…*).
- Wrong keyboard layout tolerated (AZERTY ↔ QWERTY).
- **Home screen**: press **Alt+Space again** while the bar is open, or **Alt+Shift+Space** directly (configurable in the home screen settings): full screen, separate cards over your blurred desktop: large *Resume* cards (cover art of your recent games and apps), pinned then most-launched apps, today's screen and gaming time and this week's commits (Bilan), recent projects, sleep / game mode / lock. Esc goes back to the bar.
- **Pins**: right-click a result (or Ctrl+P) to pin an app, a game or a folder; pins come first in the empty bar and on the home screen, in the order you pinned them.
- **Appearance**: the bar is a pane of glass that blurs what is really behind it (desktop and windows, captured in memory just before it opens, never saved). Opacity goes down to 0 % (*Settings* on the home screen, or type `glass` / `verre` in the bar). Theme (dark, light or like Windows; dark by default), blur, accent and animations are in the same place; an image or a folder dropped on the bar becomes the background seen through it.
- Headless: `Launcher.exe --action "<query>"` runs the first result without UI (for a Stream Deck). Files and folders are not searched in this mode.

## English and French

The interface is available in English and French. It follows the Windows regional format, then the display language; to switch, open the bar and type `language` (`langue` in French), or set `"langue": "en"` / `"fr"` in `settings.json`. A typo in that file is reported with its line number, and the file is left alone until you fix it. Command names work in both languages, so `--action "sleep"` and `--action "veille"` both do the same thing in the English interface.

*En français :* l'interface suit les formats régionaux de Windows ; tape `langue` dans la barre pour en changer.

Integrations with the author's other apps are optional: when an app is missing or too old, its entries are hidden.

License: GPL-3.0-or-later.
