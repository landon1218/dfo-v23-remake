// Blood shoots out of the broken ground.
fn start(me) {
    let which = "outragebreak/bloodexp" + (1 + me.pick(2));
    let x = me.random(-90, 90);
    me.effect("outragebreak/bloodexp_glow", -1, x, 0);
    me.effect(which + "_none", 1, x, 0);
    me.effect(which + "_ldodge", 2, x, 0);
    me.burst("passiveobject/character/swordman/particle/outragebreak_drops.ptl", 0, 0, 0);
}
