// Claws out of the ground; the last one throws.
fn start(me) {
    me.play("etc", 0);
    me.last(500);
    me.effect("waveeye/claw" + (1 + me.pick(2)), 1);
    if this.last { this.blow(me, 0, this.percent); }
}

fn over(me) { me.done(); }
