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
// Spawn a Chaser orb orbiting behind her: 0 neutral (23002), 1 fire (23003), 2 water (23004), 3 dark (23005), 4 light (23006).
fn spawn_chaser(me, kind) {
    let ids = [23002, 23003, 23004, 23005, 23006];
    let names = ["chaserdefault", "chaserfire", "chaserwater", "chaserdark", "chaserlight"];
    let k = kind.to_int();
    if k < 0 || k > 4 { return; }
    let sk = names[k];
    if me.level_of(sk) <= 0 { return; }
    let total = 0;
    for id in ids { total += me.made(id).len; }
    let max_n = max(1, me.fixed_of(sk, 1));
    if total >= max_n { return; }
    let life = me.info_of(sk, 0);
    let dmg = me.info_of(sk, 1);
    me.make(ids[k], -24 - total * 12, 0, 72 + (total % 3) * 14, #{
        kind: k,
        life: life,
        power: dmg,
        slot: total,
    });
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
