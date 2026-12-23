// Blood Lugaru (5005). Attacks 1 and 2 are a high and a long leap, 3 and 4 are each a leap at which it bites whom it touches. `[int data]`: how
// often it bites at the lowest and at the highest level.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 1 { this.let_go(me); return; }
    let last = if this.part == 0 { me.frames - 1 } else { 0 };
    switch n {
        1 => this.leap_and_strike(me, last - 5, 100, 0.9),
        2 => this.leap_and_strike(me, last - 5, 200, 0.5),
        3 => this.leap_and_bite(me, last - 1, 100, 0.8),
        4 => this.leap_and_bite(me, last - 1, 200, 0.5),
    }
}

fn buff_hit(me, foe) { if me.attack_number >= 3 { this.seize(me, foe, round(me.by_level(0, 1)), 340); } }
fn buff_end(me) { this.let_go(me); }
