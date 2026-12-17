fn start(me) { this.ghost_start(me); }
fn over(me) { this.ghost_over(me); }

fn tick(me) {
    if me.stage > 1 || !me.every(250) { return; }
    for foe in me.foes_round(this.reach) {
        foe.boost("bremen", 500, #{ all_activestatus_resistance: -this.tolerance, equipment_magical_defense: -this.defense });
    }
}
