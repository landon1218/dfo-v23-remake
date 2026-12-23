// Titan (50032). Attack 2 takes away what strengthens those within the reach of that attack. `[int data]`: below so many
// percent of his health nothing makes him flinch.
fn buff_tick(me) {
    this.begins(me);
    if this.angry != true && me.hp < me.hp_max * me.number(0) / 100 {
        this.angry = true;
        me.armor_for("super", 10000000);
    }
    if me.attack_number != 2 { return; }
    if this.at(me, 0) { me.effect(0, 1); me.effect(1, 1); }
    if this.at(me, 5) { for foe in me.foes_round(300) { foe.unbless(100); } }
}
