// A shot of a Tempester (22224), as fast and for as long as `tempestergun.ptl` says, but down to where it aims.
fn start(me) {
    if this.hers == true { me.play("etc", 0); }
    let turn = (this.bend ?? 0) * PI() / 180;
    me.move_at(600 * turn.cos(), 0, -600 * turn.sin());
    me.last(800);
}

fn land(me) { me.done(); }
