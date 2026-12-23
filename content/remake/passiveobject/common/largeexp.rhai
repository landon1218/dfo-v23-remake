// What a shooting star or a barrel of powder does (40005, 40008). `[int data]`: the highest level of the spell, how strong it is
// at the first and the last level, and whether the ground burns.
fn start(me) {
    let share = min(1.0, (max(1, this.level ?? me.char_level) - 1.0) / max(1, me.number(0) - 1));
    if this.power == () { this.power = me.number(1) + (me.number(2) - me.number(1)) * share; }
    this.explode(me, "fire");
    me.shake(6, 400);
    if me.number(3) == 1 { me.make(40006, 0, 0, 0, #{ level: this.level ?? me.char_level }); }
}
