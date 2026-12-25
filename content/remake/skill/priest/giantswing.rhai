// Spinning Cross: he whirls the giant weapon round, striking everyone near as he goes; the more the key is struck the
// more and the faster he turns, then a last great swing. Columns: 0 a turn's percent, 1 the last swing's percent,
// 2 turns, 3 most turns. Fixed: 0 and 1 speed across and in depth, 2 presses a second for the most turns, 3 how fast
// he turns then, in percent. Code: 00712390 and 0070d7d0 state 0x17 (stage 0 ready, 1 a turn, 2 the last).
fn ready(me) { this.armed(me) }

fn start(me) {
    me.play("etc", me.stage + 4);
    switch me.stage {
        0 => {
            this.turns = 0;
            this.presses = [];
            this.clock = 0.0;
            me.stop();
            me.sound("PR_SPIN");
        }
        1 => {
            this.turns += 1;
            me.haste(this.speed(me));
            this.steer(me);
            me.strike(3);
            me.percent(me.info(0));
            me.effect(if this.turns % 2 == 1 { "giantswing1" } else { "giantswing2" }, 2);
            me.sound("TURN_ATK_01");
        }
        _ => {
            me.stop();
            me.haste(this.speed(me));
            me.strike(4);
            me.percent(me.info(1));
            me.effect("giantswingfinal", 1);
            me.sound("PR_SPIN_FIN");
            me.sound("TURN_ATK_02");
            me.weapon_sound(1);
        }
    }
}

// Presses in the last second, as a share of those for the most.
fn rate(me) {
    let now = this.clock;
    this.presses = this.presses.filter(|t| now - t < 1000);
    min(1.0, this.presses.len / max(1.0, me.fixed(2)))
}

fn speed(me) { (100 + (me.fixed(3) - 100) * this.rate(me)) / 100 }

fn tick(me) {
    this.clock += 1000.0 / 60;
    if me.pressed("attack") || me.pressed("skill") { this.presses.push(this.clock); }
    if me.stage == 1 { this.steer(me); }
}

// The arrow keys move him while he turns.
fn steer(me) { me.move_at(me.fixed(0) * me.way_x * me.ahead, me.fixed(1) * me.way_y, 0); }

fn over(me) {
    if me.stage == 2 { return me.done(); }
    let most = me.info(2) + (me.info(3) - me.info(2)) * this.rate(me);
    if me.stage == 0 || this.turns < most { me.enter(1); } else { me.enter(2); }
}
