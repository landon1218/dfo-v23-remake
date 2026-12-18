// The twister of Twister of Judgment: it follows the nearest enemy at its own speeds, striking every `every` ms, and
// keeps turning until its maker's time for it is up. Its maker gives every, speed, deep (and life).
// Code: 0066bf10 (each tick), 0066bdb0 (a new target when it has none or the old one fell), 0066b990 (moving).
fn start(me) {
    this.target = ();
    me.sound("HOJ_LOOP");
}

fn tick(me) {
    if this.every != () && me.every(this.every) { me.again(); }
    if this.target == () || !this.target.alive {
        let near = me.foes_round(2000);
        this.target = if near.len > 0 { near[0] } else { () };
    }
    let foe = this.target;
    if foe == () { return me.move_at(0, 0, 0); }
    me.face(foe);
    let across = if abs(foe.x - me.x) < 6 { 0 } else { this.speed };
    let deep = if abs(foe.y - me.y) < 6 { 0 } else if foe.y < me.y { -this.deep } else { this.deep };
    me.move_at(across, deep, 0);
}

// The middle of the animation turns again and again.
fn over(me) { me.set_frame(6); }
