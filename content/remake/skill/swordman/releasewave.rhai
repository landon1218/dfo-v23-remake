// Wave Radiation: throws everyone near away at once, even while being hit.
const USE = ["attack", "skill", "hurt"];

fn start(me) {
    me.play("throw", 1);
    me.stop();
    me.last(me.fixed(0));
    me.effect("releasewave1", 1);
    me.effect("releasewave2", -1);
    me.sound("SM_WAVE");
    me.sound("WAVE_CREATE");
    me.make(20018, 0, 0, 0, #{ power: me.info(0) });
    me.shake(3, 200);
}

fn over(me) { me.done(); }
