// EX-S Viper (60004): a cannon on its carriage that fires a few times in a row (22016) at whoever comes before it. Broken,
// or when its time is up, it blows up (22216). `[etc motion]`: 1 is the cannon, 2 how it fires, 5 its glow, 7 the back of
// the carriage, 8 and 9 the robot that works it.
fn buff_start(me) {
    me.wear(7, -1);
    me.wear(1, 1, 3, -58);
    me.wear(8, 1);
    this.shots = 0;
    this.next = 0.0;
    me.sound("ROBOT_EX_READY");
}

fn buff_tick(me) {
    let m = me.master;
    let mine = m != () && m.level_of("robotexs") > 0;
    if me.age > (if mine { m.info_of("robotexs", 3) } else { 15000 }) || me.recall("boom") > 0 || !me.alive {
        me.burst("monster/gunner/robot/particle/exs_robotboom.ptl", 0, 0, 40);
        return this.robot_bursts(me, 22216, "robotexs", 2, 100, "exs_boom");
    }
    if this.begins(me) {
        this.shots = if mine { m.fixed_of("robotexs", 1) } else { 5 };
        this.next = me.age;
        me.rest(0, (if mine { m.fixed_of("robotexs", 0) * this.shots + m.fixed_of("robotexs", 2) } else { 2000 }));
        me.drop(1);
        me.drop(8);
        me.wear(2, 1, 3, -58);
        me.wear(9, 1);
    }
    if this.shots <= 0 || me.age < this.next { return; }
    this.next += if mine { m.fixed_of("robotexs", 0) } else { 200 };
    this.shots -= 1;
    me.effect(5, 1, 3, -58);
    me.effect("monster/gunner/robot/exs_ani/shoot", 1, 72, -58);
    me.sound("ROBOT_EX_0" + (1 + me.pick(3)));
    let given = #{};
    if m != () { given = #{ by: m, percent: m.info_of("robotexs", 1) }; }
    me.fling("monster/gunner/robot/particle/exs_bullet.ptl", 22016, 80, 0, 58, given);
    if this.shots == 0 {
        me.drop(2);
        me.drop(9);
        me.wear(1, 1, 3, -58);
        me.wear(8, 1);
    }
}
