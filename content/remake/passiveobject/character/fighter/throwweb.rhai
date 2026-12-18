// The net of Heaven's Net: it flies in an arc, and whoever it holds is marked for the pull.
fn start(me) {
    me.status("hold", this.hold);
    me.move_at(400, 0, 50);
    me.gravity(100);
}

fn hit(me, foe) { foe.remember("netted", 1); }
fn land(me) { me.stop(); }
