// Miasma's bubble (30513). From its `[int data]`: it flies for two seconds, keeps whom it touches for seven and then
// bursts, which takes 30 percent of their health; it withstands 1000. That those within can beat against it is ours.
fn start(me) {
    if me.stage == 0 {
        me.gravity(0);
        me.move_at(300, 0, 0);
        me.last(2000);
    } else if me.stage == 1 {
        me.stop();
        me.play("etc", 0);
        me.toughen(1000);
        me.sound("MERMAID_BUBBLE");
    } else if me.stage == 2 {
        me.play("etc", 1);
        me.last(7000);
    } else {
        me.play("etc", 2);
        me.sound("HYDRACLE_BUBBLE");
    }
}

fn tick(me) {
    if me.stage == 0 {
        for foe in me.foes(20, 30, 15) {
            if foe.is_player && me.hold(foe, 0, -1, 0) {
                this.foe = foe;
                me.enter(1);
                return;
            }
        }
    } else if me.stage < 3 {
        me.hold(this.foe, 0, -1, 0);
        me.pose(this.foe, "reel", 0);
        if this.foe.pressed("any") { me.bleed(100); if me.hp <= 1 { me.release(this.foe); me.enter(3); } }
    }
}

fn over(me) {
    if me.stage == 0 { me.done(); }
    else if me.stage == 1 { me.enter(2); }
    else if me.stage == 2 {
        me.release(this.foe);
        me.wound(this.foe, this.foe.hp_max * 0.3);
        me.enter(3);
    } else { me.done(); }
}
