// Robotics: boosts HP, strength, intelligence, and move speed of all active Mechanic robots.
// Columns: 0 duration ms, 1 hp_max+ %, 2 str+, 3 int+, 4 move speed+ (0.1%).
fn start(me) {
    if !this.spell(me, 200) { return this.voice(me, "GN_ROBOTICS", "FG_ROBOTICS"); }
    me.sound("BUFF_TAKE");
    me.effect("robotics", 1);
    me.linger(me.info(0));
}

fn buff_tick(me) {
    if !me.every(400) { return; }
    let bonus = #{
        hp_max: this.share(me.info(1)),
        strength: me.info(2),
        intelligence: me.info(3),
        move_speed: me.info(4),
    };
    for bot in me.made(0) {
        if !bot.is_object { bot.boost("robotics", 600, bonus); }
    }
}

fn over(me) { this.after_spell(me); }
