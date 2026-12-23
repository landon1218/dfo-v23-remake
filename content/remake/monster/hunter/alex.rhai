// Alex (201). Attack 1 is a leap that strikes on the way up and on the way down, 2 spits. `[int data]`: below half of his
// health he moves so many percent faster.
fn buff_tick(me) {
    this.begins(me);
    if this.angry != true && me.hp < me.hp_max * 0.5 {
        this.angry = true;
        me.boost("anger", 0, #{ move_speed: `${me.number(0)}%` });
    }
    if me.attack_number == 1 {
        if this.at(me, 2) { this.leap(me, 300, 0.8); }
        if this.air == true && me.rising < 0 && me.frame == 2 { me.set_frame(3); me.again(); }
        if this.lands(me) { me.set_frame(5); }
    } else if me.attack_number == 2 && this.at(me, 3) {
        me.effect("monster/hunter/commonani/spitouteffect", 1);
        me.fling("monster/hunter/particle/hunterspittle.ptl", 30003, 45, 1, 60);
    }
}
