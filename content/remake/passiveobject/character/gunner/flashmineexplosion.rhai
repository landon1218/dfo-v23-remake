// The burst of a Flash Mine (22243). Whoever is close enough is stunned, whether it struck them or not.
fn start(me) {
    this.fireworks(me, "none");
    me.sound("FLASH_BOMB");
    for foe in me.foes_round(this.radius) { me.afflict(foe, "stun", this.stun); }
    me.flash([40, 60, 180, 50, 255, 255, 255]);
}
