// White Tiger guardian object (24020): buffs allies in range and shoots BaekHoThunder (24021) when 2+ tigers stand,
// or toward nearby enemies.
fn start(me) {
    if me.stage == 0 {
        this.total = 0.0;
        this.fire_at = max(500, this.init_delay);
        me.wear(24, -1);
        return;
    }
    me.play("etc", 13);
}

fn tick(me) {
    this.total += 1000.0 / 60;
    if this.total >= this.life { return me.done(); }
    if me.every(250) {
        for friend in me.friends_round(this.aura_r) {
            friend.boost("baekho", 400, #{ move_speed: this.move_speed, jump_power: this.jump_power });
        }
    }
    if me.stage == 1 && this.total >= this.fire_at {
        let tigers = if me.master != () { me.master.made(24020) } else { [] };
        let count = tigers.len;
        let bonus = if count >= 5 { 2.5 } else if count == 4 { 2.0 } else if count == 3 { 1.5 } else { 1.0 };
        let gap = if count >= 5 { 500 } else if count == 4 { 700 } else if count == 3 { 900 } else { 1300 };
        this.fire_at = this.total + gap;
        if count >= 2 || me.foes_round(350).len > 0 {
            me.make(24021, 10, 0, 50, #{ percent: this.percent * bonus });
        }
    }
}

fn over(me) { if me.stage == 0 { me.enter(1); } }
