// Nightshade (1052), whom the gates of Aphelia hold. The numbers are her `[int data]`: a plant of Pandemonium every 15
// seconds and no more than 20, ten seeds each at 80, 60, 40 and 20 percent of her health, and nobody within 700 of her
// recovers mana. That the sun comes with the first seeds is a guess, as is when each part of a motion takes effect.
fn home() { "monster/cosmofiend/animation_overgrowth/" }

fn buff_start(me) {
    this.now = -1;
    this.sown = 0;
    this.sun = false;
    this.dry = [];
    me.speak(0);
}

fn buff_tick(me) {
    let home = home();
    if me.every(250) { this.aura(me, home); }
    // Seeds and the sun come when she is hurt, not at random.
    let share = me.hp / me.hp_max * 100;
    let due = 0;
    for part in [80, 60, 40, 20] { if share <= part { due += 1; } }
    if this.sown > 0 && !this.sun {
        if me.attack(3) { this.sun = true; }
    } else if due > this.sown && me.attack(2) {
        this.sown = due;
    }
    let n = me.attack_number;
    if n != this.now {
        this.now = n;
        this.done = 0;
        if n == 1 { me.speak(2); me.effect(home + "ef_castingsummonmonsterflower", 1); me.rest(1, 15000); }
        if n == 2 { me.speak(4); }
        if n == 3 {
            me.speak(5);
            me.effect(home + "ef_overgrowthsuncastingbottom", -1);
            me.effect(home + "ef_overgrowthsuncastingover", 1);
        }
        if n == 4 { me.speak(3); }
        if n == 5 { me.speak(6); }
    }
    let f = me.frame;
    if n < 1 || this.done == 1 { return; }
    let foe = me.target;
    let x = if foe == () { 100 } else { (foe.x - me.x) * me.ahead };
    let y = if foe == () { 0 } else { foe.y - me.y };
    if n == 1 && f == 1 {
        this.done = 1;
        me.make(30520, 100, 10, 0);
    } else if n == 2 && f == 5 {
        this.done = 1;
        me.shake(5, 400);
        for i in 0..10 { me.make(30521, me.random(-280, 280), me.random(-90, 90), 0); }
    } else if n == 3 && f == 5 {
        this.done = 1;
        me.make(30522, 0, -10, 0);
        me.remember("sun", 1);
    } else if n == 4 && f == 1 {
        this.done = 1;
        me.make(30525, x, y, 0);
    } else if n == 5 && f == 1 {
        this.done = 1;
        me.make(30527, 40, 1, 60);
    }
}

fn aura(me, home) {
    if me.friends(5000, 5000, 5000).filter(|f| f.index == 905).len >= 20 { me.rest(1, 500); }
    if me.made(30527).len >= 3 { me.rest(5, 500); }
    let near = me.foes_round(700).filter(|f| f.is_player);
    for foe in near {
        if !foe.boosted("nightshade") {
            foe.wear(home + "ef_mpregendownblackbottom", -1);
            foe.wear(home + "ef_mpregendownblueup", 1);
        }
        foe.boost("nightshade", 600, #{ mp_regen_speed: "-100%" });
        if !this.dry.some(|w| w == foe) { this.dry.push(foe); }
    }
    for foe in this.dry { if !foe.boosted("nightshade") { this.clean(foe, home); } }
    this.dry.retain(|w| w.boosted("nightshade"));
}

fn clean(foe, home) {
    foe.drop(home + "ef_mpregendownblackbottom");
    foe.drop(home + "ef_mpregendownblueup");
}

fn buff_end(me) {
    me.speak(1);
    for foe in this.dry { this.clean(foe, home()); }
}
