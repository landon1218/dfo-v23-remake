// Master (202), who fights as Alex does: below half of his health he moves so many percent faster (`[int data]`), attack 1
// is a leap that strikes on the way up and on the way down, 2 spits and 3 spits three times.
fn buff_tick(me) {
    this.begins(me);
    if this.angry != true && me.hp < me.hp_max * 0.5 {
        this.angry = true;
        me.boost("anger", 0, #{ move_speed: `${me.number(0)}%` });
    }
    let n = me.attack_number;
    if n == 1 {
        if this.at(me, 2) { this.leap(me, 300, 0.8); }
        if this.air == true && me.rising < 0 && me.frame == 2 { me.set_frame(3); me.again(); }
        if this.lands(me) { me.set_frame(5); }
    } else if n >= 2 && (this.at(me, 3) || n == 3 && (this.at(me, 5) || this.at(me, 10))) {
        me.effect(0, 1);
        me.fling("monster/hunter/particle/hunterspittle.ptl", 30003, 45, 1, 60, #{ blow: 0 });
    }
}
