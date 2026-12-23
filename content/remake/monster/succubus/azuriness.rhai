// Azuriness (1061) throws a trident (30516). Up to three at once, by her `[int data]`; when is a guess.
fn buff_tick(me) {
    let n = me.attack_number;
    if n != 0 { this.done = 0; return; }
    if me.frame < me.frames / 2 || this.done == 1 { return; }
    this.done = 1;
    let foe = me.target;
    let far = if foe == () { 250 } else { max(120, abs(foe.x - me.x)) };
    me.make(30516, 40, 1, 60, #{ far: far });
}
