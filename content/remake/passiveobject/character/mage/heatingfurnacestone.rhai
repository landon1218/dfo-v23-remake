// A coal of the Raging Flame Furnace (23058): 0-1 of a failure, 2-3, 4-5 of a great one. A failure's strikes by itself, the
// others blow up where they land (23060). It flies about a second.
const ANI = "passiveobject/character/mage/animation/heatingfurnace/";

fn start(me) {
    me.wear(this.roll * 2 + me.pick(2), 1);
    me.gravity(1200);
    me.move_at(this.fly[0], this.fly[1], this.fly[2]);
    if this.roll > 0 { me.disarm(); } else { me.strike(0); me.power(this.worth); }
}

fn tick(me) { if this.roll > 0 && me.every(70) { me.scene(global::ANI + "stone_tail" + (1 + me.pick(4)), 0, -1, 0); } }

fn land(me) {
    if this.landed == true { return; }
    this.landed = true;
    if this.roll > 0 { me.make(23060, 0, 0, 0, #{ power: this.worth, size: this.wide }); }
    me.scene(global::ANI + "stone_piece_" + ["failed", "normal", "great"][this.roll] + "_break", 0, 0, 0);
    me.done();
}
