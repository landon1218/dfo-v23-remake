// What several of the Mage's skills need. Most spells go through one state of the Mage's skill code (state 0xa of
// client 006f3e90's starter, see docs/PARITY.md): stage 0 is the casting, stage 1 lets go.

// How long a spell gathers to its full strength: its own time, less Magic Festival's share while that lasts and less
// Memorize's (state 0xa, stage 0).
fn full_charge(me, ms) {
    let ms = ms * 1.0;
    if me.lingers("magicaltempoup") { ms = ms * (1000 - me.info_of("magicaltempoup", 3)) / 1000; }
    if me.level_of("castspeedup") > 0 { ms = ms * (1000 - me.info_of("castspeedup", 1)) / 1000; }
    max(ms, 1.0)
}

// A spell: get ready with throw motion `kind` (0 one hand, 1 both hands, 2 turning, 3 a wink) for the casting time.
// Keeping the key down from the start gathers strength until `full` ms (nothing gathers if 0), and she may keep it down
// for `more` ms beyond that. Then the next motion lets go and she stands for `rest` ms. True in the stage that lets go,
// where `this.charge` says how full it was, from 0 to 1000. Use `gather` in `tick` and `after_cast` in `over`.
// `element` (0 fire, 1 water, 2 dark, 3 light, 4 none) is the skill's own (table 00d6f358): it picks the colour of the
// light that gathers about her (client 004e0e20) and which mastery strengthens it.
fn cast(me, kind, element, full, more, rest) {
    if me.stage == 0 {
        me.play("throw", kind * 2);
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.within(ms);
        me.last(ms);
        me.casting(ms);
        this.kind = kind;
        this.element = element;
        this.full = if full > 0 { this.full_charge(me, full) } else { 0.0 };
        this.more = more;
        this.gathered = 0.0;
        this.gathering = full > 0;
        if this.gathering { this.glow(me, "magiconcharge"); }
        return false;
    }
    this.unglow(me);
    me.play("throw", kind * 2 + 1);
    me.last(rest);
    this.charge = this.charged();
    true
}

fn glow(me, name) {
    this.glows = name + this.element;
    me.wear(this.glows + "1", -1);
    me.wear(this.glows + "2", 1);
}

fn unglow(me) {
    if this.glows == () { return; }
    me.drop(this.glows + "1");
    me.drop(this.glows + "2");
    this.glows = ();
}

fn charged() {
    if this.full == () || this.full <= 0 { return 0.0; }
    min(1000.0, this.gathered * 1000 / this.full)
}

// Count the time the key is kept down while casting.
fn gather(me) {
    this.speak(me);
    if me.stage != 0 || this.gathering != true { return; }
    if !me.holds("skill") {
        this.gathering = false;
        return;
    }
    let was = this.gathered;
    this.gathered += 1000.0 / 60;
    if was < this.full && this.gathered >= this.full {
        this.unglow(me);
        this.glow(me, "magicfullcharge");
        // Mobile Cast: from then on she may walk, at a share of her speed (walking is 143 px a second, 114 in depth).
        if me.level_of("moveoncast") > 0 && !me.in_air {
            let share = me.info_of("moveoncast", 0) / 1000 * me.move_speed;
            me.steer(143 * share, 114 * share);
        }
    }
}

// What she says as she begins and as she lets go. The second is held back until `ms` after the first (006de3f0 and
// 006e3730), so that quick casting does not cut her short.
fn ready_voice(me, tag) { me.sound(tag); }

fn voice(me, tag, ms) {
    this.says = tag;
    this.says_at = ms - this.casted;
    this.speak(me);
}

fn speak(me) {
    if me.stage == 0 {
        this.casted = me.age;
        return;
    }
    if this.says == () || me.age < this.says_at { return; }
    me.sound(this.says);
    this.says = ();
}

// Skills with [auto cooltime apply] 0 begin to cool down when they take effect. Magic Festival shortens that.
fn cool_spell(me, name) {
    me.cool();
    this.festive(me, name);
}

// Magic Festival: what is magical and not among its [static data] cools down sooner.
fn festive(me, name) {
    if !me.lingers("magicaltempoup") || !me.is_magical(name) { return; }
    let buffs = ["magicaltempoup", "elementalchain", "followme", "aurashield", "chaserautocreate", "mpregenrateup",
        "jumppowerup", "magicalattackup", "superarmoroncast"];
    let left = me.cooling(name);
    if buffs.contains(name) || left <= 0 { return; }
    me.cool(name, left * (1000 - me.info_of("magicaltempoup", 1)) / 1000);
}

