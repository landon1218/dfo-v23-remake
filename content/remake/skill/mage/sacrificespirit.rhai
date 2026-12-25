// Spirit Sacrifice: draws a pentacle in front of the Summoner, sacrificing lower spirits within it for elemental
// explosions (when their respective Sacrifice passives are learned) and lowering enemy elemental resistances.
// Columns: 0 diameter, 1 debuff ms, 2-5 fire/water/dark/light res-. Fixed: 0 x offset (200), 1 max stacks, 2 rest after.
fn start(me) {
    if !this.cast(me, 1, 4, 0, 0, me.fixed(2)) {
        me.effect("sacrificespirit1", 1);
        me.sound("R_WZ_SACRIFICE_SPIRIT");
        return;
    }
    me.sound("SPIRIT_SACRIFICE");
    let ox = me.fixed(0);
    let r = me.info(0) / 2;
    let cx = me.x + ox * me.ahead;
    me.scene("sacrificespirit2", ox, 0, 0);
    let lower = [60007, 60006, 60008, 60009];
    let passives = ["sacrificespiritattackfire", "sacrificespiritattackwater", "sacrificespiritattackdark", "sacrificespiritattacklight"];
    let sacrificed = [false, false, false, false];
    for e in 0..4 {
        for sp in me.made(lower[e]) {
            if abs(sp.x - cx) <= r && abs(sp.y - me.y) <= r * 0.5 {
                sacrificed[e] = true;
                let sk = passives[e];
                if me.level_of(sk) > 0 {
                    this.goes_off(me, e, sk, (sp.x - me.x) * me.ahead, sp.y - me.y);
                }
                sp.fade(0);
            }
        }
    }
    for foe in me.foes(r - ox, ox + r, r * 0.5) {
        foe.boost("sacrificespirit", me.info(1), #{
            fire_resistance: if sacrificed[0] { -me.info(2) } else { 0 },
            water_resistance: if sacrificed[1] { -me.info(3) } else { 0 },
            dark_resistance: if sacrificed[2] { -me.info(4) } else { 0 },
            light_resistance: if sacrificed[3] { -me.info(5) } else { 0 },
        });
    }
}

// A spirit of this element goes off: fire and dark explode (30550, 30551; the skill's column 0 is how large), water sends a wave each
// way (30552; for how long), light calls three bolts (23019; how far apart). Columns 1 the percent, 2-4 the status: chance in 0.1%,
// level, ms, 5 and on its strength. That there are two waves and three bolts is a guess.
fn goes_off(me, e, sk, x, y) {
    let of = |i| me.info_of(sk, i);
    let brings = [of.call(2) / 10, of.call(3), of.call(4)];
    for i in 5..([9, 5, 6, 6][e]) { brings.push(of.call(i)); }
    let given = #{ percent: of.call(1), brings: brings };
    if e == 0 || e == 2 {
        given.size = of.call(0);
        return me.make(if e == 0 { 30550 } else { 30551 }, x, y, 20, given);
    }
    if e == 1 {
        for way in [true, false] {
            let one = #{ percent: of.call(1), brings: brings, left: way, life: of.call(0) };
            me.make(30552, x, y, 0, one);
        }
        return;
    }
    for i in -1..2 { me.make(23019, x + i * of.call(0), y, 0, #{ percent: of.call(1), brings: brings, after: abs(i) * 80 }); }
}

fn over(me) { this.after_cast(me); }
