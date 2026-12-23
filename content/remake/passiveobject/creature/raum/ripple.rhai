// Ground Ripple.
fn start(me) {
    me.effect(0, 1);
    me.strike_as("own", 0);
    me.status("slow", this.slow);
}
