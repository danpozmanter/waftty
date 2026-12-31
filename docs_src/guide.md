---
title: User Guide - waftty
description: How to use waftty - shortcuts, the command palette, recent directories, private tabs, tabs, tiled windows, find, shell integration, links, character encodings, settings, color schemes and custom shortcuts.
---

# User Guide

A waftty window is its menu bar and its terminal, with a slim tab strip
between them once it holds more than one tab. The window title names the tab
it shows. Each tab runs your shell and reads and writes its own character
encoding.

## Shortcuts

Programs in the terminal need Ctrl with a letter, so on Linux and Windows
waftty's shortcuts use Ctrl+Shift; on macOS they use Command. ++f10++ opens
the menu bar, except on macOS, where the menus sit in the system menu bar.
**Edit > Settings > Shortcuts** changes any of them.

| Command | Linux and Windows | macOS |
|---|---|---|
| Command Palette | ++ctrl+shift+p++ | ++cmd+shift+p++ |
| New Tab / New Window | ++ctrl+shift+t++ / ++ctrl+shift+n++ | ++cmd+t++ / ++cmd+n++ |
| Close Tab / Close Window | ++ctrl+shift+w++ / (the window's close button) | ++cmd+w++ / ++cmd+shift+w++ |
| Quit | ++ctrl+shift+q++ | ++cmd+q++ |
| Copy / Paste / Select All | ++ctrl+shift+c++ / ++ctrl+shift+v++ / ++ctrl+shift+a++ | ++cmd+c++ / ++cmd+v++ / ++cmd+a++ |
| Settings | ++ctrl+comma++ | ++cmd+comma++ |
| Zoom In / Zoom Out / Reset Zoom | ++ctrl+equal++ / ++ctrl+minus++ / ++ctrl+0++ | ++cmd+equal++ / ++cmd+minus++ / ++cmd+0++ |
| Fullscreen | ++f11++ | ++ctrl+cmd+f++ |
| Show Menu Bar | ++ctrl+shift+m++ | (none; the system menu bar is always shown) |
| Find / Find Next / Find Previous | ++ctrl+shift+f++ / ++ctrl+shift+g++ / ++ctrl+shift+h++ | ++cmd+f++ / ++cmd+g++ / ++cmd+shift+g++ |
| Previous Prompt / Next Prompt | ++ctrl+shift+up++ / ++ctrl+shift+down++ | ++cmd+up++ / ++cmd+down++ |
| Select Last Command Output | ++ctrl+shift+o++ | ++cmd+shift+o++ |
| Copy Mode | ++ctrl+shift+x++ | ++cmd+shift+x++ |
| Open / Copy a Link by Keyboard | ++ctrl+shift+e++ / ++ctrl+shift+y++ | ++cmd+shift+e++ / ++cmd+shift+y++ |
| Save Scrollback | ++ctrl+shift+s++ | ++cmd+shift+s++ |
| Scroll Up / Down a Page | ++shift+page-up++ / ++shift+page-down++ | the same |
| Scroll to Top / Bottom | ++ctrl+shift+home++ / ++ctrl+shift+end++ | ++cmd+home++ / ++cmd+end++ |
| Clear Scrollback | ++ctrl+shift+k++ | ++cmd+k++ |
| Reset and Clear | (none; the Terminal menu or the palette) | ++cmd+option+k++ |
| Recent Directories | ++ctrl+shift+r++ | ++cmd+shift+r++ |
| Recent Sessions | ++ctrl+shift+period++ | ++cmd+shift+period++ |
| Processes | ++ctrl+shift+backslash++ | ++cmd+shift+backslash++ |
| Activity | ++ctrl+shift+slash++ | ++cmd+shift+a++ |
| Show Status Bar | ++ctrl+shift+2++ (the key that types @) | ++cmd+shift+2++ |
| Next Tab / Previous Tab | ++ctrl+tab++ / ++ctrl+shift+tab++ (also ++ctrl+page-down++ / ++ctrl+page-up++) | the same, or ++cmd+shift+bracket-right++ / ++cmd+shift+bracket-left++ |
| Tab 1 to 8 / Last Tab | ++alt+1++ to ++alt+8++ / ++alt+9++ | ++cmd+1++ to ++cmd+8++ / ++cmd+9++ |
| Switch to Last Tab | ++ctrl+shift+l++ | ++cmd+shift+l++ |
| Move Tab Left / Right | ++ctrl+shift+page-up++ / ++ctrl+shift+page-down++ | ++cmd+shift+page-up++ / ++cmd+shift+page-down++ |
| Split Right / Split Down | ++ctrl+shift+d++ / ++ctrl+shift+b++ | ++cmd+d++ / ++cmd+shift+d++ |
| Next Pane / Previous Pane | ++ctrl+shift+bracket-right++ / ++ctrl+shift+bracket-left++ | ++cmd+bracket-right++ / ++cmd+bracket-left++ |
| Close Pane | ++ctrl+shift+j++ | ++cmd+option+w++ |
| Next Arrangement | ++ctrl+shift+semicolon++ | ++cmd+shift+semicolon++ |

A right click on the terminal offers the link entries, Copy, Paste, Select
All, New Tab, Split Right, Split Down, Close Pane, Recent Directories, Recent Sessions, Find, Clear Scrollback,
Send Signal, Zoom, Command Palette, Show Menu Bar (not on macOS) and Settings.

## Command Palette

++ctrl+shift+p++ (++cmd+shift+p++ on macOS) opens the command palette. It
lists every command, named with its group, as in "Terminal: Split Right".
Typing narrows the list to the commands holding what you type anywhere in
their name: "pri" finds New Private Tab and New Private Window. ++up++ and ++down++ move the highlight, ++tab++ completes the
search to the highlighted command, and ++enter++ or a click runs it.
++escape++ clears the search, and closes the palette once it is empty.

The palette reaches every command, so on Linux and Windows the menu bar can
stay hidden: **View > Show Menu Bar** (++ctrl+shift+m++) hides it, and the
palette's Show Menu Bar brings it back.

## Tabs

- A tab is named for the command in front and the folder it works in, as
  `claude: ~/dev/waftty` while Claude Code runs or `bash: ~/dev/waftty` at the
  prompt; the window title shows the same. A command that prints nothing yet
  shows once it prints or ends. The tab's tooltip adds the title the program
  set, and `--title` names a tab whatever runs in it.
- Drag a tab to reorder it. The Tabs menu and a right click on a tab pin it,
  close the others, or close the tabs to its right. Pinned tabs sit first and
  stay open.
- A tab whose program rings the bell or posts a notification while hidden is
  marked until you look at it.
- Drag a tab out of its window, or choose **Move Tab to New Window** from its
  menu, to give it a window of its own. Drop a tab on another window of the
  same waftty, on its tab strip or anywhere on a window showing one tab, to
  move it there; a split tab moves with its panes, and a window left
  without tabs closes.
- Closing a tab, window or waftty while a program runs asks first and names
  the program. **Exit Anyway** (or ++e++, or ++left++ then ++enter++) closes
  it anyway; **Cancel** (++c++ or ++escape++) keeps it. Every dialog's buttons
  answer the letter underlined in their labels, and the arrow keys move
  between them.

## Recent Directories

waftty remembers the folders its tabs work in, latest first, the last 50 of
them. ++ctrl+shift+r++ (++cmd+shift+r++ on macOS) lists them, without the
one the tab is in and any that are gone. Type part of a folder's path to
narrow the list, ++tab++ completes the search to the highlighted folder, and
++enter++ or a click goes there: at a shell's prompt waftty clears the line
and types the `cd`, and while a command runs it opens a new tab in the
folder instead. Private tabs add nothing to the list, and **Terminal > Clear
Recent Directories** (or the palette) forgets every folder on it.

## Recent Sessions

When Claude Code, Codex or pi runs in a tab, waftty notes the
session it runs: the agent, the session's title or first prompt, the folder
it works in, and when it began. A running session is noted each time the
agent stops working or asks for something, and again when it exits (or its
tab closes), so sessions still running are listed too, from every waftty window and
process. waftty reads these from the session records the agents keep
themselves (`~/.claude`, `~/.codex` and `~/.pi`, or the folders
`CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `PI_CODING_AGENT_DIR` and
`PI_CODING_AGENT_SESSION_DIR` name), so nothing is taken from the screen. ++ctrl+shift+period++
(++cmd+shift+period++ on macOS) lists the last 20, latest first, as
`claude · Version 0.6.1 release · ~/dev/waftty · 11/13/26 1:20PM`. Type
part of an entry to narrow the list; ++enter++ or a click opens a new tab in
the session's folder, types a `cd` to that folder (a shell's startup file
may change folders first) and then `claude --resume`, `codex resume` or
`pi --session` with its id, so the shell's own
environment applies and its prompt comes back when the agent ends. A session
the agent was never given a prompt in has nothing to resume: it is listed as
"New session", and choosing it starts the agent afresh in its folder.
Private tabs add nothing, and
**Terminal > Clear Recent Sessions** forgets the list. Sessions are noted on
Linux, macOS and FreeBSD, where waftty can see which program runs in a tab.

## Processes

++ctrl+shift+backslash++ (++cmd+shift+backslash++ on macOS), or **View > Processes**, lists
waftty and every process its tabs started, with the tab each belongs to, its
CPU use, its memory, and how fast it reads and writes the disk. The list
refreshes every two seconds. It opens sorted by CPU, highest first; Settings >
Behavior changes that to memory, or to lowest first, and a click on a column
sorts by it, a second click the other way. Select a process, pick a signal
and press **Send Signal** to send it (Terminate by default); on Windows
**End Process** ends it. ++escape++ or **Close** closes the list. FreeBSD
shows no disk figures.

**View > Show Status Bar** (++ctrl+shift+2++, the key that types @; ++cmd+shift+2++
on macOS) shows the totals of that list under the terminal:
`CPU 3.2% · Memory 412 MB · Disk 0 B/s read, 12 KB/s written · 5
subprocesses`. It reads the processes every two seconds while it is shown,
and not at all while it is hidden or the quick terminal is put away;
**Status bar refresh** under Settings >
Appearance sets that from 1 second to 3600 (an hour). CPU and disk figures
are averages since the last reading.

## Activity

++ctrl+shift+slash++ (++cmd+shift+a++ on macOS), or **View > Activity**,
lists every tab and pane in every window by what it is doing, and for how
long:

- **Waiting on you:** its program needs an answer or a permission, the same
  signs that raise [alerts](#alerts).
- **Working:** a command is running, or an agent says it is working.
- **Done:** its program exited, or it finished something while you were
  looking elsewhere.
- **Idle:** its shell is at the prompt.

++enter++ or a double click shows the chosen tab; ++escape++ closes the list.
Private tabs are left out.

## Alerts

When a command that ran a while finishes in a tab you are not looking at,
waftty marks the tab and posts a desktop notification, such as "make
finished", with how long it ran and the tab's name. It does the same when
a program asks you something, such as a permission, a question or a
sign-in, going by what the program itself says: Codex, Claude Code and other
programs report their status to the terminal (OSC 7501, the Program Status
Protocol), and Claude Code also records its state. A program ending its
turn, finishing, or still running commands it started does not alert.
Settings > Behavior turns off each kind of alert apart and sets how many
seconds a command must run (10 by default).

## Private Tabs and Windows

Private windows and tabs let you work in a temporary directory or run
dangerous commands without history pollution. **File > New Private Tab** and
**File > New Private Window** open tabs whose shell writes nothing to its
history file. bash, zsh, fish and PowerShell keep the session's own history,
so ++up++ still brings back earlier lines; nushell and xonsh keep none at all.
waftty records nothing of a private tab either: its folders stay out of
Recent Directories, and it is left out of the windows reopened at the next
start. A private tab says "(private)" after its name; every tab and pane a
private window opens is private, and so is a pane split off a private tab.

waftty can do this for these shells:

| Shell | How |
|---|---|
| bash | starts it with a startup file that runs your usual ones, then unsets `HISTFILE` |
| zsh | starts it with a `ZDOTDIR` that hands startup back to your own files and unsets `HISTFILE` before each prompt |
| fish | `fish --private` |
| nushell | `nu --no-history`, which also leaves no history to recall in the session |
| xonsh | runs a startup file before yours that turns history off (`XONSH_HISTORY_BACKEND = 'dummy'`) once yours have run |
| sh | dash keeps no history; bash running as `sh` gets an empty `HISTFILE` |
| PowerShell | `Set-PSReadLineOption -HistorySaveStyle SaveNothing` after your profile |
| cmd | keeps its history in memory only |

For any other shell waftty says it cannot keep the history private and opens
no tab. Programs you run inside the tab, such as a Python prompt or `psql`,
keep their own history as they always do.

## Split Panes

- **Terminal > Split Right** and **Split Down** divide the focused pane and
  start your shell in the new one, in the same folder.
- Drag the divider between two panes to resize them. A click focuses a pane;
  **Next Pane** and **Previous Pane** move through them in reading order.
- **Close Pane** closes the focused pane, and its neighbor takes the space.
  A pane whose program exits closes the same way.
- A split tab is one tab in the strip, named for its focused pane. Close Tab
  closes it with all its panes.
- **File > Close All Windows** closes every window this waftty opened, which
  ends it, asking first when a program still runs in one.

## Tiling Windows

**View > Arrange Windows** lays every waftty window on the current virtual
desktop out side by side over the display the window you are in is on.
Minimized windows, windows on other desktops and the quick terminal stay
where they are; a maximized or fullscreen window gets its frame back first.
The tiled windows come to the front, and the window you are in keeps the
focus.

- **Tile Windows: Grid** makes a grid: as many columns as rows, or one more, with
  a short last row shared among its windows. **Settings > Tiling > Grid
  columns** fixes the columns instead, for rows of 2 (2x2 with four windows)
  or 3.
- **Tile Windows: Current Main** gives the window you are in one side of the
  display and splits the rest among the others. **Main window** on the
  Tiling page puts it on the left (the default), right, top or bottom, or in
  the center between two stacks, and **Main window share** sets how much of
  the display it takes.
- **Tile Windows: Columns** and **Tile Windows: Rows** put the windows side by side or
  stacked.
- **Next Arrangement** (++ctrl+shift+semicolon++, ++cmd+shift+semicolon++ on
  macOS) tiles the windows, and each further press moves to the next
  arrangement: grid, main window, columns, rows, then your saved ones.

While the windows are tiled, a new window takes a place among them and the
others close up after one closes. **Stop Tiling** leaves the windows where
they are and stops that; turning off **Keep windows tiled** on the Tiling
page does it for good. **Gap** puts space around and between the windows.

**Save Arrangement** asks for a name and keeps the arrangement in use, with
its side and share, under it. Each saved arrangement is a command in the
Arrange Windows menu and the palette, and the Shortcuts page can give it a
key, so a key press switches to it. **Saved arrangements** on the Tiling
page lists them as `Name = layout` entries separated by semicolons, where
you can rename, change or remove them:

```text
Coding = main right 65; Review = grid 3; Logs = rows
```

A layout is `grid` (Grid columns decides), `grid 0` (as even as the windows
make), `grid 3`, `columns`, `rows`, or `main` with `left`, `right`, `top`,
`bottom` or `center` and a share in percent, from 20 to 80.

Tiling covers the windows of one waftty. Windows started with
`--single-instance` share one waftty, so they tile together. On Wayland the
desktop places every window itself, so waftty can't tile there.

## Quick Terminal

```sh
waftty --quick                     # or --quick-terminal
waftty --quick-position=left       # hang it from the left edge this time
```

opens waftty as a quick terminal: a window without a frame that hangs from
an edge of the screen above other windows, on whichever virtual desktop you
are on. Its shortcut, ++f12++ unless **Settings > Quick Terminal** names
another, shows it with one press and hides it with the next, from any
application. It has no menu bar; a right click reaches Settings, Check for
Updates, About and Quit. **Position** on the same page hangs it from the top
(the default), bottom, left or right edge, and `--quick-position` overrides
that for one launch. It spans its edge and reaches half way across the
display until you resize it by dragging the edge facing the rest of the
screen, which a line marks; it then keeps the size you left it at, apart from
the size waftty's other windows remember. **Length** and **Depth** set that
size, in percent of the display along the edge and out from it.

Add `waftty --quick` to your desktop's startup applications to have it ready
at login. Launching it again while it runs shows the running one.

- On X11, Windows and macOS waftty takes the key itself. If another
  application, such as another quick or drop-down terminal, already holds
  it, waftty says so; choose another key on the Quick Terminal page.
- On Wayland the desktop's GlobalShortcuts portal takes it, and the desktop
  may ask you to confirm or change the key. Where the desktop has no such
  portal, bind a desktop shortcut to `waftty --quick`, which shows the running
  quick terminal.

## Find

**Terminal > Find** searches the whole scrollback, with options for case,
whole words and regular expressions, and shows how many matches it found.
The search field offers your earlier searches.

## Selecting Text

Drag to select, double-click for a word, triple-click for a line. To select
more than the screen shows, turn the wheel while dragging, or drag past the
top or bottom edge: the view scrolls, faster the farther out the pointer is.
++shift++ and a click move the end of a selection, so you can also select the
first word, scroll, and ++shift++-click where the text ends. **Edit > Select
All** takes the whole scrollback.

## Copy Mode

**Terminal > Copy Mode** selects and copies text without the mouse, anywhere
in the screen and the scrollback. A cursor of its own starts where the
program's is, and a frame round the terminal shows the mode is on. While it
is, keys go to copy mode, not the program.

| Key | Does |
|---|---|
| Arrows, or ++h++ ++j++ ++k++ ++l++ | Move a cell or a row |
| ++w++ / ++b++ | Next / previous word |
| ++0++ or ++home++ / `$` or ++end++ | Start / end of the line |
| ++page-up++ / ++page-down++ | A screen up / down |
| ++g++ / ++shift+g++ | The oldest row kept / the program's cursor |
| ++v++ or ++space++ | Start or drop a selection |
| ++y++, ++enter++ or ++ctrl+shift+c++ | Copy the selection (the cursor's line without one) and leave |
| ++escape++ or ++q++ | Leave |

## Link Hints

**Edit > Open a Link by Keyboard** labels every link and file path on the
screen with a letter or two; type a label to open that link, as a Ctrl+click
would. **Copy a Link by Keyboard** copies it instead. ++escape++ leaves
without choosing, and ++backspace++ takes back a typed key.

## Saving Output

**File > Save Scrollback** writes everything the tab keeps, the oldest row
first, to a text file; **Save Selection** writes what is selected. A long
line that wrapped on screen comes back as one line. **Open Scrollback in
Editor** saves the scrollback to a file in the system's temporary folder and
opens it in the editor Settings name, or with the desktop's default
application.

A saved terminal holds only what the scrollback kept: a full-screen program
redraws its screen in place, and the oldest rows leave once the scrollback
is full. For a complete record of an agent's work, keep the agent's own log.

## Pasting

With **Ask before pasting several lines** on in Settings, a paste of several
lines or of control characters asks first; it is off by default. Pastes of up to 16 MiB reach the program as fast as it reads
them, as one paste: typing meanwhile follows the paste, and ++escape++ or
++ctrl+c++ stops it where the program has got to. A paste that can't be
sent says why.

## Shell Integration

When the shell marks its prompts and its commands' output (OSC 133) and says
which folder it is in (OSC 7), waftty knows where each command starts and
ends:

- **Previous Prompt / Next Prompt** scroll from one prompt to the next.
- **Select Last Command Output** selects everything the last command printed.
- New tabs and windows open in the folder the shell is in.

waftty carries the scripts that do this for bash, zsh, fish, nushell, xonsh
and PowerShell; `waftty --shell-integration SHELL` prints one. Add the line for your shell to
its startup file. Each runs only in waftty and leaves your prompt as it is.

=== "bash"

    ```sh
    # ~/.bashrc
    [ "$TERM_PROGRAM" = waftty ] && eval "$(waftty --shell-integration bash)"
    ```

=== "zsh"

    ```sh
    # ~/.zshrc
    [[ $TERM_PROGRAM == waftty ]] && eval "$(waftty --shell-integration zsh)"
    ```

=== "fish"

    ```fish
    # ~/.config/fish/config.fish
    test "$TERM_PROGRAM" = waftty; and waftty --shell-integration fish | source
    ```

=== "nushell"

    Nushell writes the marks and the folder itself, and has them on unless
    your config turns them off. `waftty --shell-integration nu` prints the
    two settings; in config.nu:

    ```nu
    $env.config.shell_integration.osc133 = true
    $env.config.shell_integration.osc7 = true
    ```

=== "xonsh"

    ```python
    # ~/.xonshrc
    if ${...}.get('TERM_PROGRAM') == 'waftty':
        execx($(waftty --shell-integration xonsh))
    ```

=== "PowerShell"

    ```powershell
    # $PROFILE
    if ($env:TERM_PROGRAM -eq 'waftty') { waftty --shell-integration powershell | Out-String | Invoke-Expression }
    ```

To check it works, run a command, then press ++ctrl+shift+o++: the command's
output should be selected. Without integration, the prompt commands say that
shell integration is off.

## Keyboard Protocol

Programs that ask for it (with kitty's keyboard protocol) get keys other
terminals can't tell apart, such as ++shift+enter++, ++ctrl+i++ apart from
++tab++, and key releases. Programs that don't ask get the classic xterm keys
they always had.

## Notifications from Agents

waftty alerts only when a program needs you, going by what the program
itself says:

- **Codex and Claude Code** report their status to the terminal (OSC 7501,
  the Program Status Protocol); nothing to set up. A permission prompt or a
  question in a tab out of view alerts; a finished turn does not.
- **pi:** copy [`waftty-status.ts`](https://github.com/danpozmanter/waftty/blob/main/extras/pi/waftty-status.ts)
  to `~/.pi/agent/extensions/`. Whenever an extension asks you something,
  such as a permission or a choice, the tab alerts.
- **mini-swe-agent:** put [`waftty_status.py`](https://github.com/danpozmanter/waftty/blob/main/extras/mini/waftty_status.py)
  in a folder on `PYTHONPATH` and run
  `mini --agent-class waftty_status.ReportingAgent`. Asking you to confirm
  its commands alerts.
- **Any program** can do the same: report `blocked` by OSC 7501, ask with
  iTerm2's `OSC 1337 ; RequestAttention=yes`, or ring the bell or post a
  desktop notification (OSC 9, 99 or 777), which mark a hidden tab:

    ```sh
    printf '\033]7501;state=blocked:app=deploy:kind=question\033\\'
    ```

A program that reports its status alerts through those reports alone, so
its bells and notifications do not mark the tab as well. A program that
posts one message as several kinds of notification, to reach whichever a
terminal reads, shows it once: a hidden tab does not repeat the notification
it showed last until you have looked at the tab. Settings >
Behavior turns these alerts off, and long command alerts apart from them;
see [Alerts](#alerts).

## Scripting

Scripts and agents can drive waftty from the command line. For example, to
run the tests in a split below and act on the result:

```sh
waftty run --label tests --split below -- make test
waftty wait tests || waftty capture tests | grep FAIL
```

| Command | What it does |
| --- | --- |
| `waftty run -- PROGRAM [ARGS...]` | Opens a pane running the program and prints its key. |
| `waftty wait PANE` | Waits for the pane's program to exit, and exits with its status. |
| `waftty capture PANE` | Prints the pane's screen; `--scrollback` prints everything it kept. |
| `waftty send PANE [TEXT]` | Types the text, or standard input, into the pane; `--enter` presses Enter after it, `--paste` pastes it. |
| `waftty list` | Lists every pane: its key, label, state, program and folder. |
| `waftty events` | Prints a JSON line each time a pane opens, changes or closes. |
| `waftty focus PANE` | Shows the pane. |
| `waftty close PANE` | Closes the pane. |

`list --json` prints the list as JSON. A pane's state is the one
[Activity](#activity) shows.

**Naming a pane.** Use the label `run --label` gave it, or the key that `run`
printed and `list` shows. Inside a waftty tab you can leave it out to mean
the pane you are in.

**Where `run` opens.** A new tab by default; `--split right` or
`--split below` splits the current pane, and `--window` opens a window. It
starts in the current folder unless `--cwd` names another, and `--title`
sets the tab's title. The focus stays where it was unless you add `--focus`.
The pane stays open after its program exits so you can read the output;
`close` closes it.

**Which waftty.** `--socket PATH` picks one. Otherwise a command run inside
a waftty tab talks to that waftty, and one run elsewhere talks to the waftty
started last. Each tab's `WAFTTY_SOCKET` and `WAFTTY_PANE` variables hold
its socket and its own pane key.

**Safety.** Only your user can reach the socket. Private tabs are out of
reach of every command. To turn scripting off, clear **Let scripts drive
waftty** under Settings > Behavior.

## Starting waftty

```sh
waftty --working-directory ~/dev/project     # the first tab starts there
waftty --title review -e codex               # the tab keeps this name
waftty --hold -e ./run-checks                # the tab stays open after it ends
```

`waftty --quick` starts the [quick terminal](#quick-terminal). Each launch
of waftty is a program of its own; `--single-instance` opens the window in
the waftty already started with `--single-instance` instead, with its folder,
program, title and `--hold`, so tabs move between all of those windows. Its
shells share that waftty's environment variables.
Every argument after `-e` is the program's own. `--hold` keeps the
program's last screen and adds the status it exited with; close the tab when
you are done. A folder or a program on the command line starts a new session
rather than reopening the last one.

## Links, Paths and Files

waftty recognizes links that programs mark with OSC 8, plus URLs, email
addresses and file paths in the text, including ones a long line wraps
across.

- Ctrl+click (Command+click on macOS) a link to open it. Right click it to
  open it, copy it, or copy an email address.
- Ctrl+click a file path (such as `src/main.gos:42:7` in a compiler error) to
  open it in the editor Settings name, at its line and column, or with the
  desktop's default application.
- Drop files on the terminal to paste their paths, quoted for the shell.

## Character Encodings

**Terminal > Set Encoding** switches the current tab between UTF-8 and other
encodings, grouped by region. The default for new tabs is in Settings.

## Signals

**Terminal > Send Signal** sends a signal to the job in the foreground of the
tab: Interrupt, Terminate, Kill and the other common ones by name, the rest
under **More**. Not available on Windows.

## Settings

**Edit > Settings** opens a window with six pages. Each value has a button
that puts it back to its default; only values that differ from the defaults
are saved, so the defaults follow your desktop.

- **General**: the shell, as a command line (empty runs your login shell,
  as a login shell on macOS; PowerShell on Windows), the starting folder
  (empty is your home folder), where new tabs open, the character encoding,
  whether new windows open at their last size or at the columns and rows
  set there, whether windows and tabs come back at the next start, and whether closing a running program asks first.
- **Appearance**: the font, its size and weight (empty uses the desktop's
  monospace font), ligatures, [font features and variations](#font-features-and-styles),
  the fonts and weight of bold and italic text, the color scheme, the cursor shape and
  blinking, bold text in bright colors, readability adjustment, padding,
  background opacity (below 100 percent the desktop shows through the
  terminal, where it blends windows), the scrollbar and its side, the menu
  bar, the tab bar, and the status bar and how often it refreshes.
- **Behavior**: scrollback lines, scrolling on output and typing, the
  characters a double click selects, copying on select, asking before
  pasting several lines, the bell (mark the tab, flash or sound),
  notifications, [alerts](#alerts) and how long a command runs before its
  end alerts, how [Processes](#processes) sorts, programs writing the clipboard (OSC 52; they can never read
  it), the editor for file paths (such as `nvim +{line} {path}`), on macOS
  whether Option is Meta, and on Linux whether keys go through the input
  method (see below).
- **Quick Terminal**: the shortcut that shows and hides the
  [quick terminal](#quick-terminal), the edge it hangs from, and its length
  and depth.
- **Tiling**: where [Tile Windows: Current Main](#tiling-windows) puts the
  main window and its share, the grid's columns, the gap between tiled
  windows, whether they stay tiled as windows open and close, and the saved
  arrangements.
- **Shortcuts**: every command's chords.

### Font features and styles

**Font features** turns a font's OpenType features on or off, separated by
spaces or commas: `ss01` or `+ss01` turns a stylistic set on, `-calt` turns
contextual alternates off, and `cv01=2` picks the second form of a character
variant. A coding font such as MonoLisa or Fira Code lists its features on
its site.

**Font variations** sets a variable font's axes by their tags, such as
`wdth=90 slnt=-5`; the weight comes from the font weight setting.

Bold text draws in the font's bold, 300 heavier than the font's weight, and
italic text in the font's own italic, or in its upright letters slanted where
it has none. **Bold font**, **Bold weight**, **Italic font** and **Bold italic
font** give each style a font or weight of its own.

Settings are saved in the configuration directory:

| Platform | Configuration directory |
|---|---|
| Linux | `$XDG_CONFIG_HOME/dev.gossamer.waftty` (default `~/.config/dev.gossamer.waftty`) |
| macOS | `~/Library/Application Support/dev.gossamer.waftty` |
| Windows | `%APPDATA%\dev.gossamer.waftty` |

In [portable mode](installation.md#portable-mode) the configuration directory
is `user/dev.gossamer.waftty` beside waftty instead.

Dialog text and controls follow the desktop's interface font size.

### Input Method

On Linux, an input method such as ibus or fcitx composes Chinese, Japanese
and Korean text, and every key waits for it, about a millisecond. **Use the
input method** decides whether waftty sends keys through it:

- **When it has more than keyboard layouts** (the default): waftty asks ibus
  (its preloaded engines) or fcitx5 (its profile) which engines are set up,
  and uses the input method only when one of them is more than a keyboard
  layout.
- **Always** or **Never**.

The choice applies at the next start. Programs in the tabs keep the
desktop's input method either way.

## Color Schemes

The built-in schemes are **System theme** (light or dark with the
desktop), **Light**, **Dark**, **Solarized Light**, **Solarized Dark**,
**High Contrast Light** and **High Contrast Dark**.

- **Edit Colors** opens the current scheme's colors; OK saves them as a
  scheme by the name you give it.
- **Import Scheme** reads iTerm2 (`.itermcolors`), Windows Terminal
  (`.json`), xfce4-terminal (`.theme`) and base16 (`.yaml`) schemes.
- **Open Schemes Folder** shows the folder scheme files live in.

A scheme file is `scheme-NAME.toml` in the configuration directory:

```toml
name = "Night Sky"
appearance = "dark"          # "light" or "dark": the window around the terminal
foreground = "#d8e7f2"
background = "#0c1824"
cursor = "#74c6f4"
selection = "#1f4d70"
selection_text = "#ffffff"
ansi = [
  "#0c1824", "#e06c75", "#98c379", "#e5c07b", "#4bb7ee", "#c678dd", "#56b6c2", "#d8e7f2",
  "#3b5368", "#ff7b86", "#b5e890", "#ffd88a", "#86cff5", "#de9bf0", "#7fd8e2", "#ffffff",
]
```

## Updates

**Help > Check for Updates** asks GitHub for the latest release. When it is
newer than the waftty running, Download opens its page; otherwise waftty says
it is up to date. waftty checks only when asked.

## Custom Shortcuts

The Shortcuts page of Settings writes `shortcuts.toml` in the configuration
directory, which maps a command id to a chord or a list of chords; an empty
list removes a command's shortcut. waftty refuses chords the terminal needs,
such as a bare letter, Ctrl with a letter, or Alt with a letter, and says
which entries it could not use.

```toml
"tabs.next" = ["Ctrl+Tab", "Ctrl+Shift+Right"]
"view.fullscreen" = []
```

Every command can be rebound, including Undo, Redo and Cut in waftty's text
fields and the toolkit's Toggle Inspector. The Send Signal and Set Encoding
entries (`terminal.signal:15`, `terminal.encoding:KOI8-R`) can only be bound
in the file. A command bound to Ctrl+Shift+C, Ctrl+Shift+V, Shift+PageUp or
Shift+PageDown takes the chord from the terminal's own copy, paste and
scrolling.
