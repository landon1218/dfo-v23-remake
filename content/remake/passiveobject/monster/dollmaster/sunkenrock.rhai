// Rocks that a puppeteer raises from the ground (30069). Each puppeteer has a blow of their own.
fn start(me) {
    if this.blow != () { me.strike(this.blow); }
    me.effect(0, -1);
}
fn frame(me, n) { if n == 7 { me.shake(5, 300); me.burst("passiveobject/common/particle/sunkendust.ptl", 0, 0, 0); } }
