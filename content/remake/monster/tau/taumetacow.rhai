// The Meta Cow (17). `[int data]`: below four shares of its health (0 to 3) it roars (attack 1) and so many alarm robots
// (8 to 11) of such a level (12) come (60011); as it gets up from the ground so many bolts (4) strike round it, so many ms
// apart (5) and so hard (7), at most each so many ms (6). Attack 4 grabs and throws (`[etc motion]` 0), after which it does
// without for so long (14). Where the bolts strike and that these are 30071 is a guess.
fn buff_tick(me) {
    this.begins(me);
    this.storms = (this.storms ?? 0.0) - 1000.0 / 60;
    let lay = this.lay == true;
    this.lay = me.lies;
    let n = me.attack_number;
    if n < 0 {
        this.let_go(me);
        let step = this.step ?? 0;
        if lay && !me.lies { this.rises = true; }
        if this.rises == true && this.storms <= 0 && me.attack(5) { this.rises = false; this.storms = me.number(6) * 1.0; return; }
        if step < 4 && me.hp < me.hp_max * me.number(step) / 100 { if me.attack(1) { this.step = step + 1; } return; }
        let foe = me.target;
        if foe != () && foe.holdable && abs(foe.x - me.x) < 90 && abs(foe.y - me.y) < 25 && this.feels_like(me, 1000, 15) { me.attack(4); }
        return;
    }
    if n == 1 && this.at(me, 3) {
        me.shake(8, 800);
        for i in 0..me.number(7 + this.step) { me.summon(60011, me.number(12), me.random(-300, 300), me.random(-100, 100), 0); }
    } else if n == 5 && this.at(me, 3) {
        for i in 0..me.number(4) {
            me.make(30071, me.random(-250, 250), me.random(-90, 90), 0, #{ after: i * me.number(5), power: me.number(7) });
        }
    } else if n == 4 && this.part == 0 {
        // This attack has boxes but no blow of its own.
        for foe in me.foes(-10, 95, 18) { if this.part == 0 && this.catch_hold(me, foe, 55, -1, 1, 500) { this.did = []; } }
    } else if n == 4 && this.part == 1 {
        if this.time > 500 && this.prey != () && this.at(me, 0) {
            this.part = 2;
            me.play("etc", 0);
        }
    } else if n == 4 && this.part == 2 && this.at(me, 3) {
        me.strike_as("attack", 5);
        me.hit(this.prey);
        me.throw_off(this.prey, 500, 350);
        this.prey = ();
        me.rest(4, me.number(14));
    }
}
fn buff_end(me) { this.let_go(me); }
