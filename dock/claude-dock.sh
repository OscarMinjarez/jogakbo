#!/bin/bash
# Claude Code hook: tells the tablet what Claude is doing.
# Sends ONLY: session code, kind of activity and time. Never sends
# messages, commands, paths or file names.
# The address (user@ip) is in tablet.txt, next to this file
read -r tablet < "${BASH_SOURCE[0]%/*}/tablet.txt" 2>/dev/null; tablet=${tablet%$'\r'}
[ -n "$tablet" ] || exit 0
j=$(head -c 8000; cat >/dev/null)
field() { local re="\"$1\" *: *\"([^\"\\\\]*)\""; [[ $j =~ $re ]] && v=${BASH_REMATCH[1]} || v=; }
field hook_event_name; ev=$v
field session_id; id=${v//[^a-z0-9]/}; id=${id:0:10}
[ -n "$ev" ] && [ -n "$id" ] || exit 0
case $ev in
  SessionStart) e=ready; [[ $j == *'"source":"compact"'* ]] && e=thinking;;
  UserPromptSubmit|PostToolUse|PostToolUseFailure) e=thinking;;
  PreToolUse) field tool_name
    case $v in
      Edit|Write|NotebookEdit) e=writing;;
      Read|Grep|Glob|LSP) e=reading;;
      Bash|PowerShell|Monitor) e=running;;
      WebSearch|WebFetch) e=web;;
      Agent|Task|SendMessage) e=agents;;
      AskUserQuestion|ExitPlanMode) e=waiting;;
      *) e=working;;
    esac;;
  PermissionRequest) e=waiting;;
  PreCompact) e=compacting;;
  Stop) e=done;;
  StopFailure) e=error;;
  Interrupt) e=ready;;
  SessionEnd) e=end;;
  *) exit 0;;
esac
pe=
t=${EPOCHREALTIME:-$(date +%s)000000}; t=${t//[.,]/}; t=${t:0:13}
d=${TEMP:-/tmp}/claude-dock; [ -d "$d" ] || mkdir -p "$d"
# the same state is not sent again for 60 s
if [ -f "$d/$id" ]; then read -r pe pt < "$d/$id"; [ "$pe" = "$e" ] && [ $((t - ${pt:-0})) -lt 60000 ] && exit 0; fi
if [ "$e" = end ]; then rm -f "$d/$id"; else echo "$e $t" > "$d/$id"; fi
s=/c/Windows/System32/OpenSSH/ssh.exe; [ -x "$s" ] || s=ssh      # on Linux and macOS, the system one
MSYS_NO_PATHCONV=1 "$s" -n -T -o BatchMode=yes -o ConnectTimeout=3 \
  -o ServerAliveInterval=3 -o ServerAliveCountMax=1 "$tablet" "/opt/dock/dock-in $id $e $t $pe" >/dev/null 2>&1 &
exit 0
