// RX-78 Land Runner (60002): runs to the nearest enemy and blows up there (22214).
fn buff_tick(me) {
    let m = me.master;
    let mine = m != () && m.level_of("robotrx78") > 0;
    if this.robot_is_due(me, if mine { m.info_of("robotrx78", 2) } else { 7000 }, 430) {
        this.robot_bursts(me, 22214, "robotrx78", 1, if mine { m.fixed_of("robotrx78", 1) } else { 105 }, "rx78_boom");
    }
}
