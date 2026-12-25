// G-3 Raptor (22252): above whoever it is after, a beam (`[etc motion]` 3) hangs down from it, 305 long. 2 is the machine as
// it floats, 0 and 1 as it goes, 4 and 5 are lights at the end and the beginning of the beam.
fn start(me) {
    me.play("etc", 2);
    me.sound("G3_LOOP");
    this.fires = false;
    me.last(this.life);
}

fn tick(me) {
    me.remember("left", this.life - me.age);
    let m = me.master;
    if m == () || !m.alive { return me.done(); }
    let foe = this.prey;
    if foe == () || !foe.alive || abs(foe.x - m.x) > this.range {
        // The nearest to him, or the next one for the other.
        let near = m.foes_round(this.range);
        foe = if near.is_empty() { () } else { near[this.slot % near.len] };
        if foe != () { me.sound("G3_MOVE"); }
        this.prey = foe;
    }
    let to = if foe == () { [m.x + (this.slot * 60 - 30), m.y, 110 + m.z] } else { [foe.x + this.slot * 20 - 10, foe.y + this.slot, 290] };
    let far = [to[0] - me.x, to[1] - me.y, to[2] - me.z];
    let step = |n, most| max(-most, min(most, n));
    me.shift_to(me.x + step.call(far[0], 9.0), me.y + step.call(far[1], 5.0));
    me.set_height(me.z + step.call(far[2], 8.0));
    let above = foe != () && abs(far[0]) < 30 && abs(far[1]) < 12 && abs(far[2]) < 20;
    if above != this.fires {
        this.fires = above;
        if above {
            for n in [3, 5] { me.wear(n, 1); }
            me.wear(4, 1, 0, 285);
            me.sound("G3_SHOT_LOOP");
        } else {
            for n in 3..=5 { me.drop(n); }
        }
    }
    if !above || !me.every(this.gap) { return; }
    me.strike(0);
    me.percent(this.part);
    for one in me.foes(30, 30, 14) { me.hit(one); }
    me.disarm();
}

fn over(me) { if me.age >= this.life { me.done(); } }
