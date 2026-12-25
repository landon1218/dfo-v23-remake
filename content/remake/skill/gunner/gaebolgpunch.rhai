// Gaebolg Punch: opens a gate, out of which the fist of a giant robot comes (22228).
// Columns: 0 power of each blow. Fixed: 0 how high it throws, 1 how fast back, 2 how many blows.
fn start(me) {
    me.play("etc", 59);
    me.effect("gaebolgpunch", 1);
    me.sound("GN_GPUNCH_01");
    me.sound("GPUNCH_LIGHT");
    me.stop();
    me.invincible(1500);
    me.make(22228, 40, 1, 0, #{ power: me.info(0), hits: max(1, me.fixed(2)), lift: me.fixed(0), back: me.fixed(1) });
}

fn frame(me, n) {
    if n != 3 { return; }
    me.effect("gaebolgpunchclick", 1);
    me.sound("GN_GPUNCH_02");
}
