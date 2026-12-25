// Shururu (60010), the Witch's doll. Whoever comes near wants to beat it. Jackyl walks on and blows up: 23039 for a
// success, 23038 for a great one. That those teased wear the mark over their heads is a guess.
fn buff_start(me) {
    let m = me.master;
    let mine = m != () && m.recall("doll wide") > 0;
    this.wide = if mine { m.recall("doll wide") } else { 400 };
    this.life = if mine { m.recall("doll life") } else { 20000 };
    this.less = if mine { m.recall("doll less") } else { 300 };
    this.roll = if mine { m.recall("doll roll") } else { -1 };
    let size = this.wide / 260.0;
    me.effect("character/mage/effect/animation/provocationdollareastart", -1, 0, 0, size);
    me.wear("character/mage/effect/animation/provocationdollarealoop", -1, 0, 0, size);
}

fn buff_tick(me) {
    if me.age > this.life || me.recall("boom") > 0 || !me.alive { return this.finish(me); }
    let m = me.master;
    if this.roll > 0 && m != () { me.shift(m.fixed_of("improvedshururu", if this.roll == 2 { 8 } else { 6 }) / 60.0, 0); }
    if !me.every(250) { return; }
    for foe in me.foes_round(this.wide / 2) {
        me.provoke(foe, 1000);
        if !foe.boosted("shururu") {
            foe.effect("character/mage/effect/animation/provocationdollsymbol1", 1, 0, -foe.height - 20, 0.4);
            foe.effect("character/mage/effect/animation/provocationdollsymbol2", 1, 0, -foe.height - 20, 0.4);
        }
        foe.boost("shururu", 600, #{ equipment_magical_defense: -this.less });
    }
}

fn finish(me) {
    if this.gone == true { return; }
    this.gone = true;
    me.drop("character/mage/effect/animation/provocationdollarealoop");
    let m = me.master;
    if this.roll > 0 && m != () {
        let great = this.roll == 2;
        me.make(if great { 23038 } else { 23039 }, 0, 0, 0, #{
            by: m, power: m.info_of("improvedshururu", if great { 1 } else { 0 }),
            size: if great { m.info_of("improvedshururu", 2) } else { 100 },
        });
    }
    me.sound("SHU_DIE");
    me.fade(0);
}
