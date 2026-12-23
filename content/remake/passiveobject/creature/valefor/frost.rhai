// Ice of Frost Wing. It breaks at the frame that `[int data]` names.
fn frame(me, n) {
    if n != 5 { return; }
    for part in ["frost_solid", "frost_steam"] { me.burst("passiveobject/creature/valefor/particle/" + part + ".ptl", 0, 0, 0); }
    me.strike_as("own", 0);
    me.status("freeze", this.dose);
    if this.foe.alive { me.hit(this.foe); }
}
