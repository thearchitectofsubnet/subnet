# subnet

```sh
d=$PWD/subnet
[ -d "$d" ] || {
  printf 'Clone subnet into %s? [Enter = yes, or type another folder] ' "$d"
  read -r a; d=${a:-$d}
  git clone https://github.com/CogitoGITHUB/subnet.git "$d"
}
cd "$d" && ./subnet install
```

subnet is one person's computing system, grown on a phone and made to hold
together under real constraints (Termux and proot-Arch Linux, no systemd, no
real root). Everything operational lives in `subnet-engine/`: a shell, a package
manager, a document notation, an editor, a terminal multiplexer, a web
interface and an orchestrator for AI agents. The rest of the repository is the
thinking that produced it - the `.org` pages at the root are the philosophy,
`subnet-engine/` is the code that has to survive contact with a real device.

The design laws are written down in `subnet-engine/AGENTS.md`. In short: every
operation narrates what it does and why; AI is a first-class operator from day
one (one JSON surface for CLI, MCP, skills and plugins; read is free, mutate
needs a human); names say what the thing does; and nothing is finished until
it is finished, with a commit hash beside it.

This page is the map and the base for tutorials: for each tool it says what it
is, how to start it, the commands that matter and a small example. Deeper
reference lives in each tool's own `README`.

## Primary: AI mode, orchestration, linguistics

Three things are primary points of this console — they come first, they are
always on, and everything else is built around them:

- **AI mode, everywhere.** One shared panel (`tui_core/ai_panel`, F12 on any
  hosted screen, `a` in the shell) with the screen's own context filled in.
  User-typed `/action <name> <arg>` drives the screen it sits on —
  confirm-first, nothing runs on AI text alone. First `i` prefills the
  prompt scaffold (Subject, Expectations, Suggestions, Context, Contracts
  from `.runfile/contracts`). Conversations save as book pages under
  `.runfile/agent/conversation/`.
- **Orchestration.** The orchestrator is the wiring between agents and
  tools: one command surface (`orchestrator ...`), a member bus, sessions,
  approvals, audit. New capabilities join as members, not as side doors.
- **Linguistics (PLI), automatic everywhere.** The linguistics engine is a
  primary, always-registered member of the orchestrator — not an add-on.
  It checks automatically: every prompt in the AI panel is checked before
  it sends (suggestions shown, second enter sends as-is), every completed
  answer is checked when it lands (`/fixa <n>` applies, `/rejecta <n>`
  keeps), and every orchestrated message is checked on send (sent
  unchanged, suggestions reported back). Originals are never silently
  rewritten; accepted fixes teach your profile (`console linguist`:
  check, learn, accept, reject, due, terms). It works fully offline —
  local rules and your learned words, no AI needed.

The editor is part of it too: in the AI panel, `space x` or `/edit <path>`
opens the file in the Helix boxes editor (the host suspends, Helix draws
with its boxes UI and your theme, the host resumes after; edits land on
disk and the next book save writes a new page). `/read <path>` loads a file
into the prompt (bare `/read` reloads the last edited file) so the AI can
work on its current contents. From the shell, `space x` opens the same
editor standalone (`console editor`); the face lives in
`tui_core/editor_face`.

## The two load-bearing layers: PLI and the one TUI

Two things carry more weight in this system than any single tool below, so they
get stated before the map: **PLI (Personal Linguistic Intelligence)** and
**the one TUI** - one shared language service, and one shared terminal host
that every screen lives on. The full designs are in
`running master plan.run` (PLI chapters, Live Configuration Engine chapters)
and the never-break rules in `subnet-engine/engine-console/ARCHITECTURE/ARCHITECTURE.run`.

### PLI - Personal Linguistic Intelligence

PLI is one shared linguistic service for the whole system - shell, TUI,
editor edges, the AI screen, notes and `.run` documents all use the same
service, registered as a component of the Live Configuration Engine instead
of each app growing its own spellchecker. It teaches rather than rewrites:
the original text is always preserved, and a suggestion arrives with its
explanation and context, for the user to accept or refuse. Feedback strength
is graded by surface and profile - passive, suggestive, active, educational,
analytical - and a learning loop records original / suggestion / explanation /
context / decision in local pointer stores, so vocabulary gaps become spaced
repetition instead of repeated mistakes. Its modules cover dictionary,
grammar, semantics, vocabulary, expression and translation (English and
Japanese first).

