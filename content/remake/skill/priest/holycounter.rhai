// Sacred Counter: he kneels in prayer; struck meanwhile, he answers with a body blow that slides at the attacker.
// Columns: 0 percent. Fixed: 0 and 1 slide, 2 percent against the undead, demons and spirits.
// Code: 00712390 and 0070d7d0 state 0x1f; the pause before the blow, "hc delay", is in data/skill/priest.sd.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 17);
        me.stop();
        // Blows do not shake him from prayer: they set off the counter.
        me.armor("super");
        me.sound("PR_HC_PRAY");
        return;
    }
    if me.stage == 1 {
        // Struck: stand fast for a moment, then strike.
        me.pause();
        me.invincible(me.tuned("hc delay") + 200);
        me.last(me.tuned("hc delay"));
        return;
    }
    me.play("etc", 18);
    me.resume();
    me.armor("none");
    me.strike(14);
    me.percent(me.info(0));
    me.unholy(me.fixed(2));
    me.slide(me.fixed(0), me.fixed(1));
    me.sound("PR_HC_ATK");
    me.sound("H_COUNTER");
    me.effect("holycounter", 1);
}

fn hurt(me, foe, amount) {
    if me.stage != 0 { return; }
    me.face(foe);
    me.enter(1);
}

fn over(me) { if me.stage == 1 { me.enter(2); } else { me.done(); } }
