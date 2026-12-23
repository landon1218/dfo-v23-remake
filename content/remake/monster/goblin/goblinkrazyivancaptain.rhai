// Krazy Ivan's captain (50070). `[int data]`: below so many percent of his health (0) he runs at his target so fast (2) and
// blows himself up with the strength of such a level (1). That his bomb is that of the others (30008) is a guess.
fn buff_tick(me) {
    if !me.alive || me.hp > me.hp_max * me.number(0) / 100 { return; }
    if this.mad != true {
        this.mad = true;
        this.time = 0.0;
        me.armor_for("super", 10000000);
        me.boost("rage", 0, #{ move_speed: me.number(2) });
        me.outline([255, 60, 40]);
    }
    this.time += 1000.0 / 60;
    let foe = me.target;
    if this.time < 6000 && (foe == () || abs(foe.x - me.x) > 45 || abs(foe.y - me.y) > 18) { return; }
    me.make(30008, 0, 1, 0, #{ level: me.number(1) });
    me.perish();
}
