// Sand Splash: a handful of sand in the face; it may blind. Columns: 0-1 blinding chance in 0.1% and level, 2 percent,
// 3 how long, 4 and 5 less sight and fewer hits in percent. Fixed: 0 time before throwing, 1 rest after.
fn start(me) {
    me.play("throw", 0);
    me.stop();
    this.thrown = false;
}

fn tick(me) {
    if this.thrown || me.age < me.fixed(0) { return; }
    this.thrown = true;
    me.play("throw", 1);
    me.last(me.age + me.ms_until(99) + me.fixed(1));
    me.make(21004, 65, 0, 50, #{
        percent: me.info(2), blind: [me.info(0) / 10, me.info(1), me.info(3), me.info(4), me.info(5)],
    });
    me.sound("FT_THROW");
    me.sound("SAND_SPREAD");
}

fn over(me) { if this.thrown { me.done(); } }
