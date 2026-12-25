// A sword that falls (30567) when Kasijas comes: straight, or at a slant.
const FX = "passiveobject/monster/casillas/animation/swordrain/";
fn start(me) {
    let way = if (this.kind ?? 0) % 2 == 0 { "vertical" } else { "slant" };
    let n = (this.kind ?? 0) % 3 + 1;
    me.effect(global::FX + way + "hall", -1);
    me.effect(global::FX + way + "normal" + n, 1);
    me.effect(global::FX + way + "dodge" + n, 1);
    me.disarm();
    me.last(760);
}
fn tick(me) { if me.after(240) { me.strike(0); me.effect(global::FX + "slash", 1); me.shake(4, 150); } if me.after(400) { me.disarm(); } }
fn over(me) { me.done(); }
