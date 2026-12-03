#!/usr/bin/env bash
# Measures what a running Wibble costs, state by state and kind by kind,
# and prints a small table to paste into the README.
#
# It measures the Wibble already running (the installed app, not a debug
# build) and never launches, clicks or changes anything itself: for each
# kind and each state it says what to do, waits for Return, leaves ten
# seconds to do it, then reads the process for a while:
#   - `top` (no password): CPU % and Energy Impact, one reading a second;
#   - `powermetrics` (needs sudo, asked once at the start): CPU ms/s and
#     Energy Impact, the figure Activity Monitor is built on.
# Run it on battery, with nothing else busy, the Mac in the state you use
# it in. On mains it stops unless --on-ac.
#
# Usage: scripts/power-bench.sh [options]
#   --seconds N         how long each measure lasts (60)
#   --settle N          seconds left to set the state up after Return (10)
#   --kinds a,b         the kinds to measure (jelly,caillou,melow,sprig,tiggy)
#   --states a,b        the states (asleep,idle,playing,pocket)
#   --no-powermetrics   top only: no sudo
#   --on-ac             measure even when plugged in (the table says so)
#   --pid N             measure that process instead of looking for Wibble
#   --no-prompt         do not wait for Return (every state taken as set)
#   --out FILE          also write the table there
#   --self-test         check the parsing on canned samples, measure nothing
set -euo pipefail
# Figures with a point, whatever the Mac's language.
export LC_ALL=C

seconds=60
settle=10
kinds="jelly,caillou,melow,sprig,tiggy"
states="asleep,idle,playing,pocket"
metrics=1
on_ac=0
pid=""
prompt=1
out=""
self_test=0

usage() { sed -n '2,25p' "$0" | sed 's/^# \{0,1\}//'; }
die() { echo "power-bench.sh: $*" >&2; exit 1; }
need() { [ "$#" -ge 2 ] || die "$1 needs a value"; }

while [ "$#" -gt 0 ]; do
  case "$1" in
    --seconds) need "$@"; seconds="$2"; shift 2 ;;
    --settle) need "$@"; settle="$2"; shift 2 ;;
    --kinds) need "$@"; kinds="$2"; shift 2 ;;
    --states) need "$@"; states="$2"; shift 2 ;;
    --no-powermetrics) metrics=0; shift ;;
    --on-ac) on_ac=1; shift ;;
    --pid) need "$@"; pid="$2"; shift 2 ;;
    --no-prompt) prompt=0; shift ;;
    --out) need "$@"; out="$2"; shift 2 ;;
    --self-test) self_test=1; shift ;;
    -h | --help) usage; exit 0 ;;
    *) die "unknown option $1 (see --help)" ;;
  esac
done

case "$seconds" in '' | *[!0-9]*) die "--seconds takes a whole number" ;; esac
case "$settle" in '' | *[!0-9]*) die "--settle takes a whole number" ;; esac
[ "$seconds" -ge 2 ] || die "--seconds must be 2 or more"

# The mean of top's readings for process $1, from top's output on stdin,
# as "<cpu> <power>". The first reading is left out: top has nothing to
# compare it with, and gives the average since the process started.
parse_top() {
  awk -v pid="$1" '
    $1 == pid { n += 1; if (n > 1) { cpu += $2; power += $3 } }
    END {
      if (n > 1) printf "%.1f %.1f\n", cpu / (n - 1), power / (n - 1)
      else print "- -"
    }'
}

# The mean of powermetrics' readings for process $1, from its output on
# stdin, as "<cpu ms/s> <energy impact>". In the tasks table the process
# id is the second column, CPU ms/s the third, and with
# --show-process-energy the Energy Impact is the last.
parse_powermetrics() {
  awk -v pid="$1" '
    $2 == pid && $3 ~ /^[0-9.]+$/ && $NF ~ /^[0-9.]+$/ { n += 1; cpu += $3; energy += $NF }
    END {
      if (n > 0) printf "%.1f %.1f\n", cpu / n, energy / n
      else print "- -"
    }'
}

