// The explosion of Karma Flames, which only looks like one: the Phoenix strikes itself.
fn start(me) {
    me.disarm();
    for n in 1..=4 { me.burst("passiveobject/creature/phoenix/particle/fireexplosionparticle" + n + ".ptl", 0, 0, 0); }
}
