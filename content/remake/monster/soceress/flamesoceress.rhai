// Binoche (50023). `[int data]`: the levels of her fire spirits (601) at her lowest and highest level. When she calls
// them or a shooting star (30066), and that three spirits are enough, is a guess.
fn buff_tick(me) {
    this.begins(me);
    if me.act_number != 1 {
        this.cast = false;
        if this.feels_like(me, 2000, 30) { me.act(1); }
        return;
    }
    if this.cast == true || me.frame < 6 { return; }
    this.cast = true;
    if me.made(me.number(2)).len < 3 && me.chance(50) {
        me.summon(me.number(2), me.by_level(0, 1), 50, 10, 0);
        return;
    }
    let way = this.toward(me, 400.0);
    me.make(30066, way[0] - 200, way[1], 400);
}
