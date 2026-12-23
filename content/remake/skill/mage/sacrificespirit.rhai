// Spirit Sacrifice: draws a pentacle in front of the Summoner, sacrificing lower spirits within it for elemental
// explosions (when their respective Sacrifice passives are learned) and lowering enemy elemental resistances.
// Columns: 0 diameter, 1 debuff ms, 2-5 fire/water/dark/light res-. Fixed: 0 x offset (200), 1 max stacks, 2 rest after.
fn start(me) {
    if !this.cast(me, 1, 4, 0, 0, me.fixed(2)) {
        me.effect("sacrificespirit1", 1);
        me.sound("WZ_SACRIFICE_SPIRIT_01");
        return;
    }
    let ox = me.fixed(0);
    let r = me.info(0) / 2;
    let cx = me.x + ox * me.ahead;
    me.scene("sacrificespirit2", ox, 0, 0);
    let lower = [60007, 60006, 60008, 60009];
    let passives = ["sacrificespiritattackfire", "sacrificespiritattackwater", "sacrificespiritattackdark", "sacrificespiritattacklight"];
    let objs = [23016, 23026, 23012, 23019];
    let sacrificed = [false, false, false, false];
    for e in 0..4 {
        for sp in me.made(lower[e]) {
            if abs(sp.x - cx) <= r && abs(sp.y - me.y) <= r * 0.5 {
                sacrificed[e] = true;
                let sk = passives[e];
                if me.level_of(sk) > 0 {
                    let dx = (sp.x - me.x) * me.ahead;
                    let dy = sp.y - me.y;
                    me.make(objs[e], dx, dy, 20, #{ percent: me.info_of(sk, 1), flight: 600, gap: 300 });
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

fn over(me) { this.after_cast(me); }
