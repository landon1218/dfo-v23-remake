// Steyr AMR shell (22203): strikes an enemy and detonates into 22218 (M) or 22262 (F).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.percent(this.percent);
    me.move_at(920, 0, 0);
    me.last(800);
    this.blown = false;
}

fn hit(me, foe) {
    if this.blown { return; }
    this.blown = true;
    me.make(this.blast_id, 0, 0, 0, #{
        after: 350,
        power: this.blast_power,
        percent: this.blast_pct,
        size: this.blast_size,
    });
    me.done();
}

fn over(me) { me.done(); }
