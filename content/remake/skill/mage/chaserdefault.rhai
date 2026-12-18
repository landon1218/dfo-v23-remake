// Neutral Chaser passive: spawns a Neutral Chaser on the last hit of basic combo.
fn buff_hit(me, foe) {
    if me.doing("attack") && me.attack_number >= 2 {
        this.spawn_chaser(me, 0);
    }
}
