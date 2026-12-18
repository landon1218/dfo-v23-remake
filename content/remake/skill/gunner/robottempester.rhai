// Air Combat Mech Tempester (Male: 60018) / Air Bomb Mech: Gale Force (Female: 60041).
// Columns: 0 robot level, 1 bullet power, 2 missile power, 3 dive power, 4 blast power, 5 duration ms.
fn start(me) {
    if !this.spell(me, 250) { return; }
    me.play("etc", 34);
    let mon = if this.female(me) { 60041 } else { 60018 };
    me.summon(mon, me.info(0), 60, 0, me.info(5));
}

fn over(me) { this.after_spell(me); }
