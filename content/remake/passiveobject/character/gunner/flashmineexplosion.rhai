// Flash Mine explosion (22243).
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    if this.size != () { me.size(this.size); }
    for foe in me.foes_round(this.radius) {
        me.afflict(foe, "stun", this.stun);
    }
    me.flash([40, 60, 180, 50, 255, 255, 255]);
}
