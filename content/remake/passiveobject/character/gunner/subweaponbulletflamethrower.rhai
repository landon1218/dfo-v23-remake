// M-3 Flamethrower flame stream (22201).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.percent(this.percent);
    me.last(this.life);
}

fn tick(me) {
    if me.every(this.gap) { me.again(); }
}

fn over(me) { me.done(); }
