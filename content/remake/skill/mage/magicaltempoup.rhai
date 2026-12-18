// Magic Festival: for a while she casts faster, gathers sooner and her magic cools down sooner; not so the buffs that
// its [static data] lists (common.rhai, `festive` and `full_charge`). Columns: 0 how long, 1 less cooldown, 2 faster
// casting, 3 less gathering, all in 0.1%.
fn start(me) {
    if !this.gather_buff(me) {
        me.sound("WZ_SHOWTIME");
        return;
    }
    me.linger(me.info(0));
}

fn over(me) { this.after_spell(me); }

fn used(me, skill) { this.festive(me, skill); }

fn buff_start(me) {
    me.boost("magic festival", 0, #{ cast_speed: me.info(2) });
    me.sound("BUFF_SHOWTIME_LOOP");
}

// Its two particle files follow her.
fn buff_tick(me) {
    if !me.every(500) { return; }
    for n in 1..=2 { me.burst("character/mage/effect/particle/magicaltempoup" + n + ".ptl", 0, 0, 0); }
}

fn buff_end(me) { me.unboost("magic festival"); }
