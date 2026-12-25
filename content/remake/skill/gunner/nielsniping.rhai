// Neil the Sniper: radios someone far off, whose sight (22245) the arrow keys move; the attack key or the skill's own fires
// (22246). Without a key Neil waits for the time to pass.
// Columns: 0 power, 1 to 3 stun (chance 0.1%, level, ms). Fixed: 0 rest after, 1 how many shots, 2 ms between them, 3 how
// long in all, 4 and 5 how fast the sight goes, 6 and 7 how far it can go, 8 time to call.
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 34);
        this.voice(me, "GN_SNIPING", "FG_SNIPING");
        me.sound("SNIPING_START");
        me.effect("nielsniping/radioappear1", 1);
        me.effect("nielsniping/radioappear2", 1);
        me.stop();
        me.last(me.fixed(8));
        return;
    }
    if me.stage == 2 {
        for s in me.made(22245) { s.fade(0); }
        me.effect("nielsniping/radiodisappear1", 1);
        me.effect("nielsniping/radiodisappear2", 1);
        if this.hits > 0 { this.voice(me, "R_GN_SNIPING_SUC", "R_FG_SNIPING_SUC"); }
        else { this.voice(me, "R_GN_SNIPING_FAIL", "R_FG_SNIPING_FAIL"); }
        me.last(me.fixed(0));
        return;
    }
    me.play("waiting");
    me.stop();
    this.left = me.fixed(1);
    this.next = 0.0;
    this.hits = 0;
    // The sight begins at the nearest enemy; the original's place for that is not known.
    let near = me.foes_round(me.fixed(6) / 2);
    this.at = if near.is_empty() { [me.x + 200.0 * me.ahead, me.y + 0.0] } else { [near[0].x, near[0].y] };
    me.make(22245, (this.at[0] - me.x) * me.ahead, this.at[1] - me.y, 45, #{ life: me.fixed(3) });
    me.last(me.fixed(3));
}

fn tick(me) {
    if me.stage != 1 { return; }
    let keep = |n, middle, most| max(middle - most, min(middle + most, n));
    this.at[0] = keep.call(this.at[0] + me.way_x * me.fixed(4) / 60.0, me.x, me.fixed(6) / 2.0);
    this.at[1] = keep.call(this.at[1] + me.way_y * me.fixed(5) / 60.0, me.y, me.fixed(7) / 2.0);
    for s in me.made(22245) { s.shift_to(this.at[0], this.at[1]); }
    if me.age < this.next || !(me.pressed("attack") || me.pressed("skill")) { return; }
    this.left -= 1;
    this.next = me.age + me.fixed(2);
    me.sound("SNIPING_SHOT");
    for s in me.made(22245) { s.effect(2, 1); }
    let at = this.at;
    if !me.foes_round(me.fixed(6)).filter(|f| abs(f.x - at[0]) < 100 && abs(f.y - at[1]) < 30).is_empty() { this.hits += 1; }
    me.make(22246, (this.at[0] - me.x) * me.ahead, this.at[1] - me.y, 45, #{
        power: me.info(0),
        stun: [me.info(1) / 10, me.info(2), me.info(3)],
    });
    me.shake(8, 200);
    if this.left <= 0 { me.enter(2); }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); }
    else if me.stage == 1 { if me.age >= me.fixed(3) { me.enter(2); } }
    else { me.done(); }
}

fn leave(me) { for s in me.made(22245) { s.fade(0); } }
