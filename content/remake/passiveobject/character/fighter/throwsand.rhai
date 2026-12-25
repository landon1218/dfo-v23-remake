// The sand of Sand Splash.
fn start(me) {
    me.status("blind", this.blind);
    for n in 1..=2 { me.burst("passiveobject/character/fighter/particle/throwsandparticle" + n + ".ptl", 0, 0, 0); }
    me.effect("throwsanddust", 1);
}
