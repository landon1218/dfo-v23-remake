// What things that monsters throw and those out of the bag have in common. Which parts belong together is the
// original's (`[etc motion]`, `[int data]`, names of files). How one follows the other was code, so the timing is a guess.

// It has come down to the ground.
fn is_down(me) { me.age > 50 && me.z <= 0 }

// Something else in its place, once.
fn turn_into(me, what) { this.turn_into(me, what, #{}); }

fn turn_into(me, what, given) {
    if this.spent == true { return; }
    this.spent = true;
    // Things out of the bag hit harder with the thrower's `[throw attack]`.
    if given.percent == () { given.percent = 100 + me.throw_attack; }
    me.make(what, 0, 0, -me.z, given);
}

// A bomb: once on the ground its fuse burns down.
fn fuse(me) {
    if this.lit == true || !this.is_down(me) { return; }
    this.lit = true;
    me.stop();
    me.disarm();
    me.play("etc", 0);
}

// It goes off with a flash, and the ground shakes.
fn blast(me) {
    me.effect(0, -1);
    me.effect(1, -1);
    me.effect(2, 1);
    me.burst("common/hiteffect/particle/firehitparticle.ptl", 0, 0, 20);
    me.burst("common/hiteffect/particle/firehitparticlelight.ptl", 0, 0, 20);
    me.shake(5, 300);
}

// A burst of an element: "fire", "dark", "light" or "none".
fn explode(me, element) {
    if this.power != () { me.power(this.power); }
    for n in 1..=4 { me.burst("passiveobject/common/particle/" + element + "explosionparticle" + n + ".ptl", 0, 0, 0); }
}

// Fire on the ground. `[int data]`: the highest level of the spell, what it does at the first and at the last level, and
// how long it burns at those.
fn burn(me) {
    let share = min(1.0, (max(1, this.level ?? me.char_level) - 1.0) / max(1, me.number(0) - 1));
    let between = |a, b| me.number(a) + (me.number(b) - me.number(a)) * share;
    let power = between.call(1, 2);
    if power > 0 { me.power(power); }
    me.last(max(100, between.call(3, 4)));
}

fn go_on_burning(me) {
    if me.age < 30 || me.every(300) { me.burst("passiveobject/common/particle/earthfirehikari.ptl", 0, 0, 0); }
    if me.every(500) { me.again(); }
}

// A mine: it waits until someone steps on it.
fn watch(me) {
    if this.lit == true || me.foes(16, 16, 10).is_empty() { return; }
    this.lit = true;
    me.play("etc", 0);
}

// A web: where it hits it spreads.
fn spread(me) { me.effect(0, 1); }
