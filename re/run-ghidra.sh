#!/bin/sh
# Import, analyse and decompile the captured DFO client image. The Ghidra project is kept, so
# later queries can reopen it with "-process dfo-captured-analysis.pe -noanalysis".
# GHIDRA: Ghidra's folder. IMAGE: the running client's unpacked code, as a .pe file.
W="$(cd "$(dirname "$0")/.." && (pwd -W 2>/dev/null || pwd))"
mkdir -p "$W/re/out/project"
"$GHIDRA/support/analyzeHeadless.bat" "$W/re/out/project" DFO \
  -import "$IMAGE" \
  -analysisTimeoutPerFile 7200 -scriptPath "$W/re/scripts" \
  -postScript DecompileAll.java "$W/re/out" > "$W/re/ghidra.log" 2>&1
echo "exit $?"; tail -5 "$W/re/ghidra.log"
