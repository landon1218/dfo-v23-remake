// The Guard of Light (50068). Attack 2 calls lightning down on everyone (30311) once its casting is done. Below
// three shares of his health (`[int data]` 0 to 2) he prays to the holy spirit, and one, two and three (3 to 5) come with so
// many percent of his level (10). That these are Wisps (603), as with the GBL's priests, goes by his words.
fn buff_tick(me) {
    this.begins(me);
    let step = this.step ?? 0;
    if step < 3 && me.hp < me.hp_max * me.number(step) / 100 && me.act(0) {
        this.step = step + 1;
        me.speak(if step < 2 { 1 } else { 2 });
        for i in 0..me.number(3 + step) {
            me.summon(603, me.char_level * me.number(10) / 100, me.random(-150, 150), me.random(-60, 60), 0);
        }
        return;
    }
    if me.attack_number != 2 { return; }
    if this.at(me, 0) { me.wear(5, 1); }
    if !this.at(me, 1) { return; }
    me.drop(5);
    me.flash([50, 100, 500, 60, 0, 0, 40]);
    for foe in me.foes_round(2000) { me.make(30311, (foe.x - me.x) * me.ahead, foe.y - me.y, 0); }
}
