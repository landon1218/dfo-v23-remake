// Where Spirazzi's breath strikes (30395). `[int data]`: it strikes again after so many ms (0), so often (1), and moves
// ahead (2) or to its target's row (3), there at most so far (4).
fn start(me) { this.row = me.y; this.struck = 1; }
fn tick(me) {
    if this.life != () && me.age > this.life { me.done(); return; }
    if me.frame < 8 { return; }
    if this.lit != true { this.lit = true; me.again(); }
    if me.every(100) {
        me.burst("monster/drake/particle/firebreathfloor.ptl", 0, 0, 0);
        me.burst("monster/drake/particle/dragonfirebreathfloor.ptl", 0, 0, 0);
    }
    if me.every(me.number(0)) && this.struck < me.number(1) { this.struck += 1; me.again(); }
    if this.ahead == true { me.move_at(me.number(2), 0, 0); return; }
    let foes = me.foes_round(900);
    let off = if foes.is_empty() { 0.0 } else { foes[0].y - me.y };
    let far = me.y - this.row;
    if abs(off) < 4 || abs(far) > me.number(4) && far * off > 0 { me.stop(); } else { me.move_at(0, off.sign() * me.number(3), 0); }
}
fn over(me) { me.set_frame(8); }
