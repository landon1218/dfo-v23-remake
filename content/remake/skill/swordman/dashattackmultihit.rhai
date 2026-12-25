// Thrust: goes on thrusting after the attack out of a run.
const USE = ["attack", "not standing"];

fn ready(me) { me.doing("dash attack") && me.frame >= me.tuned("damh start frame") }

fn start(me) {
    me.play("etc", 11);
    me.strike(14);
    me.percent(me.info(0));
    me.stuck(-me.info(1) / 10);
    me.weapon_sound(0);
    me.sound("SM_THRUST");
    me.sound("THRUST_BEAMS");
    if me.holds("forward") { me.slide(me.fixed(2), me.fixed(3)); }
    else if me.holds("back") { me.stop(); }
    else { me.slide(me.fixed(0), me.fixed(1)); }
    if this.master_of(me, 5, "lightswordmastery", 0) {
        me.make(20020, 0, 0, 1, #{ percent: me.info_of("lightswordmastery", 2) });
    }
}

fn frame(me, n) {
    if n == 1 {
        me.effect("dashattackmultihit1", -1);
        me.effect("dashattackmultihit2", 1);
    }
}

fn tick(me) {
    if me.frame >= 3 && me.pressed("attack") { me.enter(0); }
}
