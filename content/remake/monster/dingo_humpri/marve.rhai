// Marve (50096). Attack 1 lays a mine that goes off when it is stepped on (340), as strong as his `[int data]` says; 2
// throws a handful of them (343). At which frames is a guess.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 1 && this.at(me, 5) { me.make(340, 30, 1, 0, #{ power: me.number(0) }); }
    if n == 2 && this.at(me, 3) {
        for way in ["left", "center", "right", "longleft", "longright"] {
            me.fling("monster/dingo_humpri/particle/mine" + way + ".ptl", 343, 30, 1, 60);
        }
    }
}
