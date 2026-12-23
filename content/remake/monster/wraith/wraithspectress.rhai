// The Lady Specter (411). Attacks 1 and 2 are a kiss that holds and drains health (`[etc motion]` 0) or mana (4) and lets
// go (1); 3 calls a swarm of bats (30300). `[int data]`: how likely her scythe blinds. How often she drains is a guess, and
// so is how long and how strongly the scythe blinds.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 1 || n == 2 {
        if this.part != 1 { return; }
        let before = this.bites;
        let each = if n == 1 { 740 } else { 1700 };
        if this.drain(me, if n == 1 { 0 } else { 4 }, n, each) { this.part = 2; me.play("etc", 1); me.disarm(); }
        else if this.bites <= before - 1 {
            if n == 2 { this.prey.drain_mp(this.prey.mp_max * 0.08); } else { me.heal(me.hp_max * 0.02); }
        }
        return;
    }
    this.let_go(me);
    if n == 0 && this.at(me, 0) { me.effect(5, 1); }
    if n == 3 && this.at(me, 2) { me.make(30300, 40, 1, 0); }
}
fn buff_hit(me, foe) {
    let n = me.attack_number;
    if n == 1 || n == 2 { this.catch_hold(me, foe, 30, -1, 3, if n == 1 { 740 } else { 1700 }); }
    if n == 0 { me.afflict(foe, "blind", [me.number(0), me.char_level, 5000]); }
}
fn buff_end(me) { this.let_go(me); }
