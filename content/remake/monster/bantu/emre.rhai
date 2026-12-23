// Kunic Emrei (50089): holds as the other Bantu (attacks 1 and 2, see `bantu_holds`). `[int data]`: so likely an attack
// turns into a flurry (4; attack 5), he dashes at his target (5) with his steps so much faster (6), and answers with a
// flurry as he gets up (7). Which attack it follows and how long he dashes is a guess; what 8 is about is not known.
fn buff_tick(me) {
    this.begins(me);
    if this.bantu_holds(me, 1, 2) { return; }
    let n = me.attack_number;
    let lay = this.lay == true;
    this.lay = me.lies;
    if lay && !me.lies && me.chance(me.number(7)) { this.flurry = true; }
    if n < 0 {
        if this.flurry == true { if me.attack(5) { this.flurry = false; } return; }
        let foe = me.target;
        if foe != () && abs(foe.x - me.x) > 120 && this.feels_like(me, 2000, me.number(5)) {
            me.boost("short dash", 500, #{ move_speed: `${me.number(6) - 100}%` });
        }
    } else if (n == 0 || n == 4) && this.at(me, 0) {
        if me.chance(me.number(4)) { this.flurry = true; }
    } else if n == 5 {
        this.anew(me, [2, 6, 9, 13, 18, 21, 25, 28, 31]);
    }
}
fn buff_hit(me, foe) { this.bantu_hit(me, foe, 1, 2); }
fn buff_end(me) { this.let_go(me); }
