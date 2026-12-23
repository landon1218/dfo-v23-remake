// A chandelier (268) shakes when somebody is below it, falls and burns. `[int data]`: the levels of the small and the great
// fires. How long it shakes and how many fires there are is a guess.
fn start(me) {
    if me.stage == 0 {
        me.disarm();
        me.wear(1, -1);
        for n in 5..8 { me.wear(n, 1); }
    } else if me.stage == 1 {
        me.play("etc", 3);
        me.disarm();
        me.drop(1);
        me.wear(2, -1);
        me.wear(4, 1);
    } else {
        for n in 1..8 { me.drop(n); }
        me.play("stand");
        me.strike_as("stand", 0);
        me.gravity(1500);
    }
}

fn tick(me) {
    if me.stage == 0 && !this.upon(me, 40, 14).is_empty() { me.enter(1); }
    if me.stage == 1 && me.age >= this.soon(me, 800) { me.enter(2); }
}

fn land(me) {
    if me.stage != 2 { return; }
    for x in [-35, 35] { me.make(40003, x, 0, 0, #{ level: me.number(0) }); }
    me.make(40006, 0, 0, 0, #{ level: me.number(1) });
    me.done();
}

fn over(me) { }
