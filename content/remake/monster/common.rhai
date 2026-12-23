// What the programs of monsters whose attacks were code have in common. The motions, blows, things and numbers that these
// programs name are the original's; at which moment each comes, how far they leap and the like is a guess.

// Notices when another attack begins. `at` tells once in each when its motion has come to a frame.
fn begins(me) {
    let n = me.attack_number;
    if n == this.now { return false; }
    this.now = n;
    this.did = [];
    this.part = 0;
    this.air = false;
    n >= 0
}

fn at(me, frame) {
    if me.frame < frame || this.did.contains(frame) { return false; }
    this.did.push(frame);
    true
}

// How far ahead and aside its target is, but at most so far.
fn toward(me, most) {
    let foe = me.target;
    if foe == () { return [most / 2.0, 0.0]; }
    let within = |n| max(-most, min(most, n));
    [within.call((foe.x - me.x) * me.ahead), within.call(foe.y - me.y)]
}

// Off the ground towards its target, to be back down after so many seconds.
fn leap(me, far, seconds) {
    let way = this.toward(me, far * 1.0);
    me.move_at(way[0] / seconds, way[1] / seconds, 750.0 * seconds);
    this.air = true;
}

// True once when it is back on the ground.
fn lands(me) {
    if this.air != true || me.z > 0 || me.rising > 0 { return false; }
    this.air = false;
    me.stop();
    true
}

// Leaps, waits in the air (motions have a frame of ten seconds for that) and goes on with the last frame.
fn leap_and_strike(me, from, far, seconds) {
    if this.at(me, from) { this.leap(me, far, seconds); }
    if this.lands(me) { me.set_frame(me.frames - 1); }
}

// Leaps, and bites whom it touches `bites` times: `[etc motion]` 0 is the bite and 1 how it lets go.
fn leap_and_bite(me, from, far, seconds) {
    if this.part == 0 {
        this.leap_and_strike(me, from, far, seconds);
    } else if this.part == 1 {
        this.chew(me);
    } else if this.lands(me) {
        me.set_frame(1);
    }
}

fn seize(me, foe, bites, ms) {
    if this.part != 0 || this.air != true || !foe.holdable { return; }
    if !me.hold(foe, (foe.x - me.x) * me.ahead, foe.y - me.y, 0) { return; }
    this.prey = foe;
    this.part = 1;
    this.bites = bites;
    this.bite_ms = ms * 1.0;
    this.ms = this.bite_ms;
}

fn chew(me) {
    // It hangs there: this much each tick outweighs the fall.
    me.move_at(0, 0, 12.5);
    this.ms += 1000.0 / 60 * me.rate;
    // Beating about shortens it.
    if this.prey.pressed("any") { this.bites -= 0.25; }
    if this.ms < this.bite_ms && this.prey.alive { return; }
    this.ms = 0.0;
    if this.bites < 1 || !this.prey.alive {
        this.let_go(me);
        this.part = 2;
        this.air = true;
        me.play("etc", 1);
        me.disarm();
        me.move_at(-150, 0, 250);
        return;
    }
    this.bites -= 1;
    me.play("etc", 0);
    me.strike(0);
    me.hit(this.prey);
}

fn let_go(me) {
    if this.prey == () { return; }
    me.release(this.prey);
    this.prey = ();
}

// One of its things made where its target stands, at most so far away.
fn make_at_target(me, thing, far, given) {
    let way = this.toward(me, far * 1.0);
    me.make(thing, way[0], way[1], 0, given);
}

// Now and then it does something else: after so many ms, with such a chance, while it has someone to fight.
fn feels_like(me, ms, chance) {
    if me.target == () { return false; }
    me.every(ms) && me.chance(chance)
}

// Leaps up, spins as it comes down (`[etc motion]` 2, `[etc attack info]` 1) and lands (3).
fn somersault(me) {
    if this.part == 0 {
        if this.at(me, 1) { this.leap(me, 120, 0.6); }
        if this.air == true && me.rising < 0 {
            this.part = 1;
            me.play("etc", 2);
            me.strike(1);
        }
    } else if this.lands(me) {
        this.part = 2;
        me.disarm();
        me.play("etc", 3);
    }
}

// Puppeteers. `[int data]`: a chance of so many percent each so many ms, their golem, and at 5 and 6 its levels at their
// lowest and highest one. One golem at a time, and what else they do instead, are a guess. Motions: 0 calls the golem,
// 1 raises rocks (30069) with the puppeteer's own blow, 3 is a spell of its own.
fn puppeteer(me, blow, spell) {
    this.begins(me);
    let n = me.act_number;
    if n < 0 {
        this.cast = false;
        if !this.feels_like(me, me.number(1), me.number(0) * 2) { return; }
        if me.made(me.number(2)).is_empty() { me.act(0); }
        else if spell != () && me.chance(50) { me.act(3); }
        else { me.act(1); }
        return;
    }
    if this.cast == true || me.frame < if n == 3 { 6 } else { 9 } { return; }
    this.cast = true;
    if n == 0 {
        me.summon(me.number(2), me.by_level(5, 6), 60, 5, 0);
    } else if n == 3 {
        me.speak(0);
        me.make(spell, 40, 1, 50);
    } else {
        this.make_at_target(me, 30069, 300, if blow == () { #{} } else { #{ blow: blow } });
    }
}

// The undead of the GBL. They blow up with all of their kind that are so near.
fn blow_up(me, near) {
    if !me.alive { return; }
    for friend in me.friends_round(near) {
        if friend != me && (friend.index == 1038 || friend.index == 1039) && friend.alive {
            me.make(30523, (friend.x - me.x) * me.ahead, friend.y - me.y, 0);
            friend.perish();
        }
    }
    me.make(30523, 0, 0, 0);
    me.perish();
}

fn call_others(me) {
    let at = 1 + me.number(0) * 2;
    if me.attack_number == 0 {
        this.ms = (this.ms ?? 0.0) + 1000.0 / 60;
        if this.ms < 500 || this.cast == true { return; }
        this.cast = true;
        this.calls = (this.calls ?? 0) + 1;
        for kind in 0..me.number(0) {
            for n in 0..me.number(2 + kind * 2) {
                me.summon(me.number(1 + kind * 2), me.char_level, me.random(-80, 80), me.random(-40, 40), 0);
            }
        }
        return;
    }
    this.ms = 0.0;
    this.cast = false;
    if me.attack_number < 0 && (this.calls ?? 0) < me.number(at) && this.feels_like(me, me.number(at + 1), me.number(at + 2)) {
        me.attack(0);
    }
}
