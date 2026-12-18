// Lava Pool (23044): deals periodic lava damage and lowers move speed, jump, and fire resistance.
fn start(me) {
    me.strike(0);
    me.power(this.power);
    if this.size != () { me.size(this.size); }
    me.last(this.life);
}

fn tick(me) {
    if !me.every(this.gap) { return; }
    me.again();
    for foe in me.foes_round(160) {
        foe.boost("lavapotion", 1200, #{
            move_speed: -this.move_down,
            jump_power: -this.jump_down,
            fire_resistance: -this.fres_down,
        });
    }
}

fn over(me) { me.done(); }
