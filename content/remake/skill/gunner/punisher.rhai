// Punisher / Spriggan: pins an enemy and fires 5 rapid shots into them with splash shockwaves (22207).
// Columns: 0 shot %, 1 splash power. Fixed: 0 shots (5), 1 post invincibility ms (500).
// Gunner etc motion 12 (TryTread), 13 (TreadShoot), etc attack 2 (TryTread.atk).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 12);
        me.strike(2);
        this.held = ();
        this.shots = 0;
        return;
    }
    me.play("etc", 13);
    me.disarm();
    me.invincible(me.fixed(1) + 900);
    this.next_shot = 100.0;
    this.voice(me, "GN_PUNISHER", "FG_SPGUN_01");
}

fn hit(me, foe) {
    if me.stage != 0 || this.held != () { return; }
    if me.hold(foe, 32, 0, 0) {
        me.pose(foe, "down", 0);
        this.held = foe;
        me.enter(1);
    }
}

fn tick(me) {
    if me.stage != 1 { return; }
    if this.shots < me.fixed(0) && me.age >= this.next_shot {
        this.shots += 1;
        this.next_shot += 150;
        me.make(22207, 32, 0, 10, #{ percent: me.info(0), power: me.info(1) });
    }
}

fn over(me) {
    if me.stage == 1 && this.held != () {
        me.throw_off(this.held, 160, 220);
        this.held = ();
    }
    me.done();
}

fn leave(me) {
    if this.held != () { me.release(this.held); }
}
