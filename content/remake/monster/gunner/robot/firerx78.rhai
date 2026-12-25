// Red Land Runner of Mech Drop (60014): faster than the others, and its burst (22222) burns.
fn buff_start(me) { me.play("etc", 3); }

fn buff_tick(me) {
    let m = me.master;
    let mine = m != () && m.level_of("mechadrop") > 0;
    if this.robot_is_due(me, if mine { m.fixed_of("mechadrop", 4) } else { 5000 }, 430) {
        this.robot_bursts(me, 22222, "mechadrop", 7, if mine { m.info_of("mechadrop", 8) } else { 100 }, "rx78_boom");
    }
}
