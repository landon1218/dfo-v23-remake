// Illusion Sword Dance: a whirl of cuts, the more the faster the key is hit, and a gust of swords.
fn start(me) {
    me.stop();
    me.armor("super");
    if me.stage == 0 {
        this.n = 0;
        this.cuts = 0;
        this.keys = 0;
        me.sound("SM_HOANYOUNG_START");
        me.play("etc", 51);
        return this.cut(me);
    }
    me.play("etc", 55);
    this.blow(me, 47, me.info(0));
}

fn cut(me) {
    me.weapon_sound(0);
    me.make(20033 + this.n % 4, 0, 1, 1, #{ percent: me.info(0) });
    this.n += 1;
}

// How many cuts this weapon makes at least and at most.
fn cuts_of(me) {
    let first = 1 + 2 * me.weapon;
    [me.fixed(first), me.fixed(first + 1)]
}

fn tick(me) {
    if me.stage != 0 { return; }
    while me.pressed("any") { this.keys += 1; }
    // So many presses a second are the most that count.
    let fast = min(1.0, this.keys * 1000 / max(me.age, 500.0) / me.fixed(0));
    let most = cuts_of(me);
    let every = 300 / me.attack_speed / (1 + fast * 0.3);
    if me.every(every) {
        if this.n >= lerp(most[0], most[1], fast, 1).round() {
            this.part = fast;
            return me.enter(1);
        }
        me.sound("R_SM_HOANYOUNG");
        me.play("etc", 51 + this.n % 4);
        this.cut(me);
    }
}

fn frame(me, n) {
    if me.stage != 1 { return; }
    let size = switch me.weapon { 3 => 1.0, 0 => 0.85, _ => 0.9 };
    if n == 2 { me.effect("illusionslash/upper", 1, 0, 0, size); }
    if n == 6 {
        me.effect("illusionslash/smash", 2, 0, 0, size);
        this.blow(me, 48, me.info(0));
        let tilt = if me.holds("up") { -1 } else if me.holds("down") { 1 } else { 0 };
        me.make(20037, 65, 0, 1, #{
            percent: lerp(me.info(1), me.info(2), this.part, 1), life: lerp(me.fixed(13), me.fixed(14), this.part, 1),
            way: tilt * me.fixed(15), hits: lerp(me.fixed(16), me.fixed(17), this.part, 1),
        });
        me.sound("SM_HOANYOUNG_FIN");
        me.shake(4, 300);
    }
}

fn over(me) { if me.stage == 1 { me.done(); } else { me.play("etc", 51 + this.n % 4); } }
