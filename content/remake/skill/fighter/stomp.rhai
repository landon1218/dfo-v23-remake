// Air Walk: from the air, stomp on an enemy's head and leap off it as from the ground; the key stomps again, until
// the last and strongest stomp. The time to wait begins when she is back on the ground.
// Columns: 0 percent, 1 stomps, 2 the last one's percent.
const USE = ["air", "not standing"];

fn start(me) {
    if me.stage == 0 { this.stomps = 0; }
    this.stomps += 1;
    let last = this.stomps >= me.info(1);
    this.last = last;
    me.play("etc", 11);
    me.strike(6);
    me.percent(me.info(if last { 2 } else { 0 }));
    me.effect(if last { "stomp/lastkick" } else { "stomp/kick" }, 1);
    me.sound("FT_SKYSTEP");
    this.landed_on = ();
}

fn hit(me, foe) {
    if this.landed_on != () { return; }
    this.landed_on = foe;
    foe.effect(if this.last { "character/fighter/effect/animation/stomp/lasthit" } else { "character/fighter/effect/animation/stomp/hit" }, 1);
    me.leap(me.jump_power);
    me.disarm();
}

fn tick(me) {
    if this.landed_on != () && !this.last && me.rising < 0 && (me.pressed("skill") || me.pressed("jump")) {
        me.enter(me.stage + 1);
    }
}

fn land(me) { me.done(); }
fn over(me) { if me.z <= 0 { me.done(); } else { me.play("jump"); } }
fn leave(me) { me.cool(); }
