// The higher spirit of water (604). Attack 0 lets a lump of ice fall upon its target (30561) from so high (`[int data]`).
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number != 0 || !this.at(me, 3) { return; }
    let way = this.toward(me, 450.0);
    me.make(30561, way[0], way[1], me.number(0));
}
