// Fling: hold an enemy up and throw it ahead, or high with up, or onto the ground with down. Its body hurts all that it
// meets. Columns: 0 at a wall, 1 on the ground, 2 others, 3 longest time. Fixed: 0 time to grab, 1-6 push and lift
// ahead, up and down, 7 and 8 off the wall, 9 and 10 for heavy ones, 11 out of reach, 12 and 13 percent up and down.
fn start(me) {
    switch me.stage {
        0 => {
            this.reach_out(me, 44, me.fixed(0));
            me.effect("throwenemy/trygrab", 1);
        }
        1 => {
            me.play("etc", 45);
            me.sound("FT_ROPLING");
            me.last(me.info(3));
        }
        2 => {
            me.turn();
            this.way = if me.way_y < 0 { 1 } else if me.way_y > 0 { 2 } else { 0 };
            me.play("etc", 46);
            me.sound("FT_THROW");
        }
        _ => this.shove(me),
    }
}

fn hit(me, foe) {
    if me.stage != 0 { return; }
    if this.seize(me, foe) { me.enter(1); }
    else if this.can_shove(me, foe) { this.target = foe; me.cool(); me.enter(3); }
}

fn tick(me) {
    this.slide_on(me);
    switch me.stage {
        1 => {
            this.carry(me, 60, this.up_to_arms(this.foe), "damage", 0);
            if me.pressed("skill") || me.pressed("attack") || me.pressed("jump") { me.enter(2); }
        }
        2 => if this.flies != true { this.carry(me, 0, max(40.0, 93 - this.foe.height / 2), "damage", 0); },
        3 => this.shoved(me, 0, me.info(1), me.info(2), 1),
        _ => {}
    }
}

fn frame(me, n) {
    if me.stage != 2 || n != 1 { return; }
    this.flies = true;
    let foe = this.foe;
    let high = max(40.0, 93 - foe.height / 2);
    let share = switch this.way { 1 => me.fixed(12), 2 => me.fixed(13), _ => 100 } / 100.0;
    let down = this.way == 2;
    me.hold(foe, if down { 90 } else { 40 }, 0, max(0.0, high - if down { 40 } else { 10 }));
    me.throw_off(foe, me.fixed(1 + this.way * 2), me.fixed(2 + this.way * 2));
    let heavy = 100 + max(0.0, foe.weight - me.fixed(9)) / 10000 * me.fixed(10);
    me.make(48028, 0, 0, 0, #{
        foe: foe, spare: foe,
        power: if down { 0 } else { this.grab_power(me, me.info(2) * share, true, false) * heavy / 100 },
        wall: if down { 0 } else { this.grab_power(me, me.info(0) * share, false, false) },
        floor: this.grab_power(me, me.info(1) * share, false, false),
        back: me.fixed(7), up: me.fixed(8),
        splash: if down { this.grab_power(me, me.info(2) * share, true, false) } else { 0 },
        size: this.grab_size(me, 100),
    });
    me.cool();
}

fn over(me) { if me.stage == 1 { me.enter(2); } else { me.done(); } }

fn leave(me) {
    // Interrupted before she threw.
    if this.foe != () && this.flies != true { me.cool(); }
    this.let_be(me, me.fixed(11));
}
