// The Monk's weapon in the ground (24002): it strikes once as it is driven in; then its circle helps his friends and
// weakens enemies as Will Mastery says. Its maker gives kind (0 cross, 1 rosary, 2 totem, 3 scythe, 4 axe), gives, radius,
// walk, blows and jump. Code: 0066fd90, 0066fd00, 006705f0.
fn start(me) {
    me.strike(0);
    me.sound("WD_CRASH");
    let kind = this.kind;
    me.sound(["WD_CROSS", "WD_ROSANY", "WD_CROSS", "WD_SCYTHE", "WD_AXE"][kind]);
    // Pictures 0 and 1 of a kind are its circle, dark and glowing, 2 and 3 what flares up at the weapon.
    for n in [[1, 3], [1, 3], [1, 3], [0, 1, 2, 3], [0, 1, 2]][kind] {
        let file = `willdriver${kind}#${kind},${n}` + if n % 2 == 1 || kind == 4 && n == 2 { "+" } else { "" };
        if n < 2 { me.wear(file + "!", -110 + n); } else { me.effect(file, n); }
    }
    let n = 0;
    for part in me.master.weapon_pictures("etc 12", 6) { me.wear(part, n); n += 1; }
    // Whoever stands beside it is thrown up. How near is a guess: no file says.
    for foe in me.foes_round(90) { me.hit_once(foe); }
    me.disarm();
    me.last(3600000);
}

fn tick(me) {
    if !me.every(250) { return; }
    let kind = this.kind;
    let gives = this.gives;
    let help = #{ move_speed: this.walk, attack_speed: this.blows, jump_power: this.jump };
    switch kind {
        0 => { help.equipment_physical_defense = gives[0]; help.light_resistance = gives[1]; }
        1 => { help.equipment_magical_defense = gives[0]; help.water_resistance = gives[1]; }
        2 => { help.hit_recovery = gives[0]; help.attack_speed += gives[1]; }
        3 => { help.dark_resistance = gives[1]; }
        _ => { help.fire_resistance = gives[2]; }
    }
    for friend in me.friends_round(this.radius) {
        friend.boost("willdriver", 400, help);
        friend.glow("character/priest/effect/animation/willdriver", 1, 400);
    }
    if kind < 3 || gives[0] == 0 { return; }
    let harm = if kind == 3 { #{ equipment_physical_attack: `-${gives[0]}%` } } else { #{ hit_recovery: -gives[0], stuck_resistance: -gives[1] } };
    for foe in me.foes_round(this.radius) { foe.boost("willdriver harm", 400, harm); }
}

fn over(me) { me.done(); }
fn leave(me) { me.sound("WD_DISAPPEAR"); }
