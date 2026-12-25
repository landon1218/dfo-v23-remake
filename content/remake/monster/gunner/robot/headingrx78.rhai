// Heading Land Runner of Mech Drop (60015): it butts so many times, which can stun, and blows up (22227) only then.
fn buff_start(me) {
    me.play("etc", 3);
    this.butts = 0;
}

fn buff_tick(me) {
    let m = me.master;
    let mine = m != () && m.level_of("mechadrop") > 0;
    if this.begins(me) {
        this.butts += 1;
        me.effect(0, 1);
        me.sound("ROBOT_BUTTING_ACT");
        if mine {
            me.percent(m.info_of("mechadrop", 9));
            me.status("stun", [m.info_of("mechadrop", 10) / 10, m.info_of("mechadrop", 11), m.info_of("mechadrop", 12)]);
        }
    }
    let most = if mine { m.fixed_of("mechadrop", 5) } else { 3 };
    if this.butts >= most && me.attack_number < 0 || me.age > 15000 || me.recall("boom") > 0 || !me.alive {
        this.robot_bursts(me, 22227, "mechadrop", 5, if mine { m.info_of("mechadrop", 6) } else { 100 }, "rx78_boom");
    }
}
