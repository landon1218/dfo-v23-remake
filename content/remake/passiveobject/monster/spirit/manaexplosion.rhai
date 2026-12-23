// The Soul Eater's mana explosion (30381).
fn start(me) {
    for n in 1..=4 { me.burst("passiveobject/monster/spirit/particle/manaexplosionparticle" + n + ".ptl", 0, 0, 0); }
    me.shake(3, 200);
}
fn over(me) { me.done(); }
