// Snack Time: one of six snacks, in the order of `[etc motion]`. The files do not say what they are good for; these
// numbers are ours.
fn tick(me) {
    if !this.now(me, 400) { return; }
    let owner = me.master;
    let much = 20 + this.level;
    let snack = me.pick(6);
    switch snack {
        0 => { owner.heal(owner.hp_max * 0.2); owner.restore(owner.mp_max * 0.2); }
        1 => owner.boost("snack", 60000, #{ strength: much }),
        2 => owner.boost("snack", 60000, #{ intelligence: much }),
        3 => owner.boost("snack", 60000, #{ move_speed: "10%", attack_speed: "10%" }),
        4 => owner.boost("snack", 60000, #{ critical_hit_rate: 10 }),
        _ => owner.boost("snack", 60000, #{ strength: much, intelligence: much, move_speed: "10%", attack_speed: "10%", critical_hit_rate: 10 }),
    }
    let picture = ["recoverhpmp", "strengthpowerup", "intelligencepowerup", "speedup", "criticalup", "superpowerup"][snack];
    owner.effect("creature/rat_female/animation/" + picture, 1);
}
