// What several of the Gunner's skills need. The female Gunner runs the same code (the original has one class,
// CNGunner, whose byte 0x6da says which of the two it is), so her skills fall back on these programs and ask
// `this.female(me)` where she differs. Her motions have the same numbers as his but are her own pictures.

fn female(me) { me.job == "at gunner" }

// His voice or hers.
fn voice(me, his, hers) { me.sound(if this.female(me) { hers } else { his }); }

// His picture or hers.
fn own(me, his, hers) { if this.female(me) { hers } else { his } }

// How far ahead of the fighter someone or something stands, as `make` and `shift` count it, and how far in depth.
fn ahead_of(me, thing) { (thing.x - me.x) * me.ahead }
fn aside_of(me, thing) { thing.y - me.y }

// The time the gun needs to come up and go back, from the gun's own speeds: the original divides by them
// (code 006bb5c0 for reloading, 006bb680 for drawing).
fn reload_ms(me, ms) { ms / max(0.01, me.gun("reload") * me.attack_speed) }
fn draw_ms(me, ms) { ms / max(0.01, me.gun("draw") * me.attack_speed) }

// A single shot with the other hand, as Headshot, Rising Shot and the like fire it (the shooting state 8 of code
// 006c3fb0, which these skills enter at its third part): draw from frame 2 of the second draw, shoot level or low
// as an ordinary shot would choose, wait `wait` ms divided by the reload speed, and reload.
// `shot` is what the bullet gets, as `shoot` takes it; `haste` speeds up drawing and shooting.
fn one_shot(me, shot, wait, haste) {
    this.shot = shot;
    this.wait = wait;
    this.haste = haste;
    me.play("attack", 1);
    me.pace("fixed");
    me.haste(me.gun("draw") * me.attack_speed * haste);
    me.set_frame(2);
    me.stop();
    this.step = 0;
}

// What `tick` does meanwhile; true once the bullet is away, once.
fn one_shot_tick(me) {
    // Draws hold their last frame, as the ordinary shots do (code 006cfc30).
    if this.step == 0 && me.frame + 1 >= me.frames {
        this.step = 1;
        this.low = me.holds("down") && !me.holds("forward");
        me.play("etc", if this.low { 3 } else { 2 });
        me.pace("fixed");
        this.fire_at = me.age + me.gun("reaction") / (me.attack_speed * this.haste);
        return false;
    }
    if this.step == 1 && me.age >= this.fire_at {
        this.step = 2;
        me.set_frame(1);
        this.shot.last = true;
        me.shoot("auto", this.shot);
        this.reload_at = me.age + me.gun("delay") / me.attack_speed + this.reload_ms(me, this.wait);
        return true;
    }
    if this.step == 2 && me.age >= this.reload_at {
        this.step = 3;
        me.play("etc", 4);
        me.pace("fixed");
        me.haste(me.gun("reload") * me.attack_speed);
    }
    false
}

// What `over` does for it: the reload ends the skill.
fn one_shot_over(me) { if this.step == 3 { me.done(); } }

// Bullets of the gun: every gun's bullet object (`passiveobject/character/gunner/*bullet*.obj`) calls these. What
// the Gunner's bullet skills (Blazing, Freezing and Silver Bullet, Pierce and Immobility Booster, Death by Revolver)
// and passives (Sudden Death) do to shots is decided here, from what lingers on whoever fired it. Skills that fire
// bullets themselves give the bullet what `shoot` was given: `sudden` names the column of Sudden Death that applies.
fn bullet(me) {
    let m = me.master;
    if m == () { return; }
    if m.weapon == 1 { m.burst("character/gunner/effect/particle/automaticshell.ptl", 35, 0, 95); }
    if m.boosted("improvepiercing") { me.pierce(m.recall("bullet_pierce")); }
    if m.boosted("improvehitdelay") { me.stun(1.0 + m.recall("bullet_stun") / 100.0); }
    if m.lingers("stayonjumpshoot") && m.in_air {
        me.percent(100 + m.info_of("stayonjumpshoot", 1));
    }
    let bkind = m.recall("bullet_kind").to_int();
    let bleft = m.recall("bullet_left");
    if bkind > 0 && bleft > 0 {
        m.remember("bullet_left", bleft - 1);
        this.bkind = bkind;
        if bkind == 2 { me.sound("R_FREEZE_SHOT"); } else if bkind == 3 { me.sound("R_SILVER_SHOT"); }
        // What the skill's columns say, noted by `load`.
        if bkind == 1 {
            me.element("fire");
        } else if bkind == 2 {
            me.element("water");
            me.more(m.recall("bullet_3"));
            me.against(["human", "beast"], 100 + m.recall("bullet_5"));
        } else {
            me.element("light");
            me.pour("character/gunner/effect/particle/silverbulletparticle", 0, 0, 0);
            me.more(m.recall("bullet_1"));
            me.unholy(100 + m.recall("bullet_2"));
        }
    }
}

