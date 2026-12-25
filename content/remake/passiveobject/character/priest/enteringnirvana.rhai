// Holy Amulet (24009): it opens, then bursts and strikes `hits` times, slowing whom it strikes.
// Its maker gives percent, unholy, heals, hits and slow. Etc motions: 0 its glow, 1 the burst, 2 the burst's glow.
fn start(me) {
    this.undress(me);
    if me.stage == 0 { return this.dress(me, 0, 1, 0, 0); }
    me.play("etc", 1);
    this.dress(me, 2, 1, 0, 0);
    me.sound("BUDD_LIGHTBALL");
    me.strike(0);
    me.percent(this.percent);
    me.unholy(this.unholy);
    me.status("slow", this.slow);
    this.second = false;
}

fn frame(me, n) {
    if me.stage == 1 && !this.second && n >= 7 && this.hits > 1 {
        this.second = true;
        me.again();
    }
}

fn hit(me, foe) {
    if foe.alive || !foe.unholy || me.master == () { return; }
    me.master.heal(this.heals[0]);
    me.master.restore(this.heals[1]);
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
