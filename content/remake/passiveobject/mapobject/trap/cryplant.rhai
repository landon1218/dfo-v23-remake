// Cry Plant (261). `[int data]`: how hard it strikes at the first and the last level, how long it rests, which element
// destroys it, what is left burning then and at which levels, and the monsters it lets be.
fn start(me) {
    this.endure(me);
    if me.stage == 1 {
        me.sound("G_TRAP_GRASS_UP");
        me.play("etc", 0);
        me.strike_as("stand", 0);
        me.power(this.scaled(me, 0, 1));
    } else {
        me.play("stand");
        me.disarm();
    }
}

fn lets_be(me, foe) {
    if foe.is_player { return false; }
    let n = 7;
    while me.number(n) != 0 {
        if me.number(n) == foe.index { return true; }
        n += 1;
    }
    false
}

fn tick(me) {
    if me.stage == 2 && me.age >= this.soon(me, me.number(2)) { me.enter(0); return; }
    if me.stage != 0 { return; }
    for f in this.upon(me, 14, 8) {
        if !this.lets_be(me, f) { me.enter(1); return; }
    }
}

fn over(me) { if me.stage == 1 { me.enter(2); } else { me.play("stand"); } }

fn hurt(me, foe, amount) {
    this.endure(me);
    if me.hit_by_element == me.number(3) {
        me.sound("TRAP_GRASS_DIE");
        me.burst("passiveobject/mapobject/trap/particle/grassdestroy.ptl", 0, 0, 20);
        me.make(me.number(4), 0, 0, 0, #{ level: this.scaled(me, 5, 6) });
        me.done();
    } else if me.stage != 1 {
        me.play("etc", if foe.x < me.x { 2 } else { 1 });
    }
}
