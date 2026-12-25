// Ez-8 Time Bomb (60003): it stands there, blinks (`[etc motion]` 0), opens (1) and blows up (22215). The Mechanic's note
// `ez8_more` says how much longer that takes for having held the key.
fn buff_tick(me) {
    let m = me.master;
    let mine = m != () && m.level_of("robotez8") > 0;
    if this.fuse == () {
        this.fuse = if mine { m.info_of("robotez8", 2) + m.recall("ez8_more") } else { 3000 };
        this.part = 0;
    }
    let left = this.fuse - me.age;
    if this.part == 0 && left < 1700 {
        this.part = 1;
        me.play("etc", 0);
        me.sound("ROBOT_CLICK_LOOP");
    } else if this.part == 1 && left < 680 {
        this.part = 2;
        me.play("etc", 1);
    }
    if left <= 0 || me.recall("boom") > 0 || !me.alive {
        this.robot_bursts(me, 22215, "robotez8", 1, if mine { m.info_of("robotez8", 3) } else { 100 }, "ez8_boom");
    }
}
