// The Goblin Chief who throws (6). `[int data]`: his nut, which goes off at the first touch.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 0 && this.at(me, 2) {
        me.fling("passiveobject/throwitem/particle/flybomb.ptl", me.number(0), 20, 0, 60);
    }
}
