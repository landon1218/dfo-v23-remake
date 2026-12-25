// Power Fist: stronger but slower blows, which make enemies reel longer. Columns: 0 how long, 1 strength.
// Fixed: 0 slower strikes in 0.1%, 1 how long they reel in percent.
fn start(me) {
    if !this.spell(me, 300) { return; }
    me.boost("power fist", me.info(0), #{
        strength: me.info(1), attack_speed: this.share(-me.fixed(0) / 10), stun_given: me.fixed(1) - 100,
    });
    me.sound("FT_STRONG_FIST");
    me.sound("BUFF_POWERFIST");
}

fn over(me) { this.after_spell(me); }
