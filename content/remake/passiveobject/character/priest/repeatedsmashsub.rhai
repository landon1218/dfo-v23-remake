// The shockwave of Chaos Hammer's last blow: it may stun whom it strikes. Its maker gives stun: [chance, level, ms].
// Code: 005d2350.
fn hit(me, foe) {
    if this.stun != () { me.afflict(foe, "stun", this.stun); }
}
