// C4 Remote charge (22244): slows nearby enemies and detonates on remote trigger or expiry.
fn start(me) {
    me.last(this.life);
    this.blown = false;
}

fn detonate(me) {
    if this.blown { return; }
    this.blown = true;
    me.strike(0);
    me.power(this.power);
    if this.size != () { me.size(this.size); }
    me.shake(7, 220);
    me.last(180);
}

fn tick(me) {
    if this.blown { return; }
    if me.recall("boom") > 0 { return this.detonate(me); }
    if me.every(300) {
        for foe in me.foes_round(85) {
            foe.boost("c4remote", 500, #{ move_speed: -this.move_down, attack_speed: -this.atk_down });
        }
    }
}

fn over(me) { if !this.blown { this.detonate(me); } else { me.done(); } }
