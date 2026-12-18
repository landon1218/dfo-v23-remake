// Death Dust (Death Powder): enchants the broomstick with dark magic damage and a chance to poison on hit.
// Columns: 0 duration ms, 1-8 bonus magic damage, 10-13 poison (chance 0.1%, lv, ms, dmg). Befriend Pluto extends duration.
fn start(me) {
    if !this.cast(me, 2, 2, 0, 0, 250) { return; }
    let ms = me.info(0);
    if me.level_of("friendlyblackcat") > 0 { ms += me.info_of("friendlyblackcat", 3); }
    me.linger(ms);
}

fn buff_hit(me, foe) {
    if me.doing("attack") || me.doing("dash attack") || me.doing("jump attack") {
        me.wound(foe, me.info(1));
        me.afflict(foe, "poison", [me.info(10) / 10, me.info(11), me.info(12), me.info(13)]);
    }
}

fn over(me) { this.after_cast(me); }
