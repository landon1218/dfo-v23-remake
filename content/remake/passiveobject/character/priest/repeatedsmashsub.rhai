// The shockwave of Chaos Hammer's last blow: it may stun whom it strikes. Its maker gives stun: [chance, level, ms].
// Code: 005d2350.
fn start(me) {
    me.effect(0, -1);
    me.effect(1, 1);
}

fn hit(me, foe) {
    if this.stun != () { me.afflict(foe, "stun", this.stun); }
}
