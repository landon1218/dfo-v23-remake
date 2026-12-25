// A lump of ice (30561). It takes shape (motions 0 and `[etc motion]` 0), falls (1, 2) and breaks.
const ANI = "passiveobject/monster/spirit/animation/element_water_ice_break_";
fn start(me) {
    me.gravity(0);
    if me.stage == 0 { me.disarm(); me.effect(0, 1); return; }
    me.play("etc", 1);
    me.wear(2, 1);
    me.strike_as("stand", 0);
    if this.percent != () { me.percent(this.percent); }
    me.last(3000);
    me.move_at(0, 0, -900);
}
fn tick(me) {
    if me.stage != 1 || !this.is_down(me) { return; }
    me.shake(4, 200);
    me.scene(global::ANI + "none", 0, 0, 0);
    me.scene(global::ANI + "ldodge", 0, 0, 0);
    me.done();
}
fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
