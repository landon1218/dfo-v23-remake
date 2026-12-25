// Extreme Overkill: a sword drinks the blood of every enemy struck. Used again, or when its time is up, it comes down and
// the ground bursts.
const USE = ["again"];
fn start(me) {
    if me.stage == 10 {
        me.stop();
        me.armor("super");
        me.play("etc", 74);
        me.strike(61);
        me.power(lerp(me.info(0), me.info(1), this.part, 1));
        for i in 1..=3 { me.effect("hellbenter/finish" + i, i); }
        return;
    }
    if me.stage == 0 && (me.lingering || me.recall("overkill due") == 1) {
        this.part = min(1.0, me.recall("overkill blood") / me.fixed(3));
        me.remember("overkill due", 2);
        me.stop_lingering();
        return me.enter(10);
    }
    if !this.spell(me, me.fixed(1)) {
        me.effect("hellbenter/cast1", 1);
        me.effect("hellbenter/cast2", 2);
        return me.sound("SM_BLOOD_CAST");
    }
    me.remember("overkill due", 0);
    me.linger(me.fixed(2));
}

fn frame(me, n) {
    if me.stage == 10 && n == 3 {
        me.shake(10, 800);
        me.make(20052, me.tuned("hbt x offset"), 1, 0, #{
            power: lerp(me.info(2), me.info(3), this.part, 1), hits: me.fixed(16), ms: me.fixed(15),
            last: lerp(me.info(4), me.info(5), this.part, 1), reach: me.fixed(17) / 2,
            size: lerp(me.fixed(13), me.fixed(14), this.part, 1),
        });
    }
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }

// Where the sword hangs: this far behind and above him.
const SWORD = [-45, -130];

fn buff_start(me) {
    this.blood = 0.0;
    this.whole = false;
    this.grown = 0;
    gain(me, 0.0);
    let x = global::SWORD[0];
    let y = global::SWORD[1];
    me.wear("hellbenter/sword1#!", -3, x, y);
    me.wear("hellbenter/sword2#!", -2, x, y);
    me.effect("hellbenter/buffmark1", 3, 0, -95);
}

// The blood of this one flies to the sword.
fn drink(me, foe) {
    this.blood += 1;
    me.dart(#{
        head: "hellbenter/ballhead", tail: "hellbenter/balltail", from: [foe.x, foe.y, foe.z + foe.height / 2],
        up: 130, ms: 350, bow: me.random(-30, 60),
    });
    if me.after(100) { me.effect("hellbenter/absorb", 4, global::SWORD[0], global::SWORD[1] + 20); }
    foe.scene("character/swordman/effect/animation/hellbenter/targetmark1", 0, 1, foe.height);
}

// It grows with what it drank, and flares up once it is whole.
fn grow(me) {
    let full = me.fixed(3);
    let x = global::SWORD[0];
    let y = global::SWORD[1];
    if this.whole || this.blood < full {
        if !this.whole && this.blood > 0 {
            let n = (this.blood * 4 / full).to_int();
            if n != this.grown {
                this.grown = n;
                me.wear("hellbenter/blade", -1, x, y, 0.7 + n * 0.25);
            }
        }
        return;
    }
    this.whole = true;
    for part in ["sword1#!", "sword2#!", "blade"] { me.drop("hellbenter/" + part); }
    me.wear("hellbenter/completesword1", -3, x, y);
    me.wear("hellbenter/completesword3", -2, x, y);
    me.effect("hellbenter/completesword2", -1, x, y);
    me.effect("hellbenter/completeflash1", 4, x, y);
    me.effect("hellbenter/completeflash2", 5, x, y);
}

fn gain(me, blood) {
    me.remember("overkill blood", blood);
    let part = min(1.0, blood / me.fixed(3));
    me.boost("extreme overkill", 0, #{
        attack_speed: lerp(me.info(6), me.info(7), part, 1), move_speed: lerp(me.info(8), me.info(9), part, 1),
    });
}

fn buff_hit(me, foe) {
    let chance = me.fixed(4 + foe.rank);
    while chance > 0 {
        if me.chance(chance) { this.drink(me, foe); }
        chance -= 100;
    }
    gain(me, this.blood);
    this.grow(me);
}

fn buff_tick(me) {
    if me.after(500) { me.wear("hellbenter/buffmark3", 3, 0, -95); }
    if !me.every(me.fixed(10)) { return; }
    for foe in me.foes_round(me.fixed(11)) {
        if !foe.suffers("bleeding") { continue; }
        for n in 1..=2 { foe.scene("character/swordman/effect/animation/hellbenter/bleeding" + n, 0, n, foe.height / 2); }
        this.drink(me, foe);
    }
    gain(me, this.blood);
    this.grow(me);
}

fn buff_end(me) {
    me.unboost("extreme overkill");
    for part in ["sword1#!", "sword2#!", "blade", "completesword1", "completesword3", "buffmark3"] {
        me.drop("hellbenter/" + part);
    }
    // Its time is up: it comes down by itself.
    if me.recall("overkill due") == 0 && me.alive && !me.in_air {
        me.remember("overkill due", 1);
        me.perform("hellbenter");
    }
}
