// Rukuku's starfish (252) only leaps and spins.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 1 { this.somersault(me); }
}
