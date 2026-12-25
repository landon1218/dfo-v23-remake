// Where Wild Cannon Spike comes down: a wave over the ground, and stones that stand up around it and break again.
fn start(me) {
    me.effect("wildcannonspike/sub2", -1);
    me.last(900);
    for n in 1..=3 {
        me.wear("wildcannonspike/stone" + n, n);
        me.wear("wildcannonspike/stone" + n + "layer", n + 3);
    }
}

fn tick(me) { if me.after(200) { me.disarm(); } }

fn over(me) {
    for n in 1..=2 {
        me.scene("wildcannonspike/stoneexp" + n, if n == 1 { -60 } else { 60 }, n, 0);
        me.scene("wildcannonspike/stoneexp" + n + "layer", if n == 1 { -60 } else { 60 }, n + 2, 0);
    }
    me.done();
}
