// Lucky Straight Punch: steps in with a straight punch that lands several times; the last blow throws the enemy away
// and is likelier to be a critical hit. Columns: 0 percent, 1 last blow's percent, 2 blows, 3 more critical chance in
// 0.1%. Fixed: 0 and 1 slide, 2 and 3 how far and how high the last blow throws. Code: 00712390 and 0070d7d0 state 0x1d.
fn start(me) {
    me.play("etc", 13);
    me.strike(9);
    me.percent(me.info(0));
    me.slide(me.fixed(0), me.fixed(1));
    me.sound("PR_LUCKY");
    // The other blows come evenly between frames 3 and 6.
    let blows = max(1, me.info(2));
    this.gap = (me.ms_until(6) - me.ms_until(3)) / blows;
    this.left = blows - 1;
    this.next = me.ms_until(3);
}

fn tick(me) {
    if this.left <= 0 || me.age < this.next { return; }
    this.left -= 1;
    this.next += this.gap;
    me.again();
    if this.left == 0 {
        me.push(me.fixed(2));
        me.raise(me.fixed(3));
        me.percent(me.info(1));
        me.critical(me.info(3) / 10);
    }
}

fn frame(me, n) {
    if n == 2 { me.sound("LSTRAIGHT"); }
    if n == 3 { me.effect("luckystraightglowglove", 1); }
    if n == 4 { me.effect("luckystraightwave", 2); }
}
