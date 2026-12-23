// The Stone Skeleton (1001). Attack 4 lets stones fall (30390): one upon its target and so many more (`[int data]` 3)
// around it (4), which begin so much higher (5).
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number != 4 { return; }
    if this.at(me, 0) { me.effect(0, 1); me.effect(1, 1); }
    if !this.at(me, 1) { return; }
    let way = this.toward(me, 400.0);
    me.make(30390, way[0], way[1], me.number(2));
    let off = me.number(4);
    for n in 0..me.number(3) {
        me.make(30390, way[0] + me.random(-off, off), way[1] + me.random(-off, off) / 3, me.number(2) + me.random(0, me.number(5)));
    }
}
