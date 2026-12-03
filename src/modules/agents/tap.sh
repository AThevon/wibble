#!/bin/sh
# Written by Wibble (Settings, Coding agents): wibble-tap 2.
# Claude Code's status line pipes its input through this script on its way
# to your own command: the input goes on untouched and this script ends,
# then, in the background, only the quotas (rate_limits) are kept, in
# Wibble's folder. Without this file the line runs your command alone.
# Wibble keeps it up to date; Remove deletes it.
exec 2>/dev/null
folder='@FOLDER@'
[ -d "$folder" ] || exec cat
umask 077
in=$(mktemp "$folder/.tap-in.XXXXXX") || exec cat
if ! cat >"$in"; then
  cat "$in"
  rm -f "$in"
  exec cat
fi
cat "$in"
exec >/dev/null </dev/null
(
account=${CLAUDE_CONFIG_DIR:-$HOME/.claude}
account=${account%/}
account=${account##*/}
if command -v jq >/dev/null; then
  rows=$(jq -r '.rate_limits // empty | objects | to_entries[]
    | select((.value | type) == "object" and (.value.used_percentage | type) == "number")
    | [.key, (.value.used_percentage | tostring),
       (.value.resets_at | if type == "number" then tostring else "" end)]
    | @tsv' "$in")
elif py=$(command -v python3) && { [ "$py" != /usr/bin/python3 ] || [ ! -x /usr/bin/xcode-select ] || /usr/bin/xcode-select -p >/dev/null; }; then
  rows=$("$py" -I -S -c '
import json, sys
try:
    d = json.load(open(sys.argv[1], encoding="utf-8"))
except Exception:
    sys.exit(0)
r = d.get("rate_limits") if isinstance(d, dict) else None
for k, v in (r.items() if isinstance(r, dict) else ()):
    u = v.get("used_percentage") if isinstance(v, dict) else None
    if isinstance(u, bool) or not isinstance(u, (int, float)):
        continue
    t = v.get("resets_at")
    t = "" if isinstance(t, bool) or not isinstance(t, (int, float)) else repr(t)
    print("%s\t%s\t%s" % (k, repr(u), t))
' "$in")
else
  rows=$(awk '
function keep(field, num) {
  w = key[2]
  if (!(w in seen)) { seen[w] = 1; order[++count] = w }
  if (field == "used_percentage") used[w] = num
  else resets[w] = num
}
{ s = s $0 "\n" }
END {
  n = length(s); i = 1; d = 0; wantkey = 0
  while (i <= n) {
    ch = substr(s, i, 1)
    if (ch == "\"") {
      rest = substr(s, i + 1)
      if (!match(rest, /^([^"\\]|\\.)*"/)) break
      str = substr(rest, 1, RLENGTH - 1)
      i += RLENGTH + 1
      if (d > 0 && kind[d] == "o" && wantkey) { key[d] = str; wantkey = 0 }
      continue
    }
    if (ch == "{" || ch == "[") {
      d++; kind[d] = (ch == "{") ? "o" : "a"; key[d] = ""; wantkey = (ch == "{"); i++
      continue
    }
    if (ch == "}" || ch == "]") { if (d > 0) d--; wantkey = 0; i++; continue }
    if (ch == ",") { wantkey = (d > 0 && kind[d] == "o"); i++; continue }
    if (ch ~ /[-0-9]/ && match(substr(s, i), /^-?[0-9][0-9.eE+-]*/)) {
      num = substr(s, i, RLENGTH); i += RLENGTH
      if (d == 3 && kind[1] == "o" && key[1] == "rate_limits" && kind[2] == "o" && kind[3] == "o" && (key[3] == "used_percentage" || key[3] == "resets_at"))
        keep(key[3], num)
      continue
    }
    i++
  }
  for (k = 1; k <= count; k++)
    if (order[k] in used) print order[k] "\t" used[order[k]] "\t" resets[order[k]]
}' "$in")
fi
at=$(date +%s)
case $at in '' | *[!0-9]*) at= ;; esac
json=
[ -z "$at" ] || json=$(printf '%s\n' "$rows" | awk -v at="$at" '
function plain(x) { sub(/^0+/, "", x); if (x == "" || x ~ /^[.]/) x = "0" x; return x }
BEGIN { FS = "\t" }
$1 ~ /^[A-Za-z0-9_]+$/ && $2 ~ /^[0-9]+([.][0-9]+)?$/ {
  u = $2
  if (u ~ /[.]/) { sub(/0+$/, "", u); sub(/[.]$/, "", u) }
  u = plain(u)
  r = $3
  if (r ~ /^[0-9]+([.][0-9]*)?$/) { sub(/[.].*$/, "", r); r = plain(r) } else r = ""
  item = "\"" $1 "\":{\"used_percentage\":" u
  if (r != "") item = item ",\"resets_at\":" r
  out = out sep item "}"
  sep = ","
}
END { if (out != "") printf "{\"at\":%s,\"rate_limits\":{%s}}\n", at, out }')
if [ -n "$json" ] && part=$(mktemp "$folder/claude-$account.json.XXXXXX"); then
  if printf '%s\n' "$json" >"$part"; then
    mv -f "$part" "$folder/claude-$account.json" || rm -f "$part"
  else
    rm -f "$part"
  fi
fi
rm -f "$in"
) &
exit 0
