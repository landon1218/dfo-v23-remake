// Stimulating Breath: everyone near strikes and casts faster. Columns: 0 faster strikes in 0.1%, 1 how long, 2 faster
// casting in 0.1%. Fixed: 0 rest after, 1 how wide.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("FT_FAST_FIST_BUFF"); }
    for friend in this.party_near(me, me.fixed(1)) {
        friend.boost("stimulating breath", me.info(1), #{
            attack_speed: this.share(me.info(0) / 10), cast_speed: this.share(me.info(2) / 10),
        });
        friend.sound("BUFF_FASTFIST");
    }
}

fn over(me) { this.after_spell(me); }
