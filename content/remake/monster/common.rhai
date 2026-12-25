// What the programs of monsters whose attacks were code have in common. The motions, blows, things and numbers that these
// programs name are the original's; at which moment each comes, how far they leap and the like is a guess.

// Notices when another attack begins. `at` tells once in each when its motion has come to a frame.
// `this.time` is for how many ms it has gone on.
fn begins(me) {
    let n = me.attack_number;
    this.time = (this.time ?? 0.0) + 1000.0 / 60;
    if n == this.now { return false; }
    this.now = n;
    this.time = 0.0;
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

// ---- Those that skills call ----
// One that the skill `name` of its master calls. `needs`: for each attack, the `[int data]` with the level of the skill
// from which it knows it, or -1 for always. `column`: the skill's column with how long the first attack rests; those of
// the others follow. True as another attack begins.
fn called_by(me, name, needs, column) {
    let m = me.master;
    let level = if m == () { 0 } else { m.level_of(name) };
    if this.taught != true {
        this.taught = true;
        for n in 0..needs.len { if level > 0 && needs[n] >= 0 && level < me.number(needs[n]) { me.rest(n, 1000000000); } }
    }
    if !this.begins(me) { return false; }
    let n = me.attack_number;
    // Summoner's Rage makes them rest less.
    if level > 0 && n < needs.len {
        let less = if me.recall("rage until") > me.age { me.recall("rage") } else { 0 };
        me.rest(n, m.info_of(name, column + n) * (100 - less) / 100);
    }
    true
}

// A column of that skill, or this if someone else called it.
fn taught_by(me, name, column, otherwise) {
    let m = me.master;
    if m == () || m.level_of(name) == 0 { otherwise } else { m.info_of(name, column) }
}

// Leaps, waits in the air (motions have a frame of ten seconds for that) and goes on with the last frame.
fn leap_and_strike(me, from, far, seconds) {
    if this.at(me, from) { this.leap(me, far, seconds); }
    if this.lands(me) { me.set_frame(me.frames - 1); }
}

// Runs at whoever is in the way. `how`: `wait` for so many ms in the motion of getting ready, then `[etc motion]` `run`,
// at a speed `from` that has become `to` after `ms`, when it stops, as it does at a wall. `blow` is the `[etc attack
// info]` if it is not the attack's own. True once, when it stops.
fn charge(me, how) {
    if this.part == 0 && this.time >= how.wait {
        this.part = 1;
        this.time = 0.0;
        this.lap = 1;
        me.play("etc", how.run);
        if how.blow != () { me.strike(how.blow); }
    } else if this.part == 1 {
        // Some of these motions do not repeat by themselves.
        if this.time >= (this.lap ?? 1) * me.ms_until(me.frames) - 34 { this.lap = (this.lap ?? 1) + 1; me.set_frame(0); }
        me.slide(how.from + (how.to - how.from) * min(1.0, this.time / how.ms), 0);
        if this.time < how.ms && !me.blocked { return false; }
        this.part = 2;
        me.stop();
        me.disarm();
        return true;
    }
    false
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
    this.begins(me);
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

// The Mechanic's robots. Whatever they blow up with is a thing of the one who called them, as strong as column `column`
// of the skill says, with a size in percent; `pieces` is what flies about. Then they are gone.
fn robot_bursts(me, thing, skill, column, size, pieces) {
    if this.burst == true { return; }
    this.burst = true;
    let given = #{ size: size };
    let m = me.master;
    if m != () {
        given.by = m;
        given.percent = m.info_of(skill, column);
    }
    me.make(thing, 0, 0, 30, given);
    me.burst("monster/gunner/robot/particle/" + pieces + ".ptl", 0, 0, 20);
    me.sound("R_BOMB");
    me.fade(0);
}

// Those that run to someone and blow up there: when their attack is over, or their time, or when they are broken or told
// to. `boom` is for how long that attack goes on.
fn robot_is_due(me, life, boom) {
    if this.begins(me) { me.effect(0, 1); me.sound("ROBOT_BUTTING_ACT"); }
    me.attack_number == 0 && this.time >= boom || me.age > life || me.recall("boom") > 0 || !me.alive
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

// So many levels weaker once whoever called it has fallen.
fn mourn(me, levels) {
    if this.mourned == true { return; }
    let caller = me.master;
    if caller == () { return; }
    if caller.alive { this.served = true; return; }
    this.mourned = true;
    if this.served == true { me.sink(levels); }
}

// The Evil Eyes (751, 752): attack 0 makes the ground quake (30305), 1 is a large beam (30301) with a motion of its own
// (`[etc motion]` 0), 2 sends off an eye that follows its target (30302), 3 opens small eyes on the ground that each
// send a beam straight up (30303). How many small eyes there are and where is a guess.
fn evil_eye(me) {
    let begun = this.begins(me);
    let n = me.attack_number;
    if n < 0 { return; }
    if begun && n < 3 { me.effect(if n == 0 { 5 } else { 1 }, 1); }
    if n == 0 {
        if this.at(me, 8) { me.make(30305, 100, 1, 0); me.shake(6, 500); }
    } else if n == 1 {
        if this.part == 0 && this.at(me, me.frames - 1) { this.part = 1; me.play("etc", 0); }
        else if this.part == 1 && me.frame == 1 { this.part = 2; me.make(30301, 60, 1, 90); }
    } else if n == 2 {
        if this.at(me, 8) { me.make(30302, 60, 1, 90); }
    } else if this.at(me, 2) {
        let way = this.toward(me, 700.0);
        // One where its target stands, the others about it.
        for i in 0..4 {
            let off = if i == 0 { [0, 0] } else { [me.random(-160, 160), me.random(-60, 60)] };
            me.make(30303, way[0] + off[0], way[1] + off[1], 0, #{ after: i * 300 });
        }
    }
}

// Heaven's Net as the Fighter throws it (30110), at a level of hers: the chance in percent, the level of the hold and for
// how long it holds are that skill's.
fn throw_net(me, level) {
    me.make(30110, 60, 1, 60, #{ hold: [100, 34 + level * 2, 4842 + level * 158] });
}

// Holds whom it has caught there and strikes so often, each time with a motion and a blow of its own; true once when it
// is over. Beating about shortens it.
fn drain(me, motion, blow, each_ms) {
    if this.prey == () { return false; }
    if this.prey.pressed("any") { this.bites -= 0.25; }
    this.ms += 1000.0 / 60;
    if this.ms < each_ms && this.prey.alive { return false; }
    this.ms = 0.0;
    if this.bites < 1 || !this.prey.alive { this.let_go(me); return true; }
    this.bites -= 1;
    me.play("etc", motion);
    me.strike(blow);
    me.hit(this.prey);
    false
}

// Holds someone without having leaped.
fn catch_hold(me, foe, x, y, bites, each_ms) {
    // It may touch in the very moment in which it begins.
    this.begins(me);
    if this.part != 0 || this.prey != () || !foe.holdable || !me.hold(foe, x, y, 0) { return false; }
    this.prey = foe;
    this.part = 1;
    this.bites = bites;
    this.ms = each_ms * 1.0;
    me.disarm();
    true
}

// Dendroids (500 to 502) take root (`[etc motion]` 0), send up needles where their target stands and pull their roots out
// again (1). `[int data]` 2 is the seed that they spit in attack 3; 3 and 4 are for how long the golden one stays rooted to
// heal, and how often it does. `grab` is the attack that seizes someone with a root (4), beats (5) and lets go (6).
// How much is healed and how often it strikes is a guess.
fn dendroid(me, needle, grab) {
    this.begins(me);
    let n = me.attack_number;
    if n < 0 {
        this.let_go(me);
        let foe = me.target;
        if foe == () || !this.feels_like(me, 1500, 40) { return; }
        let far = abs(foe.x - me.x);
        // Its arm only holds whom its end reaches, and that is farther off than its file has it try.
        if far > 335 && far < 455 && abs(foe.y - me.y) < 18 { me.attack(grab); return; }
        if me.hp < me.hp_max * 0.5 && (this.heals ?? 0) < me.number(4) && far > 150 { this.heals = (this.heals ?? 0) + 1; this.healing = true; me.attack(4); }
        else if far < 400 && far > 120 { me.attack(4); }
        else if me.number(2) > 0 { me.attack(3); }
        return;
    }
    if n == 3 && this.at(me, 6) {
        for i in 0..3 { me.fling("monster/dendroid/particle/seed.ptl", me.number(2), 20 + i * 15, (i - 1) * 25, 130); }
    } else if n == 4 {
        this.root(me, needle);
    } else if n == grab && this.part == 1 {
        if this.drain(me, 5, 1, 560) { this.part = 2; me.play("etc", 6); me.disarm(); }
    }
}

fn root(me, needle) {
    let last = me.frame >= me.frames - 1;
    if this.part == 0 && last {
        this.part = 1;
        me.play("etc", 0);
        // The golden one's first picture waits for as long as it may stay.
        if me.ms_until(1) > 5000 { me.set_frame(1); }
    } else if this.part == 1 && last {
        this.part = 2;
        this.time = 0.0;
        me.play("etc", 7);
        if this.healing == true { me.wear(8, 1); }
        else {
            let way = this.toward(me, 400.0);
            for i in 0..3 { me.make(needle, way[0] + (i - 1) * 35, way[1] + [0, 12, -12][i], 0, #{ after: i * 120 }); }
        }
    } else if this.part == 2 {
        let stay = if this.healing == true { me.number(3) } else { 900 };
        if this.healing == true && this.time % 500 < 1000.0 / 60 { me.heal(me.hp_max * 0.02); }
        if this.time < stay { return; }
        if this.healing == true { me.drop(8); this.healing = false; }
        this.part = 3;
        me.play("etc", 1);
    }
}

// The Bantu's holds. Attack `choke` strangles whom it catches so many times (`[int data]` 0), `grab` lifts someone and
// throws them down (`[etc attack info]` 0). `[int data]`: how long after one throw the next may come (1), how high they
// bounce (2) and how likely they try it when someone stands close enough (3; how often they think of it is a guess). True
// while it holds.
fn bantu_holds(me, choke, grab) {
    this.thrown = (this.thrown ?? 0.0) - 1000.0 / 60;
    let n = me.attack_number;
    if n != choke && n != grab {
        this.let_go(me);
        let foe = me.target;
        if n < 0 && this.thrown <= 0 && foe != () && foe.holdable && abs(foe.x - me.x) < 70 && abs(foe.y - me.y) < 10
            && this.feels_like(me, 1000, me.number(3)) { me.attack(grab); }
        return false;
    }
    if this.part != 1 { return false; }
    if n == choke {
        if this.prey.pressed("any") { this.bites -= 0.25; }
        this.ms += 1000.0 / 60;
        me.set_frame(1);
        if this.ms < 400 { return true; }
        this.ms = 0.0;
        if this.bites < 1 || !this.prey.alive { this.let_go(me); this.part = 2; me.set_frame(2); return false; }
        this.bites -= 1;
        me.strike_as("attack", choke);
        me.hit(this.prey);
    } else if this.at(me, 3) {
        me.strike(0);
        me.hit(this.prey);
        me.throw_off(this.prey, 150, if me.number(2) > 0 { me.number(2) * 0.5 } else { 250 });
        this.prey = ();
        this.part = 2;
        this.thrown = me.number(1) * 1.0;
        me.rest(grab, me.number(1));
        me.shake(4, 200);
        return false;
    }
    true
}

fn bantu_hit(me, foe, choke, grab) {
    let n = me.attack_number;
    if n == choke { this.catch_hold(me, foe, 45, -1, if me.number(0) > 0 { me.number(0) } else { 5 }, 400); }
    else if n == grab { this.catch_hold(me, foe, 40, -1, 1, 400); }
}

// A flurry strikes anew with each of these frames.
fn anew(me, frames) { if this.at(me, me.frame) && frames.contains(me.frame) { me.again(); } }

// A zeppelin gets ready above its prey (`[etc motion]` 4), drops onto it (5, `[etc attack info]` 0) with a crash (6 under it
// and 7 over it), and rises again. How often it does is a guess.
fn crash_down(me) {
    if me.act_number != 4 {
        if this.part != 0 { this.part = 0; me.hover(true); }
        let foe = me.target;
        if foe != () && abs(foe.x - me.x) < 200 && abs(foe.y - me.y) < 60 && this.feels_like(me, 1500, 50) { me.act(4); }
        return;
    }
    if this.part == 0 {
        this.part = 1;
        let way = this.toward(me, 200.0);
        me.move_at(way[0] / 0.6, way[1] / 0.6, 0);
    } else if this.part == 1 && me.frame >= 5 {
        this.part = 2;
        me.hover(false);
        me.play("etc", 5);
        me.strike(0);
        me.move_at(0, 0, -500);
    } else if this.part == 2 && me.z <= 0 {
        this.part = 3;
        me.stop();
        me.effect("monster/zepplin/commonani/crashunder", -1);
        me.effect("monster/zepplin/commonani/crashover", 1);
        me.shake(5, 300);
    }
}

// The GBL's clergy. In a circle of light (`[etc motion]` 4 to 6) they pray (2) for the spirit that `[int data]` names: a
// Stalker for priests, a Wisp for bishops. A barrier (3) and, for bishops, a thunderbolt (30073) and a prayer (7) that
// makes the zealots around them furious are the others. When they pray for which, that one spirit is enough, and how
// long and how well the barrier and the fury work, is a guess.
fn pray(me, bishop) {
    this.begins(me);
    if (this.guard ?? 0.0) > 0 {
        this.guard -= 1000.0 / 60;
        if this.guard <= 0 { me.drop(3); me.unward(); }
    }
    let n = me.act_number;
    if n < 0 {
        if this.praying == true { this.circle(me, false); }
        if !this.feels_like(me, 1000, 20) { return; }
        this.flock = if bishop { me.friends_round(300).filter(|f| [260, 263, 264].contains(f.index) && !f.boosted("fury")) } else { [] };
        if me.act(if this.flock.is_empty() || me.chance(50) { 2 } else { 7 }) { this.circle(me, true); this.answered = false; this.prays = 0.0; }
        return;
    }
    this.prays += 1000.0 / 60;
    if this.answered == true || this.prays < 700 { return; }
    this.answered = true;
    if n == 7 {
        for f in this.flock { if f.alive { f.boost("fury", 10000, #{ attack_speed: "30%", move_speed: "30%", equipment_physical_attack: "30%" }); } }
    } else if me.made(me.number(0)).is_empty() {
        me.summon(me.number(0), me.char_level, 60, 5, 0);
    } else if bishop && me.chance(60) {
        this.make_at_target(me, 30073, 400, #{});
    } else {
        this.guard = 5000.0;
        me.wear(3, 1);
        me.ward(50, 50);
    }
}

fn circle(me, on) {
    this.praying = on;
    for n in 4..=6 { if on { me.wear(n, if n == 4 { -1 } else { 1 }); } else { me.drop(n); } }
}

// Zealots show their fury (`[etc motion]` 4 to 6).
fn show_fury(me) {
    let now = me.boosted("fury");
    if now == (this.furious == true) { return; }
    this.circle(me, now);
    this.furious = now;
}

// The zealots who throw daggers do so with attacks 1 and 2.
fn throw_dagger(me, first, second) {
    this.begins(me);
    let n = me.attack_number;
    if (n == 1 || n == 2) && this.at(me, 2) { me.fling("monster/zealot/particle/dagger.ptl", if n == 1 { first } else { second }, 25, 1, 50); }
}
