// Mana Shield: mana takes a share of every blow, for as long as there is any. Using it again ends it.
// Columns: 0 that share in percent, 1 mana for each 100 of it. Concentrated Mana Shield makes it cheaper (0.1%).
// Source: client 006e0d50; pictures 005b3760.
fn start(me) {
    if me.stage == 0 && me.lingering {
        me.stop_lingering();
        me.cool();
        return me.done();
    }
    if !this.gather_buff(me) {
        me.sound("WZ_SHIELD");
        return;
    }
    me.cool();
    me.linger(0);
}

fn over(me) { this.after_spell(me); }

fn buff_start(me) {
    let price = me.info(1) / 100;
    if me.level_of("aurashieldmastery") > 0 { price *= (1000 - me.fixed_of("aurashieldmastery", 0)) / 1000; }
    me.mana_shield(me.info(0) / 100, price);
    me.wear("aurashield/loop1", -1, 0, 45);
    me.wear("aurashield/loop2", 1, 0, 45);
    me.sound("AURA_SHIELD_LOOP");
}

fn buff_hurt(me, foe, amount) {
    me.effect("aurashield/hit1", -1, 0, 45);
    me.effect("aurashield/hit2", 1, 0, 45);
}

fn buff_end(me) {
    me.no_mana_shield();
    me.drop("aurashield/loop1");
    me.drop("aurashield/loop2");
}
