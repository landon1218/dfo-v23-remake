// Robot Detonation: remotely detonates all active RX-78 Land Runners (22214), Ez-8 Time Bombs (22215),
// and EX-S Vipers (22216) within range.
// Columns: 0 range diameter. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return; }
    let r = me.info(0) / 2;
    let rx_pct = if me.level_of("robotrx78") > 0 { me.info_of("robotrx78", 1) } else { 250 };
    let ez_pct = if me.level_of("robotez8") > 0 { me.info_of("robotez8", 1) } else { 500 };
    let ex_pct = if me.level_of("robotexs") > 0 { me.info_of("robotexs", 2) } else { 400 };
    for bot in me.made(60002) {
        if abs(bot.x - me.x) <= r {
            me.make(22214, (bot.x - me.x) * me.ahead, bot.y - me.y, 10, #{ percent: rx_pct });
            bot.fade(0);
        }
    }
    for bot in me.made(60003) {
        if abs(bot.x - me.x) <= r {
            me.make(22215, (bot.x - me.x) * me.ahead, bot.y - me.y, 10, #{ percent: ez_pct });
            bot.fade(0);
        }
    }
    for bot in me.made(60004) {
        if abs(bot.x - me.x) <= r {
            me.make(22216, (bot.x - me.x) * me.ahead, bot.y - me.y, 10, #{ percent: ex_pct });
            bot.fade(0);
        }
    }
    me.shake(8, 250);
}

fn over(me) { this.after_spell(me); }
