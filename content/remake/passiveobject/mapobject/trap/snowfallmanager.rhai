// Avalanches (48046 to 48048). `[int data]`: how often it is decided, the chance in ten thousandths, how much snow (48045) comes
// down, and how much at a time. Where it falls and how fast one lot follows the other are guesses.
fn tick(me) {
    if this.left == () { this.left = 0; }
    if this.left <= 0 {
        if me.every(this.soon(me, me.number(0))) && me.chance(me.number(1) / 100.0) { this.left = me.number(2); me.shake(4, 1500); }
        return;
    }
    if !me.every(100) { return; }
    let there = me.foes(5000, 5000, 5000).filter(|f| f.is_player);
    if there.is_empty() { return; }
    for n in 0..me.number(3) {
        let f = there[me.pick(there.len)];
        me.make(48045, (f.x - me.x + me.random(-350, 350)) * me.ahead, f.y - me.y + me.random(-80, 80), 500);
    }
    this.left -= me.number(3);
}
fn over(me) { }