Inside runfile the split is strict: *notation validity* (the parser's job)
and *language quality* (PLI's job) are separate validities. PLI derives a
terminology registry from the tree's own `name:` declarations and `<<name>>`
link graph, and reports duplicate, conflicting or ambiguous definitions as
`.run` pages. A suggestion never silently overrides a notation contract or
the user's own terminology - language changes apply only through an engine
transaction (preview, permission, backup, rollback). PLI is local-first,
works manually with AI off, and its backends are interchangeable - no
single-provider dependency.

Status: built as `console linguist` (`src/linguistic.run`): five feedback
modes (passive to analytical), a local core dictionary, grammar/confusion
rules with explanations, a saved profile (learned words, seen counts,
accept/reject decisions) driving the learning loop, a terminology report
over the tree's `name:` declarations, and Japanese detection. In the AI
panel, `space l` runs a language check on the prompt and `/fix <n>` /
`/reject <n>` apply or record each suggestion — originals untouched. The
orchestrator registers it as its `linguist` service member, and the live
registry carries it as the `linguistic` component. The design above
remains in `running master plan.run`; the condensed law ("linguistic
intelligence is shared and advisory") is in `ARCHITECTURE.run`.

### The one TUI - one host, live reload by trigger

The console is literally one Cargo package (`console`), and every terminal
screen is built on one shared host library, `tui_core`: a single owner loop
(`run_hosted`) owns the terminal - 500 ms poll, then tick, draw, key - so no
screen runs a private event loop of its own. Screens implement a small
hosted protocol: versioned serde checkpoints (`Checkpointable`) so a screen
resumes where it left off after a reload, crash or restart; an
`on_settings_changed` fan-out so theme and settings changes reach live
screens; and AI hooks (`ai_context` / `ai_action`) so the AI mode can see and
drive every hosted screen. AI answers, shell output and files share one
`.run` block renderer in `tui_core`. On top of the hooks sits the shared AI
panel (`tui_core/ai_panel`): F12 opens it as an overlay on any hosted screen
with that screen's `ai_context` filled in, and a user-typed
`/action <name> <arg>` prompt runs the screen's `ai_action` — confirm-first,
nothing runs on AI text alone. Pressing `i` to type prefills a prompt
scaffold (Subject, Expectations, Suggestions, Context, Contracts) from the
screen context and the `.runfile/contracts` rows found walking up from the
cwd; saved conversations are book pages (one chapter per turn) under
`.runfile/agent/conversation`, beside those contracts.

Reload is explicit, never watched: pressing F5, running `console tui reload`,
or dropping the reload pointer rebuilds the live screens in place, in three
classes - data only, screen rebuild, or core/host rebuild. There are no
watchers anywhere in the system. Already on the host: the package-manager
progress screen, the dotfiles manager, explore-config, explore-regex and
system-dashboard; the remaining screens migrate onto it screen by screen.

## The repository

- `subnet-engine/` - the ecosystem: the console, runpm, runfile, the editor, zellij,
  the web interface, the orchestrator, and the Android apps it runs inside.
- `subnet-engine/Android/` - the phone apps the Linux runs in: `omalauncher` (the
  launcher and home screen), `buddy-android`, `opencode-mobile`, `wmkeyboard`.
- `0.*`, `1.*`, `Shaping My Business/`, `neomacs/`, `universe/` - the written
  work: strategy, self-mapping, the continuum. Not code.
- `ai-architecture/` - notes on the AI layer.

## The critical software

`subnet-engine/engine-console/cli/runpm/manifests/critical/` is the small manifest `subnet-engine/install.sh`
installs by default (press Enter within five seconds to ask for the full
ecosystem instead). It holds symlinks to seven packages:

- `console` - the shell (a Nushell fork) with its screen, entry, server and
  settings TUI.
- `runtree` - the tree file manager (a broot fork).
- `console-orchestrator` - the agent orchestrator: sessions, bus, ledger,
  approvals, audit, budgets, harnesses and an MCP server.
- plus `runfile`, `editor`, `zellij` and `web-interface`, the tools the shell
  leans on.

The three pillars are the console (where you work), runtree (where you find
things) and the orchestrator (where agents work beside you).

## The tools

### console - the shell

What it is: a Nushell fork. Structured data in, structured data out: every
command speaks typed values (tables, records, lists) instead of plain text,
and the same data can be piped, filtered or turned into JSON. Its own TUI
(`console-screen`) draws boxed command/output pairs - rounded frames for an
idle box, thick ones for the focused box - in two modes: visual (the default;
keys move and act) and write (`i` to type, `esc` back). `space` is the leader:
a pending chord opens the keys menu, built from the keymap so it only offers
what can run here. Inside zellij the menu opens as a floating `fzf-tui`
picker (type to narrow, `enter` runs the entry); without zellij, as the
in-shell overlay. It hosts the AI mode too (`a` opens it, in visual mode).

Start it:

```sh
console            # the shell
console-entry status   # what is installed
console-entry screen   # the multiplexer (zellij) around it
```

Key commands:

```sh
ls | where size > 1mb            # filter a table
ls | get name                    # one column
open file.json | get users.0     # read structured data
ls | to json                     # emit JSON
^bash -c "..."                   # escape to plain bash
```

Key habits (visual mode):

```text
i / esc                  # write mode / back to visual
space                    # the leader menu (the next key picks a command)
space e                  # runtree; also space g git-tui, space p rmp,
                         #   space b hcom, space h ssh-manager, space d finder,
                         #   space y shell history, space t tuicr, space c ghgrab
                         #   (each entry appears only when it is installed)
space j / space w        # jump to a folder / open the website
space f                  # a floating pane (space 1-3: todo, journal, notes)
u                        # the settings pane
a / o / q                # AI mode / open opencode / quit
```

Example - the five largest files under a folder, as a table:

```sh
ls **/* | where type == file | sort-by size --reverse | first 5
```

`console-entry` is the console's front door for builds and services: `status`,
`live NAME`, `dev NAME`, `update [--dry]`, `apply`, `serve`/`stop`,
`devmode on|off|toggle|status`, `screen`, `edit`, `editor`, `state`,
`settings`, `deverrors [clear]`.

### runfile - the .run notation

What it is: the page notation and the engine that reads it. A `.run` file is
plain text made of named blocks that nest (`chapter`, `paragraph`, `code`,
`table`, `contract`, `answer` ...). One source is read many ways: as boxes,
as rich text, as plain text, as JSON, by checks and by a database. The editor,
the website and the orchestrator all build on the same crate, so they agree
on what a page means.

Start it:

```sh
runfile --help        # the command list
runfile FILE          # open FILE in the editor
runfile view FILE     # render a page in the terminal
```

Key commands:

```sh
runfile parse FILE          # check the syntax
runfile view FILE           # draw it
runfile view FILE --json    # the same page as JSON
runfile index FOLDER        # index a folder of pages
runfile links FILE          # links and backlinks
runfile todos FILE          # todo blocks
runfile dashboard FOLDER    # every page at a glance
```

Example - prove a page round-trips, then read its todos:

```sh
runfile roundtrip page.run
runfile todos page.run
```

The notation's full reference is `subnet-engine/engine-console/core/runfile/README.run`.

### runpm - the package manager

What it is: the one package manager of the ecosystem (binary `runpm`), and the
only sanctioned way to build and install anything here. Its manifests are
themselves `.run` files: each package names its identity, origin, forge stages
(the cargo commands), what it delivers and how to prove it. `runpm` opens a
ratatui interface over the engine; the same engine is `subnet-pm` on the
command line.

Start it:

```sh
runpm               # the TUI
runpm --help        # the command line
```

Key commands:

```sh
runpm status PROFILE LOCKFILE        # what is installed, with held marks
runpm plan SPECSDIR                 # show the install plan
runpm apply SPECSDIR                # show the plan; changes nothing
runpm apply SPECSDIR --confirm      # apply it (the gate)
runpm update VAULT LOCK PROFILE      # check every locked package
runpm verify VAULT LOCK PKG         # re-check one against its pin
runpm rollback PROFILE N            # go back to generation N
runpm why LOCK MAN PKG              # why is this package declared
```

Example - see what a manifest would install, then do it:

```sh
runpm plan runpm/manifests/critical
runpm apply runpm/manifests/critical --confirm
```

### runtree - the tree file manager

What it is: a broot fork, the console's file browser and launcher. It shows
a tree you can search and filter, previews files, and runs verbs (open, edit,
copy, delete) on the selection. Panels can sit on any side of the screen.

Start it:

```sh
runtree            # browse the current folder
runtree /some/dir  # start somewhere else
```

Key habits:

```text
type a few letters   # fuzzy-filter the tree
enter                # open the selected file / enter a folder
alt-left/right/up/down   # move the panel stack to another side
:                    # the verb line (e.g. cp, rm, edit)
```

Example - find a file by name without leaving the tree: start `runtree` at a
project root, type part of the name, and the tree narrows to the matches;
`enter` opens the one you want.

### runtd - the editor

What it is: the terminal editor for `.run` pages and ordinary text. It is
being rewritten into Rust: the hot path (every keystroke), the face (ratatui)
and the widget view are Rust today; the document meaning, routes and commands
are still Racket. It journals every edit, so nothing is lost, and it can put
the tree back at a checkpoint. `runtd ai` is its AI command.

Start it:

```sh
runtd FILE          # open a file (README.run or README.md when none)
runfile FILE        # the same, through runfile's front door
```

Key commands:

```sh
runtd update             # compile and test
runtd test --level N     # tests at level N or below
runtd record NAME KEYS   # record a test from a real run
runtd docs               # write the tutorial from the recorded flows
runtd ai --block 3 explain this
```

Example - record a flow and turn it into documentation:

```sh
runtd record open-file j j k
runtd docs
```

The editor's reference is `subnet-engine/engine-console/editor/README.run`.

### zellij - the multiplexer

What it is: the terminal multiplexer the console runs inside (a zellij fork
built with the web-server capability). It keeps panes, tabs and sessions, and
its session list is what the web interface's terminal panel attaches to. It
also grows an AI pane (`zellij-ai`) that speaks the same ACP boundary.

Start it:

```sh
zellij                # a new session
zellij -s work        # a named session
zellij list-sessions  # what is running
zellij attach work    # come back to one
```

Key habits:

```text
ctrl-p / ctrl-n     # previous / next pane
ctrl-t              # new tab
ctrl-o              # session actions (detach, rename, layout)
ctrl-q              # quit
```

Example - keep a build in one pane and the logs in another: start
`zellij -s build`, run the build, `ctrl-p` to a second pane, tail the log,
then detach with `ctrl-o d` and `zellij attach build` later.

### web-interface - the site and terminal in a browser

What it is: the console's website. A page draws the mind map of one folder's
index on a canvas, beside a terminal panel that runs the same zellij sessions
the shell uses. The bridge is Rust compiled to wasm, so the browser reads
`.run` pages with the same runfile code the editor does. console-server is the
one origin for it: it serves the folder and answers the page and index queries
over its socket - `load`, `links`, `backlinks`, `names`, `marks`, `rules`,
`facts`, `cards`, `routines`, `coverage`, `dashboard`, `practice`, `resolve`,
`embed`, `broken` - so the site, the shell and every tool read the same data.

Start it:

```sh
console-server serve     # serves subnet-engine/engine-console/web-interface at 127.0.0.1:8080
```

Then open `http://127.0.0.1:8080` in a browser. `CONSOLE_SERVER_PORT`
overrides the port. The page's data comes from the same origin: `index.db`
for the index, `theme`, `file`/`raw` for page text, `bridge.wasm` for the
bridge.

Example - point the site at a folder and reload:

```sh
(printf 'load /root/subnet/subnet-engine\n'; sleep 20) \
  | socat - UNIX-CONNECT:$HOME/.local/state/console/server.sock
```

Details are in `subnet-engine/engine-console/web-interface/README.run`.

### console-orchestrator - the agent orchestrator

What it is: one package that runs and coordinates the console's agents -
their sessions, tasks, the messages between them, and the policy that decides
what each one may do. State is JSON with a fixed key order in one folder;
the history is an append-only ledger; dangerous actions wait in an approval
queue; every action is chained into an audit log; budgets cap spend; a kill
switch stops everything at once.

Start it:

```sh
console-orchestrator store path   # where its state lives
console-orchestrator mcp tools    # the MCP tool names it answers
```

Key commands:

```sh
console-orchestrator agent register w1 --kind worker --session main
console-orchestrator agent spawn w1 --session main --route default --prompt "fix the test"
console-orchestrator agent status          # what is alive
console-orchestrator send w1 w2 hello      # one message
console-orchestrator inbox w2             # what waits for w2
console-orchestrator approval list         # what waits for a person
console-orchestrator approval allow 1 --by person
console-orchestrator audit check          # has the chain a gap
console-orchestrator budget charge day 2500
console-orchestrator kill set "stop everything"
```

Example - start an agent, watch it, stop it:

```sh
console-orchestrator backend define opencode "opencode run" arg
console-orchestrator agent spawn w1 --session main --route default --prompt "summarize store.rs"
console-orchestrator agent logs w1
console-orchestrator agent stop w1
```

The full command list and the file map are in
`subnet-engine/console-orchestrator/README.run`; the design is `plan.run` next to it.

## Plans

### AI mode

One interface, everywhere: **ACP** (the Agent Client Protocol, JSON-RPC over
stdio, `opencode acp` as the reference agent). The UI is the client and owns
the terminal; the agent never draws. One shared crate,
`console-ai-client`, does the protocol so no UI re-implements it.

- **The client** - `subnet-engine/engine-console/src/console_ai_client`: spawns the
  agent, frames JSON-RPC, types the ACP messages, queues events, answers
  permissions and keeps the transcript. The transcript serializes to runfile
  blocks.
- **The panel** - `subnet-engine/engine-console/src/tui_core/ai_panel.run`: one
  session core for the shell panel and the F12 overlay on every hosted
  screen (`console_screen/ai.run` is its shim). Opening it fills in the
  screen's `ai_context`; `/action <name> <arg>` typed by the user runs that
  screen's `ai_action`. First `i` in insert mode prefills the scaffold
  (Subject, Expectations, Suggestions, Context, Contracts) from the context
  and the `.runfile/contracts` rows walking up from the cwd.
- **AI blocks in runfile** - `prompt`, `answer`, `thought`, `tool`,
  `permission` blocks plus an `ai` filetype, so a conversation is a page:
  saved, indexed, shown in the dashboard, rendered the same by every UI.
  Saved conversations are book pages (`Transcript::render_book`: title
  `kind: book`, one `chapter` per turn) under `.runfile/agent/conversation`,
  beside `.runfile/contracts` — the same directory mechanism the runfile
  renderer uses for contracts.
- **`runpm ai <github-url>`** - clone the repository, draft a `.run` manifest
  for what it builds, apply it through the package manager, and prove the
  installed binary runs. A failed apply goes back to the backend with its log,
  at most three attempts. `runpm ai diagnose` reads the last failed apply log
  and asks what failed and how to fix it. Backend: `opencode run "<prompt>"`,
  model overridden by `RUNPM_AI_MODEL`; drafts land in
  `runpm/manifests/subnet-ecosystem/NAME.run`, the log in
  `~/.local/share/state/ai/last-apply.log`.
- **AI modes in the tools** - every hosted screen (F12 overlay with the
  screen's context and typed `/action` drive), the shell (`a` from visual
  mode: answer, permission, status and prompt boxes), the editor
  (`runtd ai`, with a diff approval before anything is written) and the
  dashboard.

The plan and its phases are `subnet-engine/engine-console/ai/ai-mode-plan.run`.

### The orchestration system

`console-orchestrator` (design in `subnet-engine/console-orchestrator/plan.run`,
harvested feature by feature from twelve upstream systems into one package):
one bus, one ledger, one policy, one CLI, one MCP surface and one binary.

- **Sessions** - agents register on the bus under a handle, get a session and
  a route; a session can own a worktree and a group.
- **Approvals** - a dangerous action waits in a queue until a person allows
  or denies it, once, and the answer survives a restart.
- **Audit** - one entry per action, each naming the entry before it, so a
  removed entry breaks the chain (`audit check` finds the gap).
- **Budgets** - a cap per bucket (day, run ...), charged as work spends and
  printed as what is left; routing decides which backend a role goes to.
- **MCP server** - the same operations exposed as MCP tools over stdio, with
  the same JSON shape as the CLI and runfile (`mcp tools` lists the names).
- **Kill switch, loops, durable runs** - one file stops every agent at once;
  loops repeat a round until a check passes; runs checkpoint, resume and
  replay.

Milestones `N0`-`N9` are the near plan (skeleton, bus, ledger, policy and
audit, sessions, loops, durable runs, spend and routing, harness backends,
libraries); `S1`-`S3` are the later multi-machine plan (engine, mesh,
deployment).

## Building and installing

Through the package manager only - never cargo by hand:

```sh
cd core
./install.sh
```

`install.sh` builds `runpm`, records it, then asks which manifest to open:
press Enter within five seconds for the full ecosystem, or let it fall back to
the critical set. On the command line afterwards:

```sh
console-entry status
console-entry update --dry
console-entry apply
```

## Where to read more

- `subnet-engine/AGENTS.md` - the design laws and build rules.
- `subnet-engine/ai-starting-point.md` - paths, build rules and how to work here.
- `subnet-engine/engine-console/core/runfile/README.run` - the `.run` notation.
- `subnet-engine/engine-console/editor/README.run` - the editor.
- `subnet-engine/console-orchestrator/README.run` and `plan.run` - the orchestrator.
- `subnet-engine/engine-console/cli/runpm/manifests/` - every package, `critical/` and `subnet-ecosystem/`.
