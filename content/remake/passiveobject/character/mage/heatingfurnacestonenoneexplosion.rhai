// Furnace coal neutral explosion (23059).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    if this.size != () { me.size(this.size); }
}
