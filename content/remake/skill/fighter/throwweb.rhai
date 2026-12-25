// Heaven's Net: a net thrown ahead that may hold those it falls on; then she pulls them in, strikes them and they reel.
// Columns: 0-1 holding chance in 0.1% and level, 2 damage, 3 size, 4 how long it holds, 5 more damage in percent.
// Fixed: 0 how long they reel after.
fn start(me) {
    switch me.stage {
        0 => {
            this.spell(me, 0);
            me.sound("FT_NET");
        }
        1 => {
            this.spell(me, 400);
            me.make(21015, 40, 0, 50, #{
                power: me.info(2), size: me.info(3), hold: [me.info(0) / 10, me.info(1), me.info(4)],
            });
            me.effect("throwwebshoot", 1);
            me.sound("NET_OUT");
        }
        _ => {
            me.play("etc", 35);
            me.strike(22);
            me.power(me.info(2) * (100 + me.info(5)) / 100);
            me.status("hold", [me.info(0) / 10, me.info(1), me.info(4)]);
            me.effect("throwweblineardodge", 1);
            me.effect("throwwebnormal", 2);
            this.pulled = false;
        }
    }
}

fn tick(me) {
    if me.stage != 2 { return; }
    for foe in this.netted {
        if !foe.alive { continue; }
        let gap = foe.x - me.x - 60 * me.ahead;
        if abs(gap) > 10 { me.pull(foe, -gap.sign() * min(abs(gap) * 8, 900), 0, 100); }
    }
    if me.frame > 4 && !this.pulled {
        this.pulled = true;
        me.sound("FT_NET_PULL");
        me.sound("NET_IN");
    }
}

fn hit(me, foe) { if me.stage == 2 { me.afflict(foe, "stun", [100, me.char_level, me.fixed(0)]); } }

fn over(me) {
    switch me.stage {
        0 => me.enter(1),
        1 => {
            let caught = [];
            for foe in me.foes(800, 800, 300) { if foe.recall("netted") > 0 && foe.suffers("hold") { caught.push(foe); } }
            if caught.len == 0 { return me.done(); }
            this.netted = caught;
            me.enter(2);
        }
        _ => me.done(),
    }
}
