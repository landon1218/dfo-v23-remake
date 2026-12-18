// A crystal of Astral Storm (23036): falls from 250 px at 2000 px/s and faster (its particle file), sticks in the ground
// and bursts (client 005d3780).

fn start(me) {
    if me.stage == 0 {
        me.gravity(4000);
        me.move_at(0, 0, -2000);
        me.effect(0, -1);
        me.last(20000);
        this.down = false;
        return;
    }
    me.play("etc", 1);
    me.strike(0);
    me.power(this.blow);
    me.effect(2, -1);
    if this.last { me.shake(5, 500); }
    me.sound("ASTORM_EXP_LIGHT");
}

fn tick(me) {
    if me.stage != 0 { return; }
    if !this.down {
        if me.z > 0 { return; }
        this.down = true;
        me.stop();
        me.set_frame(1);
        me.sound("R_ASTORM_CRASH");
        this.since = me.age;
    }
    if me.frame > 2 { me.enter(1); }
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
