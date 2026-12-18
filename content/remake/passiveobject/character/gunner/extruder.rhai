// X-1 Extruder orb (22237): blasts forward dragging enemies and detonating at the end of its flight.
fn start(me) {
    me.strike(0);
    me.power(this.power);
    if this.size != () { me.size(this.size); }
    me.move_at(this.speed, 0, 0);
    me.last(this.fly_ms);
}

fn tick(me) { if me.every(120) { me.again(); } }
fn over(me) { me.shake(9, 300); me.done(); }
