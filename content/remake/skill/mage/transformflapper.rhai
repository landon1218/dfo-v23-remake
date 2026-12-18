// Devolution Flyswatter: swats enemies with a giant flyswatter, cursing them and summoning a monster on kill
// (906 fail, 907 success, 908 great success).
// Columns: 0 power, 1 curse chance (0.1%), 2 curse lv, 3 curse ms, 4 curse stat-, 5 summon chance (0.1%), 6 mon lv, 7 life.
// Mage etc motion 38 (ground) / 39 (air), etc attack 27.
const USE = ["air"];

fn start(me) {
    me.play("etc", if me.in_air { 39 } else { 38 });
    me.strike(27);
    let roll = this.witch_roll(me, "friendlyblackcat");
    this.roll = roll;
    let mult = if roll == 2 { 1.35 } else if roll == 1 { 1.0 } else { 0.75 };
    me.power(me.info(0) * mult);
    let c_chance = me.info(1) + if me.level_of("friendlyblackcat") > 0 { me.info_of("friendlyblackcat", 8) } else { 0 };
    let c_lv = me.info(2) + if me.level_of("friendlyblackcat") > 0 { me.info_of("friendlyblackcat", 9) } else { 0 };
    me.status("curse", [c_chance / 10, c_lv, me.info(3), me.info(4)]);
    this.summoned = false;
}

fn hit(me, foe) {
    if !this.summoned && !foe.alive && me.chance(me.info(5) / 10) {
        this.summoned = true;
        let mon = me.fixed(6 + this.roll);
        me.summon(mon, me.info(6), (foe.x - me.x) * me.ahead, foe.y - me.y, me.info(7));
    }
}
