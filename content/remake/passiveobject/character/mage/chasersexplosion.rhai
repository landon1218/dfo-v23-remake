// Chaser Press comes down (23030): a wave along the floor.
fn start(me) {
    me.sound("CHASERP_CRASH");
    me.effect("character/mage/effect/animation/chasersexplosion/smash", 1, 0, 0);
    this.fireworks(me, "none");
    me.shake(9, 300);
}
