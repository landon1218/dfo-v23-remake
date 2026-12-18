// Suppression Amulet object (24010): slows enemies within its aura every 250 ms, scaled by enemy rank.
fn start(me) {
    me.wear(1, -1);
    me.wear(2, -1);
    me.last(this.life);
}

fn tick(me) {
    if !me.every(250) { return; }
    for foe in me.foes_round(this.radius) {
        let rate = switch foe.rank { 1 => this.champ, 2 => this.named, 3 => this.boss, _ => 1.0 };
        foe.boost("oppressiontalisman", 400, #{
            move_speed: -this.move_slow * rate,
            jump_power: -this.jump_slow * rate,
            hit_rate: -this.hit_down * rate,
        });
    }
}
