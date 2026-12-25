// Cheeky Doll Shururu: throws the doll (23017), which gets up as Shururu (monster 60010). It teases the enemies around it
// into attacking it, and they have less magical defence there. With Jackyl learned it walks ahead and blows up at the
// end or when the key is pressed again, unless it is a failure.
// Columns: 0 how long, 1 how wide it teases, 2 magical defence less, 3 its level. Fixed: 0 rest after. Of Jackyl:
// 0-1 power of the explosion for a success and a great one, 2 size of a great one; fixed 6 and 8 how fast it walks.
fn ready(me) { me.made(60010).len == 0 && me.made(23017).len == 0 }

fn start(me) {
    if !this.cast(me, 0, 0, 0, 0, me.fixed(0)) {
        return me.sound(if me.level_of("improvedshururu") > 0 { "WZ_IMPROVED_SHURURU" } else { "WZ_SHURR" });
    }
    let life = me.info(0);
    let roll = -1;
    if me.level_of("improvedshururu") > 0 {
        roll = this.jackyl(me);
        this.outcome(me, roll);
        if me.level_of("friendlyjol") > 0 { life += me.info_of("friendlyjol", 4); }
    }
    me.sound("R_SHU_THROW");
    me.make(23017, 70, 0, 0, #{ life: life, wide: me.info(1), less: me.info(2), lv: me.info(3), roll: roll });
    if roll > 0 { me.linger(life + 600); }
}

// The key once more, and Jackyl blows up.
fn buff_tick(me) {
    let doll = me.made(60010);
    if me.age > 1000 && doll.len == 0 { return me.stop_lingering(); }
    if doll.len > 0 && me.pressed("skill") { doll[0].remember("boom", 1); }
}

// Jackyl has its own chances: 0 a failure, 1 a success, 2 a great one.
fn jackyl(me) {
    let chances = [];
    for n in 0..3 {
        let more = if me.level_of("friendlyjol") > 0 { me.info_of("friendlyjol", me.fixed_of("improvedshururu", 3 + n).to_int()) } else { 0 };
        chances.push(max(0, me.fixed_of("improvedshururu", n) + if n == 0 { -more } else { more }));
    }
    let at = me.random(0, max(1, chances[0] + chances[1] + chances[2]));
    if at < chances[2] { 2 } else if at < chances[2] + chances[1] { 1 } else { 0 }
}

fn over(me) { this.after_cast(me); }
