// Last Fighting Will (60019): it goes with the Gunner in a glow (`[etc motion]` 0) and is broken when its time is up.
fn buff_start(me) { me.wear(0, -1); }

fn buff_end(me) {
    me.burst("monster/gunner/robot/particle/ez8_boom.ptl", 0, 0, 20);
    me.sound("R_BOMB");
}
