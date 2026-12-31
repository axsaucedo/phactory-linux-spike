#!/bin/sh
# An invented program for a pane: prints something believable, then does what
# it is told on stdin (working, blocked, done, idle, code, flood, tick).
e=$(printf '\033')
st() { printf "$e]7501;state=%s$e\\" "$1"; }
code() {
  printf '%s\n' "$e[35mfn$e[0m $e[34mmerge$e[0m(a: &[u32], b: &[u32]) -> Vec<u32> {" "    $e[35mlet mut$e[0m out = Vec::with_capacity(a.len() + b.len());" "    $e[35mlet$e[0m ($e[35mmut$e[0m i, $e[35mmut$e[0m j) = ($e[33m0$e[0m, $e[33m0$e[0m);" "    $e[35mwhile$e[0m i < a.len() && j < b.len() {" "        $e[90m// keep the smaller one$e[0m" "        $e[35mif$e[0m a[i] <= b[j] { out.push(a[i]); i += $e[33m1$e[0m; }" "        $e[35melse$e[0m { out.push(b[j]); j += $e[33m1$e[0m; }" "    }" "    out.extend_from_slice(&a[i..]);" "    out.extend_from_slice(&b[j..]);" "    out" "}" ""
}
agent() { printf '%s\n' "$e[1m> speed up the merge step$e[0m" "" "$e[32m*$e[0m Reading src/merge.rs" "$e[32m*$e[0m Reading tests/merge.wf" "" "  The loop copies each element twice. I will" "  reserve the output once and push in place." ""; }
tests() { i=1; while [ $i -le 9 ]; do printf "$e[32mok$e[0m   w%02d-resize-while-printing   $e[90m0.%d s$e[0m\n" $i $((i%7+1)); i=$((i+1)); done; }
case $1 in agent*) agent ;; tests*) tests ;; *) code ;; esac
stty -echo 2>/dev/null
while read -r cmd arg; do
  case $cmd in
    working|blocked|done|idle|error) st "$cmd"
      case $cmd in working) printf "$e[34m*$e[0m Editing src/merge.rs\n" ;; blocked) printf "\n$e[33m?$e[0m Run $e[1mmake bench$e[0m?  yes / no\n" ;; done) printf "$e[32m*$e[0m Done. 412 ms before, 238 ms after.\n" ;; esac ;;
    code) code ;;
    flood) i=0; while [ $i -lt "${arg:-400}" ]; do printf "$e[90m%5d$e[0m  $e[32mok$e[0m  step %d of the build, nothing to report\n" $i $i; i=$((i+1)); done ;;
    tick) i=0; while [ $i -lt "${arg:-100}" ]; do printf "\r$e[34m%s$e[0m working, %d tokens  " "*" $((i*37)); sleep 0.1; i=$((i+1)); done ;;
    cat) stty echo; exec cat ;;
  esac
done
