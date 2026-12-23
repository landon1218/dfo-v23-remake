// Miasma's thundercloud (30515). From its `[int data]`: for a minute a bolt falls every second on one of those within
// 200 to the sides and 100 in depth.
fn start(me) {
    me.gravity(0);
    if me.stage == 0 { me.play("etc", 0); me.effect(1, 1); }
    else if me.stage == 1 { me.play("etc", 2); me.wear(3, 1); me.last(max(1000, 60000 - this.spent)); }
    else { me.drop(3); me.play("etc", 6); me.effect(7, 1); }
}

fn tick(me) {
    if me.stage != 1 || !me.every(1000) { return; }
    let foes = me.foes(200, 200, 100).filter(|f| f.is_player);
    if foes.len > 0 {
        let f = foes[me.pick(foes.len)];
        me.effect(4, 1);
        me.effect(5, 2);
        me.make(30070, (f.x - me.x) * me.ahead, f.y - me.y, -me.z);
    }
}

fn over(me) {
    if me.stage == 0 { this.spent = 400; me.enter(1); }
    else if me.stage == 1 { me.enter(2); }
    else { me.done(); }
}
