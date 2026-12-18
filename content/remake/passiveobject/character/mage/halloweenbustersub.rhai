// The burst of Halloween Buster (23014; client 0065cf00, 0065d720).
fn start(me) {
    for part in ["smoke", "", "etc"] { me.burst("passiveobject/common/particle/shootingstarexp" + part + ".ptl", 0, 0, 0); }
    me.sound("SSTAR_HIT");
}
