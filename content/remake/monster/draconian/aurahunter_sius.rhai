// Sius the aura hunter (50007). Attack 4 puts a cage of lightning (30071) round the target. How many bolts it has, how
// wide it is and that it strikes twice is a guess.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 1 && this.at(me, 0) { me.effect(4, 1); me.effect(5, 1); }
    if n != 4 || !this.at(me, 1) { return; }
    let way = this.toward(me, 400.0);
    for i in 0..16 {
        let turn = i * 0.785398;
        me.make(30071, way[0] + cos(turn) * 75, way[1] + sin(turn) * 28, 0, #{ after: if i < 8 { i * 40 } else { 400 + i * 40 } });
    }
}
