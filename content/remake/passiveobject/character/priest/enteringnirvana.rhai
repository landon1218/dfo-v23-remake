// Holy Amulet object (24009): appears, then detonates in EnteringNirvanaExplosion hitting twice and slowing foes.
fn start(me) {
    if me.stage == 0 { return; }
    me.play("etc", 1);
    me.strike(0);
    me.percent(this.percent);
    me.status("slow", this.slow);
    this.second = false;
}

fn frame(me, n) {
    if me.stage == 1 && !this.second && n >= 7 && this.hits > 1 {
        this.second = true;
        me.again();
    }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
