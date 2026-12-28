#!/bin/bash
# Hook of Claude Code and of other AIs: tells the dock what they are doing: the one open in this PC, the one
# of a tablet, or both. Sends ONLY: name of the AI, session code, kind of activity and time. Never sends
# messages, commands, paths or file names.
#   claude-hook.sh [AI]                    its hooks call it, with their JSON (without a name, Claude)
#   claude-hook.sh AI STATE [SESSION]      from any other program. STATE: ready, thinking, writing, reading,
#                                          running, web, agents, working, waiting, compacting, done, error or end
# The address of the tablet (user@ip) is next to this file: in tablet.txt or, after `jogakbo connect`, in device.txt.
# The open dock leaves its path in "exe"
simple() { v=$(printf %s "$1" | LC_ALL=C tr 'A-Z' 'a-z' | LC_ALL=C tr -cd 'a-z0-9'); }
simple "${1:-claude}"; ai=${v:0:20}; [ -n "$ai" ] || exit 0
# some of them want an answer: nothing is changed
if [ $# -lt 2 ]; then case $ai in cursor) echo '{"continue":true}';; gemini) echo '{}';; esac; fi
here=${BASH_SOURCE[0]%/*}
read -r tablet 2>/dev/null < "$here/tablet.txt" || { read -r tablet; read -r key; } 2>/dev/null < "$here/device.txt"
tablet=${tablet%$'\r'}; key=${key%$'\r'}      # key: how known_hosts calls it, if it has another address now
read -r exe 2>/dev/null < "${LOCALAPPDATA:-$HOME/.local/state}/jogakbo/exe"; [ -x "$exe" ] || exe=
if [ $# -ge 2 ]; then
  case $2 in
    ready|thinking|writing|reading|running|web|agents|working|waiting|compacting|done|error|end) e=$2;;
    *) echo "unknown state: $2" >&2; exit 1;;
  esac
  simple "$ai$3"; id=${v:0:40}
  [ -n "$tablet$exe" ] || exit 0
else
  [ -n "$tablet$exe" ] || { cat >/dev/null; exit 0; }
  j=$(head -c 8000; cat >/dev/null)
  field() { local re="\"$1\" *: *\"([^\"\\\\]*)\""; [[ $j =~ $re ]] && v=${BASH_REMATCH[1]} || v=; }
  field hook_event_name; ev=$v
  field session_id; [ -n "$v" ] || field conversation_id
  id=${v//[^a-z0-9]/}; id=${id:0:10}
  [ -n "$ev" ] && [ -n "$id" ] || exit 0
  case $ev in
    SessionStart|sessionStart) e=ready; [[ $j == *'"source":"compact"'* ]] && e=thinking;;
    UserPromptSubmit|PostToolUse|PostToolUseFailure|BeforeAgent|AfterTool|beforeSubmitPrompt) e=thinking;;
    PreToolUse|BeforeTool|postToolUse) field tool_name      # Cursor is only heard after each tool
      case $v in
        Edit|Write|NotebookEdit|apply_patch|write_file|replace|edit) e=writing;;
        Read|Grep|Glob|LSP|read_file|read_many_files|grep_search|search_file_content|glob|list_directory) e=reading;;
        Bash|PowerShell|Monitor|Shell|run_shell_command) e=running;;
        WebSearch|WebFetch|google_web_search|web_fetch|web_search) e=web;;
        Agent|Task|SendMessage|spawn_agent|task) e=agents;;
        AskUserQuestion|ExitPlanMode|ask_user) e=waiting;;
        *) e=working;;
      esac;;
    PermissionRequest|Notification) e=waiting;;
    PreCompact|preCompact|PreCompress) e=compacting;;
    Stop|stop|AfterAgent) e=done;;
    StopFailure|ErrorOccurred) e=error;;
    Interrupt) e=ready;;
    SessionEnd|sessionEnd) e=end;;
    *) exit 0;;
  esac
fi
pe=
t=${EPOCHREALTIME:-$(date +%s)000000}; t=${t//[.,]/}; t=${t:0:13}
d=${TEMP:-/tmp}/jogakbo-claude; [ -d "$d" ] || mkdir -p "$d"
# the same state is not sent again for 60 s
if [ -f "$d/$id" ]; then read -r pe pt < "$d/$id"; [ "$pe" = "$e" ] && [ $((t - ${pt:-0})) -lt 60000 ] && exit 0; fi
if [ "$e" = end ]; then rm -f "$d/$id"; else echo "$e $t" > "$d/$id"; fi
[ -n "$exe" ] && "$exe" claude-in "$id" "$e" "$t" "${pe:-none}" "$ai" >/dev/null 2>&1
[ -n "$tablet" ] || exit 0
s=/c/Windows/System32/OpenSSH/ssh.exe; [ -x "$s" ] || s=ssh      # on Linux and macOS, the system one
MSYS_NO_PATHCONV=1 "$s" -n -T -o BatchMode=yes -o ConnectTimeout=3 \
  -o ServerAliveInterval=3 -o ServerAliveCountMax=1 ${key:+-o "HostKeyAlias=$key"} "$tablet" "/opt/jogakbo/claude-in $id $e $t ${pe:-none} $ai" >/dev/null 2>&1 &
exit 0
