// Starfish (250). Attack 0 is a leap at which it sucks itself fast on whom it touches, 6 to 12 times (`[int data]`);
// attack 1 leaps, spins on the way down and lands.
fn buff_tick(me) {
    this.begins(me);
    switch me.attack_number {
        0 => this.leap_and_bite(me, 2, 80, 0.4),
        1 => this.somersault(me),
        _ => this.let_go(me),
    }
}

fn buff_hit(me, foe) { if me.attack_number == 0 { this.seize(me, foe, round(me.by_level(0, 1)), 480); } }
fn buff_end(me) { this.let_go(me); }