// Load special bullets of this kind (1 blazing, 2 freezing, 3 silver): as many as the skill's first column says, and
// more with Cartridge Expansion. What its other columns say goes along for whoever shoots them.
fn load(me, kind) {
    let count = me.info(0);
    if me.level_of("increasebulletbuffcount") > 0 { count += me.info_of("increasebulletbuffcount", 0); }
    for one in this.comrades(me) {
        one.remember("bullet_kind", kind);
        one.remember("bullet_left", count);
        for n in 1..=5 { one.remember("bullet_" + n, me.info(n)); }
        if one.id != me.id { one.sound("BUFF_TAKE"); }
    }
}

// Who gets special bullets: the Gunner, and with Cartridge Supply the friends who are Gunners too.
fn comrades(me) {
    let all = [me];
    if me.level_of("chargingsupply") > 0 {
        for friend in me.friends_round(2000) {
            if friend.id != me.id && friend.job.contains("gunner") { all.push(friend); }
        }
    }
    all
}

fn bullet_hit(me, foe) {
    let m = me.master;
    if m == () || !foe.alive { return; }
    if this.bkind == 1 {
        me.make(22213, (foe.x - me.x) * me.ahead, foe.y - me.y, 20, #{
            percent: m.recall("bullet_1"), plants: 100 + m.recall("bullet_2"),
        });
    } else if this.bkind == 2 {
        me.afflict(foe, "freeze", [m.recall("bullet_2") / 10, m.recall("bullet_1"), m.recall("bullet_4")]);
    }
    if m.lingers("revolvercriticaldamageup") && m.weapon == 0 && me.struck_hard {
        me.wound(foe, max(10, m.info_of("revolvercriticaldamageup", 1) * 4));
    }
    if this.sudden != () { this.sudden_death(me, m, foe, this.sudden.to_int()); }
}

// Sudden Death ends whoever is weak enough; `column` is the one of the shot.
fn sudden_death(me, m, foe, column) {
    if m.level_of("suddendeath") <= 0 || !foe.alive || foe.rank != 0 || foe.hp > m.info_of("suddendeath", 0) { return; }
    if !me.chance(m.info_of("suddendeath", column) / 10) { return; }
    me.wound(foe, foe.hp + 1);
    me.sound("SUDDEN_DEATH");
    me.scene("character/gunner/effect/animation/hiteffect/suddendeath", (foe.x - me.x) * me.ahead, foe.y - me.y, 60);
}

// Heavy guns are so long that someone can stand beside the barrel, out of reach of what comes out of it. What is shot also
// strikes the first one there (all of them if `all`); `near` is how long the barrel is. Whether the original's shots begin
// further back instead is not known.
fn beside_barrel(me, near, all) {
    let there = me.foes(near, 0, 16);
    if there.is_empty() { return (); }
    if all { for foe in there { me.hit_once(foe); } return there[0]; }
    // The farthest from the muzzle is the nearest to the Gunner.
    let foe = there[there.len - 1];
    me.hit_once(foe);
    foe
}

// The gun in hand, as files name it.
fn gun_name(me) { ["revolver", "automatic", "musket", "handcannon", "bowgun"][max(0, min(4, me.weapon))] }

// From here on he strikes as a bullet of that gun does, without one flying.
fn as_bullet(me, percent) {
    me.strike("passiveobject/character/gunner/attackinfo/bullet" + this.gun_name(me) + ".atk");
    me.percent(percent);
}

// A shot that strikes everyone in a box at once, as the original's `effect/animation/bullet/*.ani` have one for some
// skills. Those struck are given back.
fn spray(me, percent, behind, ahead, depth, low, high) {
    this.as_bullet(me, percent);
    let struck = [];
    for foe in me.foes(behind, ahead, depth) {
        if foe.z > high || foe.z + foe.height < low { continue; }
        me.hit(foe);
        struck.push(foe);
    }
    me.disarm();
    struck
}

