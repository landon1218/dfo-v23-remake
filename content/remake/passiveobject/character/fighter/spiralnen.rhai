// A ball of Spiral Nen. It goes round its maker every 900 ms and lasts until it has struck so many times.
fn start(me) { me.trail("spiralnentail", 30); this.age = if this.side { 450 } else { 0 }; this.struck = 0; }

fn tick(me) {
    let master = me.master;
    if master == () || !master.alive { return me.done(); }
    this.age += 1000 / 60;
    let turn = this.age / 900.0 * 6.2832;
    me.shift_to(master.x + 60 * turn.sin(), master.y + 60 * turn.cos() * 0.4);
    me.set_height(master.z + 50 - 40 * turn.sin());
    if me.every(this.every) { me.again(); }
}

fn hit(me, foe) {
    this.struck += 1;
    if this.struck >= this.hits { me.done(); }
}

fn over(me) {}
