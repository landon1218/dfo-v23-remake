// Lantern Firebomb: a burning pumpkin that bursts at the first one it touches. With Aerial Lantern Firebomb it can be
// thrown in a jump too, slanting down, which pushes her back and up and gathers nothing.
// Columns: 0-1 percent plain and full, 2-3 flight time, 4-5 its size in 0.1%, 6-7 that of the burst.
// Fixed: 0 rest after, 1 time to gather fully, 2 how long it may be kept then.
// Source: state 0xa of the Mage's skill code, skill 0xf.
const USE = ["air"];

fn ready(me) { !me.in_air || me.level_of("launchjolonjump") > 0 }

fn start(me) {
    if me.stage == 0 { this.high = me.in_air; }
    let full = if this.high { 0 } else { me.fixed(1) };
    if !this.cast(me, 1, 0, full, me.fixed(2), me.fixed(0)) {
        me.sound("R_WZ_LANTERN_FIRE_READY");
        return;
    }
    me.sound("R_WZ_LANTERN_FIRE");
    this.eb_mark(me, 0);
    let percent = this.mastered(me, "launchjol", 0, this.by_charge(me, 0, 1));
    let given = #{
        blow: percent, flight: this.by_charge(me, 2, 3), size: this.by_charge(me, 4, 5) / 10,
        blow_size: this.by_charge(me, 6, 7) / 10, angle: 0,
    };
    if this.high {
        given.angle = me.fixed_of("launchjolonjump", 3);
        me.make(23008, 73, 0, 0, given);
        me.move_at(-me.fixed_of("launchjolonjump", 0), 0, 0);
        me.leap(me.fixed_of("launchjolonjump", 1));
    } else {
        me.make(23008, 68, 0, 53, given);
    }
    this.voice(me, "R_WZ_LANTERN_FIRE", 500);
}

fn tick(me) { this.gather(me); }

// Thrown in a jump, it is over when she is on the ground again.
fn land(me) { if me.stage == 1 && this.high { me.done(); } }

fn over(me) { this.after_cast(me); }