// The four of Black Rose. `[etc motion]`: 0 they come, with 5 and 6, 1 they stand, 2 they shoot, 3 they run, 4 they go, with
// 7 and 8, and 9 and 10 count the last six seconds. `how`: `thing` they shoot along `file`, `flashes` of the gun, `at` which
// frame, the `sound` of the shot and their own `voice`. Which of the voices belongs to which of them is a guess.
fn rose_start(me, how) {
    this.how = how;
    if me.stage == 0 {
        me.play("etc", 0);
        me.effect(5, 1);
        me.effect(6, -1);
        if this.n == 0 { me.sound("BL_IN"); }
        this.next = 0.0;
        this.runs = false;
        this.shots = 0;
    } else if me.stage == 1 {
        me.play("etc", 1);
        me.last(this.life);
    } else {
        for n in 9..=10 { me.drop(n); }
        me.play("etc", 4);
        me.effect(7, 1);
        me.effect(8, -1);
        me.sound("BL_" + how.voice + "_OUT");
    }
}

fn rose_tick(me) {
    let m = me.master;
    if m == () || !m.alive { return me.done(); }
    if me.stage != 1 { return; }
    if this.counts != true && this.life - me.age < 6000 {
        this.counts = true;
        me.wear(9, 1);
        me.wear(10, -1);
        if this.n == 0 { me.sound("BL_COUNT"); }
    }
    let together = m.recall("rose_fire") > 0;
    let pace = if together { this.faster } else { 1.0 };
    if this.shots > 0 { return this.rose_shoots(me, pace); }
    // They stand behind him, each at a place of her own.
    let far = [m.x - m.ahead * (30 + 32 * this.n) - me.x, m.y + [-14, 14, -26, 26][this.n] - me.y];
    if !this.runs && abs(m.x - me.x) + abs(far[1]) > this.far + 32 * this.n { this.runs = true; me.play("etc", 3); }
    if this.runs {
        let left = max(1.0, (far[0] * far[0] + far[1] * far[1]).sqrt());
        if left < this.near * 0.5 {
            this.runs = false;
            me.move_at(0, 0, 0);
            me.play("etc", 1);
        } else {
            me.face(far[0] < 0);
            let speed = max(220.0, min(420.0, left * 2));
            return me.move_at(abs(far[0]) / left * speed, far[1] / left * speed, 0);
        }
    }
    me.face(m.left);
    if me.age < this.next || !(together || !me.foes(0, 450, 60).is_empty()) { return; }
    this.shots = this.count;
    this.fired = false;
    this.began = me.age;
    me.play("etc", 2);
    if together { me.effect("passiveobject/character/gunner/animation/blackroseeffectconcentric1", 1); }
    if me.chance(30) { me.sound("BL_" + this.how.voice + if me.chance(50) { "_ATK" } else { "_ATK2" }); }
}

fn rose_shoots(me, pace) {
    // How far she is with this shot, faster when they all fire.
    let at = (me.age - this.began) * pace;
    for n in 0..me.frames { if at >= me.ms_until(n) && me.frame < n { me.set_frame(n); } }
    if !this.fired && at >= this.how.at {
        this.fired = true;
        for flash in this.how.flashes { me.effect("passiveobject/character/gunner/animation/" + flash, 1); }
        me.sound(this.how.sound);
        me.fling("passiveobject/character/gunner/particle/" + this.how.file + ".ptl", this.how.thing, 40, 0, 68, #{
            power: this.hits, stun: this.stun, wide: this.wide,
        });
    }
    if at < me.ms_until(me.frames) { return; }
    this.shots -= 1;
    this.fired = false;
    this.began = me.age;
    if this.shots > 0 { return me.play("etc", 2); }
    this.next = me.age + this.gap / pace;
    me.play("etc", 1);
}

fn rose_over(me) {
    if me.stage == 0 { me.enter(1); } else if me.stage == 2 { me.done(); } else if me.age >= this.life { me.enter(2); }
}

// How much longer the machine of G-1, G-2 or G-3 would have stayed, which is put away for another.
fn machine_left(me) {
    let left = 0.0;
    for id in [22247, 22250, 22252] {
        for old in me.made(id) {
            left = max(left, old.recall("left"));
            old.fade(0);
        }
    }
    left
}

// The three grenades. The first use of the skill puts them on the belt, each further one throws one: far with the up key,
// at his feet with the down key, and in the air as well. `note` counts them, `thing` is what flies, `reload` the picture.
fn grenade(me, note, thing, voices, reload, given) {
    let left = me.recall(note);
    this.loading = me.stage == 1 || left <= 0;
    if this.loading {
        if me.in_air { return me.done(); }
        if !this.spell(me, 150) {
            me.effect(reload + this.own(me, "", "at"), 1);
            return this.voice(me, voices[0], voices[1]);
        }
        me.sound("GRENADE_LOAD");
        me.remember(note, me.fixed(0));
        // They can be thrown at once. Its own time begins with the last one.
        me.cool(0);
        return;
    }
    me.remember(note, left - 1);
    me.play("throw", 1);
    this.voice(me, "GN_GRENADE", "FG_GRENADE");
    let how = if me.in_air { if me.way_x != 0 { "jump" } else { "drop" } }
        else if me.holds("up") { "up" } else if me.holds("down") { "down" } else { "center" };
    given.wait = me.fixed(3);
    given.wide = me.info(1) / 3.0;
    me.fling("character/gunner/particle/grenade" + how + ".ptl", thing, 30, 0, 75, given);
    if me.in_air { me.leap(me.fixed(8)); }
    if left <= 1 { me.cool(); } else { me.cool(if me.in_air { me.fixed(7) } else { me.fixed(5) }); }
    me.last(me.fixed(2));
}

