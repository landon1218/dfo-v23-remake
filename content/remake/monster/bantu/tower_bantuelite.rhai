// The elite Bantu fighter of the Tower of Despair (50503): as the fighter (see `bantu_holds`), and so likely (`[int data]` 4) a punch turns into a
// flurry (attack 3). Its second picture waits for four seconds; that it runs at its target meanwhile is a guess.
fn buff_tick(me) {
    this.begins(me);
    if this.bantu_holds(me, 1, 2) { return; }
    let n = me.attack_number;
    if n < 0 && this.flurry == true { this.flurry = false; me.attack(3); return; }
    if n == 0 && this.at(me, 0) && me.chance(me.number(4)) { this.flurry = true; }
    if n != 3 { return; }
    if me.frame == 1 {
        let foe = me.target;
        me.slide(450, 0);
        if foe == () || abs(foe.x - me.x) < 60 || this.time > 1500 || me.blocked { me.stop(); me.set_frame(2); }
    } else {
        this.anew(me, [2, 6, 11, 15]);
    }
}
fn buff_hit(me, foe) { this.bantu_hit(me, foe, 1, 2); }
fn buff_end(me) { this.let_go(me); }
