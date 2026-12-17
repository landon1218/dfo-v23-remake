// Backstep: a low leap backwards. Guns can fire during it, and some skills follow from it.
fn start(me) {
    me.sound("back step");
    me.leap_back(me.fixed(0), 286);
}
