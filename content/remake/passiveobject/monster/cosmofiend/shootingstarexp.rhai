// The burst of Blaze's great star (30501).
fn start(me) {
    me.effect("shootingstar_glowexp", 1);
    me.burst("passiveobject/monster/cosmofiend/particle/shootingstarexp.ptl", 0, 0, 10);
    me.sound("SSTAR_HIT");
}

fn over(me) { me.done(); }
