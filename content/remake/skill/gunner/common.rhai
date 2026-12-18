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
    if m.lingers("improvepiercing") { me.pierce(m.info_of("improvepiercing", 0)); }
    if m.lingers("improvehitdelay") { me.stun(1.0 + m.info_of("improvehitdelay", 0) / 100.0); }
    if m.lingers("stayonjumpshoot") && m.in_air {
        me.percent(100 + m.info_of("stayonjumpshoot", 1));
    }
    let bkind = m.recall("bullet_kind").to_int();
    let bleft = m.recall("bullet_left");
    if bkind > 0 && bleft > 0 {
        m.remember("bullet_left", bleft - 1);
        this.bkind = bkind;
        if bkind == 1 { me.element("fire"); }
        else if bkind == 2 { me.element("water"); }
        else if bkind == 3 { me.element("light"); }
    }
}

fn bullet_hit(me, foe) {
    let m = me.master;
    if m == () || !foe.alive { return; }
    if this.bkind == 1 && m.level_of("flamebullet") > 0 {
        me.make(22213, (foe.x - me.x) * me.ahead, foe.y - me.y, 20, #{ percent: m.info_of("flamebullet", 1) });
    } else if this.bkind == 2 && m.level_of("freezebullet") > 0 {
        me.afflict(foe, "freeze", [m.info_of("freezebullet", 2) / 10, m.info_of("freezebullet", 1), m.info_of("freezebullet", 4)]);
    }
    if m.lingers("revolvercriticaldamageup") && m.weapon == 0 && me.struck_hard {
        me.wound(foe, max(10, m.info_of("revolvercriticaldamageup", 1) * 4));
    }
    if this.sudden != () && m.level_of("suddendeath") > 0 && foe.rank == 0 && foe.hp <= m.info_of("suddendeath", 0) {
        if me.chance(m.info_of("suddendeath", this.sudden.to_int()) / 10) {
            me.wound(foe, foe.hp + 1);
        }
    }
}

// Heavy Firearm damage multiplier from Eagle Eye (subweaponstuckdown).
fn heavy_rate(me) {
    if me.lingers("subweaponstuckdown") { 1.0 + me.info_of("subweaponstuckdown", 2) / 100.0 } else { 1.0 }
}

// Sub Weapon Crusher: brief close-range melee swing when drawing a heavy firearm.
fn crusher_hit(me) {
    if me.level_of("hitonsubweapon") <= 0 { return; }
    me.strike(4);
    me.percent(me.info_of("hitonsubweapon", 2));
    me.stun(1.0 + me.info_of("hitonsubweapon", 1) / 100.0);
}
