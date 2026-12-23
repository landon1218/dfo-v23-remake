// Where a pig lands.
fn start(me) {
    me.strike_as("own", 0);
    me.status("stun", this.dose);
    for part in ["dust", "stone"] { me.burst("passiveobject/creature/common/particle/pig_overskill_" + part + ".ptl", 0, 0, 0); }
}
