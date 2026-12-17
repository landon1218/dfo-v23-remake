// A ghost: drifts until it meets an enemy, then clings to it and makes it ill.
fn start(me) {
    me.disarm();
    switch me.stage {
        0 => me.effect(0, 1),
        1 => {
            me.play("etc", 1);
            me.wear(2, 1);
        }
        2 => {
            me.drop(2);
            me.play("etc", 3);
            me.effect(4, 1);
        }
        _ => {
            me.play("etc", 5);
            me.wear(6, 1);
            me.last(this.clings);
        }
    }
}

fn tick(me) {
    if me.stage == 1 {
        for foe in me.foes_round(60) {
            if foe.boosted("rasa") { continue; }
            this.foe = foe;
            let share = this.shares[foe.rank] / 100.0;
            foe.boost("rasa", this.clings + 900, #{
                attack_speed: -this.slow * share, equipment_physical_defense: -this.defense * share, hit_recovery: -this.recovery * share,
            });
            return me.enter(2);
        }
        if me.every(700) { me.move_at(me.random(-40, 40), me.random(-16, 16), 0); }
    }
    if me.stage >= 2 {
        if !this.foe.alive { return me.done(); }
        me.shift_to(this.foe.x, this.foe.y + 1);
        me.stop();
        if me.stage == 3 && me.every(this.ails) {
            me.afflict(this.foe, "poison", this.poison);
            me.afflict(this.foe, "blind", this.blind);
            me.afflict(this.foe, "bleeding", this.bleeding);
        }
    }
}

fn over(me) {
    if me.stage == 0 || me.stage == 2 { me.enter(me.stage + 1); }
    if me.stage == 3 { me.done(); }
}
