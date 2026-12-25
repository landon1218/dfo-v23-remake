// A shot of the G-1 Corona (22248): it bursts at whom it touches (`[etc motion]` 0) or on the ground (1).
fn hit(me, foe) { this.bursts(me, 0); }
fn land(me) { this.bursts(me, 1); }

fn bursts(me, n) {
    if this.burst == true { return; }
    this.burst = true;
    me.move_at(0, 0, 0);
    me.gravity(0);
    me.play("etc", n);
    me.strike(0);
    me.percent(this.part);
    me.stun(this.stop / 100.0);
    me.size(this.blast_size);
}

fn over(me) { if this.burst == true { me.done(); } }
