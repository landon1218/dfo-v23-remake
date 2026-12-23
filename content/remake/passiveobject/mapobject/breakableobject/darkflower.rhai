// Dark flowers (799), one of five kinds, on a stone that stays.
fn start(me) { this.endure(me); this.n = me.pick(5); me.wear(this.n, 1); }
fn hurt(me, foe, amount) {
    if this.cut == true { return; }
    this.cut = true;
    me.sound("GRASS_HASH");
    me.burst("passiveobject/mapobject/breakableobject/particle/darkflowerdestroy.ptl", 0, 0, me.number(0));
    me.drop(this.n);
    me.invincible(100000000);
}
fn over(me) { }
