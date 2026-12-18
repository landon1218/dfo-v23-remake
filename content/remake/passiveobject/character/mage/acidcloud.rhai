// Acid Rain cloud (23041): showers acid rain every rain_gap ms, debuffs enemies, and drops thunder (23042) on great success.
fn start(me) {
    me.strike(0);
    me.power(this.rain);
    me.last(this.life);
}

fn tick(me) {
    if me.every(this.rain_gap) {
        me.again();
        for foe in me.foes_round(180) {
            foe.boost("acidcloud", this.debuff_ms, #{
                equipment_physical_attack: -this.patk_down,
                equipment_physical_defense: -this.pdef_down,
                water_resistance: -this.wres_down,
            });
        }
    }
    if this.roll == 2 && me.every(this.bolt_gap) {
        let foes = me.foes_round(200);
        if foes.len > 0 {
            let f = foes[me.pick(foes.len)];
            me.make(23042, (f.x - me.x) * me.ahead, f.y - me.y, -me.z, #{ power: this.bolt });
        }
    }
}

fn over(me) { me.done(); }
