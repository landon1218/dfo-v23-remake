// The dome of Nen Guard.
fn start(me) {
    me.barrier(this.wide, this.strength);
    me.size(this.wide * 100 / 240.0);
    me.effect(0, 0);
    me.effect(1, 0);
    me.last(this.time);
}

fn hurt(me, foe, amount) {
    me.sound("CONDTION_LIGHT");
    if me.barrier_left > 0 { return; }
    for friend in me.friends(this.wide / 2, this.wide / 2, this.wide / 5) { friend.invincible(this.untouchable); }
    me.done();
}

fn over(me) { me.done(); }
