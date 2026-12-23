// Sigave with the flag of the snow mountain (1021): a bolt of ice as the other one.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 0 && this.at(me, 2) {
        me.fling("passiveobject/common/particle/icemissile.ptl", 30058, 20, 0, 60);
    }
}
