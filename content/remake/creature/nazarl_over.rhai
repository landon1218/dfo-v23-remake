// Sensitivity Elementals: enemies around withstand the elements less for 20 seconds. How far it reaches is our guess.
fn tick(me) {
    if this.now(me, 400) {
        for foe in me.foes_round(300) {
            foe.boost("sensitivity elementals", 20000, #{ all_elemental_resistance: this.values[0] });
            foe.effect("creature/nazarl/effect/animation/sensitive", 1);
            foe.effect("creature/nazarl/effect/animation/sensitivedodge", 1);
        }
    }
}