if [ "$self_test" = 1 ]; then
  top_sample='Processes: 612 total, 3 running, 609 sleeping, 3411 threads
PID   %CPU POWER
4242  55.0 60.0

Processes: 612 total, 2 running, 610 sleeping, 3409 threads
PID   %CPU POWER
4242  1.0  2.0

PID   %CPU POWER
4242  3.0  4.0
'
  got="$(printf '%s' "$top_sample" | parse_top 4242)"
  [ "$got" = "2.0 3.0" ] || die "self-test: top parsed as '$got', expected '2.0 3.0'"
  got="$(printf '%s' "$top_sample" | parse_top 99)"
  [ "$got" = "- -" ] || die "self-test: a missing process parsed as '$got'"
  pm_sample='*** Running tasks ***

Name                               ID     CPU ms/s  User%  Deadlines (<2 ms, 2-5 ms)  Wakeups (Intr, Pkg idle)  Energy Impact
wibble                             4242   10.00     80.00  0.00    0.00               6.00    0.50               2.00
WindowServer                       400    90.00     60.00  0.00    0.00               90.00   4.00               40.00
ALL_TASKS                          -2     300.00    50.00  0.00    0.00               400.00  20.00              120.00

Name                               ID     CPU ms/s  User%  Deadlines (<2 ms, 2-5 ms)  Wakeups (Intr, Pkg idle)  Energy Impact
wibble                             4242   20.00     80.00  0.00    0.00               6.00    0.50               4.00
'
  got="$(printf '%s' "$pm_sample" | parse_powermetrics 4242)"
  [ "$got" = "15.0 3.0" ] || die "self-test: powermetrics parsed as '$got', expected '15.0 3.0'"
  echo "power-bench.sh: the parsing is right on the canned samples"
  exit 0
fi

# What each state is, and how to get there.
how() {
  case "$1" in
    asleep) echo "it sleeps (z over its head). Leave the Mac alone until it lies down: launched with WIBBLE_AWAY_MINUTES=1, a minute without input and it dozes off. Hands off while it is measured." ;;
    idle) echo "awake and left to itself: the pointer far from it, nothing open. Hands off while it is measured." ;;
    playing) echo "playing: right-click it, Play, give it its toy, and keep the pointer moving near it; give the toy again when it stops, for the whole measure." ;;
    pocket) echo "its pocket open: click it once the countdown started (a click elsewhere closes the pocket, Return in this window too), then hands off." ;;
    *) echo "the state \"$1\" (not one this script knows: set it up yourself)." ;;
  esac
}

if [ -z "$pid" ]; then
  found="$(pgrep -x wibble || true)"
  count="$(printf '%s\n' "$found" | grep -c . || true)"
  [ "$count" != 0 ] || die "no running Wibble (open the app first, or give --pid)"
  [ "$count" = 1 ] || die "$count Wibbles are running ($(echo $found)): quit the others, or give --pid"
  pid="$found"
fi
kill -0 "$pid" 2>/dev/null || ps -p "$pid" >/dev/null 2>&1 || die "no process $pid"

power="$(pmset -g batt | head -1)"
case "$power" in
  *"Battery Power"*) supply="on battery" ;;
  *)
    [ "$on_ac" = 1 ] || die "the Mac is plugged in: unplug it (the figures that matter are on battery), or pass --on-ac"
    supply="plugged in"
    ;;
esac

if [ "$metrics" = 1 ]; then
  command -v powermetrics >/dev/null || die "powermetrics is not on this Mac (pass --no-powermetrics)"
  echo "powermetrics needs sudo: your password is asked once, for it alone." >&2
  sudo -v || die "no sudo: pass --no-powermetrics to measure with top only"
fi

work="$(mktemp -d "${TMPDIR:-/tmp}/wibble-power-bench.XXXXXX")"
trap 'rm -rf "$work"' EXIT

say() { echo "$*" >&2; }
ask() {
  [ "$prompt" = 1 ] || return 0
  local answer=""
  printf '%s ' "$1" >&2
  read -r answer </dev/tty || true
  [ "$answer" != "s" ]
}

