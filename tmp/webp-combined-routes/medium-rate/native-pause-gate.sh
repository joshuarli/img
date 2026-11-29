set -eu
batch_pid=$1
capture=$2
shift 2
paused=0
resume() {
  if [ "$paused" = 1 ]; then kill -CONT "$batch_pid" 2>/dev/null || true; paused=0; fi
}
trap resume EXIT
trap 'resume; exit 130' HUP INT TERM
attempt=0
while [ -r "/proc/$batch_pid/cmdline" ]; do
  case "$(tr '\000' ' ' < "/proc/$batch_pid/cmdline" 2>/dev/null || true)" in
    *"$capture"*) ;;
    *) exit 2 ;;
  esac
  if [ "$(cat "/proc/$batch_pid/wchan" 2>/dev/null || true)" = hrtimer_nanosleep ]; then
    kill -STOP "$batch_pid"
    paused=1
    if [ -z "$(cat "/proc/$batch_pid/task/$batch_pid/children")" ]; then
      printf 'Suspended native batch between attempts at process %s\n' "$batch_pid"
      break
    fi
    resume
  fi
  children=$(cat "/proc/$batch_pid/task/$batch_pid/children" 2>/dev/null || true)
  gate_pid=$(printf '%s' "$children" | awk 'NF==1 {print $1}')
  if [ -n "$gate_pid" ]; then
    gate_args=$(tr '\000' ' ' < "/proc/$gate_pid/cmdline" 2>/dev/null || true)
    gate_kind=
    case "$gate_args" in
      *perf-gate-ready" -1 ") gate_kind=post ;;
      *perf-gate-ready" ") gate_kind=pre ;;
    esac
    if [ -n "$gate_kind" ]; then
        kill -STOP "$batch_pid"
        paused=1
        children=$(cat "/proc/$batch_pid/task/$batch_pid/children" 2>/dev/null || true)
        if [ "$(printf '%s' "$children" | awk 'NF==1 {print $1}')" = "$gate_pid" ]; then
          if [ "$gate_kind" = pre ]; then
            kill -TERM "$gate_pid" 2>/dev/null || true
            printf '%s %s\n' "$(date -u +%FT%TZ)" "pre-round gate deferred for isolated parser checks" >> "${capture%.json}.manual-deferrals.log"
          fi
          gate_wait=0
          while [ "$gate_wait" -lt 50 ]; do
            gate_status=$(ps -o stat= -p "$gate_pid" 2>/dev/null || true)
            case "$gate_status" in
              Z*)
                printf 'Suspended native batch at the %s-round gate at process %s\n' "$gate_kind" "$batch_pid"
                break 2 ;;
            esac
            gate_wait=$((gate_wait+1))
            sleep 0.2
          done
        fi
        resume
    fi
  fi
  attempt=$((attempt+1))
  if [ "$attempt" -ge 600 ]; then exit 75; fi
  sleep 0.2
done
"$@"
resume
printf 'Native batch resumed\n'
