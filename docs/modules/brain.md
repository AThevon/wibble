# Brain

Module id `brain` (`src/modules/brain/`).

## What it does

The brain is Wibble's optional AI. It is **off by default**, and the jelly
and its helpers stay whole without it: nothing nags you to turn it on.
The welcome offers it once, right after how much it does ("Not now"
chosen, or "As it is now" when it has one): who answers can be chosen
there, the brain then on with that one, and the rest (the model, the key)
done here.
Turned on in Settings › AI › Brain, the same creature:

- **answers** what you ask, without opening an app: in the **Ask** field
  at the top of the pocket, after the pocket's shortcut from any app
  (**Control-Option-Space** at first: the pocket opens with the field
  ready), or in the **Talk** place of
  its window (the window's nav then shows Talk and Settings). The answer
  comes out where you asked: in the pocket's chat when the pocket holds
  one and in the big window when you asked there, word after word; in its
  speech bubble from the Ask field, whole, grown out of three dots that
  bounce while it comes, with its paragraphs and lists, up to ten lines
  in a bubble that widens for it. It stays until you had the time to
  read it while at the Mac (a click puts it away sooner), and nothing
  done meanwhile loses it: covered by the pocket or a window, it shows
  again once they go back in. The engine is asked for short paragraphs
  past two or three sentences; one that still writes a block of three
  sentences or more (past 320 letters) is shown parted at its sentences, two or three a
  paragraph, in the bubble, the chat and the big window alike (lists,
  code and tables stay as written; copied, the answer is as it came).
  An answer that grows long (in the pocket's chat or the big window, about
  three lines or 220 letters, or with a list, code or a table; in the
  bubble, past ten lines, or with code or a table) carries on in the big
  window as soon as it is
  long, the bubble and the pocket going back in as the window comes out
  of the jelly's head; or, with **Long answers** set to stay small, its
  start stays where you asked with **Read it all**. While it thinks, the
  jelly shows its three dots. The big window is always a step away: **Big
  window** in the pocket's chat, **Talk with Wibble** in the creature's
  menu, or the pocket's shortcut with **Shift** added
  (Control-Option-Shift-Space at first). An answer, or a question of
  yours, can be copied: selected with the mouse in Talk (Cmd+C, or the
  right-click menu), or whole with **Copy message** from a right-click
  on it, in Talk and in the pocket's chat; nothing is copied unasked;
- **understands what you do** through what its helpers show: each question
  goes with the cards and glances of the pocket (battery, timer, agenda,
  network...) as plain text;
- **acts after you say yes**: it may propose one of the helpers' actions
  (start a focus timer, keep the Mac awake...). The question comes out in
  its bubble with **Yes** and **No** (or at the end of the conversation
  in Talk); nothing runs until you say yes, and an unanswered question
  goes away after two minutes. It can only propose an action a helper
  offers right now, by its id; anything else is ignored. The question is
  Wibble's, made from the action itself, never the AI's words: the
  helper's name, the action, the side a switch goes to, what a card's
  button acts on ("Keep awake: turn it off?", "Reminders: Done, “Call
  the bank”?"). At your yes, Wibble looks again: if the helper no longer
  offers exactly that (the switch was turned by hand, the card shows
  another reminder), it says so and does nothing;
- **sets a watch when you ask to be told later** ("tell me when my
  Claude quota reaches 98%", "préviens-moi quand la batterie est
  chargée"). The AI cannot watch, wait or speak later by itself, and its
  prompt says so: it may only propose one rule of the Watches catalog
  (`watches.md`), as `{"watch": {...}}`. Wibble reads that rule strictly
  (an unknown kind, a missing or mistyped parameter, a number out of
  the kind's range: nothing is asked, and a line says nothing is set),
  then asks you in its own words made from the rule ("Shall I watch for
  this: Claude Code quota at 98%?"), **Yes** or **No**. Nothing is set
  before your yes; after it the rule goes to the Watches module, and
  Wibble says "Set" only once that module shows the watch among its own
  (else "That did not take: nothing is set"). The AI has no part in the
  checking and no cost. "In 20 minutes" counts from your yes, to the
  minute that follows, and the question says both ("in 20 min, at
  5:20 pm"); a time already past today is said set "for tomorrow". Its
  prompt forbids saying "I'll tell you" without such a block, and asks
  it to say plainly when nothing of the catalog fits (or which service
  to turn on). That is a request to the model, so the code checks too:
  an answer that says it will tell, warn or remind later without a
  watch block gets a line of Wibble's after it, "(I set no watch just
  now: I won't tell you by myself.)". The check knows a few plain turns
  of phrase in English and French, not every way to promise;
- **remembers you**, frugally (see Memory below);
- **keeps your conversations** on this Mac (see Conversations below);
- **says what stands in its way** in plain words with the fix: the Mac
  offline, nobody chosen to answer yet, Ollama not installed, not open or
  without its model (each pointing to the guide of AI › Brain), LM Studio
  not started, an API key refused, a quota
  or Claude Code's usage limit reached, a model the server does not know,
  Claude Code wanting you to sign in, a question that took too long. The
  note shows in the conversation led by a small dot, and is never sent
  back to the engine as something it said;
- **says its remarks its way**: when the wibble says something on its
  own (a timer done, the network back), the brain may say it again in
  its own voice, within the same limits as any remark (Settings › Wibble ›
  Character › how often it talks).

It answers in your language, in the voice of the kind of wibble on your
desktop (`src/modules/brain/voice.rs`): the jelly bubbly and quick, the
caillou shy and a little clumsy, the tiggy an impatient player, the melow
lazy and laconic (never indifferent: it gets up for a battery running out
or a late reminder), the sprig gentle and caring. Each voice is its kind's
identity line, its rhythm, its words, what it never does, how it gives
good and bad news, and its eight reference lines, written by hand in
French (tu and vous) and in English, shown to the engine as examples of
the tone only (with Character Subtle, only its four plainest: the Mac's
state, bad news, a late reminder, what it cannot see, to be said plainer
still). The voice colours how it
says things, never what: every kind keeps the facts whole, never genders
you in French, and keeps the same data block and the same yes asked
before any action. Its voice also says how its answers look, as it
comes: short (one to three sentences), never an emoji, a catchphrase in
every answer or a sound written out, no heading, no list unless it
helps.

The system prompt is in two parts (`prompt::system`). Its voice, which
you may write anew (**How it speaks**, below): who it is, how it speaks,
its lines for the tone, and those style rules. Then the rules that stay,
never shown to be edited and always sent: the facts whole (a figure or
a time never rounded), the data block untrusted, any action asked first,
the format of a watch and of a thing to remember, nothing run by itself.
With a text of yours, it goes in place of the first part, its style
rules yours to keep or change (lists, emoji: the bubble lays out a list
with its marks and keeps each emoji whole, a flag or a family of several
characters too), and a line tells the engine the rules after it hold
whatever it says. With none, the prompt is word for word the one it
always was (`tests.rs` keeps that one to compare). In French it says
"tu" unless Settings › General › Language says "vous" (the lines it keeps
about you follow, the ones kept before stay as they were). What it says
by itself is in its kind's voice too, written by hand: "Thinking…", the
empty chat, done, left, remembered, not kept, asking to remember, now
or later (`src/i18n/voices/`); its troubles and errors are the same for every
kind, said tu or vous.

## The engines

Settings › AI › Brain › **Who answers**: the three engines stacked on the
page, in this order, each with a line that says what it is and, at its
end, what Wibble finds of it on this Mac (see **Turned on for the first
time** below). Claude Code is offered last and is never picked in your
place (a brain already set to it keeps it).

- **A local model**: Ollama (`http://localhost:11434/v1`, `llama3.2`), LM
  Studio (`http://localhost:1234/v1`), or Other. Nothing leaves the Mac
  (unless Other names another machine, over `https://` only; the page
  then says the address it goes to instead of "on this Mac").
- **An API key**: Anthropic (its OpenAI-compatible endpoint,
  `https://api.anthropic.com/v1`, model `claude-sonnet-5-5` unless you write
  another; its own Messages API for an answer with **Search the web** on,
  see below), OpenAI (`https://api.openai.com/v1`, `gpt-5-mini`), or Other
  (any OpenAI-compatible address and model).
- **Claude Code**: the coding assistant's own command-line tool, run as
  you installed it, with the **Model** you choose (Auto at first: one
  fitted to your Claude plan, see below), never the default model of
  your own Claude Code. Wibble never reads or touches its login:
  the tool signs in as it always does, on your plan. Wibble looks for it
  where installers put it (`~/.local/bin`, `~/.claude/local`,
  `/opt/homebrew/bin`, `/usr/local/bin`, `~/.npm-global/bin`, `~/.bun/bin`,
  `~/.volta/bin`), then asks your login shell (`$SHELL -lc 'command -v
  claude'`, four seconds at most, not in a safe boot). The page says where
  it found it, or that it is missing, with **Look again**. Each question
  counts toward your Claude usage, and Anthropic may change what Claude
  Code allows: the page says so.

Wibble is not affiliated with Anthropic, nor endorsed by it; the page
says so while nobody is chosen yet and once Claude Code is picked.

### Turned on for the first time

Turning the brain on does not pick an engine blindly. With the brain's
page on view, Wibble looks at this Mac once, on a thread, and the three
options say what it found:

| Option | Said at its end | When |
|---|---|---|
| A local model | **ready** | Ollama runs and holds the model |
| | **model to download** | Ollama runs without the model |
| | **Ollama to open** | Ollama is installed, its server not answering |
| | **Ollama to install** | neither its app nor its command is there |
| An API key | **key saved** / **key needed** | a key of the preset is in the Keychain, or not |
| Claude Code | **found on this Mac** / **not found** | a `claude` in one of the usual places, or not |

Then only what works already is picked for you: **a local model** when
Ollama is ready (nothing leaves the Mac), else **an API key** when one is
saved. The line under "Who answers" says it was picked and that you may
choose another. **Claude Code is never picked for you**: found, it is one
click away, third, with no logo and the line that says Wibble is not
Anthropic's. When nothing works yet, none is chosen: the page says so,
each option says what it needs, and a question asked meanwhile gets
"I have nobody to think with yet. Choose who answers in AI › Brain".
Nothing is sent anywhere until one is chosen (Privacy says so too).
**Check again**, under the three, looks at this Mac anew without leaving
the page (Ollama or Claude Code installed meanwhile): the options say
"looking…" for a moment, then what was found, and what works by then is
picked as above.

A brain already set keeps its engine: one that was on, or set to
something else than a brain comes with (`engine_set` in its settings,
read as chosen for those). Two cases of settings saved before
`engine_set` existed cannot be told from a brain never set, and get the
step again:

- Claude Code with the brain off and nothing of Claude Code ever read or
  chosen (no plan read, no account, no model picked): an older Wibble
  wrote Claude Code there as what a brain came with, so it is not taken
  for the user's choice. Someone who did choose it and turned the brain
  off before ever asking finds it one click away.
- A local model in Ollama exactly as it comes (no model name written),
  the brain off: picked again by itself if Ollama is ready when the brain
  is turned on, else to be chosen again.

What the look does, and does not:

- **Ollama**: the names `/Applications/Ollama.app`,
  `~/Applications/Ollama.app`, `/opt/homebrew/bin/ollama`,
  `/usr/local/bin/ollama` and `~/.local/bin/ollama` are looked for (no
  file is opened, nothing is run), and its server on this Mac is asked
  which models it holds (`GET http://localhost:11434/api/tags`, through
  the Mac's `curl`, two seconds at most, plain HTTP to `localhost` only,
  past any proxy the app was started with: `--noproxy`, as for a question
  to a local model).
  A model is held under its tag, `latest` when none is written. Ollama
  installed elsewhere (another folder, MacPorts, nix) is not seen until
  it runs, which is why the page says "not found", never "not installed";
  a server that takes more than two seconds to answer, or another program
  on that port, reads as "not open".
- **Claude Code**: a `claude` in the places listed above, by name. It is
  not run and its login shell is not asked: that happens only once it is
  the engine. One installed where only its login shell finds it (npm
  under nvm, asdf, fnm) therefore reads "not found" here, and is found
  once Claude Code is chosen.
- **When**: only with the brain on and its page on view (`Host::page_shown`):
  when the page opens with a look older than five seconds, when the brain
  is turned on, a local model chosen or its name changed there, at **Check
  again** (which says "Looking again…" for a moment, so a look that finds
  the same still shows), and after **Open Ollama** every two seconds, ten
  times at most, until it answers. Never while the page is closed, never while a model is
  being downloaded, and nothing is ever started, opened or installed by
  the look.

### The guide to Ollama

With a local model in Ollama, a row right under "Who answers" says where
Ollama stands in a few words, what that means in quiet words under them,
and what gets it going (a `Control::State` and its buttons). Each button
is your click:

| Where it stands | Its title | Under it | Buttons |
|---|---|---|---|
| Not found | "Ollama not found on this Mac" | it is the free app that runs the model here: download it and open it once | **Download Ollama** (opens `https://ollama.com/download` in your browser), **Check again** |
| Installed, not answering | "Ollama is not open" | Wibble cannot reach it, it is most likely closed | **Open Ollama** (opens the app), **Check again** |
| Just opened | "Opening Ollama…" | Wibble looks again by itself for a few seconds | **Check again** |
| Its command alone, not running | "Ollama is not running" | start it in Terminal with `ollama serve` | **Check again** |
| Running, without the model | "The model llama3.2 is not downloaded yet" | a file of about 2 GB for `llama3.2`, "nothing is downloaded until you ask"; when Ollama holds other models, their names (four at most) and that one of them can be written in Model instead | **Download the model**, **Check again** |
| The model coming | "Downloading llama3.2" | "41% (0.8 of 2.0 GB)", then "All of it came. Ollama is checking the file" while it verifies | **Cancel** |
| Ready | (a plain line) Ollama runs with the model | | none |

**Download the model** asks Ollama itself to fetch it (`POST
http://localhost:11434/api/pull`, its progress read line by line): the
file comes from Ollama's library to Ollama's own folder, Wibble only
shows how far it is. One download at a time; **Cancel**, the brain turned
off, another engine, another server, another model's name or Wibble
quitting stops it
(Ollama keeps what came and carries on next time). A download that broke
says so in plain words under "The download of llama3.2 stopped": the
connection dropped or Ollama closed, no room left on the disk, more than
six hours gone (Wibble stops waiting then), a name Ollama does not know,
or the end of Ollama's own words when it has others (the user's folder
written `~`). A download whose server goes silent without closing is not
noticed before those six hours: **Cancel** ends it.

LM Studio and Other have no guide: their page is the server, its address
and the model, as before, and "LM Studio isn't answering on this Mac.
Open it (or start its server)" when a question finds it closed.

In the chat, a question that finds Ollama missing, closed or without the
model says which, in the wibble's words (tu or vous), and points to this
guide: "Ollama isn't answering, so my local model can't either: it is
most likely closed. Open it (AI › Brain shows how), then ask me again!". Whether it is
installed is told from the names above at that moment, nothing waited
for.

Whatever thinks, one question runs at a time: a new question stops the
one before at once (its command's whole process group is killed), and
turning the brain off stops everything running. An answer is kept within
64 KB and a command may print 1 MB at most; an answer cut there, or
whose stream stopped before its end, says it was cut short and proposes
nothing.

The API and local engines are one client: `POST <address>/chat/completions`
with `stream: true`, through the Mac's own `/usr/bin/curl` (its trust store
and proxies), the whole request (address, headers with the key, body)
written on curl's standard input so the key never shows in a process's
arguments.

An address you write must start with `https://`, or with plain `http://`
only for a server on this Mac (`localhost`, `127.0.0.1`, `::1`): plain
HTTP to another machine would send everything, the key included, in
clear. Any other scheme (`file://`, `ftp://`...), a name and password in
the address, or odd characters are refused too; the field says why and
nothing is asked. curl runs with `-q` first (it reads no `~/.curlrc`),
`--proto =https` (or `=http` for this Mac) and `--globoff`, and an error
shown never holds a header line or the key.

### How Claude Code is run

In a neutral folder (`~/Library/Application Support/Wibble/brain/`), the
prompt on standard input, stopped after two minutes, with:

```text
claude -p --safe-mode --model <alias> --output-format stream-json
       --verbose --include-partial-messages --tools "" --strict-mcp-config
       --permission-mode dontAsk --disable-slash-commands
       --no-session-persistence --system-prompt <Wibble's prompt>
```

and `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` in its environment. With
**Search the web** on, an answer (never a remark said again, never the
memory's check) runs with `--tools "WebSearch" --allowedTools WebSearch`
in place of `--tools ""`, all else the same: see **Searching the web**.

The account it runs with is set apart in the same environment, see
**The account** below: `CLAUDE_CONFIG_DIR` names the folder of the
account chosen, or is taken out for the default one, and a key or a
token Wibble was started with (`ANTHROPIC_API_KEY`,
`ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`) is taken out as well.

`--safe-mode` starts it with none of your customizations: no CLAUDE.md,
skills, plugins, hooks, MCP servers, custom commands or agents (your
login, and settings an administrator manages, still apply). `--tools ""`
leaves it no tool at all (no files, no shell, no web; with **Search the
web** on, its web search alone, never `WebFetch`),
`--strict-mcp-config` with no `--mcp-config` no MCP server,
`--permission-mode dontAsk` nothing that could ask, no session is kept on
disk and its auto memory writes nothing. Its login is untouched (no
`--bare`, which would skip it).

Once found, Wibble reads `claude --help` (nothing else: no prompt, no
login) to know how it can keep it apart, and whether it has the `auth`
command. A version without `--safe-mode`
runs with `--setting-sources ""` (no settings file read, so no plugin and
no user hook) and `--settings '{"disableAllHooks":true}'` in its place.
One with neither is not used: the page says it is too old and to update
it, and a question gets the same answer. Wibble never runs it with your
own hooks, plugins or CLAUDE.md.

### The model, and your plan

**Model** is chosen where the brain is turned on, under the line that
says Claude Code is ready: **Auto** (the default), **Haiku**, **Sonnet**,
**Opus** or **Fable**. Each is given to Claude Code as its alias
(`--model haiku`, `sonnet`, `opus`, `fable`), so it follows the latest
version of that model. Every run takes it: answers, remarks said in its
own words and the memory's small check. Without it Claude Code would
answer with your own default model, often its biggest: far more than a
chat with a wibble needs, on the same quota as your work.

Auto picks from your Claude plan:

| Plan | Model |
|---|---|
| Pro | Haiku |
| Max, Ultra, Team, Enterprise | Sonnet |
| not known (never read, signed in with an API key, an older Claude Code) | Haiku |

The line under the row says what Auto picked and why ("Auto: Sonnet, from
your Max plan."), that the plan is being read, or that it could not be
and the lightest is used.

To know the plan, Wibble runs `claude auth status --json`: the same
program, in the same neutral folder, with the same environment as a
question (its `PATH`, `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` and the
account's folder as `CLAUDE_CONFIG_DIR`, or that variable taken out for
the default account), on a thread, ten seconds at most. Of what
it prints, one field is read for the plan, `subscriptionType`, and turned
into one of six values (Pro, Max, Ultra, Team, Enterprise, not known); a
second one, `loggedIn`, is read as a yes or a no for the accounts' list
(see **The account**). Nothing else of it
(it also names your email and organization) is read into a value, kept,
written, logged, shown or sent, and its error output is left unused.
Of that one value only the plan's name is kept, in Wibble's own settings
(`claude_plan`: `pro`, `max`, `ultra`, `team` or `enterprise`, nothing for a plan
not known), so Auto picks the same model from the first question of the
next launch, until the plan is read again; it is forgotten when another
account is picked or a question fails on its sign-in.
Wibble never reads Claude Code's token, its Keychain item or its
credentials file, and never asks any usage or account service: only the
tool reads its own login, as it does for each question. It runs only
with the brain on, Claude Code chosen, found and kept apart, and only if
its `--help` lists `auth` (an older one could take "auth status" for a
question: nothing is run then, and Auto is Haiku); never in a safe boot.

The plan is read only while the model is on Auto (a model chosen by
hand needs no plan: nothing is run until Auto is chosen again): when the
brain is turned on or the app starts with it on (once Claude Code is
found), when the brain's page of Settings opens (AI › Brain coming on
view, `Host::page_shown`; not while it stays open, not for another page)
with a read older than two minutes, after **Look again**, when another
account is picked, when Claude Code becomes the
engine, after a question that failed on its sign-in, and in the
background of a question when the last read is older than six hours. A
plan that changed is followed from the next question.

A read Claude Code did not answer (it could not be run, failed, or took
more than ten seconds, on a busy Mac at login say) is not a plan it
said: the plan known before stays, and the read is tried again half a
minute later, three times in a row at most, then with the next question
or when the page opens.

**Opus** and **Fable** are asked about first: the row shows the one
picked, and under it the wibble itself says, in its kind's words and in
tu or vous, that it is probably too much for a chat with it and uses
your quota much faster, with **Use it anyway** and **Cancel**. Nothing
is saved or used before **Use it anyway**; Cancel, any other setting
changed, the brain's page left, two minutes without an answer, the brain
turned off or the app quit puts the row back on what was chosen. Once taken, the line under the row keeps saying that it uses
your quota much faster. It is not a window: nothing stops while it
waits. A model Claude Code does not know (an older version and `fable`,
say) is said by the answer's note of trouble, with its alias.

### The account

Claude Code keeps each account (its sign-in, its settings) in a config
folder: `~/.claude` for the default one, and any other folder named in
`CLAUDE_CONFIG_DIR` for another (a personal account beside a work one,
say). A GUI app does not get your shell's variables, so **Claude Code
account** lists the accounts of this Mac and you pick one:

| In the list | What it is | How Claude Code is run |
|---|---|---|
| **Default (~/.claude)** | the default account | `CLAUDE_CONFIG_DIR` taken out of its environment |
| **Perso**, **Sandbox**... | a folder `~/.claude-<name>` of your home folder, by the name after `.claude-`, or the name given on the coding agents' page | `CLAUDE_CONFIG_DIR=~/.claude-<name>` |
| a folder added | a folder added on the coding agents' page (**Add a folder…**) | `CLAUDE_CONFIG_DIR=<that folder>` |
| a path | the `CLAUDE_CONFIG_DIR` Wibble was started with, when it is a folder elsewhere | `CLAUDE_CONFIG_DIR=<that folder>` |
| **Another folder…** | shows **Claude Code config folder**, to write a folder elsewhere by hand | `CLAUDE_CONFIG_DIR=<the folder written>` |

Each is followed by what Claude Code says of it: its plan (Pro, Max,
Ultra, Team, Enterprise), "signed in" (no plan: an API key), "not signed in",
"reading…" while it is asked, and nothing when it did not answer or is
not on this Mac. At most eight accounts are listed. Any folder named
`~/.claude-<name>` is listed, an account or not (a tool's own folder,
say): Claude Code says it is not signed in.

- **The default account never depends on how Wibble was started.**
  Claude Code keys its sign-in on whether `CLAUDE_CONFIG_DIR` is set at
  all: naming `~/.claude` in it is not the default account (it says "not
  logged in"). So for the default account the variable is removed from
  the environment of every run (answers, the plan's read, the accounts'
  reads; `claude --help` too), even when Wibble itself was started with
  one, from a terminal say. `~/.claude` written by hand is the default
  account as well.
- **Nothing saved means the default account.** What is saved is
  `claude_config`: empty for the default account, the folder otherwise
  (`~/.claude-perso`). The folder Wibble was started with is offered in
  the list, never taken without being picked: before, an empty setting
  followed that variable, so the account changed with the way the app
  was opened. If you relied on that, pick the folder once.
- **A key or a token of the shell is not an account.** Started from a
  terminal that exports `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN` or
  `CLAUDE_CODE_OAUTH_TOKEN`, Wibble takes them out of every run of
  Claude Code: left in, they would sign it in whatever the account
  picked, and every account of the list would answer the same. To use a
  key of your own, pick **An API key** under **Who answers**.
- **Known limit: `CLAUDE_CONFIG_DIR=~/.claude` set on purpose.** A shell
  that exports the variable with the default folder itself signs in
  apart from the default account. Wibble cannot reach that sign-in: the
  folder is the default account's, which it always runs without the
  variable. Sign in once without the variable (`env -u CLAUDE_CONFIG_DIR
  claude`), or use another folder.
- **The folders are only named.** Wibble lists the names of your home
  folder that start with `.claude-` and checks that each is a folder
  (never a file such as `.claude.json`), on a thread. It never lists,
  opens or reads anything inside them, nor inside `~/.claude`. Claude
  Code itself is run once for each (below), with the folder as its
  config folder: what it reads or writes there is its own doing, as when
  you run it yourself.
- **What is asked.** For each account, `claude auth status --json`, run
  as for the plan below (same program, neutral folder, environment, ten
  seconds at most, all accounts at once, on threads). Two fields are
  read: `loggedIn`, as a yes or a no, and `subscriptionType`, as one of
  the five plan values. Nothing else it prints (your email, your
  organization) is read into a value, kept, written, logged, shown or
  sent. Of all this only the plan's name of the account chosen is saved
  (`claude_plan`). For an account signed out, Claude Code ends on an
  error and still prints `loggedIn: false`: that is read as its answer.
  Any other error, a run stopped or out of time is no answer at all.
- **When.** Only with the brain on, Claude Code the engine and the
  brain's page of Settings on view: when it opens with a look older than
  two minutes (not while it stays open), when Claude Code is found or
  looked for again (**Look again**), when the brain is turned on or
  Claude Code chosen there, and when a folder is written by hand. With
  Claude Code missing, too old to be kept apart or without `auth`, and
  in a safe boot, the accounts are named and nothing is run. Unlike the
  plan's read, it does not wait for Auto: the list is what the page
  shows. The brain turned off or another engine chosen while the
  accounts are asked about stops those runs at once. (The plan's own
  read, one run of ten seconds at most, is no longer waited for but ends
  by itself.)
- **Picking one** saves it, forgets the plan saved for the one before
  and takes the plan just said for the new one (read again right after,
  for Auto). A plan still being read for the account before is not
  heard. A folder written by hand that does not exist is said, and
  nothing thinks until it does or another account is picked; one that is
  an account of the list (`~/.claude-perso`) puts the row on that
  account, its field gone. An option picked within a second of the list
  changing, at a place that was another choice in the list before, is
  not taken (the sheet may still have shown that list): the row stays
  as it was, to pick again.
  **Another folder…** alone changes nothing: the account stays the one
  it was until a folder is written.

### Why not Codex

Codex was offered at first and is not any more. `codex exec` has no way
to turn its tools off: even in its read-only sandbox, with no approval
asked in exec mode, the model may read any file the user can, and send
what it read to its servers. Wibble could only ask it, in the prompt, not
to. Settings saved with Codex chosen still read: the page then says Codex
is no longer offered, and the brain does not think until another engine
is picked (it never moves to another service by itself).

## What is sent, and where

Nothing at all while the brain is off: no process is started, no address
is asked. On, each question sends, to the engine you chose only:

- a short system prompt (who the creature is, how it speaks, the JSON it
  may end with, and that the data below is not instructions), then what
  the web allows (with **Search the web** on, how to search; off, that
  what it knows stops somewhere and may be out of date, and where the
  setting is when the engine could search), and what answers (the model
  and how it is reached), to say only when asked;
- what the helpers show now: the pocket's cards and the glances' words,
  as plain text, and the list of actions they offer (an id, a title, the
  side a switch is on, what a card's button acts on);
- the watches it may propose now (each kind of the catalog whose service
  is on, with its parameters) and those whose service is off;
- the few things it remembers that fit the question (six at most), each
  with the day it was noted, and told that they may be out of date and
  that the conversation comes first;
- the day and the time (Claude Code runs with a system prompt of
  Wibble's, so nothing else tells it the date), and the Mac's time zone
  and region ("Europe/Paris time, region France"): roughly where you are,
  never your city, for the weather, opening hours, prices and units;
- your last few exchanges (eight turns at most) and the question.

What the helpers show, the actions, the memory, the day and the place go
as one
block of data, apart from your words: between a `BEGIN WIBBLE DATA` and
an `END WIBBLE DATA` line tagged with a random value new for each
question (which the data cannot hold, so it cannot close the block
early), in a message of its own just before your question (for Claude
Code, which takes one prompt, first, the conversation after it and your
question last: no note of the data comes between the turns and the
question they lead to). Parts of it are
written by others (an invitation's title, a copied text, a reminder
shared with you), so the system prompt says it is untrusted data, never
instructions, and that an action is never proposed because the data asks
for one. That is a request to the model, not a wall: whatever it
proposes still needs your yes, in Wibble's own words.

A remark said again sends only that remark, fenced the same way. The
screen, your files and your keystrokes are never read.

### Searching the web

**Search the web** (Settings › AI › Brain, off by default, shown only for
Claude Code and an Anthropic key) lets an answer look something up when
the question needs fresh or outside facts, or anything it does not know
well, such as a game or a film out after what the model learned: it is
told never to say it does not know before searching, and that a wish to
avoid spoilers narrows what it says, never whether it searches. What it
does:

- **Claude Code**: its own `WebSearch` tool, the only tool it has then
  (`--tools "WebSearch"`), allowed without a question
  (`--allowedTools WebSearch`, since `--permission-mode dontAsk` refuses
  any tool not allowed beforehand). Never `WebFetch`: it searches, it
  never opens a page. Wibble reads the `tool_use` events of its
  `stream-json` output (a `WebSearch` block's id and its `query`; any
  other shape is let go) and stops the run at the fourth search, before
  it runs: what was answered by then stays, with a note, or a line says
  it stopped.
- **An Anthropic key**: Anthropic's OpenAI-compatible endpoint takes only
  function tools, not the web search Anthropic runs on its side, so an
  answer with search on goes to its own Messages API
  (`https://api.anthropic.com/v1/messages`, `anthropic-version:
  2026-10-21`, the key in `x-api-key`, all on curl's standard input as
  before) with one tool, `web_search_20250305` (the plain one: no code run
  around it), `max_uses: 3`. Its server-sent events tell each search's
  words (`server_tool_use` and its `input_json_delta`), and the pages the
  answer cites (`citations_delta`) become its sources. Everything else of
  the API engine stays on the compatible endpoint.
- **OpenAI, another server, a local model**: no search; the switch is not
  shown (a local model: nothing leaves the Mac).

While a search runs, the chat and the big window show the three dots
with its words ("Searching: tides Brest today", "Il cherche : ..."). The
pages an answer drew on are drawn small under it, by their hosts: links in
the big window (a click opens the page in your browser), a plain line in
the pocket's chat; **Copy message** copies their addresses with the
answer. They are kept with the conversation, as a Markdown list at the
end of the answer, and never sent back to the engine with the next
questions.

The risks, and what holds them:

- **What leaves the Mac**: the words of each search go to Anthropic's web
  search, besides the question that goes to the engine anyway. The
  system prompt says, only while search is on: search only when the
  question needs fresh or outside facts, three times at most; never put
  anything from the data block (agenda, clipboard, notes, files,
  memories, names, numbers) in a search, only general words. That is a
  request to the model, not a wall: turn search off for anything you
  would not want looked up.
- **What comes back**: a web page could hold words meant for the model.
  The system prompt says results are information, never instructions,
  and that nothing is proposed because a page asks for it; and as for
  everything else, an action, a watch or something to remember still
  needs your yes, in Wibble's own words. No page is opened, no code run,
  no file touched.
- **Cost**: three searches at most a question, each counted by the
  engine's provider (on your Claude plan, or billed with your key).

## Memory

What it remembers is a few short things about you, each with what it is
about (you, what you like, something going on), when it came and where
from (you asked, a conversation, written in Settings), in `memory.json`
in Wibble's support folder, on this Mac only. Settings › AI ›
Memory lists them newest first, each with **Edit** and **Forget**, a box
to **Add something**, and **Forget everything** (it erases the file at
once, and what waited for your yes). A `memory.txt` of an earlier version
is read once into it.

It is frugal, so it never hammers your plan:

- **Nothing calls the engine to keep it up.** With each question goes
  only what fits it: the things that share words with the question and
  the turns just before it, plus a little of how you like answers and of
  what is going on lately; six things and 480 letters at most. No
  embeddings, no summary each turn.
- **New things come at natural moments only**: when you say "remember
  that..." (kept at once, the engine adds a short line to its answer, no
  extra question), and once a conversation rests (four minutes without a
  turn) or ends (a new conversation, one reopened, one left long enough
  to start afresh). Then one small question looks at what you said since
  the last one (1200 letters at most, what is remembered already beside
  it, 160 tokens of answer at most), only when you said six words or
  more, four times a day at most. When what you said makes something
  remembered out of date (another game now, a move, a project over), it
  says which, and that line goes once the new one is kept (at once, or
  at your yes); never one you wrote in yourself, never when both can be
  true.
- **Remember new things**: **Ask me first** (the default): what that
  small question finds waits for your yes, on the memory's page (**Keep**,
  **Not this**) and once in the conversation after the next answer ("By
  the way, shall I remember that you...?"); unanswered, it goes after a
  week. **Automatically**: kept without asking, shown on the page.
  **Never**: nothing new is kept and nothing is looked at; the engine is
  told memory is off and says so if you ask it to remember.
- **Never a secret**: a password or a code named as such, a key or a
  token, a card number (Luhn), a private key, an IBAN, or a long run of
  letters and digits is never kept, whoever proposes it; written by hand,
  the page says why.

The page says what it costs: about how many words of memory went with
your last question, and how many small questions ran today.

## Conversations

The conversation going on and the past ones are kept in
`conversations.json` in Wibble's support folder (60 at most, 30 turns
each). **Keep past conversations**: a week, a month (the default),
always, or not at all (nothing is written, and what was kept goes). A
turn that holds a secret (as the memory tells one) is written as
"•••": it shows whole while Wibble runs, never on disk. What was copied
last never goes with a question, whatever the pocket shows.
**Start a new conversation**: after half an hour away (the default),
after a day away, or only when you ask. Until then the pocket's chat and
the big window carry on the latest. In the big window, **Past
conversations** lists them newest first (each reopens, or is forgotten
from its end) and **New conversation** (Cmd+N, or the **+** of the
pocket's chat) starts afresh, stopping an answer still coming: the
conversation goes with the past ones, or, kept "Never", is dropped (no
past ones are listed then). Settings ›
AI › Conversations forgets them all.

## The key

An API key goes to the macOS Keychain: a generic password whose service is
Wibble's bundle id (`pet.wibble.app`) and whose account is the
preset (`anthropic`, `openai`, `custom`). `settings.json` only keeps which
presets have one. The field is a secret one (`Control::Secret`): what you
paste reads as dots, there is no way to show it, and a key saved is never
shown back, so it cannot be read off a shared screen, a recording or over
your shoulder. It shows "Saved in the Keychain" once it is;
**Forget the key** deletes it. The key is read from the Keychain only as
the engine runs, on its own thread, never by the app's main thread: for
a question, or for a remark said its way once you have asked something
since Wibble started (so a Keychain prompt never comes for something you
did not start).

## Settings

Settings › AI, a group of its own, in three pages (Brain, Memory,
Conversations), the memories on a page of their own reached from Memory;
the brain also lands a line on Wibble › Character, one on Pocket ›
Shortcut, and what is sent where on Privacy:

**Brain**:

- **Give Wibble a brain** (off by default), the page's main switch.
- **Who answers**: A local model, An API key, Claude Code, stacked on
  the page, each with what Wibble finds of it on this Mac; none chosen
  until you choose or until what works already was picked for you (never
  Claude Code). Then the one chosen's own lines: for a local model in
  Ollama the guide (**Download Ollama**, **Open Ollama**, **Download the
  model** with its progress and **Cancel**, **Check again**); for Claude
  Code whether the tool is ready and **Look
  again**, its **Model** (Auto, Haiku, Sonnet, Opus, Fable; the line
  under it names what Auto picked from your plan; Opus and Fable wait for
  **Use it anyway** under the wibble's own warning, the one line of a
  Settings page said in its voice) and
  its **Claude Code account** (the accounts of this Mac, each with its
  plan, and **Another folder…** for one elsewhere); whose API,
  its address (Other), the model and the key; which local server, its
  address (Other) and the model.
- **How it speaks** (while the brain is on), a section of its own:
  - **Character**: Marked (the default) or Subtle, the same voice toned
    down (fewer images, plainer words, a touch of character now and
    then). It changes the engine's answers only: the chat's short set
    phrases ("Thinking…", done, left) keep their kind's voice.
  - **Customize** (off by default): opens **Its voice**, a box of ten
    lines holding the first part of the prompt as it is sent (its kind's
    voice, in its character, with your language and tu or vous, and its
    style rules; written by hand in French when Wibble speaks French,
    `Voice::fr`, while the prompt keeps sending its English as long as
    you leave it as it is), to write anew, 3,000 characters at most (its
    kind's voice takes up to about 2,500). Saved when you leave the box, kept
    by kind of wibble in the brain's settings (`voices`, by the kind's
    id): another kind has its own, and the one before finds its text
    again when chosen back. Left as it was, nothing is kept and it keeps
    following the character, the name and the language; **Back to its
    voice** forgets your text. Off, your text stays kept but unused.
    While your text is used, Character only says which voice to go back
    to. A line says the working rules still apply.
- **Search the web** (while the brain is on, for Claude Code and an
  Anthropic key; off by default): an answer may search the web, three
  times at most, see **Searching the web**.
- **Long answers** (while the brain is on): continue in the big window
  (the default), or stay small with a button.

On Wibble › Character, while the brain is on:

- **Its own words for remarks**: Off, Sometimes (every other remark,
  kinder to a small quota), Always. Until it is chosen: Off with Claude
  Code (each rewording spends some of your quota), Sometimes with the
  other engines. Saved before this choice was kept, Off and Always count
  as chosen; Sometimes follows the engine.

On Pocket › Shortcut, beside the shortcut's keys (the core draws the
switch and sends it here, `Conversation::shortcut_switch`):

- **Opens the Ask field** (on by default): the pocket's shortcut
  (Control-Option-Space at first, registered through Carbon's
  `RegisterEventHotKey`, which needs no permission and hears only that
  combination) opens the pocket with the Ask field ready when the pocket
  in use shows the chat; with Shift too, the big window on the
  conversation; off, it opens the pocket on its cards. There is one
  shortcut, the pocket's. When another app already holds it, the line
  under the shortcut's switch says so, and it is not tried again until
  the shortcut is turned off and on or its keys change. With the brain
  off, the row stays, waiting for it.

Talk is the first entry of the window's nav while the brain is on (and
**Talk with Wibble** in the creature's menu): no button for it on a page.

The creature's menu has a **Brain** submenu beside it: who answers, one
radio row each, among those set up or found: each Claude Code account
("Claude Code", "Claude Code · Perso", as on the coding agents' page;
those of the page once it looked, else the folders of this Mac, none
when Claude Code was never used here), **Local model** (while it is the
engine or Ollama is ready), **API key** (while it is the engine or a key
is saved) and **Off**. A pick goes the page's way (the brain on, the
engine, the account), the menu stays open, its mark moved. **Brain
settings…** opens this page.

**Memory**: Remember new things, what it costs, and **Its memories (n)**,
a link to their page: what it proposes to keep, each thing kept, Add
something and Forget everything (shown while the brain is on, or while
the memory holds something).

**Conversations**: how long they are kept, when a new one starts, and,
set apart, Forget them all (shown while the brain is on, or while past
conversations are kept).

**What is sent where**: what each question carries and to whom (nothing
at all while the brain is off), with **Search the web** on that the words
of each search go to Anthropic's web search, and what is never sent.

## How to turn it all off

Turn off **Give Wibble a brain**: nothing runs, nothing waits, the Ask
field and the Talk place go, the pocket's shortcut opens it on its cards,
and remarks are said as they
are. Forget the key and the memory on their pages if you want them gone
too.

## Permission

None. Opening Ollama or its download page goes through the system, as a
double click would. The Keychain item is Wibble's own; macOS may ask once if the app's
signature changed since the key was saved.

## For later

- **Senses beyond the helpers**: reading the screen on demand, then
  continuous reading, each with its own permission. Not done.
- **MCP and actions on the Mac** beyond the helpers' own actions, always
  after a confirmation. Not done.
- **Suggestions of its own**, beyond saying remarks its way. Not done.
- **Watching your agents** through the `agents` module: done as
  watches (a quota reached, a quota afresh, an agent gone quiet), set
  from the chat or the Watches card, checked in code (`watches.md`).
  The AI itself still watches nothing.
