// Tiger Flash: the white tiger's spirit goes into her blows for a while: her ordinary attacks become of magic and
// stronger, and some may call lightning; everyone near moves faster and takes less damage.
// Columns: 0-4 the five attacks, 5 the dash attack and 6 the jump attack in percent of magical weapon damage, 7 how long,
// 8 lightning chance of the fifth attack in 0.1%, 9-11 its level, time and damage, 12 faster moving in 0.1%, 13 less
// damage taken in 0.1%, 14 and 15 lightning chance of the dash and jump attacks in 0.1%. Fixed: 0 how wide.
fn start(me) {
    if !this.spell(me, 300) { return me.sound("FT_NEN_TIGER"); }
    me.effect("gangcast", 1);
    me.linger(me.info(7));
    for friend in this.party_near(me, me.fixed(0)) {
        friend.boost("tiger flash", me.info(7), #{
            move_speed: this.share(me.info(12) / 10), physical_cut: me.info(13) / 10, magical_cut: me.info(13) / 10,
        });
    }
}

fn over(me) { this.after_spell(me); }

fn buff_start(me) {
    me.wear("nenmonster/whitetiger/rnbody_a", -1);
    me.wear("nenmonster/whitetiger/rnbody_b", 1);
}

fn buff_end(me) {
    me.drop("nenmonster/whitetiger/rnbody_a");
    me.drop("nenmonster/whitetiger/rnbody_b");
}

// Each new attack is changed as it begins.
fn buff_tick(me) {
    let now = if me.attack_number >= 0 { "a" + me.attack_number } else if me.doing("dash attack") { "dash" }
        else if me.doing("jump attack") { "jump" } else { "" };
    if now == this.last { return; }
    this.last = now;
    let lightning = |chance| [chance / 10, me.info(9), me.info(10), me.info(11)];
    switch now {
        "" => {}
        "dash" => {
            me.play("etc", 52);
            me.strike(43);
            me.percent(me.info(5));
            me.status("lightning", lightning.call(me.info(14)));
            me.effect("nenmonster/whitetiger/rn_dash", 1);
            me.sound("R_NEN_TIGERATK");
        }
        "jump" => {
            me.play("etc", 53);
            me.strike(44);
            me.percent(me.info(6));
            me.status("lightning", lightning.call(me.info(15)));
            me.effect("nenmonster/whitetiger/rn_jump", 1);
            me.sound("R_NEN_TIGERATK");
        }
        _ => {
            let n = me.attack_number;
            me.magical();
            me.percent(me.info(min(n, 4)));
            if n == 4 { me.status("lightning", lightning.call(me.info(8))); }
            me.effect("nenmonster/whitetiger/rn" + (min(n, 4) + 1), 1);
            if n < 4 { me.sound("R_NEN_TIGERATK"); }
        }
    }
}
