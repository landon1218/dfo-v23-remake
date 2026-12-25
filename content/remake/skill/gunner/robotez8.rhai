// Ez-8 Time Bomb: puts down a robot (60003) that blows up (22215) after a while; holding the key makes that longer.
// Columns: 0 level of the robot, 1 percent, 2 ms until then, 3 size, 4 and 5 how much longer at least and at most.
// Fixed: 0 for how long holding the key counts.
fn start(me) {
    if me.stage == 0 { this.voice(me, "R_GN_COUNTDOWN", "R_FG_CDOWN"); return this.spell(me, 150); }
    if me.stage == 1 {
        this.held = 0.0;
        me.play("etc", 34);
        me.pause();
        return;
    }
    me.sound("ROBOT_SET_0" + (1 + me.pick(3)));
    me.remember("ez8_more", lerp(me.info(4), me.info(5), this.held, max(1, me.fixed(0))));
    me.summon(60003, me.info(0), 35, 0, 0);
    me.last(200);
}

fn tick(me) {
    if me.stage != 1 { return; }
    let whole = me.fixed(0);
    if me.holds("skill") && this.held < whole {
        this.held += 1000.0 / 60;
        if this.held >= whole {
            me.effect("robotez8fullcharge1", 1, 30, -20);
            me.effect("robotez8fullcharge2", 1, 30, -20);
        }
        return;
    }
    me.enter(2);
}

fn over(me) { if me.stage == 0 { me.enter(1); } else if me.stage == 2 { me.done(); } }
