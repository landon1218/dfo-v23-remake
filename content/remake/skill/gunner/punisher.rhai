// Punisher, hers Spriggan: steps on someone and shoots them again and again; each shot's shock (22207) also strikes those
// around.
// Columns: 0 percent of a shot, 1 power of the shock. Fixed: 0 how many shots, 1 ms without harm after it.
// Motions 12 (to step) and 13 (to shoot), attack 2. Motion 13 waits in frames of ten seconds for the shots: his in the
// ninth and the thirteenth, hers in every other one.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 12);
        me.effect(this.own(me, "", "at") + "trytread", 1);
        me.strike(2);
        this.held = ();
        this.shots = 0;
        return;
    }
    me.play("etc", 13);
    me.disarm();
    me.invincible(me.fixed(1) + 2000);
    this.next = if this.female(me) { 100 } else { 800 };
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
    if me.stage != 1 || me.age < this.next { return; }
    if this.shots >= me.fixed(0) {
        // Off again: out of the frame it waits in, once more if there is another.
        this.next = me.age + 260;
        if me.frame + 1 >= me.frames { me.done(); } else { me.set_frame(me.frame + 1); }
        return;
    }
    this.shots += 1;
    this.next += 150;
    me.effect("shooteffect/" + this.own(me, "", "at") + "tread" + this.gun_name(me), 1);
    me.effect("tread", 1, 32, 0);
    me.effect("treadshootdust1", 1, 32, 0);
    me.shot_sound();
    if this.held != () && this.held.alive {
        this.as_bullet(me, me.info(0));
        me.hit(this.held);
        me.disarm();
    }
    me.make(22207, 32, 0, 0, #{ power: me.info(1) });
}

fn over(me) { me.done(); }

fn leave(me) {
    if this.held == () { return; }
    if this.shots > 0 { me.throw_off(this.held, 160, 220); } else { me.release(this.held); }
    this.held = ();
}
