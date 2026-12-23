// Trooper's Signal: nothing interrupts the party.
fn tick(me) {
    if this.now(me, 400) {
        for friend in this.party(me) {
            friend.armor_for("super", this.values[0] * 1000);
            friend.effect("creature/balam/effect/animation/rushsign_dodge", 1);
        }
    }
}
