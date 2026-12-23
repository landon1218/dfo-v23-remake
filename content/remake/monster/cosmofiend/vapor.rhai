// Miasma (1051), whom the gates on the Behemoth hold. The numbers are her `[int data]`: attacks around her are 10
// percent slower, one bubble and four clouds of steam at most, a thundercloud every 30 seconds, a summons every 15, and
// she recovers 25 and 50 percent faster with one and two who came. How far her aura reaches is a guess, as is when each
// part of a motion takes effect.
fn home() { "monster/cosmofiend/animation_vapor/" }

fn buff_start(me) {
    this.now = -1;
    this.wet = [];
    me.speak(0);
    me.wear(home() + "ef_aura_ground", -2);
    me.rest(5, 5000);
}

fn buff_tick(me) {
    let home = home();
    if me.every(250) { this.aura(me, home); }
    let n = me.attack_number;
    if n != this.now {
        this.now = n;
        this.done = 0;
        if n == 2 { me.speak(3); me.effect(home + "steam_cast", 1); }
        if n == 3 { me.speak(2); me.effect(home + "bubble_cast", 1); }
        if n == 4 { me.speak(4); me.effect(home + "cloud_cast", 1); me.rest(4, 30000); }
        if n == 5 { me.speak(5); me.effect(home + "cloud_cast", 1); me.rest(5, 15000); }
    }
    let f = me.frame;
    if n == 1 {
        if f >= 2 && f <= 6 || f >= 8 { me.slide(700, 0); } else { me.slide(0, 0); }
        if f == 8 && this.done == 0 { this.done = 1; me.again(); }
    } else if n == 2 && f == 2 && this.done == 0 {
        this.done = 1;
        me.make(30514, 60, 1, 80);
    } else if n == 3 && f == 1 && this.done == 0 {
        this.done = 1;
        me.make(30513, 50, 1, 20);
    } else if n == 4 && f == 6 && this.done == 0 {
        this.done = 1;
        let foe = me.target;
        if foe != () { me.make(30515, (foe.x - me.x) * me.ahead, foe.y - me.y, 250); }
    } else if n == 5 && f == 6 && this.done == 0 {
        this.done = 1;
        me.summon(1061, me.char_level, 80, 30, 0);
    }
}

fn aura(me, home) {
    if me.made(30513).len >= 1 { me.rest(3, 500); }
    if me.made(30514).len >= 4 { me.rest(2, 500); }
    let came = me.made(1061).len;
    if came >= 2 { me.rest(5, 500); }
    if came > 0 { me.boost("azuriness", 500, #{ hp_regen_speed: if came == 1 { "25%" } else { "50%" } }); }
    let near = me.foes_round(300).filter(|f| f.is_player);
    for foe in near {
        if !foe.boosted("miasma") { foe.wear(home + "ef_aura_target", 1); }
        foe.boost("miasma", 600, #{ attack_speed: "-10%" });
        if !this.wet.some(|w| w == foe) { this.wet.push(foe); }
    }
    for foe in this.wet {
        if !foe.boosted("miasma") { foe.drop(home + "ef_aura_target"); }
    }
    this.wet.retain(|w| w.boosted("miasma"));
}

fn buff_end(me) {
    me.speak(1);
    for foe in this.wet { foe.drop(home() + "ef_aura_target"); }
}
