// The spirit of water (600). Attack 1 raises a wave of ice at its target (30094). `[int data]`: below so many percent of
// its health (1) it raises a guard with attack 2, at most each so many ms (2). That this wards off half of every blow for
// five seconds is a guess.
fn buff_tick(me) {
    this.begins(me);
    this.cool = (this.cool ?? 0.0) - 1000.0 / 60;
    let n = me.attack_number;
    if n < 0 && this.cool <= 0 && me.hp < me.hp_max * me.number(1) / 100 && me.attack(2) { this.cool = me.number(2) * 1.0; return; }
    if n == 1 && this.at(me, 7) { this.make_at_target(me, 30094, 320, #{}); }
    if n == 2 && this.at(me, 7) { me.wear(1, -1); me.wear(2, 1); this.guard = 5000.0; me.ward(50, 50); }
    if (this.guard ?? 0.0) <= 0 { return; }
    this.guard -= 1000.0 / 60;
    if this.guard <= 0 { me.drop(1); me.drop(2); me.unward(); }
}
