// Dorniar EX (281), a zeppelin with two guns. Attacks 0 and 1 fire them (`[etc motion]` 1 and 3 with the flashes 8 and 9)
// ahead and down (30018); a bullet's pictures last just as long as it takes to the ground then. It also drops onto its prey
// (see `crash_down`). For how long and how fast it fires, and that it flies on in attack 1, is a guess.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n != 0 && n != 1 {
        if this.guns == true { this.guns = false; me.drop(1); me.drop(3); }
        this.crash_down(me);
        return;
    }
    if this.guns != true { this.guns = true; me.wear(1, 1); me.wear(3, -1); }
    if n == 1 { me.slide(120, 0); }
    if this.time >= 2400 { me.stop(); me.done(); return; }
    let shots = (this.time / 100).floor();
    if this.time < 300 || shots == this.shots { return; }
    this.shots = shots;
    let back = shots % 2 == 1;
    me.effect(if back { 9 } else { 8 }, if back { -1 } else { 1 });
    me.make(30018, 35, if back { -12 } else { 12 }, -15, #{ away: 440 });
}
fn buff_end(me) { me.drop(1); me.drop(3); }