// ---- Aiming ----
// Put down the mark that the direction keys move, and take it up again.
fn mark(me, ahead, vx, vy, reach) {
    me.make(59900, ahead, 0, 0, #{ vx: vx, vy: vy, reach: reach });
    this.mark_x = me.x + ahead * me.ahead;
    this.mark_y = me.y;
}

// Where it is: this.mark_x and this.mark_y, and from her this.mark_ahead and this.mark_deep.
fn look(me) {
    let marks = me.made(59900);
    if marks.len > 0 {
        this.mark_x = marks[0].x;
        this.mark_y = marks[0].y;
    }
    this.mark_ahead = (this.mark_x - me.x) * me.ahead;
    this.mark_deep = this.mark_y - me.y;
}

fn unmark(me) { for mark in me.made(59900) { mark.fade(0); } }

// When the casting is over she lets go, unless the key is still down and it may gather on.
fn after_cast(me) {
    if me.stage != 0 { return me.done(); }
    if this.gathering == true && this.gathered < this.full + this.more {
        me.pause();
        return;
    }
    me.enter(1);
}

// A number between the plain and the fully gathered columns of the skill's [level info].
fn by_charge(me, plain, full) { lerp(me.info(plain), me.info(full), this.charge, 1000) }

// What a spell named `name` of this element (0 fire, 1 water, 2 dark, 3 light) is worth with that element's mastery,
// in percent (client 006dfa60): only skills of [skill class] 0, the Elementalist's, gain.
fn mastered(me, name, element, percent) {
    let mastery = ["fireelementmastery", "waterelementmastery", "darkelementmastery", "lightelementmastery"][element];
    if me.level_of(mastery) <= 0 || me.class_of(name) != 0 { return percent; }
    (me.info_of(mastery, 1) + 100) * percent / 100
}

// Up (-1), level (0) or down (1) as the keys say.
fn aim(me) { if me.holds("up") { -1 } else if me.holds("down") { 1 } else { 0 } }

// ---- Summoner ----
// Summon skills share a layout of [static data] (client 006e94e0 summons, 006f3e90's frame function checks):
// 0 kind (0 spirit, 1 spirit king, 2 hired), 1 element of a spirit (0 fire, 1 water, 2 dark, 3 light), 2 the monster,
// 3 throw motion, 4 rest after, 5 width of the place spirits come to, or how far ahead a hired one comes, 6 whether it
// follows her into other rooms, 7 lower spirits of its element given up for it, 8 higher spirits given up for it.
// Columns: 0 its level, 1 how many at once, 2 most at a time, 3 how long it stays (0 for good).

// The lower spirits by element, and the higher ones made of them.
fn su_lower(element) { [60007, 60006, 60008, 60009][element.to_int()] }
fn su_higher(element) { [60023, 60020, 60021, 60022][element.to_int()] }

// What she has of these monsters.
fn su_count(me, kinds) {
    let n = 0;
    for kind in kinds { n += me.made(kind).len; }
    n
}

// A summon can be cast while fewer than the most are out and what must be given up is there.
fn su_ready(me) {
    if me.made(me.fixed(2)).len >= me.info(2) { return false; }
    if me.fixed(7) > 0 && me.made(this.su_lower(me.fixed(1))).len < me.fixed(7) { return false; }
    let higher = [60023, 60020, 60021, 60022];
    if me.fixed(8) > 0 && this.su_count(me, higher) < me.fixed(8) { return false; }
    true
}

// Get ready with the skill's own motion; Spirit Bond shortens the casting by its share in percent.
fn su_cast(me) {
    if me.stage == 0 {
        me.play("throw", (me.fixed(3) * 2).to_int());
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        if me.level_of("upgradesummonskill") > 0 { ms = ms * (100 - me.info_of("upgradesummonskill", 0)) / 100; }
        me.within(ms);
        me.last(ms);
        me.casting(ms);
        return false;
    }
    me.play("throw", (me.fixed(3) * 2 + 1).to_int());
    me.last(me.fixed(4));
    true
}

// Call those it summons, giving up what it needs. Spirits come 100 px ahead (there are no spirit stones to come to
// here), hired ones `fixed(5)` ahead. Spirit Bond makes them stay longer.
fn su_summon(me) {
    let index = me.fixed(2);
    let count = min(me.info(1), me.info(2) - me.made(index).len);
    if count < 1 { return []; }
    for spirit in me.made(this.su_lower(me.fixed(1))) {
        if spirit.recall("given up") > 0 || this.su_given >= me.fixed(7) { continue; }
        this.su_give_up(me, spirit);
    }
    this.su_given = 0;
    let higher = [60023, 60020, 60021, 60022];
    for kind in higher {
        for spirit in me.made(kind) {
            if this.su_given >= me.fixed(8) { break; }
            this.su_give_up(me, spirit);
        }
    }
    let life = me.info(3);
    if me.level_of("upgradesummonskill") > 0 { life = life * (100 + me.info_of("upgradesummonskill", 1)) / 100; }
    let ahead = if me.fixed(0) == 2 { me.fixed(5) } else { 100 };
    for i in 0..count.to_int() {
        let y = if count > 1 { (i - (count - 1) / 2.0) * 20 } else { 0 };
        me.summon(index, me.info(0), ahead, y, life);
    }
    if me.fixed(0) != 2 {
        let size = me.fixed(5) / 530.0;
        for n in 1..5 { me.effect("summonspirit" + n, 1, 0, 0, size); }
    }
}

fn su_give_up(me, spirit) {
    if this.su_given == () { this.su_given = 0; }
    spirit.remember("given up", 1);
    spirit.scene("character/mage/effect/animation/summonspirit1", 0, 0, 0);
    spirit.fade(0);
    this.su_given += 1;
}

// ---- Elementalist ----
// A spell of this element (0 fire, 1 water, 2 dark, 3 light) tells Elemental Burn of it.
fn eb_mark(me, element) { me.remember("burns", element + 1); }

// ---- Battle Mage ----
// Chasers: 0 neutral, 1 fire, 2 water, 3 dark, 4 light, 5 Teana's. What they are is in passiveobject/character/mage.
fn chaser_things() { [23002, 23003, 23004, 23005, 23006, 23037] }
fn chaser_skills() { ["chaserdefault", "chaserfire", "chaserwater", "chaserdark", "chaserlight"] }

// All that are with her, the oldest first.
fn chasers(me) {
    let all = [];
    for thing in this.chaser_things() {
        for orb in me.made(thing) { if orb.recall("gone") <= 0 { all.push(orb); } }
    }
    all.sort(|a, b| if a.id < b.id { -1 } else { 1 });
    all
}

// One more of a kind, thanks to a blow at `foe` (or `()`). It is larger, and hits that much harder (a guess), if that
// blow came from behind or after many others: [static data] 4 to 8.
fn gain_chaser(me, kind, foe) {
    let skill = this.chaser_skills()[kind];
    if me.level_of(skill) <= 0 { return; }
    let size = 100;
    if foe != () && foe.left == me.left { size = max(size, me.fixed_of(skill, 4)); }
    if me.combo >= me.fixed_of(skill, 6) {
        size = max(size, me.fixed_of(skill, 8));
    } else if me.combo >= me.fixed_of(skill, 5) {
        size = max(size, me.fixed_of(skill, 7));
    }
    this.make_chaser(me, kind, size);
}

fn make_chaser(me, kind, size) {
    let skill = this.chaser_skills()[kind];
    let with_her = this.chasers(me);
    if me.level_of(skill) <= 0 || with_her.len >= me.fixed_of(skill, 1) { return; }
    let taken = with_her.map(|orb| orb.recall("slot"));
    let slot = 0;
    while taken.contains(slot) || taken.contains(slot.to_float()) { slot += 1; }
    me.remember("last chaser", kind + 1);
    // As Teana all of them are hers.
    let teana = me.lingers("bellatrix");
    let life = if teana { me.fixed_of("bellatrix", 4) } else { me.info_of(skill, 0) };
    let power = if teana { me.info_of("bellatrix", 11) } else { me.info_of(skill, 1) };
    let thing = this.chaser_things()[if teana { 5 } else { kind }];
    if !teana {
        me.effect("chaser/cast1", 1, 0, 0);
        me.effect("chaser/cast2", -1, 0, 0);
    }
    me.sound(["COLORLESS_CHASER", "FIRE_CHASER", "WATER_CHASER", "DARK_CHASER", "LIGHT_CHASER"][kind]);
    me.make(thing, -30, 0, 60, #{ life: life, worth: power * size / 100, size: size, slot: slot });
}

// The ways in which she holds a blow back: her motion stands still in frame `at` while the key is down, up to `most`
// ms. True once she lets go; `this.r` is how full it was, from 0 to 1.
fn charging(me, at, most) {
    if me.frame < at { return false; }
    if this.held == () { this.held = 0.0; }
    if me.holds("skill") && this.held < most {
        this.held += 1000.0 / 60;
        return false;
    }
    this.r = min(1.0, this.held / max(1.0, most));
    true
}

// The bits that fly about when something of this element ("fire", "water", "dark", "light", "none") goes off. Every
// `...explosion` names these four in its [string data].
fn fireworks(me, element) {
    for n in 1..=4 { me.burst("passiveobject/common/particle/" + element + "explosionparticle" + n + ".ptl", 0, 0, 0); }
}

// ---- Chasers ----
// They hover in an arc behind her, the first above her head (where is a guess), until Chaser Launcher sends one off,
// Chaser Press calls them in or their time is over. Motions: 0 staying, 1 going, 2 flying at someone, 3 bursting; those
// of two layers have the second at 4 to 7, with the coming first.
const CHASER_RISE = 55;
const CHASER_ARM = 50;

fn chaser_start(me, layers) {
    this.layers = layers;
    this.phase = "coming";
    me.disarm();
    if layers == 2 { me.effect(4, 1); }
    me.remember("slot", this.slot);
    me.remember("worth", this.worth);
    me.remember("size", this.size);
    this.dx = -30.0;
    this.dz = 60.0;
}

fn chaser_play(me, n, stays) {
    me.play("etc", n);
    if this.layers == 2 {
        me.drop(5);
        if stays { me.wear(n + 5, 1); } else { me.effect(n + 5, 1); }
    }
}

fn chaser_tick(me) {
    let her = me.master;
    if her == () { return me.done(); }
    if this.phase == "flying" { return this.chaser_fly(me); }
    if this.phase == "bursting" || this.phase == "going" { return; }
    if me.recall("launch") > 0 { return this.chaser_launch(me, her); }
    if me.age >= this.life {
        this.phase = "going";
        me.remember("gone", 1);
        return this.chaser_play(me, 1, false);
    }
    let x = 0.0;
    let z = 0.0;
    if me.recall("gather") > 0 {
        // To the hand that is about to press them.
        x = me.recall("gather x");
        z = me.recall("gather z");
        if (this.dx - x).abs() + (this.dz - z).abs() < 12 {
            me.remember("gone", 1);
            return me.done();
        }
    } else if her.recall("teana ring") > 0 {
        // Round and round as she changes.
        let turn = (me.age / her.tuned("btx chaser round time") + this.slot / 7.0) * 2 * PI();
        x = turn.cos() * her.tuned("btx chaser distance");
        z = her.tuned("btx chaser height") + turn.sin() * 12;
    } else {
        let at = (100 + this.slot * 25) * PI() / 180;
        x = at.cos() * global::CHASER_ARM;
        z = global::CHASER_RISE + at.sin() * global::CHASER_ARM + (me.age / 400 + this.slot).sin() * 3;
    }
    this.dx += (x - this.dx) * 0.2;
    this.dz += (z - this.dz) * 0.2;
    me.face(her.left);
    me.shift_to(her.x + this.dx * her.ahead, her.y - 1);
    me.set_height(her.z + this.dz);
}

// Off it goes, at whom she has just struck.
fn chaser_launch(me, her) {
    this.phase = "flying";
    me.remember("gone", 1);
    let whom = me.recall("launch");
    let foes = her.foes(500, 700, 300);
    for foe in foes { if foe.id == whom { this.foe = foe; } }
    if this.foe == () && foes.len > 0 { this.foe = foes[0]; }
    if this.foe != () {
        me.face(this.foe);
        this.foe.scene("character/mage/effect/animation/chaser/target", 0, 0, this.foe.height / 2);
    }
    me.scene("character/mage/effect/animation/chaser/startattack", 0, 0, 0);
    this.chaser_play(me, 2, false);
    this.ends_at = me.age + 650;
    this.chaser_arm(me);
    me.move_at(800, 0, 0);
}

fn chaser_arm(me) {
    me.strike(0);
    me.power(this.worth);
    let her = me.master;
    if this.kin == "fire" {
        me.push(her.info_of("chaserfire", 2));
        me.raise(her.info_of("chaserfire", 3));
    } else if this.kin == "dark" {
        me.push(her.info_of("chaserdark", 2));
        me.raise(her.info_of("chaserdark", 3));
    } else if this.kin == "light" {
        me.push(her.info_of("chaserlight", 2));
        me.raise(her.info_of("chaserlight", 3));
    } else if this.kin == "water" {
        let of = |i| her.info_of("chaserwater", i);
        me.status("slow", [of.call(2) / 10, of.call(3), of.call(4), of.call(5), of.call(6)]);
    }
}

fn chaser_fly(me) {
    if me.age >= this.ends_at { return this.chaser_burst(me); }
    if this.foe == () || this.foe.hp <= 0 { return; }
    let dx = (this.foe.x - me.x) * me.ahead;
    let dy = this.foe.y - me.y;
    let dz = this.foe.z + this.foe.height / 2 - me.z;
    let far = max(1.0, (dx * dx + dy * dy + dz * dz).sqrt());
    if far < 15 { return this.chaser_burst(me); }
    me.move_at(dx / far * 800, dy / far * 800, dz / far * 800);
}

// Whom it touches it strikes; what stands close by gets the burst.
fn chaser_hit(me, foe) {
    if this.phase == "flying" { this.chaser_burst(me); }
    if this.paid == true { return; }
    this.paid = true;
    this.chaser_gift(me.master);
    let kin = if this.kin == "teana" { "default" } else { this.kin };
    let parts = switch kin { "fire" => 5, "dark" => 3, "light" => 2, _ => 4 };
    for n in 1..=parts { me.burst("character/mage/effect/particle/chaser" + kin + n + ".ptl", 0, 0, 0); }
}

fn chaser_burst(me) {
    this.phase = "bursting";
    me.move_at(0, 0, 0);
    if this.layers == 2 { me.drop(5); }
    me.play("etc", 3);
    if this.kin == "teana" { me.size(100 * me.master.tuned("btx chaser size")); }
}

// Its element strengthens her, and friends who stand in the light round her, once it has struck.
fn chaser_gift(her) {
    if her == () || this.kin == "teana" { return; }
    let skill = "chaser" + this.kin;
    let last = switch this.kin { "default" => 3, "water" => 8, _ => 5 };
    let much = switch this.kin { "default" => her.info_of(skill, 2), "water" => her.info_of(skill, 7), _ => her.info_of(skill, 4) };
    let ms = her.info_of(skill, last);
    let of = switch this.kin {
        "default" => #{ move_speed: much },
        "fire" => #{ strength: much },
        "water" => #{ equipment_physical_defense: much },
        "dark" => #{ physical_critical_hit: much / 10 },
        _ => #{ attack_speed: much },
    };
    let round = her.friends_round(her.fixed_of(skill, 2) / 2);
    if !round.some(|f| f.id == her.id) { round.push(her); }
    for friend in round {
        friend.boost(skill, ms, of);
        friend.effect("character/mage/effect/animation/chaseraura" + this.kin, -1, 0, 0);
    }
}

fn chaser_over(me) {
    switch this.phase {
        "coming" => {
            this.phase = "staying";
            this.chaser_play(me, 0, true);
        }
        "flying" => this.chaser_play(me, 2, false),
        "staying" => (),
        _ => me.done(),
    }
}

// ---- Witch ----
// Roll Witch skill outcome: 0 fail, 1 success, 2 great success, factoring in the matching Befriend passive and Lollipop.
fn witch_roll(me, befriend) {
    let fail = me.fixed(0);
    let ok = me.fixed(1);
    let great = me.fixed(2);
    if befriend != "" && me.level_of(befriend) > 0 {
        fail = max(0, fail - me.info_of(befriend, me.fixed(3).to_int()));
        ok += me.info_of(befriend, me.fixed(4).to_int());
        great += me.info_of(befriend, me.fixed(5).to_int());
    }
    let candy = me.recall("lollipop_left");
    if candy > 0 && me.lingers("sweetcandybar") {
        let bonus = me.info_of("sweetcandybar", 2);
        fail = max(0, fail - bonus);
        ok += bonus * 0.5;
        great += bonus * 0.5;
        me.remember("lollipop_left", candy - 1);
    }
    let total = max(1.0, fail + ok + great);
    let r = me.random(0, total);
    if r < great { 2 } else if r < great + ok { 1 } else { 0 }
}

// ---- Witch ----
// How a brew or a machine turned out, over her head: 0 a failure, 1 a success, 2 a great one. The pictures have sounds.
fn outcome(me, roll) {
    let name = ["fail", "success", "great"][roll];
    if roll == 0 { return me.effect("familiar/flashfail", 1, 0, -110); }
    me.effect("familiar/flash" + name + "1", 1, 0, -110);
    me.effect("familiar/flash" + name + "2", 1, 0, -110);
}

// Two layers of the picture `file` with the outcome's name in it, one of them light.
fn turned_out(me, folder, roll, x, y) {
    let name = ["fail", "success", "great"][roll];
    me.effect(folder + "/" + name + "_n", 1, x, y);
    me.effect(folder + "/" + name + "_d", 1, x, y);
}

// How often a second she hits the skill or attack key, from what she did in the last second.
fn mash(me) {
    if this.taps == () { this.taps = []; }
    if me.pressed("skill") || me.pressed("attack") { this.taps.push(me.age); }
    while this.taps.len > 0 && this.taps[0] < me.age - 1000 { this.taps.remove(0); }
    this.taps.len
}

// A thing's own four bursts, "passiveobject/character/mage/particle/NAME1.ptl" and so on.
fn own_fireworks(me, name) {
    for n in 1..=4 { me.burst("passiveobject/character/mage/particle/" + name + n + ".ptl", 0, 0, 0); }
}

// Snow Dust (1) and Death Dust (2) on her broom: her blows have motions of their own (remake/form/powder.etc) and the
// powder flies with them. The one laid on last is the one that counts.
fn powder_tick(me, kind, folder) {
    if this.kind != kind {
        this.kind = kind;
        me.remember("powder", kind);
    }
    if me.recall("powder") != kind { return me.stop_lingering(); }
    let broom = me.weapon == 4;
    if broom != this.on {
        if broom { me.take_form("powder"); } else if this.on == true { me.leave_form("powder"); }
        this.on = broom;
    }
    let n = if !broom { 0 } else if me.doing("attack") { min(me.attack_number, 2) + 1 }
        else if me.doing("jump attack") { 4 } else if me.doing("dash attack") { 6 }
        else if me.using("upperswing") { 7 } else if me.using("thrust") { 8 }
        else if me.using("equipbroom") { me.recall("broom blow").to_int() } else { 0 };
    let anew = n != this.blow || me.frame < this.frame;
    this.blow = n;
    this.frame = me.frame;
    if n == 0 || !anew { return; }
    let name = ["attack1-", "attack2-", "attack3-", "jumpattack1-", "jumpattack2-", "dashattack", "upperswing", "thrust"][n - 1];
    for i in 1..=3 { me.effect(folder + "/" + name + i, 1); }
}

// Columns 1 to 8 are what each kind of blow does on top, column 9 how much longer (in percent) the struck ones reel.
fn powder_hit(me, foe, folder) {
    let n = if this.blow == () { 0 } else { this.blow };
    if n == 0 { return false; }
    me.wound(foe, me.info(n) * me.fixed(0) / 100);
    if n == 6 { for i in 1..=2 { me.effect(folder + "/dashattackhit" + i, 1); } }
    true
}

fn powder_end(me) { if this.on == true && me.recall("powder") == this.kind { me.leave_form("powder"); } }

// ---- Summoner ----
// Everyone she has called, spirits and hired ones.
fn called(me) {
    let all = [];
    for kind in [900, 901, 902, 903, 904, 905, 60005, 60006, 60007, 60008, 60009, 60020, 60021, 60022, 60023, 60024, 60030, 60031] {
        for one in me.made(kind) { if one.alive && one.recall("given up") <= 0 { all.push(one); } }
    }
    all
}

// Pictures of circles on the ground come as their left half; this shows both.
fn both_halves(me, file) {
    me.scene(file, 0, -1, 0);
    me.turn();
    me.scene(file, 0, -1, 0);
    me.turn();
}

// The machines work faster the more often she hits the key: from `slow` to `fast` at `most` times a second.
fn by_mash(slow, fast, taps, most) { slow + (fast - slow) * min(1.0, taps * 1.0 / most) }
