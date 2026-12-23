// Nightshade's bug (30527). From its `[int data]`: 500 HP, and 50 damage every three seconds to whom it sits on. That it
// leaves after half a minute is ours.
fn start(me) {
    me.gravity(0);
    if me.stage == 0 {
        me.toughen(500);
        me.disarm();
        me.move_at(260, 0, 0);
        me.last(4000);
    } else {
        me.play("etc", 0);
        me.last(30000);
    }
}

fn tick(me) {
    if me.stage == 0 {
        let foes = me.foes(400, 400, 200).filter(|f| f.is_player);
        if foes.len == 0 { return; }
        let f = foes[0];
        let far = sqrt((f.x - me.x) * (f.x - me.x) + (f.y - me.y) * (f.y - me.y));
        if far < 25 { this.foe = f; me.enter(1); return; }
        me.move_at((f.x - me.x) * me.ahead / far * 260, (f.y - me.y) / far * 260, 0);
        return;
    }
    let f = this.foe;
    if !f.alive { me.done(); return; }
    me.move_at((f.x - me.x) * me.ahead * 10, (f.y + 1 - me.y) * 10, 0);
    me.set_height(f.z + f.height * 0.7);
    if me.every(3000) { me.wound(f, 50); }
}

fn over(me) { me.done(); }
