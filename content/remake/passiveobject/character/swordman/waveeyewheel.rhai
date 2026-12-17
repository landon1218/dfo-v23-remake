// The wheel: turns on the spot for a moment, then rolls ahead.
fn start(me) {
    if me.stage == 0 { return me.play("etc", 0); }
    me.play("etc", 1);
    me.wear(2, 1);
    if me.stage == 1 { me.strike_as("stand", 0); } else { me.strike(0); }
    me.percent(this.percent);
    if me.stage == 2 { me.move_at(400, 0, 0); }
    me.last(if me.stage == 1 { me.tuned("we wheel stay time") } else { me.tuned("we wheel move time") });
}

fn tick(me) { if me.stage > 0 && me.every((me.tuned("we wheel stay time") + me.tuned("we wheel move time")) / me.tuned("we wheel hit count")) { me.again(); } }
fn over(me) { if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); } }
