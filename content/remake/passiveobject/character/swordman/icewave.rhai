// One block of ice, which brings up the next.
fn start(me) {
    me.sound("ICEWAVE_CREATE");
    me.status("freeze", this.freeze);
}

// It splinters as it goes.
fn over(me) {
    for bits in ["", "smoke", "star"] {
        me.burst("passiveobject/character/swordman/particle/icewaveparticle" + bits + ".ptl", 0, 0, 0);
    }
    me.done();
}

fn tick(me) {
    if me.after(this.wait) && this.n + 1 < this.count {
        let next = this;
        next.n += 1;
        me.make(20002 + next.n % 6, 40, if next.n % 2 == 0 { -8 } else { 8 }, 0, next);
    }
}
