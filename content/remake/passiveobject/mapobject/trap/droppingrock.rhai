// A falling rock (1029) of one of eight sizes. `[int data]`: how hard each strikes.
fn start(me) {
    let n = this.n ?? me.pick(8);
    me.play("etc", n);
    me.gravity(1500);
    if me.number(n) > 0 { me.strike_as("stand", 0); me.power(me.number(n)); } else { me.disarm(); }
}
fn land(me) { me.done(); }
fn over(me) { }
