// Wild Shot, hers Gun Dance: turns about and shoots at everyone around. Beating the keys makes the shots more and faster.
// Columns: 0 percent, 1 shots, 2 shots at most. Fixed: 0 ms between shots, 1 how many presses a second are the most, 2 how
// much faster that is (%), 4 and 5 how far around.
// The box of a shot is the one of `bullet/randomshoot.ani`. Motion 15 waits in frames of fifteen seconds between turns.
const USE = ["again"];

fn start(me) {
    me.play("etc", 15);
    me.stop();
    me.armor("super");
    let hers = this.own(me, "", "at");
    for n in 1..=2 { this.dress(me, "shooteffect/" + hers + "randomshootbody" + n, 1, 0, 0); }
    if hers != "" { for n in 1..=2 { this.dress(me, "shooteffect/atrandomshootblade" + n, 1, 0, 0); } }
    this.fired = 0;
    this.pushed = 0;
    this.next = 60.0;
    this.voice(me, "GN_RANDOMSHOT", "FG_RANDOMSHOT_01");
}

fn tick(me) {
    if me.pressed("skill") || me.pressed("attack") { this.pushed += 1; }
    if me.age < this.next { return; }
    // How hard the keys are beaten, up to the most that counts.
    let hard = min(1.0, this.pushed * 1000.0 / max(500, me.age) / me.fixed(1));
    this.fired += 1;
    this.next += me.fixed(0) / (1 + (me.fixed(2) / 100.0 - 1) * hard) / me.attack_speed;
    if me.ms_until(me.frame + 1) - me.ms_until(me.frame) > 1000 { me.set_frame(if me.frame + 1 >= me.frames { 0 } else { me.frame + 1 }); }
    me.effect("shooteffect/" + this.own(me, "", "at") + "randomshootfire", 1, 70, -100);
    me.shot_sound();
    for foe in this.spray(me, me.info(0), 120, 120, 50, 1, 149) { this.sudden_death(me, me, foe, 6); }
    if this.fired >= me.info(1) + (me.info(2) - me.info(1)) * hard { me.done(); }
}

fn over(me) { me.set_frame(0); }
fn leave(me) { this.undress(me); }
