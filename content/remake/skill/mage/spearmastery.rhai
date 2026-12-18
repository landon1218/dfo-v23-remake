// Spear Mastery. Columns in 0.1%: 0 attack speed, 1 weapon attack, 2 critical.
fn passive(me) {
    if me.weapon != 0 { return; }
    me.gift(#{
        attack_speed: me.info(0), equipment_physical_attack: this.share(me.info(1) / 10),
        physical_critical_hit: me.info(2) / 10,
    });
}
