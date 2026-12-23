// The undead GBL sister (1039) holds on to whom she catches (`[etc motion]` 0), so that the others can come, and then
// blows herself up. `[int data]`: how often one must shake to get free, how long she waits after that, and the strength
// of the explosion. How long she holds on is a guess.
fn buff_tick(me) {
    this.begins(me);
    if this.prey == () { return; }
    this.ms += 1000.0 / 60;
    if me.attack_number != 0 || !this.prey.alive { this.let_go(me); return; }
    if this.prey.pressed("any") { this.shakes += 1; }
    if this.shakes > me.number(0) * 3 {
        this.let_go(me);
        me.rest(0, me.number(1));
        me.done();
    } else if this.ms > 2500 {
        this.let_go(me);
        this.blow_up(me, 100);
    } else if this.ms % 400 < 17 {
        me.play("etc", 0);
    }
}

fn buff_hit(me, foe) {
    if me.attack_number != 0 || this.prey != () || !foe.holdable || !me.hold(foe, 20, 1, 0) { return; }
    this.prey = foe;
    this.ms = 0.0;
    this.shakes = 0;
    me.disarm();
    me.play("etc", 0);
}

fn buff_end(me) { this.let_go(me); }
