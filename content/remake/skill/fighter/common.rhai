// What several of the Fighter's skills need.

// Strength of a grab with what other skills add: Intense Takedown for shockwaves, Unstoppable Grab for all of it, and
// Back Breaker from behind.
fn grab_power(me, power, splash, behind) {
    let more = 100.0;
    if splash { more += me.info_of("suplexsubpowerup", 1); }
    if me.lingers("definitegrab") { more += me.info_of("definitegrab", 1); }
    if behind { more += me.info_of("backsuplex", if splash { 1 } else { 0 }); }
    power * more / 100
}

// How wide a grab's shockwave is, in percent.
fn grab_size(me, percent) {
    if me.level_of("suplexsubpowerup") > 0 { percent * me.info_of("suplexsubpowerup", 0) / 100 } else { percent }
}

// Reach out for someone for so long. Those who know Sliding Grab slide on while they do it out of a run.
fn reach_out(me, motion, time) {
    me.play("etc", motion);
    me.strike(3);
    me.sound("FT_HOLD");
    let time = time;
    if me.came_from("run") && me.level_of("slidegrab") > 0 {
        time += me.fixed_of("slidegrab", 0);
        me.move_at(me.info_of("slidegrab", 0), me.info_of("slidegrab", 1) * me.way_y, 0);
        me.outline([255, 120, 0]);
        this.slides = true;
    }
    if me.level_of("grabmastery") > 0 {
        me.boost("grab mastery", time, #{ hit_rate: me.info_of("grabmastery", 0), evasion: me.info_of("grabmastery", 1) });
    }
    if me.lingers("definitegrab") {
        me.armor("super");
        me.stuck(me.fixed_of("definitegrab", 0));
        me.outline([255, 0, 0]);
    }
    me.last(time);
}

// Dust behind someone who slides.
fn slide_on(me) {
    if this.slides == true && me.every(250) { me.burst("common/commoneffect/particle/dustmove.ptl", -20, 0, 0); }
}

// Got someone: nothing can touch her until she has let go. False if it is one nobody can lift.
fn seize(me, foe) {
    if this.foe != () || !me.hold(foe, 60, 0, this.up_to_arms(foe)) { return false; }
    this.foe = foe;
    this.behind = foe.left == me.left;
    this.slides = false;
    me.stop();
    me.no_outline();
    me.unboost("grab mastery");
    me.invincible(60000);
    true
}

// What `leave` does for grabs: she stays out of reach for a moment.
fn let_be(me, time) {
    me.invincible(if this.foe == () { 0 } else { time });
    me.unboost("grab mastery");
    me.no_outline();
}

// The small have to be lifted to be held where the tall are.
fn up_to_arms(foe) { max(0.0, 65 - foe.height) }

// How much lower someone's head is than hers.
fn shorter(me, foe) { max(0.0, (me.height - foe.height) * 0.7) }

// Keep them there, reeling or lying, leaning by so many degrees.
fn carry(me, x, z, how, lean) {
    me.hold(this.foe, x, 0, z);
    me.pose(this.foe, how, lean);
}

fn carry_away(me, x, z, how, lean) {
    me.hold(this.foe, x, 0, z);
    me.pose(this.foe, how, lean, true);
}

// A blow against the one she holds.
fn slam(me, n, percent, plus) {
    me.strike(n);
    if percent > 0 {
        me.percent(percent);
        me.plus(plus);
    } else {
        me.power(plus);
    }
}

// Those who cannot be lifted are pushed instead by Grab Cannon. `column` says how large its blast is.
fn can_shove(me, foe) { !foe.holdable && foe.alive && me.level_of("grabcannon") > 0 }

fn shove(me) {
    me.no_outline();
    me.play("throw", 4);
    me.within(me.fixed_of("grabcannon", 1));
    me.last(me.fixed_of("grabcannon", 1) + me.fixed_of("grabcannon", 2));
    this.shoves = true;
}

fn shoved(me, percent, plus, splash, column) {
    if !me.after(me.fixed_of("grabcannon", 1)) { return; }
    me.play("throw", 5);
    me.within(me.fixed_of("grabcannon", 2));
    me.strike(15);
    if percent > 0 {
        me.percent(this.grab_power(me, percent, false, false));
        me.plus(this.grab_power(me, plus, false, false));
    } else {
        me.power(this.grab_power(me, plus, false, false));
    }
    me.hit(this.target);
    me.disarm();
    me.make(21012, 78, 1, 54, #{
        power: this.grab_power(me, splash, true, false), spare: this.target,
        size: this.grab_size(me, me.info_of("grabcannon", column)),
    });
}

