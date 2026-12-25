// Lightning Amulet (24011): every `gap` ms lightning falls on up to `max_bolts` enemies in its field.
// Its maker gives life, percent, max_bolts, radius, gap.
const LAYERS = [[0, 1], [2, -1]];

fn stand(me, layers) {
    for i in 0..layers.len { me.wear(layers[i][0], layers[i][1]); }
    me.last(this.life);
    this.closing = false;
}

// Its picture waits open in frame 7 and closes in the last 700 ms.
fn frame(me, n) { if n == 7 && !this.closing { me.pause(); } }

fn close(me, layers) {
    if this.closing || me.age < this.life - 700 { return; }
    this.closing = true;
    me.resume();
    for layer in layers { me.drop(layer[0]); }
    me.set_frame(8);
}

fn over(me) { me.done(); }
fn start(me) {
    me.sound("LIGH_OPEN");
    this.stand(me, global::LAYERS);
}

fn tick(me) {
    this.close(me, global::LAYERS);
    if !me.every(this.gap) { return; }
    let left = this.max_bolts;
    for foe in me.foes_round(this.radius) {
        if left <= 0 { break; }
        left -= 1;
        me.make(24013, (foe.x - me.x) * me.ahead, foe.y - me.y, 0, #{ percent: this.percent });
    }
}
