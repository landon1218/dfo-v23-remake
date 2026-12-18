// The head of Frosty's Head (23009): 200 px a second across, falling at 1000 px/s² (its particle file). Each landing
// shows etc motion 0 for a moment and then leaps again, turned by up to `turn` degrees to the nearest enemy that it can
// still reach in nine tenths of its time (client 00662490, 006617c0). It breaks on the first one it strikes.
fn start(me) {
    if me.stage == 0 {
        this.way = 0.0;
        this.left = this.flight;
        this.full = this.full == true;
        me.gravity(1000);
        me.move_at(200, 0, this.rise);
        if this.full {
            me.status("slow", [100, me.info(7), me.info(8), me.info(9) / 10, me.info(10) / 10]);
        }
        me.last(600000);
        return;
    }
    if me.stage == 2 {
        let a = this.way * PI() / 180;
        me.play("waiting");
        me.move_at(200 * a.cos(), 200 * a.sin(), this.leap);
        me.last(600000);
        return;
    }
    me.stop();
    me.play("etc", 0);
    me.scene("passiveobject/character/mage/animation/launchfrostheadjumpeffect", 0, 0, 0);
}

fn tick(me) {
    this.left -= 1000.0 / 60;
    if this.left <= 0 { return this.vanish(me); }
    if me.stage != 1 && me.z <= 0 && me.rising <= 0 { me.enter(1); }
}

fn over(me) {
    if me.stage != 1 { return; }
    // Where it is going now, and the nearest enemy it can turn to.
    let reach = 200 * this.left * 0.9 / 1000;
    for foe in me.foes(reach, reach, reach) {
        let way = atan(foe.y - me.y, (foe.x - me.x) * me.ahead) * 180 / PI();
        let turn = way - this.way;
        while turn > 180 { turn -= 360; }
        while turn < -180 { turn += 360; }
        if abs(turn) > this.turn { continue; }
        this.way = way;
        break;
    }
    me.sound("FROSTHEAD");
    me.enter(2);
}

fn vanish(me) {
    me.scene("passiveobject/character/mage/animation/launchfrostheaddisappear", 0, 0, 0);
    me.done();
}

fn hit(me, foe) {
    me.scene("passiveobject/character/mage/animation/launchfrostheadhit", 0, 1, 0);
    if this.full != true { return; }
    this.full = false;
    me.afflict(foe, "freeze", [me.info(11) / 10, me.info(12), me.info(13)]);
    me.make(23026, 0, 0, 0, #{ percent: this.percent, size: 100 });
}
