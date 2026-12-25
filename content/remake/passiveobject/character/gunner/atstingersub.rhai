// A bomb of the FM-92 mk2 Lancer (22261), which goes off on the ground.
fn start(me) { me.wear(0, 1); }

fn land(me) {
    if this.burst == true { return; }
    this.burst = true;
    me.drop(0);
    me.play("etc", 2);
    me.effect(1, -1);
    me.effect(3, -1);
    me.effect(4, -1);
    me.shake(6, 200);
}

fn over(me) { if this.burst == true { me.done(); } }
