// Chaser Generator: a Chaser at once and one every so often, of the kind she made last. Now and then a very large one.
// Columns: 0 duration, 1 chance of a large one (0.1%), chance of one (0.1%) as 2 a basic attack hits, 3 a skill hits,
// 4 style or technique points are gained (here: a counter, a blow from behind or in the air), 5 how often one comes.
fn start(me) {
    if !this.cast(me, 2, 4, 0, 0, 250) { return me.sound("WZ_AUTO_CHASER"); }
    me.sound("BUFF_TAKE");
    me.linger(me.info(0));
}

fn tick(me) { this.gather(me); }
fn over(me) { this.after_cast(me); }

fn generate(me) {
    let kind = max(0, me.recall("last chaser") - 1).to_int();
    let large = me.chance(me.info(1) / 10);
    this.make_chaser(me, kind, if large { me.fixed_of("chaserdefault", 8) } else { 100 });
}

fn buff_start(me) { this.generate(me); }
fn buff_tick(me) { if me.every(me.info(5)) { this.generate(me); } }

fn buff_hit(me, foe) {
    let by_hand = me.doing("attack") || me.doing("dash attack") || me.doing("jump attack");
    let chance = me.info(if by_hand { 2 } else { 3 });
    if foe.left == me.left || foe.z > 0 { chance += me.info(4); }
    if me.chance(chance / 10) { this.generate(me); }
}
