// The burst of ice that a fully gathered Frosty's Head leaves where it breaks (23026; client 00674040).
fn start(me) {
    for n in 1..=4 { me.burst("passiveobject/character/mage/particle/icefireexplosionparticle" + n + ".ptl", 0, 0, 0); }
}
