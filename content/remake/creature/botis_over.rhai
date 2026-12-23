// Gust Aura: the party is faster.
fn tick(me) {
    if this.now(me, 400) {
        for friend in this.party(me) {
            friend.boost("gust aura", this.values[0] * 1000, #{ move_speed: this.values[1] + "%", attack_speed: this.values[2] + "%" });
            friend.effect("creature/botis/effect/animation/windaurabodydodgeover", 1);
            friend.effect("creature/botis/effect/animation/windauradodgeunder", -1);
            friend.effect("creature/botis/effect/animation/windauradodgeover", 1);
        }
    }
}
