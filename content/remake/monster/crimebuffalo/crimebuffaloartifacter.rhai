// The Artifact Digger (1086) drives a staff with runes into the ground: black, blue or gold, one each attack. `[int data]`:
// at least so many ms apart.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 0 || !this.at(me, 3) { return; }
    me.make(51324 + n, 40, 1, 0);
    for other in 0..3 { me.rest(other, me.number(0)); }
}
