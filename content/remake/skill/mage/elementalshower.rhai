// Astral Storm: crystals of the elements rain down inside a mark that the direction keys move, and it draws together.
// The last ones fall at once in a ring. Columns: 0 percent of the fall, 1 of the burst, 2 how many fall, 3-4 the same
// for the last ones. Fixed: 0 time between crystals, 1 rest at the end, 2 how far the mark goes, 3-4 how fast, 5-7 its
// width: at first, at least, at most, 8 an element with a smaller share in percent does not come, 9 wait before the
// last ones, 10 how many those are, 11 the radius of their ring, 12-13 size in percent of the crystals and of the last
// ones, from 14 on: a skill and its weight. Source: state 0xa of the Mage's skill code, skill 0x4a (client 006de6a0).
fn start(me) {
    if me.stage == 0 {
        me.sound("ARCTICF_MCIRCLE");
        this.cast(me, 2, 4, 0, 0, 0);
        return;
    }
    if me.stage == 1 {
        this.cast(me, 2, 4, 0, 0, 600000);
        this.weigh(me);
        this.fallen = 0;
        this.waits = 0.0;
        this.mark(me, 0, me.fixed(3), me.fixed(4), me.fixed(2));
        me.wear("elementalshowerarea", -1);
        me.sound("WZ_ASTORM");
        me.sound("ASTORM_LOOP");
        return;
    }
    if me.stage == 2 {
        me.last(me.fixed(9));
        return;
    }
    this.unmark(me);
    let count = me.fixed(10).to_int();
    for i in 0..count {
        let a = (90 + i * 360.0 / count) * PI() / 180;
        let far = me.fixed(11);
        this.crystal(me, i % 4, far * a.cos(), far * 0.29 * a.sin(), true);
    }
    me.last(me.fixed(1));
}

// The share of each element: what she has learned of its spells, times their weights.
fn weigh(me) {
    let names = #{
        "15": "launchjol", "16": "launchfrosthead", "18": "launchblackcat", "17": "launchfluorescent",
        "57": "flamestrike", "56": "wallofice", "26": "void", "31": "sunburst", "27": "halloweenbuster",
        "59": "icefield", "58": "blackhole", "55": "thunderstrike",
    };
    let shares = [0.0, 0.0, 0.0, 0.0];
    // They come in the order fire, water, dark, light.
    for i in 0..12 {
        let name = names[me.fixed(14 + i * 2).to_int().to_string()];
        if name == () { continue; }
        shares[i % 4] += me.level_of(name) * me.fixed(15 + i * 2);
    }
    let all = shares[0] + shares[1] + shares[2] + shares[3];
    for i in 0..4 { if all <= 0 || shares[i] * 100 / all < me.fixed(8) { shares[i] = 0.0; } }
    this.shares = shares;
}

fn element(me) {
    let all = 0.0;
    for share in this.shares { all += share; }
    if all <= 0 { return me.pick(4); }
    let at = me.random(0, all);
    for i in 0..4 {
        at -= this.shares[i];
        if at < 0 { return i; }
    }
    3
}

// `x` and `y` from the middle of the mark.
fn crystal(me, element, x, y, last) {
    let add = if last { 3 } else { 0 };
    me.make(23033 + element, this.mark_ahead + x, this.mark_deep + y, 250, #{
        power: me.info(add), blow: me.info(1 + add), size: me.fixed(if last { 13 } else { 12 }), last: last,
    });
}

fn tick(me) {
    this.gather(me);
    if me.stage != 1 { return; }
    this.look(me);
    this.waits -= 1000.0 / 60;
    if this.waits > 0 { return; }
    let wide = lerp(me.fixed(5), me.fixed(6), this.fallen, me.info(2)) / 2;
    let a = me.random(0, 2 * PI());
    let far = me.random(0, wide);
    this.crystal(me, this.element(me), far * a.cos(), far * 0.29 * a.sin(), false);
    this.fallen += 1;
    this.waits = me.fixed(0);
    if this.fallen >= me.info(2) { me.enter(2); }
}

fn over(me) {
    if me.stage == 2 { return me.enter(3); }
    this.after_cast(me);
}

fn leave(me) {
    this.unmark(me);
    me.drop("elementalshowerarea");
}
