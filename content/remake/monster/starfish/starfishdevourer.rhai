// The devouring starfish (253) rolls along the ground (attack 3): so far as its reach says, in a second. Attack 2 is only
// for the GBL's own people, whom it eats.
fn buff_tick(me) {
    if this.begins(me) && me.attack_number == 3 { me.slide(250, 0); this.ms = 0.0; }
    if me.attack_number != 3 { return; }
    this.ms += 1000.0 / 60;
    if this.ms > 1000 { me.done(); }
}
