// Vines (1023). `[int data]`: whoever stands on them for so long is tied up (1030), and the level of the fire they burn with.
// That they then rest is a guess.
fn start(me) { this.endure(me); this.ms = 0.0; if me.stage == 1 { me.play("etc", 1); } }

fn tick(me) {
    if me.stage == 1 { return; }
    let on = this.upon(me, 109, 21).filter(|f| !f.held);
    this.ms = if on.is_empty() { min(0.0, this.ms) } else { this.ms + 1000.0 / 60 };
    if this.ms < this.soon(me, me.number(0)) { return; }
    this.ms = -3000.0;
    let f = on[0];
    me.make(1030, (f.x - me.x) * me.ahead, f.y - me.y, 0);
}

fn over(me) { if me.stage == 1 { me.done(); } }

fn hurt(me, foe, amount) {
    this.endure(me);
    if me.hit_by_element == 1 && me.stage == 0 {
        me.make(40006, 0, 0, 0, #{ level: me.number(1) });
        me.enter(1);
    }
}
