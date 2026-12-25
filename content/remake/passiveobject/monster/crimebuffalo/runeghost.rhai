// What the ghost of a rune staff becomes on whom it bit (51327). `[int data]`: so many percent slower, for so many ms, or for
// good if that is less than nothing. That both walking and striking are slower is a guess.
fn start(me) {
    for foe in me.foes_round(60) { if this.foe == () { this.foe = foe; } }
    if this.foe == () { me.done(); return; }
    let slower = `-${me.number(0)}%`;
    this.foe.boost("rune ghost", max(0, me.number(1)), #{ move_speed: slower, attack_speed: slower });
    if me.number(1) > 0 { me.last(me.number(1)); }
}

fn tick(me) {
    if this.foe == () { return; }
    if !this.foe.alive { me.done(); return; }
    me.shift_to(this.foe.x, this.foe.y);
}

fn over(me) { me.done(); }
