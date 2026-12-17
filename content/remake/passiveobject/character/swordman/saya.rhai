fn start(me) { this.ghost_start(me); }
fn over(me) { this.ghost_over(me); }

fn tick(me) {
    if me.stage != 1 || !me.every(this.every) { return; }
    me.strike_as("stand", 0);
    me.percent(this.damage);
    me.status("freeze", this.freeze);
    for foe in me.foes_round(this.reach) { if foe.z <= this.high { me.hit(foe); } }
    me.disarm();
}
