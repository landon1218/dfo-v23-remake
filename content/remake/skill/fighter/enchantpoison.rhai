// Apply Poison: her blows poison for a while. Columns: 0 how long, 1 chance in 0.1%, 2 level, 3 poison time, 4 damage.
fn start(me) {
    if !this.spell(me, 300) { return me.sound("R_FT_POISON_SPREAD"); }
    me.sound("BUFF_POISON_SPREAD");
    me.linger(me.info(0));
}

fn buff_hit(me, foe) {
    me.afflict(foe, "poison", [me.info(1) / 10, me.info(2), me.info(3), me.info(4) * this.poison_bonus(me)]);
}

fn over(me) { this.after_spell(me); }
