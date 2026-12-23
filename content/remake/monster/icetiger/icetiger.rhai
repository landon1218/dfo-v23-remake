// The ice tiger (1016). Attack 1 bites whom it touches and holds on, between so many times (`[int data]` 0 and 1, a little
// aside: 2); attack 2 is a leap at its target. When it leaps is a guess, for its file has no chance for that.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 1 && this.part == 1 {
        let before = this.bites;
        if this.drain(me, 0, 0, 300) { this.part = 2; me.done(); }
        else if this.bites <= before - 1 { me.effect(1, 1); }
        return;
    }
    this.let_go(me);
    if n == 2 {
        if this.at(me, 3) { this.leap(me, 260, 0.6); }
        if this.lands(me) { me.set_frame(4); me.attack(1); }
    } else if n < 0 {
        let foe = me.target;
        if foe != () && abs(foe.x - me.x) > 110 && abs(foe.x - me.x) < 280 && this.feels_like(me, 1500, 40) { me.attack(2); }
    }
}
fn buff_hit(me, foe) { if me.attack_number == 1 { this.catch_hold(me, foe, 45, -1, me.random(me.number(0), me.number(1)), 300); } }
fn buff_end(me) { this.let_go(me); }