// Spells: get ready with motion 2 * kind, then let go with the next one and stand for `rest` ms.
fn cast_as(me, kind, rest) {
    if me.stage == 0 {
        me.play("throw", kind * 2);
        me.stop();
        let time = me.casting_ms / me.cast_speed;
        me.within(time);
        me.last(time);
        me.casting(time);
        return false;
    }
    me.play("throw", kind * 2 + 1);
    me.last(rest);
    true
}

// Slide forward when the key says so, stand when it says back, else the neutral way.
fn lunge(me, speed, brake, ahead, ahead_brake) {
    if me.holds("forward") { me.slide(ahead, ahead_brake); }
    else if me.holds("back") { me.stop(); }
    else { me.slide(speed, brake); }
}

// What the shockwaves of grabs show, by kind: Suplex, Spiral, Air Steiner and Fling. Size is in percent.
fn splash(me, kind) {
    if me.level_of("suplexsubpowerup") > 0 { for i in 1..=2 { me.effect("passiveobject/character/fighter/animation/suplexsubpowerup" + i, if i == 1 { 3 } else { -1 }); } }
    let size = if this.size == () { 100.0 } else { this.size };
    switch kind {
        0 => me.effect("character/fighter/effect/animation/suplexdust", 1, 0, 0, size / 100),
        1 => {
            me.effect("character/fighter/effect/animation/jumpsuplex/crashunder", -1, 0, 0, size / 120);
            me.effect("character/fighter/effect/animation/jumpsuplex/crashover", 1, 0, 0, size / 120);
        }
        2 => {
            me.effect("legsuplexsubeffect1", -1, 0, 0, size / 250);
            me.effect("legsuplexsubeffect2", 1, 0, 0, size / 250);
        }
        _ => me.effect("throwenemysub1", 1, 0, 0, size / 200),
    }
}

// How much more poison hurts with Deadly Blood: 1 without it.
fn poison_bonus(me) { 1 + me.info_of("poisonmastery", 5) / 100.0 }

// Doppelgangers in a ring about her, the first ahead; the ring is flattened in depth as the original does.
fn images(me, kind, count, ms, far) {
    for i in 0..count.to_int() {
        let angle = 2 * PI() * i / count;
        me.summon(kind, me.char_level, angle.cos() * far, angle.sin() * far * 29 / 100, ms + 200);
    }
    me.sound("KENSIN_APPEAR");
}

// Each tick of the lingering that follows: they stand still once made, strike what touches them and vanish when time
// is up; bursting ones burst of Light at their first touch.
fn tend_images(me, kind, ms, bursts) {
    for image in me.made(kind) {
        if image.recall("shown") == 0 && image.frame >= image.frames - 1 {
            image.remember("shown", 1);
            image.play("etc", 1);
            image.strike("monster/fighter/attackinfo/illusionattack.atk");
            image.effect("monster/fighter/animation/" + if bursts { "illusionbombeffect" } else { "illusioneffect" }, 1);
        }
        let touched = bursts && image.struck > 0;
        if touched || me.age >= ms - 50 {
            let name = if bursts { "illusionbombdestroy" } else { "illusiondestroy" };
            image.scene("monster/fighter/animation/" + name, 0, 0, 0);
            if touched {
                me.make(46004, image.x - me.x, image.y - me.y, 50, #{ power: me.info(0), size: me.fixed(0) });
                me.sound("ENERGY_EXPLOTION");
            }
            image.fade(0);
        }
    }
}
