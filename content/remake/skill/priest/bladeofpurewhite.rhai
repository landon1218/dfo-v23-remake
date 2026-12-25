// Blades of Purity: arms crossed, a cross of light cuts before him. Columns: 0 damage, 1 faster in percent, 2 the
// enemy is held longer by so many percent. Code: 00712390 state 0x24.
fn start(me) {
    me.play("etc", 25);
    me.haste(1 + me.info(1) / 100);
    me.strike(23);
    me.power(me.info(0));
    me.stun((me.info(2) + 100) / 100);
    me.effect("bladeofpurewhite/cast1", 1);
    me.effect("bladeofpurewhite/cast2", 2);
    me.sound("R_PR_ATK_01");
    me.sound("R_WHITESWORD");
}

fn hit(me, foe) {
    for n in 1..=2 { foe.scene("character/priest/effect/animation/bladeofpurewhite/hit" + n, 0, n, foe.height / 2); }
}

fn frame(me, n) { if n == 4 { me.sound("R_PR_ATK_02"); } }
