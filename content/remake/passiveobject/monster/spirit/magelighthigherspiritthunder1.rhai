// One of four slanting bolts of a higher spirit of light (30560): `motion` -1 is the first picture, 0 to 2 the others.
fn start(me) {
    if (this.motion ?? -1) >= 0 {
        me.play("etc", this.motion);
        me.strike(0);
        if this.percent != () { me.percent(this.percent); }
    }
    if this.shocks != () { me.status("lightning", this.shocks); }
    if (this.motion ?? -1) < 0 { me.effect("passiveobject/monster/spirit/animation/magelighthigherspiritthundersplash", 1); me.sound("THUNDERC_LIGHTNING"); }
}
