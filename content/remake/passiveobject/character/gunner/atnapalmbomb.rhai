// Female Gunner Photon Bomb electric field (22258).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.last(this.life);
}

fn tick(me) {
    if !me.every(this.gap) { return; }
    me.again();
    for foe in me.foes_round(this.radius) {
        foe.boost("photonbomb", this.gap + 200, #{ move_speed: -this.move_down, jump_power: -this.jump_down });
    }
}

fn over(me) { me.done(); }
