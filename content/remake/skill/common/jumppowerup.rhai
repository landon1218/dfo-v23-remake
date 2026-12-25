// Leap: everyone near jumps higher for a while.
fn start(me) {
    if !this.spell(me, 300) { return this.say(me); }
    me.sound("BUFF_LEAP");
    me.boost("leap", me.info(0), #{ jump_power: me.fixed(0) });
}

fn say(me) {
    me.sound(switch me.job {
        "swordman" => "SM_LEAP_BUFF", "fighter" => "FT_LEAP_BUFF", "gunner" => "GN_LEAP_BUFF", "at gunner" => "FG_LEAP_BUFF",
        "mage" => "WZ_LEAP", _ => "PR_LEAP",
    });
}

fn over(me) { this.after_spell(me); }
