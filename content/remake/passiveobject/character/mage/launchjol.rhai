// The pumpkin of Lantern Firebomb (23008). It lights up where it is, then flies at 320 px a second (its particle file),
// slanting by `angle` degrees. Its own touch does nothing; there, on the ground or when its time is up it makes the
// burst 23016 (client 00663170, 00662850).
fn start(me) {
    me.gravity(0);
    if me.stage == 0 {
        me.sound("LANTURN_FIRE");
        me.effect(1, -2);
        return;
    }
    let a = this.angle * PI() / 180;
    me.play("etc", 0);
    me.wear(2, -1);
    me.move_at(320 * a.cos(), 0, 320 * a.sin());
    me.last(this.flight);
}

fn tick(me) { if me.stage == 1 && this.angle < 0 && me.z <= 0 { this.blow_up(me); } }

fn blow_up(me) {
    if this.over == true { return; }
    this.over = true;
    me.make(23016, 0, 0, 0, #{ percent: this.blow, size: this.blow_size });
    me.done();
}

fn hit(me, foe) { this.blow_up(me); }

fn over(me) { if me.stage == 0 { me.enter(1); } else { this.blow_up(me); } }