fn grenade_over(me) { if this.loading && me.stage == 0 { me.enter(1); } else { me.done(); } }

// What they do once thrown: they go off after a while, or at whom they touch. On the ground they roll until then.
// `[etc motion]`: 0 rolls, 1 and 2 are the burst in the air, 3 and 4 the one on the ground.
fn grenade_lands(me) { if this.burst != true { me.play("etc", 0); } }

fn grenade_bursts(me) {
    if this.burst == true { return false; }
    this.burst = true;
    let low = me.z < 30;
    me.move_at(0, 0, 0);
    me.gravity(0);
    if low { me.set_height(0); }
    me.play("etc", if low { 4 } else { 2 });
    me.effect(if low { 3 } else { 1 }, -1);
    me.strike(0);
    me.power(this.power);
    me.size(this.wide);
    true
}

// Heavy Firearm damage multiplier from Eagle Eye (subweaponstuckdown).
fn heavy_rate(me) {
    if me.lingers("subweaponstuckdown") { 1.0 + me.info_of("subweaponstuckdown", 2) / 100.0 } else { 1.0 }
}

// A heavy gun is a picture of its own that goes with the body's motions 17 to 24: one part before the body and one
// behind it. `gun` is the folder and `how` the motion, such as "frontrapid1"; those that go on are put away by `undress`.
fn heavy_gun(me, gun, how, goes_on) {
    let file = "subweapon/" + gun + "/" + this.own(me, "", "at") + how;
    if goes_on {
        this.dress(me, file + "b", -1, 0, 0);
        this.dress(me, file + "a", 1, 0, 0);
    } else {
        me.effect(file + "b", -1);
        me.effect(file + "a", 1);
    }
}

// Take it out in so many ms.
fn draw_gun(me, gun, motion, how, ms) {
    me.play("etc", motion);
    me.within(ms);
    me.last(ms);
    me.stop();
    me.sound("SUBWEAPON_DRAW");
    this.heavy_gun(me, gun, how, false);
    this.crusher_hit(me);
}

// Where its barrel ends: how far ahead and how high. Measured on the pictures, as the original's numbers were code.
fn barrel(me, gun) { this.barrel_of(this.female(me), gun) }

fn barrel_of(hers, gun) {
    switch gun {
        "gatling" => if hers { [154, 45] } else { [176, 58] },
        "gatling up" => if hers { [130, 139] } else { [153, 158] },
        "flamethrower" => if hers { [130, 64] } else { [142, 78] },
        "laser" => if hers { [137, 65] } else { [165, 79] },
        "stinger" => if hers { [108, 134] } else { [110, 148] },
        _ => if hers { [118, 52] } else { [155, 65] },
    }
}

// A picture made for his gun, moved to where hers is.
fn flare(me, file, layer, gun) {
    let off = this.off_his(me, gun);
    me.effect(file, layer, off[0], off[1]);
}

fn off_his(me, gun) {
    let his = this.barrel_of(false, gun);
    let own = this.barrel(me, gun);
    [own[0] - his[0], his[1] - own[1]]
}

// A shot turns a little towards the nearest one ahead: how much of its speed goes aside, for at most so many degrees.
fn aside(me, degrees) {
    let most = (degrees * PI() / 180).tan();
    for foe in me.foes(0, 700, 160) {
        let slope = this.aside_of(me, foe) / max(1.0, this.ahead_of(me, foe));
        if abs(slope) <= most { return slope; }
    }
    0.0
}

// Sub Weapon Crusher: brief close-range melee swing when drawing a heavy firearm.
fn crusher_hit(me) {
    if me.level_of("hitonsubweapon") <= 0 { return; }
    me.effect(this.own(me, "hitonsubweapon", "hitonsubweaponat"), 1);
    me.strike(4);
    me.percent(me.info_of("hitonsubweapon", 2));
    me.stun(1.0 + me.info_of("hitonsubweapon", 1) / 100.0);
}
