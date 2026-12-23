// The higher spirit of light (607). `[int data]`: five bolts straight ahead (30562), the first 25 from it, 100 between
// them and 70 ms between one and the next. Its other attack is four slanting ones (30560) at whom it is after.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 0 || !this.at(me, 3) { return; }
    if n == 0 {
        let way = this.toward(me, 300.0);
        me.make(30560, way[0], way[1], 0);
        for i in 0..3 { me.make(30560, way[0], way[1], 0, #{ motion: i }); }
        return;
    }
    for i in 0..me.number(0) { me.make(30562, me.number(1) + i * me.number(2), 1, 0, #{ after: i * me.number(3) }); }
}
