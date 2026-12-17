// What several of the Slayer's skills need.

// How large a cut looks: great swords reach furthest, short swords least.
fn cut_size(me) {
    switch me.weapon { 3 => 1.0, 0 => 0.8, _ => 0.9 }
}

// Percent of blood skills while Frenzy lasts; `column` is where Frenzy says how much more.
fn frenzied(me, column) {
    if me.lingers("frenzy") { 100.0 + me.info_of("frenzy", column) } else { 100.0 }
}

// Bleeding from four columns of the skill: chance in 0.1%, level, time, damage. Blood Memory makes it stronger.
fn bleeding(me, first) {
    [me.info(first) / 10, me.info(first + 1) + me.info_of("bleedingmastery", 0), me.info(first + 2), me.info(first + 3)]
}

// The three sword waves: draw the sword while casting, let go in frame `n`, then stand for a moment.
fn draw_wave(me, picture, rest) {
    me.play("etc", 9);
    me.stop();
    let ms = me.casting_ms / me.cast_speed;
    me.casting(ms);
    me.pause();
    this.wait = max(0.0, ms - 150);
    this.picture = picture;
    me.last(ms + rest);
}

fn wave_drawn(me) {
    if this.wait == () || me.age < this.wait { return; }
    this.wait = ();
    me.set_frame(1);
    me.resume();
    me.effect(this.picture, 1);
}

// The ghosts of the Soul Bender: they appear, stay a while over their circle, and go.
fn ghost_start(me) {
    me.sound(this.sound);
    switch me.stage {
        0 => {
            me.play("etc", 2);
            me.effect(3, 1);
            me.wear(0, 1);
            me.wear(1, 2);
        }
        1 => {
            me.play("etc", 4);
            me.last(this.ms - 1040);
        }
        _ => {
            me.play("etc", 5);
            me.drop(0);
            me.drop(1);
        }
    }
    this.sound = "";
}

fn ghost_over(me) { if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); } }

// What a weapon mastery gives while its weapon is in hand. The columns hold 0.1%.
fn weapon_mastery(me, weapon, magical) {
    if me.weapon != weapon { return; }
    me.gift(#{
        equipment_physical_attack: this.share(me.info(0) / 10),
        equipment_magical_attack: this.share(me.info(magical) / 10),
        hit_rate: me.info(1),
    });
}

// Weapon Wielder's Zenith lets a mastery do more from some level on, which number `n` of its data says.
fn master_of(me, weapon, mastery, n) {
    me.weapon == weapon && me.level_of("weaponmasteryup") > 0 && me.level_of(mastery) > 0 && me.level_of(mastery) >= me.fixed_of(mastery, n)
}
