// Death Dust: a powder on her broom, whose blows do more magic damage from then on. What they do more is taken from the
// enemy's life directly, which is a guess.
// Columns: 0 how long, 1-3 damage of the basic blows, 4-5 of the two in a jump, 6 of the running one, 7 of Weapon
// Uppercut, 8 of Dragon Fang, 9 longer reeling in percent, 10-13 poison: chance in 0.1%, level, ms, damage. Fixed: 0 percent of that damage.
fn start(me) {
    if !this.cast(me, 2, 1, 0, 0, 250) { return me.sound("WZ_DEATH_POWDER"); }
    me.sound("DEATH_POWDER");
    for n in 1..=2 { me.effect("deathpowder/cast" + n, n); }
    let ms = me.info(0);
    if me.level_of("friendlyblackcat") > 0 { ms += me.info_of("friendlyblackcat", 3); }
    me.linger(ms);
}

fn buff_tick(me) { this.powder_tick(me, 2, "deathpowder"); }

fn buff_hit(me, foe) {
    if this.powder_hit(me, foe, "deathpowder") { me.afflict(foe, "poison", [me.info(10) / 10, me.info(11), me.info(12), me.info(13)]); }
}

fn buff_end(me) { this.powder_end(me); }

fn over(me) { this.after_cast(me); }
