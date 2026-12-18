// Mark the Target!: throws a paint capsule (23018) that marks an enemy for DoT and draws summons to focus it.
// Columns: 0 duration, 1 dot interval, 2 dot %, 3 bonus hit %, 4 taunt range, 5 ball life, 6 dot +, 7 bonus +.
// Fixed: 0 rest after, 1 max stacks.
fn start(me) {
    if !this.cast(me, 0, 4, 0, 0, me.fixed(0)) {
        me.sound("WZ_CATCH_HIM");
        return;
    }
    me.make(23018, 40, 0, 60, #{
        percent: me.info(2),
        plus: me.info(6),
        life: me.info(5),
        mark_ms: me.info(0),
        gap: me.info(1),
    });
}

fn over(me) { this.after_cast(me); }
