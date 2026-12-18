// Shururu doll (23017): taunts enemies and lowers their magic defense; explodes into 23038/23039 if Jackyl is learned.
fn start(me) {
    me.last(this.life);
    if this.jackyl == true { me.move_at(45, 0, 0); }
    this.blown = false;
}

fn explode(me) {
    if this.blown || this.jackyl != true { return; }
    this.blown = true;
    let great = me.chance(30);
    me.make(if great { 23038 } else { 23039 }, 0, 0, 10, #{
        power: if great { this.blast_great } else { this.blast_ok },
        size: if great { this.blast_size } else { 100 },
    });
    me.done();
}

fn tick(me) {
    if me.recall("detonate") > 0 { return this.explode(me); }
    if !me.every(300) { return; }
    for foe in me.foes_round(this.radius) {
        me.provoke(foe, 1000);
        foe.boost("shururu", 500, #{ equipment_magical_defense: -this.mdef_down });
    }
}

fn over(me) {
    if this.jackyl == true { this.explode(me); } else { me.done(); }
}
