// Multi Headshot: shot after shot at the heads of those around, one after the other.
// Columns: 0 percent, 1 chance of a second hit, 2 stun %. Fixed: 0 ms to get ready, 1 how wide around, 2 how high they may
// be, 4-8 shots by weapon.
// Motions 40 (ready), 41 to 44 (one for each shot), 45 (the end), which have their own sounds.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 40);
        me.stop();
        this.left = max(3, me.fixed(4 + max(0, min(4, me.weapon))));
        this.shot = 0;
        me.effect("multiheadshot/range", -1, 0, 0, me.fixed(1) / 220.0);
        me.last(max(200, me.fixed(0)));
        return;
    }
    if me.stage == 2 { return me.play("etc", 45); }
    me.play("etc", 41 + this.shot % 4);
    me.last(260);
    this.shot += 1;
    let near = [];
    for foe in me.foes_round(me.fixed(1) / 2) { if foe.z <= me.fixed(2) { near.push(foe); } }
    if !near.is_empty() { me.face(near[this.shot % near.len]); }
    me.effect("multiheadshot/shoot", 1, 60, -80);
    me.sound("MULTI_HEADSHOT");
    if near.is_empty() { return; }
    let foe = near[this.shot % near.len];
    this.as_bullet(me, me.info(0));
    me.stun(me.info(2) / 100.0);
    me.hit(foe);
    if me.chance(me.info(1)) {
        me.again();
        me.hit(foe);
    }
    me.disarm();
    this.sudden_death(me, me, foe, 8);
}

fn over(me) {
    if me.stage == 0 { me.enter(1); }
    else if me.stage == 1 && this.shot < this.left { me.enter(1); }
    else if me.stage == 1 { me.enter(2); }
    else { me.done(); }
}
