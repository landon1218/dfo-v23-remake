// Will Driver's planted weapon (24002): strikes the ground once, then radiates its aura to allies within range.
// Code: 0066fd90, 0066fd00, 006705f0.
fn start(me) {
    me.strike(0);
    me.sound("WD_CRASH");
    let sounds = ["WD_CROSS", "WD_ROSANY", "WD_CROSS", "WD_SCYTHE", "WD_AXE"];
    let w = this.weapon.to_int();
    if w >= 0 && w < sounds.len { me.sound(sounds[w]); }
    me.last(60000);
}

fn tick(me) {
    if me.age > 200 { me.disarm(); }
    if !me.every(250) { return; }
    let r = this.radius;
    let bonus = #{
        move_speed: this.move_speed,
        attack_speed: this.attack_speed + this.totem_aspd,
        jump_power: this.jump_power,
        equipment_physical_defense: this.cross_def,
        equipment_magical_defense: this.rosary_def,
        hit_recovery: this.totem_hr,
        light_resistance: this.cross_res,
        water_resistance: this.rosary_res,
        dark_resistance: this.scythe_res,
        fire_resistance: this.axe_res,
    };
    for friend in me.friends_round(r) {
        friend.boost("willdriver", 400, bonus);
    }
    if this.axe_hr > 0 {
        for foe in me.foes_round(r) {
            foe.boost("willdriver_axe", 400, #{ hit_recovery: -this.axe_hr });
        }
    }
}

fn leave(me) { me.sound("WD_DISAPPEAR"); }
