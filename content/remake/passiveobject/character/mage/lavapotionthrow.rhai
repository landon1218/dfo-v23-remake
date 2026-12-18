// Lava Potion flask projectile (23046): arcs forward and spawns either lava pool (23044) or fail explosion (23045).
fn start(me) {
    me.move_at(280, 0, 180);
    me.gravity(-1200);
    this.broken = false;
}

fn land(me) {
    if this.broken { return; }
    this.broken = true;
    if this.roll == 0 {
        me.make(23045, 0, 0, 0, #{ power: this.fail_blast, burn: this.burn });
    } else {
        me.make(23044, 0, 0, 0, #{
            life: this.life,
            power: this.lava,
            size: this.size,
            gap: this.gap,
            move_down: this.move_down,
            jump_down: this.jump_down,
            fres_down: this.fres_down,
        });
    }
    me.done();
}
