// Devolution Flyswatter: brings a giant flyswatter down ahead of her, also out of the air. It curses, and whoever it kills
// may come back on her side: as monster 906 for a failure, 907 for a success and 908 for a great one.
// Columns: 0 power, 1-4 curse: chance in 0.1%, level, ms, how much less of strength, intelligence and the like, 5 chance
// of the monster in 0.1%, 6 its level, 7 how long it stays. Fixed: 6-8 the monsters.
const USE = ["air"];
const FX = "transformflapper/";

fn start(me) {
    let air = me.in_air;
    me.play("etc", if air { 39 } else { 38 });
    if !air { me.stop(); }
    me.sound("WZ_FLAPPER");
    me.sound("FLAPPER_CREATE");
    me.strike(27);
    me.power(me.info(0));
    let more = me.level_of("friendlyblackcat") > 0;
    let chance = me.info(1) + if more { me.info_of("friendlyblackcat", 8) } else { 0 };
    let level = me.info(2) + if more { me.info_of("friendlyblackcat", 9) } else { 0 };
    me.status("curse", [chance / 10, level, me.info(3), me.info(4)]);
    this.roll = this.witch_roll(me, "friendlyblackcat");
    this.at = if air { 2 } else { 8 };
    let n = if air { 2 } else { 1 };
    me.effect(global::FX + "flyflap_n" + n, 1);
    me.effect(global::FX + "flyflap_d" + n, 1);
    // What is on the swatter, once it is there. Its place is a guess.
    if !air { this.turned_out(me, "transformflapper", this.roll, 60, -110); }
    this.outcome(me, this.roll);
}

fn frame(me, n) {
    if n != this.at { return; }
    me.sound("FLAPPER_HIT");
    if me.z > 0 { return; }
    me.effect(global::FX + "bottom_down", -1, 80, 0);
    me.effect(global::FX + "bottom_up", 1, 80, 0);
    me.shake(5, 150);
}

fn hit(me, foe) {
    let name = "finish_" + ["fail", "success", "great"][this.roll];
    foe.effect(global::FX + name + "_n", 1, 0, -foe.height / 2);
    foe.effect(global::FX + name + "_d", 1, 0, -foe.height / 2);
    if this.called == true || foe.hp > 0 || foe.rank >= 3 || !me.chance(me.info(5) / 10) { return; }
    this.called = true;
    me.scene("character/mage/effect/animation/transformflapper/cloud", (foe.x - me.x) * me.ahead, foe.y - me.y, 60);
    me.summon(me.fixed(6 + this.roll), me.info(6), (foe.x - me.x) * me.ahead, foe.y - me.y, me.info(7));
}
