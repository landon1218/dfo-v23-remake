// Sparrow Factory (22255): sends out Sparrows (60025), which blow up (22257) together with it when its time is up or when it
// is broken. `[etc motion]`: 0 and 1 are the factory, 2 and 3 how it comes, 4 and 5 that it sends one out, 6 and 7 its end.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 2);
        me.effect(3, 1);
        me.disarm();
        me.toughen(this.hp);
        return;
    }
    if me.stage == 1 {
        me.play("etc", 0);
        me.wear(1, 1);
        me.last(this.life);
        me.sound("SPARROW_CREATE_LOOP");
        return;
    }
    if me.stage == 2 {
        me.sound("SPARROW_FIN_READY");
        me.last(700);
        return;
    }
    me.drop(1);
    me.play("etc", 6);
    me.effect(7, -1);
    me.strike(0);
    me.percent(this.blast);
    me.sound("SPARROW_FIN");
    me.burst("passiveobject/character/gunner/particle/sparrowfactorydestroy.ptl", 0, 0, 30);
    me.shake(9, 300);
    // Only so many of them do.
    let n = this.most_blasts;
    for bird in this.birds(me) {
        if n <= 0 { bird.fade(0); } else { bird.remember("boom", 1); }
        n -= 1;
    }
}

fn birds(me) { if me.master == () { [] } else { me.master.made(60025) } }

fn tick(me) {
    if me.stage != 1 || me.master == () || !me.every(this.gap) || this.birds(me).len >= this.most { return; }
    me.effect(4, 1);
    me.effect(5, 1);
    let m = me.master;
    m.summon(60025, this.lv, (me.x - m.x) * m.ahead, me.y - m.y, 0);
}

fn hurt(me, foe, amount) { if me.hp <= 0 && me.stage < 3 { me.enter(3); } }
fn over(me) { if me.stage < 3 { me.enter(me.stage + 1); } else { me.done(); } }
