// Aukuso, a plant of the Demon World (903). Attack 1 sends a root up under its target (30351), 2 looses a poisonous bug (30350)
// in its gas. `[int data]`: 1-2 its size, 3 the bug, 4-6 from which level of the skill on it knows each.
fn buff_start(me) {
    me.size(me.by_level(1, 2));
    me.sound("AUXO_INVOKE");
}

fn buff_tick(me) {
    this.called_by(me, "summonauxo", [4, 5, 6], 4);
    let n = me.attack_number;
    if n < 1 || !this.at(me, 3) { return; }
    if n == 1 {
        let way = this.toward(me, 300.0);
        me.make(30351, way[0], way[1], 0);
        me.sound("AUXO_ROOT_ATK");
    } else { me.fling("monster/monsterflower/particle/poisonbug.ptl", me.number(3), 40, 1, 40); }
}
