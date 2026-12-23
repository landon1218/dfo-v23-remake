// A trip wire (342). `[int data]`: how many stones (344) come down, how widely, from how high, and how near one must come.
fn start(me) { me.disarm(); me.wear(0, 1); }
fn tick(me) {
    if this.upon(me, me.number(3), me.number(4)).is_empty() { return; }
    let wide = me.number(1) / 2;
    for n in 0..me.number(0) { me.make(344, me.random(-wide, wide), me.random(-20, 20), me.number(2), #{ after: n * 100 }); }
    me.done();
}
fn over(me) { }
