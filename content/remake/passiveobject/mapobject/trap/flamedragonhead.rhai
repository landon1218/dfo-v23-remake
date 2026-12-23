// Red dragon's heads (1037, 1041, 1045) breathe fire as long as their picture says, then rest as long.
fn tick(me) {
    if me.worn > 0 { return; }
    if me.stage == 0 {
        if me.age >= this.soon(me, 3000) { me.enter(1); }
        return;
    }
    if me.every(500) { me.again(); }
    if me.age >= 3000 { me.enter(0); }
}

fn start(me) {
    this.turn(me);
    if me.stage == 0 {
        me.play("stand");
        me.disarm();
        return;
    }
    me.play("etc", 1);
    me.strike_as("stand", 0);
    let front = me.index == 1045;
    let file = "passiveobject/mapobject/trap/particle/flamethrower" + if front { "vertical.ptl" } else { ".ptl" };
    me.burst(file, if front { 0 } else { 35 }, 1, 85);
}
fn over(me) { }
