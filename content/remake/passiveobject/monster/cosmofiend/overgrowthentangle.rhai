// Nightshade's roots (30525). From their `[int data]`: they hold for five seconds and withstand 1000.
fn start(me) {
    this.held = [];
    me.toughen(1000);
    me.last(5480);
}

fn frame(me, n) {
    if n != 3 { return; }
    for foe in me.foes(45, 45, 20) {
        if foe.is_player && foe.z < 20 && me.hold(foe, (foe.x - me.x) * me.ahead, foe.y - me.y, 0) { this.held.push(foe); }
    }
}

fn over(me) { me.done(); }

fn leave(me) { me.burst("passiveobject/monster/cosmofiend/particle/entangleexp.ptl", 0, 0, 20); }
