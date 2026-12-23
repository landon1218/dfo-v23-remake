// Land Blessing: `[int data]` says that defenses rise by 200 to 2000 for 20 seconds.
fn tick(me) {
    if this.now(me, 400) {
        for friend in this.party(me) {
            let more = this.numbers[2] + (this.numbers[3] - this.numbers[2]) * (this.level - 1) / 49;
            friend.boost("land blessing", this.numbers[4], #{ equipment_physical_defense: more, equipment_magical_defense: more });
            friend.effect("creature/berith/animation/ef_earth_protect", 1);
        }
    }
}
