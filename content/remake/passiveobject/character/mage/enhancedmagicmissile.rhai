// Enhanced Magic Missile (23043): chains across enemies up to `bounces` times with diminishing damage.
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    me.plus(this.plus);
    if this.lightning != () { me.status("lightning", this.lightning); }
    this.left = this.bounces;
    this.hits_done = 0;
    me.last(1500);
    this.seek(me);
}

fn seek(me) {
    let foes = me.foes(this.chain, this.chain, 220);
    if foes.len > 0 {
        let f = foes[me.pick(foes.len)];
        me.face(f);
        let dy = min(300.0, max(-300.0, (f.y - me.y) * 5));
        me.move_at(580, dy, 0);
    } else {
        me.move_at(580, 0, 0);
    }
}

fn hit(me, foe) {
    this.left -= 1;
    this.hits_done += 1;
    if this.left <= 0 { return me.done(); }
    let rate = max(10.0, 55.0 - this.hits_done * 5.0) / 100.0;
    me.percent(this.percent * rate);
    me.plus(this.plus * rate);
    me.again();
    this.seek(me);
}

fn over(me) { me.done(); }
