// The bolt of Magic Missile: 400 px a second (its particle file), slanting by `angle` degrees, down for more. Each
// enemy it strikes stops it unless it goes through, `pierce` times in a hundred (code 004e9030).
fn start(me) {
    me.pour("magicmissileparticle", 0, 0, 0);
    let a = this.angle * PI() / 180;
    me.move_at(400 * a.cos(), 0, -400 * a.sin());
    me.last(this.flight);
}

fn tick(me) { if me.z <= 0 && this.angle > 0 { me.done(); } }

fn hit(me, foe) { if !me.chance(this.pierce) { me.done(); } }

fn over(me) { me.done(); }
