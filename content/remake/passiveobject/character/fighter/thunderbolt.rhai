// Suplex Thunder: lightning that strikes the thrown enemy and those about it.
fn start(me) {
    if this.shock != () { me.status("lightning", this.shock); }
}

fn frame(me, n) {
    if n == 1 {
        me.burst("equipment/character/particle/thunderboltparticle.ptl", 0, 0, 0);
        me.shake(2, 150);
    }
}
