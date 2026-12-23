// Shisuke (50078), a spirit of water. Attack 1 raises a wave of ice at its target (30094).
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 1 && this.at(me, 7) { this.make_at_target(me, 30094, 320, #{}); }
}
