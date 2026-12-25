// Teana's Broad Swing blows up (23024).
fn start(me) {
    me.effect("character/mage/effect/animation/chaser/firehit1", 1, 0, 0);
    me.effect("character/mage/effect/animation/chaser/firehit3", 1, 0, 0);
    this.fireworks(me, "none");
    me.shake(8, 300);
}
