// Overstrain: the Brawler's dark arts have turned Nen against her. Each time she uses a Nen skill there is a chance,
// out of 1000, that she is stunned (code 00693960). Fixed: 0 the chance, 1 the stun's level, which alone sets how
// long it lasts.
fn used(me, skill) {
    if me.class_of(skill) != 1 || me.pick(1000) >= me.fixed(0) { return; }
    me.suffer(me, "stun", me.fixed(1));
}
