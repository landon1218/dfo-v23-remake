// Lilith the wraith (50077). Attacks 1 and 2 are a kiss that holds and drains health (`[etc motion]` 0) or mana (4) and lets
// go (1); 3 sends off a Void as the Mage's (23012; `[int data]` 0 to 4: for how long, how much stronger, how large, how
// often it strikes and how hard); 5 lets black fire burn where her target stands (30400). How often she drains is a guess.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 1 || n == 2 {
        if this.part != 1 { return; }
        let motion = if n == 1 { 0 } else { 4 };
        let before = this.bites;
        let over = this.drain(me, motion, n, 1300);
        if over { this.part = 2; me.play("etc", 1); me.disarm(); }
        else if this.bites <= before - 1 {
            me.effect(5, 1);
            if n == 2 { this.prey.drain_mp(this.prey.mp_max * 0.08); } else { me.heal(me.hp_max * 0.02); }
        }
        return;
    }
    this.let_go(me);
    if n == 3 && this.at(me, 2) {
        me.make(23012, 40, 1, 60, #{
            flight: me.number(0), gap: me.number(3), power: me.number(4) * (100 + me.number(1)) / 100, size: me.number(2) / 10,
        });
        me.rest(3, me.number(6));
    }
    if n == 4 && this.at(me, 0) { me.effect(6, 1); me.effect(7, 1); me.shake(5, 500); me.rest(4, me.number(7)); }
    if n != 5 { return; }
    if this.at(me, 0) { me.effect(8, 1); }
    if this.at(me, 4) { this.make_at_target(me, 30400, 300, #{}); }
}
fn buff_hit(me, foe) { if me.attack_number == 1 || me.attack_number == 2 { this.catch_hold(me, foe, 30, -1, 3, 1300); } }
fn buff_end(me) { this.let_go(me); }
