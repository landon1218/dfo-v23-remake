// Furious Grab hand (24003): strikes on stretch (frames 0-4) and again on grab (frame 5+) with hold status.
// Code: 005d28f0 (switches attack power & adds hold status at frame > 4, sound GHOANGER_HIT_02).
fn start(me) {
    this.grabbed = false;
    me.strike(0);
    me.power(this.stretch);
}

fn frame(me, n) {
    if this.grabbed || n <= 4 { return; }
    this.grabbed = true;
    me.again();
    me.power(this.grab);
    me.status("hold", this.hold);
    me.hit_sound("GHOANGER_HIT_02");
}
