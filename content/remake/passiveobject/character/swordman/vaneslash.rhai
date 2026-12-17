// The wheel: turns on the spot and throws those in it off at the end.
fn start(me) {
    me.sound("YEOLPA_WIND");
    me.effect(0, 1);
    this.n = 0;
}

fn tick(me) {
    if this.n >= this.hits || !me.every(this.ms / (this.hits + 1)) { return; }
    this.n += 1;
    if this.n < this.hits { return me.again(); }
    this.blow(me, 0, this.percent);
    me.last(me.age + 300);
}

fn over(me) { if this.n >= this.hits { me.done(); } }
