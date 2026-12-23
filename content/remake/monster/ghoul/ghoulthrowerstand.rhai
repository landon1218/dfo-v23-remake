// The Skull Tosser (404) throws a skull (30089), or one with each hand.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 0 { return; }
    if this.at(me, 0) { me.effect("monster/ghoul/ghoulthrowerani/" + if n == 0 { "skull" } else { "doubleskull" }, 1); }
    if this.at(me, 3) || n == 1 && this.at(me, 9) {
        me.fling("monster/ghoul/particle/ghoulthrowerskull.ptl", 30089, 25, 1, 70);
    }
}
