# Coding agents

Module id `agents` (`src/modules/agents/`). Off by default, and not part
of onboarding: it is for people who code with Claude Code or Codex.

Wibble is not affiliated with Anthropic or OpenAI, nor endorsed by them;
its page of Settings says so.

## What it shows

How much of each tool's quotas you have used, in words first:

- **Plenty left** under 80 %, **Getting close** from 80 %, **Almost out**
  from 90 % (or from the critical share, when it is set to 80 %), **All
  used for now** at 100 %.
- Under the words, the fullest window and when it starts afresh: "62% of
  this 5-hour window, resets at 6:40 pm", "15% of the week, resets in 3
  days". Once its reset has passed: "Back to 0% of this 5-hour window".

In the pocket, one card per tool with something to say (one per Claude
Code account when there are several, see below). The card reads as a
notice from 80 % and asks for the pocket's free place from the critical
share (90 %, or 80 %). When Claude Code's quotas are not known yet, its
card shows today's tokens and "Quotas: one click in Settings". A click on
a card opens its panel in place in the pocket, on that card's account
alone, named in its header: each of its windows a bar as full as it is used with a mark where an even use
would be now (how much of the window went by), and under it when it
starts afresh and how it stands to that pace ("resets at 10:31 pm · under
the pace", warm when ahead of it), then today's tokens; the panel's
"Settings" link opens this page.

The creature steps in twice, if **Step in at critical moments** is on: a
nudge, once per window, when a quota passes the critical share, and a
cheer when a quota that was at 80 % or more starts afresh (the time of its
reset passes, or a new window shows up). Nothing sad: a full quota is a
break, not an alarm.

Over the creature's head, its glance shows the fullest share ("62%"):
worth a look from 80%, needing you soon past the critical share.

## What it reads

Only while **Watch my coding agents** is on, on a thread of its own: a
whole look about a second after the switch is turned on, then every
minute, and sooner when one of the files that says something changed does
(a few `stat` calls every 5 seconds: the quotas the tap wrote down, the
settings file, the tap, Claude Code's answers, the newest Codex rollout). Off, no thread runs and nothing
is read.

**Claude Code** (checked with version 2.1.322):

- The configuration folders: `~/.claude`, the one `CLAUDE_CONFIG_DIR`
  names when Wibble was started with it, and any `~/.claude-<name>` beside
  them that has a `projects` folder or a `settings.json` (a second
  account, shown as "Claude Code · Perso"), and the folders added by hand
  on the page (see **Several accounts**). A folder linked to another one
  is read once; two accounts sharing one `projects` folder count their
  replies under the first.
- The transcripts, `projects/<project>/<session>.jsonl` and the agents
  each session started, `<session>/subagents/*.jsonl`: only the files
  touched today or in the last ten hours, each read on from where the last
  look stopped, at most its last 8 MB the first time. From each line of
  `"type": "assistant"`: its `timestamp`, `message.id` with `requestId`
  (a reply is written once per block, with the same usage: it counts once)
  and `message.usage` (`input_tokens`, `output_tokens`,
  `cache_creation_input_tokens`; cache reads are left out). That gives
  today's tokens and replies, and the current 5-hour stretch (from the
  quota's reset when it is known, else from the hour of the first reply
  after the last stretch ended).
- A reply refused for a quota carries `"apiError": "usage_limit_reached"`
  and `quotaLimits` (`status: "rejected"`, `resetsAt` in seconds since
  the epoch, `rateLimitType: "five_hour"` or a weekly one): until
  `resetsAt` passes, that window reads as full.
- The quotas themselves are not in the transcripts nor in any cache file:
  Claude Code hands them to its status line command, as `rate_limits`
  in the JSON on its standard input (for Pro, Max and Ultra plans, after
  the first reply of a session): `five_hour` and `seven_day`, each with
  `used_percentage` (0 to 100) and `resets_at` (seconds since the epoch).
  The install below lets Wibble read them as a session goes.
  `spend_limit` (behind a gateway) is left aside. Ultra has no 5-hour
  window: its card is the week's.
- With **Ask Claude Code its quotas** on (it is, unless turned off), the
  answer of Claude Code itself: see **Asking Claude Code**.

**Codex**, when `~/.codex/sessions` or `~/.codex/archived_sessions` exists
(`CODEX_HOME` moves it): the rollouts
`sessions/YYYY/MM/DD/rollout-*.jsonl` of the two newest days and those of
`archived_sessions`, read only from their end (a rollout can grow to
gigabytes): the last 256 KB of the three newest, then up to 8 MB when no
count is found there. From the last `token_count` event
(`{"type": "event_msg", "payload": {"type": "token_count", ...}}`):
`rate_limits.primary` and `.secondary`, each with `used_percent`,
`window_minutes` (300 for the 5-hour window, 10080 for the week) and
`resets_at` (seconds since the epoch), or `resets_in_seconds` after the
event in older versions; and for today's sessions, the last
`info.total_token_usage.total_tokens` of each. Codex was not installed on
the Mac this was written on: the parser follows the format of the
`openai/codex` sources (`codex-rs/protocol`) and takes every field as
optional.

It never reads what you asked or what the agents wrote (the lines are
parsed for the fields above and dropped), and keeps nothing once the next
look is taken but the quotas Claude Code answered. Wibble itself sends
nothing; asked its quotas, Claude Code checks them with Anthropic.

## Asking Claude Code

The status line gives the quotas only while a session runs, after its
first answer, and not at all without Wibble's line. So Wibble also asks:
it starts the `claude` of this Mac, as the brain does, and puts one
question on its control channel, `get_usage` with `skip_behaviors` (the
Agent SDK's `usage`, the figures of `/usage`), then closes its input and
lets it end.

- **No token is used**: no message is sent, so no model is asked.
- **No sign-in is seen**: Claude Code signs in by itself, as in a terminal;
  Wibble reads its answer, of which only `rate_limits_available`,
  `rate_limits.five_hour` and `rate_limits.seven_day` (`utilization`,
  `resets_at`). A model's own week and the credits are left out.
- **Apart from your settings**: `-p --safe-mode` (else no settings file and
  no hook), no tool, no MCP server, `--no-session-persistence`, in
  Wibble's `brain` folder, without the key or token the app may have been
  started with. `CLAUDE_CONFIG_DIR` names the account's folder, and is
  taken out for `~/.claude`. A Claude Code that cannot be kept apart is not
  asked.
- **How often**, one account at a time: every 5 minutes while it replied in
  the last 15, every 30 minutes when quiet, every hour when nothing was
  seen of it lately, and 30 seconds after a window starts afresh. No
  quotas this time: 5 minutes later, then twice as long each time, up to
  an hour. An account without plan quotas (signed out, an API key), a
  Claude Code too old, or none found: every 6 hours, every hour while the
  account is in use. Each asking has 30 seconds.
- **What is written**: `agents/asked-<account>.json` in Wibble's folder,
  the shape of the tap's file; turning the switch off deletes it.

Claude Code marks the request experimental: an answer of another shape
reads as no quotas this time, never as a wrong figure, and the page says
so. Checked against 2.1.331.

## One reading out of two sources

Every open session writes its own last figures to the tap's file, an idle
one those of hours ago, over a busy one's. In one window a quota only
grows: the highest figure counts, and a window that ends later counts over
one that ends sooner (their ends are given up to ten minutes apart). A
lower figure is believed once the higher one was not written for ten
minutes.

Claude Code's answer counts over the tap, which only adds what grew since;
a window the answer does not have (Ultra's 5 hours) is not shown. Two
hours without an answer, the tap counts alone again.

## Several accounts

Each Claude Code configuration folder is an account, with a number that
never changes whatever else is found: 0 for `~/.claude` (so a card placed
before keeps working, `agents/claude`), otherwise a hash of the folder as
written from the home folder (`~/.claude-perso`). Without `~/.claude`, the
first account found takes 0.

- **Its name**: the one written on the page, else the folder's
  (`~/.claude-perso` is "Perso"). One account alone is "Claude Code";
  several are "Claude Code · Perso", in the catalogue of cards, on the
  cards and in the glance ("Claude Code · Perso has used 82% of its
  quota"), the main one without a name "Claude Code · Default", so no
  card's quotas pass for another's.
- **Its card**: one per account (`agents/claude#<number>`), placed and
  following that account. Its sheet shows that account alone, its name
  in the header.
- **Its section** on the page, when there are several: its name to edit,
  its folder, its quotas' state, and its own Connect / Remove of the
  status line, which touch only its `settings.json`.
- **Add a folder…** picks a configuration folder elsewhere (one with a
  `projects` folder or a `settings.json`); an added folder can be taken
  off the list again.

The names and the added folders are kept in
`<Wibble's folder>/claude-accounts.json`, read by the brain too, so its
**Claude Code account** list and the menu's Brain submenu say the same
names. `agents/statusline-install.json` holds one record per
`settings.json` connected (a file from before, with one record, still
reads). Removing one account's line deletes only its quota file
`agents/claude-<folder>.json`; the tap and its temporary files go with
the last account connected.

## What it writes, and when

In Wibble's folder, the quotas Claude Code answered. Outside it, nothing
until a click on its page. To follow the quotas as a session goes, or when
asking is off or not answered, one line goes in
the `statusLine` of each account's `settings.json` (`~/.claude/settings.json`
for the default one), your own command kept whole inside it:

```sh
{ "$HOME/.local/share/wibble/statusline-tap" 2>/dev/null || cat; } | ( your command )
```

In the file, as JSON (here around `bash ~/bar.sh`):

```json
"command": "{ \"$HOME/.local/share/wibble/statusline-tap\" 2>/dev/null || cat; } | ( bash ~/bar.sh )"
```

With no status line before, the command inside is `:` and the line is
added: `"statusLine": {"type": "command", "command": "..."}`. A command of
several lines, with a `#` or ending in a backslash gets the closing
parenthesis on a line of its own (`\n)`), so a heredoc or a comment
cannot swallow it.

How it runs, every time Claude Code draws its status line:

- **Without the tap** (another Mac, Linux, a container sharing the same
  dotfiles, Wibble never installed): the tap is not found, `cat` hands the
  input to your command, which runs as it did alone: same input, same
  output, same exit code. Nothing else happens, nothing is written.
- **With the tap**, `~/.local/share/wibble/statusline-tap`, written by
  Wibble on this Mac: it keeps the input in a temporary file of its own
  (`mktemp`, never a name another tap could share), hands it on byte for
  byte to your command and ends at once, so your command reads its whole
  input and draws the line without waiting for anything of Wibble's. Only
  then, in the background, the tap reads `rate_limits` from that file and
  writes
  `<Wibble's folder>/agents/claude-<configuration folder>.json`
  (`{"at": ..., "rate_limits": {...}}`, through a temporary file and
  `mv`), the folder named after the basename of `CLAUDE_CONFIG_DIR`
  (`.claude` without it, `.claude-perso` for a second account). It reads
  the JSON with `jq` when there is one, else `python3` (not the stub
  `/usr/bin/python3` of a Mac without the developer tools), else a small
  reader of its own in `awk`; the three write the same file. Any failure
  (no folder, a full disk, no quotas in the input, input that is not JSON,
  a reader that is slow or hangs) only means no quotas this time: your
  command always gets its input and its output is the status line, its
  exit code the line's. The temporary input goes last, once the quotas are
  written. Wibble's folder gone, the tap only hands the input on.

The line names no path of this Mac: `$HOME` is the home folder of
whichever machine runs it, and the tap's place is the same everywhere.
Only the tap, a local file, knows where Wibble's folder is.

### A plain file

When `settings.json` is a plain local file, the page shows the line that
changes and the line it becomes (folded under "What Wibble changes"), then
**Install**:

1. writes the tap;
2. writes what to undo, `agents/statusline-install.json` (the command as
   the file had it, to the byte);
3. copies `settings.json` to `settings.json.wibble-backup` next to it;
4. changes that one value of `settings.json`, as text: the rest of the
   file stays byte for byte, and the result is checked to read as the same
   settings but for that value.

### A shared file: the line to paste

When `settings.json` is a link (to a dotfiles folder, say) or lives inside
a git work tree (a `.git` folder or file in one of its folders, its real
path followed), it is shared with other machines: Wibble never writes it.
The page says why ("is a link to ~/.dotfiles/claude/settings.json",
"is in a git repository"), shows the exact line to put there in place of
your command, and **Copy the line** puts it on the pasteboard (as
`"command": "..."`, ready to paste over the old member). Copying also
writes the tap, so this Mac notes the quotas as soon as the line is in.
Once you have put it there, the page reads "Connected".

On another Mac with the same dotfiles and Wibble, the line is found
already: **Note them on this Mac** writes the tap there.

For a dotfiles folder shared with Linux machines or containers, the line
is safe as it is: there, it is your command alone.

### Never twice

Before it wraps anything, Wibble looks for itself in the command: the
portable line (taken apart again to the command inside, however many
times it was wrapped), the old line (below), or the tap's name or the old
script's anywhere else. A command that already calls Wibble is never
wrapped nor kept as "the command before": Wibble takes its own lines away
to find yours, and leaves a shape it does not know alone.

### The old line

Earlier, Wibble wrote `/bin/sh '<Wibble's folder>/agents/statusline.sh'`
there, a path of this Mac, the command before kept in `previous.sh`: in a
shared file, it broke the status line on every other machine. Wibble now
shows that line with the command it replaced (from its record, else
`previous.sh`, else the copy of the file) and offers, in a plain file,
**Use the portable line** (the portable line around that command, the old
script and `previous.sh` deleted unless another account's settings file
still runs them, the record kept so Remove still puts
back what was there before the very first install) or **Put back what was
there** (the command as it was, everything of Wibble's deleted). In a
shared file it shows both lines, each with its copy button. When nothing
says what the old line replaced, it says to put your command back by hand.

Wibble refuses to write, and says why, when the file is not plain JSON or
its status line has a shape it does not know; in a safe boot, which
touches no file outside Wibble's folder; and when it runs with
`WIBBLE_SUPPORT_DIR` (a test, a second copy): the tap would point to a
folder that may go, so the page shows the line but writes no tap.

## Why no token, and the honest limit

Wibble never reads Claude Code's sign-in token (the keychain item,
`.credentials.json`) and never calls Anthropic's usage endpoint. A token
is a key to the account; reading it for a gauge is not worth that. Nor
does it depend on another tool that does: the quotas come from Claude
Code, asked or through its status line.

Use on another device shows at the next asking. With asking off, the
quotas come only while a session runs, after its first answer. The card
says how old the last reading is from five minutes on ("62% of this 5-hour
window, resets at 6:40 pm (read 40 min ago)"), and the panel too, under
the account ("Last reading 40 min ago").

What taps cut short leave (`.tap-in.*`, `claude-*.json.*`, an hour old or
more) is swept once a run.

## How to undo

- **Remove**, in a plain file: the portable line gives way to the command
  inside it, as the record wrote it down when it is the same (byte for
  byte), or the `statusLine` Wibble added goes; then the tap (unless
  another account's settings still have the line), the record, the
  quotas written down and anything a tap cut short left (`.tap-in.*`,
  `claude-*.json.*`) are deleted. Only the command's value changes back:
  the rest of the file, its spacing around `"command"` included, stays
  byte for byte, and a `statusLine` Wibble added goes with exactly what it
  added (`{}` comes back as `{}`). An empty command (or `:`) comes back as
  it was. The copy `settings.json.wibble-backup` stays. If you edited your
  command inside the line, that edited command is what comes back.
- The old script and `previous.sh` stay as long as a settings file (this
  account's, read again at the press, or another's) still runs them: a
  shared file that has the old line again (a pull) is not stopped, Wibble
  says so and deletes nothing.
- In a shared file: the page shows your command to put back (**Copy your
  command**), and **Stop on this Mac** deletes the tap and the quotas: the
  line then runs your command alone, as on any machine without Wibble.
- **Ask Claude Code its quotas** off: nothing is asked any more, the
  answers written down are deleted.
- Turning the module off stops the reading and the asking but leaves the
  status line as it is.
- By hand: put your command back in place of the line (it is right there,
  between `| (` and the last `)`), then delete
  `~/.local/share/wibble/statusline-tap` and
  `~/Library/Application Support/Wibble/agents`.

## Settings

Settings › Services › Coding agents:

- **Watch my coding agents** (off by default), the page's main switch.
- Under it, for each tool: found or not on this Mac, the last update, today's
  tokens, the current 5-hour stretch and each quota with its reset.
- **Ask Claude Code its quotas** (on by default, with Claude Code on this
  Mac). Under it, when an account gave none, why: no plan, too old, not
  found, not this time. An account that answers shows no line to install;
  one connected keeps its **Remove**.
- For Claude Code, a row of one thing to do, **Claude Code's quotas**: where
  its status line stands under it (why the quotas need it, a shared file,
  connected, the old line) and its button: **Install** (a plain file) or
  **Copy the line** (a shared one); once connected, **Remove** or **Stop on
  this Mac**, or **Note them on this Mac** when the tap is missing; over
  the old line, **Use the portable line** (or **Copy the line**). Under it,
  **Without Wibble's line**: **Put back what was there**, **Copy your
  command** in a shared file, **Remove** when the tap is missing. The
  paths and the JSON, the line before and after, are folded under **What
  Wibble changes** (a plain file) or **The line to change by hand** (a
  shared one).
- **Step in at critical moments** (on by default): the nudge and the cheer.
- **Critical from** (80 % or 90 %, 90 % by default): where the card asks
  for the pocket's free place and the creature nudges.

## Permission

None: these files are the user's own.
