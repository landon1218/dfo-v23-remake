// Claw Mastery: with claws the weapon is stronger and blows may make enemies bleed. Columns: 0-1 bleeding chance in
// 0.1% and level, 2-3 physical and magical attack of the weapon in 0.1%, 4-5 bleeding time and damage.
fn passive(me) {
    if me.weapon != 2 { return; }
    me.gift(#{
        equipment_physical_attack: this.share(me.info(2) / 10), equipment_magical_attack: this.share(me.info(3) / 10),
    });
}

fn buff_hit(me, foe) {
    if me.weapon == 2 { me.afflict(foe, "bleeding", [me.info(0) / 10, me.info(1), me.info(4), me.info(5)]); }
}
