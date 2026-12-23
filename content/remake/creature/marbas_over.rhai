// Force Release: the party strikes harder for 20 seconds.
fn tick(me) {
    if this.now(me, 400) {
        for friend in this.party(me) {
            let more = this.values[0] + "%";
            friend.boost("force release", 20000, #{ equipment_physical_attack: more, equipment_magical_attack: more });
            friend.effect("creature/marbas/effect/animation/powerup_body_dodge_under", -1);
            friend.effect("creature/marbas/effect/animation/powerup_body_dodge_over", 1);
            friend.effect("creature/marbas/effect/animation/powerup_effect_normal", 1);
            friend.effect("creature/marbas/effect/animation/powerup_effect_dodge", 1);
        }
    }
}
