// Pole Mastery. Columns in 0.1%: 0 attack speed, 1 weapon attack, 2 hit rate.
fn passive(me) {
    if me.weapon != 1 { return; }
    me.gift(#{
        attack_speed: me.info(0), equipment_physical_attack: this.share(me.info(1) / 10), hit_rate: me.info(2),
    });
}
