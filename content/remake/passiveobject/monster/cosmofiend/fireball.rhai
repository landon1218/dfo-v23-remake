// One of Blaze's fireballs (30502).
fn start(me) {
    if me.stage == 1 { me.play("etc", 0); me.last(1500); }
    me.gravity(0);
    me.move_at(420, 0, 0);
}

fn hit(me, foe) { me.sound("BLAZE_HIT"); me.scene("passiveobject/monster/cosmofiend/animation/shootingstar_glowexp", 0, 1, 0); me.done(); }

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
