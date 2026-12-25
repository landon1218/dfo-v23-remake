// Rises with a shock, and strikes the ground at the end.
fn start(me) {
    for i in 0..=8 { me.effect(i, if i < 3 { i + 1 } else { -1 }); }
    me.power(this.first);
    for foe in me.foes_round(this.reach) { me.hit(foe); }
    me.disarm();
    me.shake(8, 800);
}

fn frame(me, n) {
    if n != 9 { return; }
    me.strike(0);
    me.power(this.last);
    let dead = 0;
    for foe in me.foes_round(this.reach) {
        me.hit(foe);
        if !foe.alive { dead += 1; }
    }
    me.disarm();
    me.effect(9, -1);
    me.effect(10, -1);
    me.effect(11, 4);
    me.shake(12, 800);
    if dead > 0 { me.master.boost("blache eats", this.wit_ms, #{ intelligence: this.wit * min(dead, this.most) }); }
}
