// Louise's ball of fire (30360), which bursts (30361) where it hits, as its last `[int data]` says. Its speed is a guess.
fn start(me) {
    me.effect(0, 1);
    me.gravity(0);
    let far = max(60, abs((this.toward ?? [300, 0])[0]));
    me.move_at(450, (this.toward ?? [300, 0])[1] * 450 / far, 0);
    me.last(1200);
}
fn hit(me, foe) { this.turn_into(me, me.number(2)); me.done(); }
fn over(me) { this.turn_into(me, me.number(2)); me.done(); }
