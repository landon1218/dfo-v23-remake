// The ball of paint of Mark the Target! (23018), and afterwards the mark on whom it hit. Its speed is a guess.
const MARK = "character/mage/effect/animation/targetit";

fn start(me) {
    if this.pains != () {
        // One pain of a mark.
        me.tint([0, 0, 0, 0], 0, 0);
        me.strike("passiveobject/character/mage/attackinfo/enhancedmagicmissile.atk");
        me.reaction("none");
        me.push(0);
        me.raise(0);
        me.percent(this.worth);
        me.plus(this.flat);
        me.hit(this.pains);
        return me.done();
    }
    me.move_at(600, 0, 0);
    me.gravity(0);
    // The mark goes on; only its pains hurt.
    me.pierce(1000);
    me.percent(0);
    me.last(this.flies);
}

fn hit(me, foe) {
    if this.foe != () || this.pains != () { return; }
    this.foe = foe;
    this.since = me.age;
    me.stop();
    me.disarm();
    me.tint([0, 0, 0, 0], 0, 0);
    me.burst("passiveobject/character/mage/particle/targetitballpaint.ptl", 0, 0, 0);
    let m = me.master;
    if m == () { return; }
    // The others: those on someone else end, and there are only so many on one.
    let same = [];
    for ball in m.made(23018) {
        let on = ball.recall("on");
        if ball == me || on == 0 { continue; }
        if on != foe.id { ball.remember("end", 1); } else { same.push(ball); }
    }
    if same.len >= this.most { same[0].remember("end", 1); }
    me.remember("on", foe.id);
    foe.wear(global::MARK, 1, 0, -foe.height / 2);
    this.next = this.gap;
    me.last(me.age + this.ms);
}

fn tick(me) {
    let foe = this.foe;
    if foe == () { return; }
    if !foe.alive || me.recall("end") > 0 { return this.finish(me); }
    me.shift_to(foe.x, foe.y);
    if me.age - this.since >= this.next {
        this.next += this.gap;
        me.make(23018, 0, 0, 0, #{ pains: foe, worth: this.worth, flat: this.flat });
    }
    let m = me.master;
    if m == () || !me.every(500) { return; }
    for one in this.called(m) {
        if abs(one.x - foe.x) > this.wide { continue; }
        foe.provoke(one, 500);
        let more = this.share(this.more);
        one.boost("targetit", 700, #{ equipment_physical_attack: more, equipment_magical_attack: more });
    }
}

fn finish(me) {
    if this.finished == true { return; }
    this.finished = true;
    me.remember("on", 0);
    let m = me.master;
    let others = 0;
    if m != () { for ball in m.made(23018) { if ball != me && ball.recall("on") == this.foe.id { others += 1; } } }
    if others == 0 { this.foe.drop(global::MARK); }
    me.done();
}

fn over(me) { if this.foe == () { me.done(); } else { this.finish(me); } }
