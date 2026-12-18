// Rising Shot: one shot with the other hand that throws whoever it hits up and back. Out of Mach Kick (Triple
// Clutch) it starts near the end of the draw, and Triple Clutch makes it stronger then.
// Columns: 0 lift, 1 push back, 2 percent. Fixed: 0 wait after the shot, divided by the reload speed.
// Code 006c3fb0 state 8 (skill 0x2f), 006cfc30 state 8: the draw is the second hand's, from frame 2.
const USE = ["attack", "skill"];

fn start(me) {
    let percent = me.info(2);
    let clutch = me.came_from("skill") && me.using("fastknee") == false && this.after_knee(me);
    if clutch { percent = percent * (100 + me.info_of("tripleclutch", 1)) / 100; }
    this.one_shot(me, #{ percent: percent, raise: me.info(0), push: me.info(1), sudden: 2 }, me.fixed(0), 1.0);
    // Out of Mach Kick the draw is all but over (frames - 3).
    if clutch { me.set_frame(max(2, me.frames - 3)); }
    this.voice(me, "R_GN_RISING_SHOT", "FG_RISINGSHOT");
}

// Triple Clutch lets Mach Kick end in this shot.
fn after_knee(me) { me.recall("after fastknee") > 0 && me.level_of("tripleclutch") > 0 }

fn tick(me) {
    if this.one_shot_tick(me) {
        let low = this.low == true;
        let way = if low { "low" } else { "level" };
        me.scene(if low { "liftshotdown" } else { "liftshotup" }, me.gun(way + " ahead"), 0, me.gun(way + " up"));
    }
}

fn over(me) { this.one_shot_over(me); }

fn leave(me) { me.remember("after fastknee", 0); }
