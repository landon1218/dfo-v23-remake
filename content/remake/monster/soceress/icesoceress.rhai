// Keraha (50024). Attack 1 raises needles of ice where her target stands (30059), 2 calls ice spirits (600), whose levels
// at her lowest and highest level are in her `[int data]`. That three of them are enough is a guess.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 1 || !this.at(me, 6) { return; }
    if n == 2 && me.made(me.number(2)).len < 3 {
        me.summon(me.number(2), me.by_level(0, 1), 50, 10, 0);
    } else {
        this.make_at_target(me, 30059, 300, #{});
    }
}
