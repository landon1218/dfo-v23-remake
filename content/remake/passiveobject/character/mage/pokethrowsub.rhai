// The ground shakes where Stabbing Wheel comes down (23028).
fn start(me) {
    me.effect(0, 1);
    me.sound("SHOCKWAVE_HIT_01");
    me.shake(8, 300);
}
