// The stone of Wild Cannon Spike: it bursts out of the ground, glows and breaks.
fn start(me) {
    me.effect(0, 1);
    me.effect(1, 2);
    me.effect(2, 3);
}

fn frame(me, n) {
    if n == 14 {
        me.strike(0);
        me.power(this.last);
        me.effect(3, 3);
        for i in 1..=2 { me.scene("wildcannonspike/explight" + i, 0, i, 0); }
        me.scene("wildcannonspike/floordisappear", 0, -1, 0);
        me.burst("passiveobject/character/fighter/particle/wildcannonspikeexp.ptl", 0, 0, 0);
        if this.spare != () { me.spare(this.spare); }
    }
}
