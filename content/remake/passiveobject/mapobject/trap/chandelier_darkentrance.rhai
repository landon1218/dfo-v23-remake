// The chandeliers of Dark Entrance (890). `[int data]` 2 to 5: how high they hang lit and raised, and how dark it is then. The
// switch (889) lowers and raises them. How fast they move is a guess.
fn start(me) {
    me.disarm();
    me.wear(1, -1);
    for n in 5..8 { me.wear(n, 1); }
    me.wear(8, 1);
    this.dark = true;
    me.set_height(me.number(3));
}

fn tick(me) {
    let lit = me.recall("lit") > 0.0;
    if lit == this.dark {
        this.dark = !lit;
        if lit { me.drop(8); } else { me.wear(8, 1); }
    }
    let goal = me.number(if lit { 2 } else { 3 });
    if me.z == goal { return; }
    let on = 300.0 / 60;
    me.set_height(if me.z < goal { min(goal, me.z + on) } else { max(goal, me.z - on) });
}

fn over(me) { }
