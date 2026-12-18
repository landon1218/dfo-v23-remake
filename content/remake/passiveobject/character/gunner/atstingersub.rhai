// Female Gunner FM-92 mk2 Lancer sub bomblet (22261).
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    me.plus(this.power);
    me.raise(this.lift);
    me.move_at(160, 0, -540);
}

fn land(me) { me.shake(6, 200); me.done(); }
