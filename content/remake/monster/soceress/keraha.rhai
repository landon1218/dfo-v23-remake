// Keraha (21), who fights as the one of ice does: attack 1 raises needles of ice where her target stands (30059), 2 calls
// so many (`[int data]` 0 and 1 are their levels at her lowest and highest) of her kind (2). Now and then a blow at her
// raises a field that wards off others (3, in percent). That two are enough, and how long the field stays, is a guess.
fn buff_tick(me) {
    this.begins(me);
    if (this.field ?? 0.0) > 0 {
        this.field -= 1000.0 / 60;
        if this.field <= 0 { me.no_outline(); }
    }
    let n = me.attack_number;
    if n < 1 || !this.at(me, 6) { return; }
    if n == 2 && me.made(me.number(2)).len < 2 {
        me.summon(me.number(2), me.by_level(0, 1), 50, 10, 0);
    } else {
        this.make_at_target(me, 30059, 300, #{});
    }
}
fn buff_hurt(me, foe, amount) {
    if !me.chance(me.number(3)) { return; }
    this.field = 1500.0;
    me.invincible(1500);
    me.outline([120, 200, 255]);
}
