// Flies to its target and strikes there.
fn start(me) {
    if me.stage == 0 {
        let s = this.ms / 1000;
        me.move_at(this.to[0] / s, this.to[1] / s, (this.to[2] - 80) / s);
        me.gravity(0);
        me.last(this.ms);
        me.trail("waveeye/speartail", 25);
    } else {
        me.stop();
        me.play("etc", 0);
        me.strike_as("stand", 0);
        me.percent(this.percent);
        me.effect(1, 1);
    }
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
