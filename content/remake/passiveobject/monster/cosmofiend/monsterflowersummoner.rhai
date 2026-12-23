// Where one of Nightshade's plants comes up (30520).
fn start(me) {
    me.effect(0, 1);
    me.effect(1, 2);
    me.effect(2, -1);
    me.effect(3, -2);
}

fn frame(me, n) { if n == 5 { me.summon(905, me.char_level, 0, 0, 0); } }

fn over(me) { me.done(); }
