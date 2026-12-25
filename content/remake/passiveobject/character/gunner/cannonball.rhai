// Cannon Ball (22238). A charged one is larger, stops at whom it reaches and goes off (22239); the others strike by
// themselves.
fn start(me) {
    if this.charged {
        me.play("etc", 0);
        me.strike(0);
    }
    me.move_at(this.speed, this.speed * this.aside, 0);
    me.last(this.fly_ms);
    let foe = this.beside_barrel(me, this.near, !this.charged);
    // `hit` hears of it a moment later, and it goes off there.
    if foe != () && this.charged { me.shift_to(foe.x, foe.y); }
}

fn hit(me, foe) { if this.charged { this.go_off(me); } }
fn over(me) { if this.charged { this.go_off(me); } else { me.done(); } }

fn go_off(me) {
    if this.gone == true { return; }
    this.gone = true;
    me.make(22239, 0, 0, 0, #{ percent: this.blast, size: this.blast_size });
    me.done();
}
