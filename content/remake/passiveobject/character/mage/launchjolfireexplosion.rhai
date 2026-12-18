// The burst of Lantern Firebomb (23016), with the flames its [string data] names (client 00674040).
fn start(me) {
    for n in 1..=4 { me.burst("passiveobject/common/particle/fireexplosionparticle" + n + ".ptl", 0, 0, 0); }
}
