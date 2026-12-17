#!/bin/bash
# States of a class with the noise taken out: re/brief.sh CLASS MAX 0xNN...
c=$1; m=$2; shift 2
python re/state.py $c "$@" 2>/dev/null | sed -E '
s/FUN_00498e60\([^)]*\);|speed_source\([^)]*\);|move\([01],0,0,0,0,0\);|s49c\([^)]*\);|goto [A-Za-z_0-9]+;|LAB_[0-9a-f]+:|code_r0x[0-9a-f]+://g
s/use_speed\(2,0\);|param_4 = \(param_4 & -256\);|DAT_00f5478c = 0;|local_8\._0_1_ = [^;]*;|FUN_00644d50\(\);|FUN_00407120\(\);//g
s/"Effect\/Animation\//"/g; s/\(new Ani\(path\(([^,]*),1\),[^)]*\)\)/Ani(\1)/g; s/\(new Ani\(("[^"]*")\)\)/Ani(\1)/g
s/,0,0,0,0,0,0,0,1\)/,~)/g; s/,0,0,0,0,1,0,0,1\)/,~1)/g; s/,-1,-1,0xc,0,0\)/)/g; s/\(\*\*\(\*me \+ 0x2b8\)\) /make/g; s/drop_effect\([^;]*;//g
s/cVar2 = mine\(\),|\(cVar2 != .\\0.\)|\(mine\(\)\)//g; s/piVar[0-9]+ = piVar[0-9]+ \+ 1;|iVar[0-9]+ = iVar[0-9]+ \+ -?1;//g
s/  +/ /g' | cut -c1-$m
