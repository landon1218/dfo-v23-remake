// Smasher: he seizes an enemy, dashes forward driving blows into it, then hurls it over his shoulder behind him.
// Columns: 0 the throw's damage, 1 each blow of the dash, 2 the enemy he carries striking others. Fixed: 0 and 1 the
// dash's speed across and in depth, 2 how long it lasts, 3 its blows, 4 out of reach after, 5 and 6 how far and how high
// the throw. Code: 00712390 and 0070d7d0 state 0x19 (0 reach, 1 caught, 2 dash, 3 throw), 00709020 the throw.
fn start(me) {
    switch me.stage {
        0 => {
            me.play("etc", 7);
            me.strike(5);
            me.sound("PR_SCATCH");
        }
        1 => {
            me.play("etc", 8);
            me.sound("SMASHER_CATCH");
        }
        2 => {
            me.play("etc", 9);
            me.move_at(me.fixed(0), me.fixed(1) * me.way_y, 0);
            me.strike(6);
            me.power(me.info(2));
            me.last(me.fixed(2));
            this.gap = me.fixed(2) / max(1, me.fixed(3));
            this.blows = 0;
            me.sound("SMASHER");
        }
        _ => {
            me.play("etc", 9);
            me.set_frame(1);
            me.pause();
            me.stop();
            me.strike(7);
            me.power(me.info(0));
            me.last(400);
            me.sound("PR_STHROW");
            // Over the shoulder: down behind him, then flung further away.
            let foe = this.foe;
            me.hold(foe, -80, 0, 0);
            me.hit(foe);
            me.throw_off(foe, me.fixed(5), me.fixed(6));
            this.foe = ();
        }
    }
}

fn hit(me, foe) {
    if me.stage != 0 || this.foe != () { return; }
    if !me.hold(foe, 60, 0, 0) { return; }
    this.foe = foe;
    me.stop();
    me.invincible(60000);
    me.enter(1);
}

fn tick(me) {
    if me.stage != 2 || this.foe == () { return; }
    me.hold(this.foe, 60, 0, 0);
    if this.blows < me.fixed(3) && me.age >= this.blows * this.gap {
        this.blows += 1;
        // Each blow on the one he carries; the one carried strikes those the dash meets.
        me.power(me.info(1));
        me.again();
        me.hit(this.foe);
        me.power(me.info(2));
    }
}

fn over(me) {
    if me.stage == 0 || me.stage == 3 { return me.done(); }
    me.enter(me.stage + 1);
}

fn leave(me) {
    if this.foe != () { me.release(this.foe); }
    me.invincible(me.fixed(4));
}