# sudo forgets the password after a few minutes, and the waits between two
# measures are longer than that: asked again here, before the countdown,
# rather than powermetrics failing unseen in the middle of the table.
renew_sudo() {
  [ "$metrics" = 1 ] || return 0
  sudo -n true 2>/dev/null && return 0
  say "  sudo has forgotten your password: it is asked again, for powermetrics."
  if ! sudo -v; then
    say "  no sudo: from here on only top measures (the powermetrics columns read -)."
    metrics=0
  fi
}

# One measure of process $pid for $seconds: "<cpu> <power> <cpu ms/s> <energy>".
measure() {
  local top_out="$work/top.txt" pm_out="$work/pm.txt" pm_pid=""
  : >"$pm_out"
  if [ "$metrics" = 1 ]; then
    sudo -n powermetrics --samplers tasks --show-process-energy -i 1000 -n "$seconds" \
      >"$pm_out" 2>/dev/null &
    pm_pid=$!
  fi
  top -l "$((seconds + 1))" -s 1 -pid "$pid" -stats pid,cpu,power >"$top_out" 2>/dev/null || true
  if [ -n "$pm_pid" ]; then
    wait "$pm_pid" || say "  powermetrics did not run to its end: its columns read - for this line."
  fi
  echo "$(parse_top "$pid" <"$top_out") $(parse_powermetrics "$pid" <"$pm_out")"
}

rows=""
IFS=',' read -r -a kind_list <<<"$kinds"
IFS=',' read -r -a state_list <<<"$states"
for kind in "${kind_list[@]}"; do
  say ""
  say "== $kind =="
  if ! ask "Choose the $kind in Settings, Wibble, Looks, wait until it has come in, close Settings. Return when done (s to skip this kind):"; then
    continue
  fi
  for state in "${state_list[@]}"; do
    say ""
    say "$kind, $state: $(how "$state")"
    if ! ask "Return to start (s to skip): then $settle s to set it up, and $seconds s of measure."; then
      continue
    fi
    renew_sudo
    if [ "$prompt" = 1 ]; then
      for left in $(seq "$settle" -1 1); do
        printf '\r  measuring in %2d s ' "$left" >&2
        sleep 1
      done
      printf '\r  measuring for %d s...   \n' "$seconds" >&2
    fi
    kill -0 "$pid" 2>/dev/null || ps -p "$pid" >/dev/null 2>&1 || die "process $pid is gone (did Wibble quit?)"
    read -r cpu impact cpu_ms energy <<<"$(measure)"
    say "  CPU $cpu %, energy impact $impact (top); CPU $cpu_ms ms/s, energy impact $energy (powermetrics)"
    rows="$rows| $kind | $state | $cpu | $impact | $cpu_ms | $energy |
"
  done
done

[ -n "$rows" ] || die "nothing was measured"

model="$(sysctl -n hw.model 2>/dev/null || echo '?')"
chip="$(sysctl -n machdep.cpu.brand_string 2>/dev/null || echo '?')"
system="$(sw_vers -productVersion 2>/dev/null || echo '?')"
app="$(ps -o comm= -p "$pid" 2>/dev/null || true)"
plist="${app%/MacOS/*}/Info.plist"
version="?"
if [ -f "$plist" ]; then
  version="$(plutil -extract CFBundleShortVersionString raw "$plist" 2>/dev/null || echo '?')"
fi

table="Measured on $(date +%Y-%m-%d) with \`scripts/power-bench.sh\`: Wibble $version, $model ($chip), macOS $system, $supply, $seconds s a state. CPU is the share of one core; the energy impact is macOS's own figure, as Activity Monitor shows it (a \`-\`: not measured).

| Kind | State | CPU % (top) | Energy impact (top) | CPU ms/s (powermetrics) | Energy impact (powermetrics) |
|---|---|---|---|---|---|
$rows"

say ""
printf '%s' "$table"
if [ -n "$out" ]; then
  printf '%s' "$table" >"$out"
  say "written to $out"
fi
