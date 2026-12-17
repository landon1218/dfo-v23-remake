fn start(me) {
    me.power(this.power);
    me.reaction(if this.hard { "damage" } else { "damage" });
    for foe in me.foes_round(this.reach) {
        foe.scene("passiveobject/character/swordman/animation/hundredswordhit", 0, 1, 40);
        me.hit(foe);
    }
    me.disarm();
}
