// The ball of lightning (24021) that the White Tigers pass round: from each to the next and back to the first. On a long
// way it grows weaker and smaller. Its speed, 750 px/s, is that of `Particle/BaekHo.ptl`. Its maker gives percent.
fn start(me) {
    me.wear(0, 1);
    me.strike(0);
    me.pour("baekhothundersmoke", 0, 0, 0);
    this.stop = 0;
    this.leave_stop(me);
}

fn leave_stop(me) {
    this.stop += 1;
    this.way = 0.0;
    me.sound("BECK_FIREBALL");
    me.scene("baekhothundersend", 0, 1, 0);
    me.again();
    this.weaken(me, 0.0);
}

fn weaken(me, by) {
    let m = me.master;
    me.strike(0);
    me.percent(this.percent * lerp(100, m.fixed_of("baekho", 6), by, 1) / 100);
    me.size(lerp(me.tuned("bh init size rate"), me.tuned("bh reduced size rate"), by, 1) * 100);
}

fn tick(me) {
    let m = me.master;
    if m == () { return me.done(); }
    let pack = this.pack(m);
    if pack.len < 2 || this.stop > pack.len { return me.done(); }
    let goal = pack[this.stop % pack.len];
    let x = goal.x - me.x;
    let y = goal.y - me.y;
    let far = (x * x + y * y).sqrt();
    let step = 750.0 / 60;
    if far <= step {
        if this.stop >= pack.len { return me.done(); }
        me.shift_to(goal.x, goal.y);
        return this.leave_stop(me);
    }
    me.face(x < 0);
    me.move_at(abs(x) / far * 750, y / far * 750, 0);
    this.way += step;
    if me.every(100) {
        let from = m.fixed_of("baekho", 4);
        let by = (this.way - from) / max(1, m.fixed_of("baekho", 5) - from);
        if by > 0 { this.weaken(me, min(1.0, by)); }
    }
}

fn hit(me, foe) { foe.scene("passiveobject/character/priest/animation/baekhothunderhit", 0, 0, foe.height / 2); }

fn over(me) { me.done(); }
