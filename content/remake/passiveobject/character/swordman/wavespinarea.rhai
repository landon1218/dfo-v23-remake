// Hurts one enemy in the wheel, or bursts and hurts all.
fn start(me) {
    if this.blast == true {
        me.sound("BOODONG_EXPLOSION");
        for n in 1..=3 { me.scene("wavespinareabomb" + n, 0, n, 0); }
        me.strike(0);
        me.power(this.power);
        for foe in me.foes_round(this.reach + 40) { me.hit(foe); }
        return me.disarm();
    }
    me.play("etc", this.motion);
    for layer in this.layers { me.effect(layer[0], layer[1]); }
    me.hit(this.foe);
    me.disarm();
}
