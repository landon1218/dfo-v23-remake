// The ball of Nen Shot: it flies straight and bursts on the first enemy it meets; a full one goes through them all.
fn start(me) {
    if me.stage == 1 {
        me.stop();
        me.play("etc", 0);
        me.strike(0);
        me.equip(this);
        me.status("lightning", this.shock);
        return;
    }
    if this.full { me.play("etc", 1); me.strike(1); me.equip(this); }
    me.status("lightning", this.shock);
    me.move_at(this.speed, 0, 0);
    me.last(this.flight);
}

fn hit(me, foe) {
    if this.full { foe.effect("passiveobject/character/fighter/animation/energyballchargehit", 1); return; }
    if me.stage == 0 { me.enter(1); }
}

fn over(me) { me.done(); }
