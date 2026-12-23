// The gate of the city hall (1093). `[int data]`: the thieves it spits out, how many ms between them, by how much that
// varies, how many there can be; at 20 percent of its health it spits out ten more, one each 100 ms.
fn buff_tick(me) {
    if me.target == () { return; }
    this.wait = (this.wait ?? 1000.0) - 1000.0 / 60;
    if this.last == () && me.hp < me.hp_max * me.number(4) / 100 { this.last = me.number(6); this.wait = 0.0; }
    if this.wait > 0 { return; }
    let raving = this.last != () && this.last > 0;
    this.wait = if raving { me.number(5) * 1.0 } else { me.number(1) + me.random(-me.number(2), me.number(2)) };
    if !raving && me.made(me.number(0)).len >= me.number(3) { return; }
    if raving { this.last -= 1; }
    me.effect("monster/cityhallgate/animation/cityhallgatethief", 1);
    me.summon(me.number(0), me.char_level, 60, me.random(-20, 40), 0);
}
