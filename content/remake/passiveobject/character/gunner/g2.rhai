// G-2 Rolling Thunder drone (22250): orbits the Mechanic damaging foes on contact; discharges forward on re-press.
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    me.last(this.life);
}

fn tick(me) {
    if me.master != () {
        let ang = (this.phase + me.age * 0.36) * PI() / 180;
        me.shift_to(me.master.x + 55 * ang.cos(), me.master.y + 22 * ang.sin());
        me.face(me.master.left);
    }
    if me.every(400) { me.again(); }
    if me.recall("fire") > 0 {
        me.remember("fire", 0);
        me.percent(this.blast);
        me.again();
        for foe in me.foes(20, 220, 80) { me.hit_once(foe); }
        me.percent(this.percent);
    }
}

fn over(me) { me.done(); }
