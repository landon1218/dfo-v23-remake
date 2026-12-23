// The Goblin Assassin (50062): a star (30079), many of them up into the air that rain down around his target (30080,
// 30081), and a bomb (30077). `[int data]`: from 1 to 8 of them, taken as the numbers at the lowest and highest level.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 0 && this.at(me, 2) {
        me.fling("monster/goblin/particle/suriken.ptl", 30079, 20, 0, 60);
    } else if n == 1 && this.at(me, 6) {
        let way = this.toward(me, 300.0);
        for i in 0..max(3, round(me.by_level(0, 1)).to_int()) {
            me.make(30080, 0, 0, 60, #{ x: me.random(-120, 120), after: i * 60 });
            me.make(30081, way[0] + me.random(-90, 90), way[1] + me.random(-30, 30), 420, #{ after: 800 + i * 90 });
        }
    } else if n == 2 && this.at(me, 2) {
        me.fling("monster/goblin/particle/aimingbomb.ptl", 30077, 20, 0, 60);
    }
}
