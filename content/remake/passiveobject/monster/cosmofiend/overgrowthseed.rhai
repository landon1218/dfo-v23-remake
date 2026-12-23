// One of Nightshade's seeds (30521). From its `[int data]`: 1500 HP; it grows into a plant of Pandemonium, three times
// as fast under her sun, and the plant turns into a Misty Lime after a minute.
fn start(me) {
    if me.stage == 0 {
        me.toughen(1500);
        me.disarm();
        me.sound("OVERGROWTH_SEED");
        me.last(1500);
    } else if me.stage == 1 {
        me.play("etc", 0);
        let fiend = me.master;
        me.pace("fixed");
        if fiend != () && fiend.recall("sun") > 0 { me.haste(3); }
    } else {
        // Nothing to be seen of it any more; it only waits.
        me.play("etc", 9);
        me.summon(905, me.char_level, 0, 0, 0);
        me.last(60000);
    }
}

fn over(me) {
    if me.stage < 2 { me.enter(me.stage + 1); return; }
    for plant in me.made(905) {
        me.summon(1060, me.char_level, 0, 0, 0);
        plant.fade(0);
    }
    me.done();
}
