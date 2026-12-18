// Lava Potion fail explosion (23045).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    if this.burn != () { me.status("burn", this.burn); }
}
