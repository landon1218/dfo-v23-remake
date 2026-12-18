// Multi Headshot: fires a rapid volley of precision headshots at enemies around the Ranger.
// Columns: 0 percent, 1 extra hit chance %, 2 hit delay %. Fixed: 0 ready ms (200), 1 range (600), 4-8 shot count by weapon.
// Gunner etc motions 40 (ready), 41-44 (shoots), 45 (finish).
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 40);
        me.stop();
        let w = if me.weapon >= 0 && me.weapon <= 4 { me.weapon.to_int() } else { 0 };
        this.shots_left = max(3, me.fixed(4 + w).to_int());
        this.shot_i = 0;
        me.last(me.fixed(0));
        return;
    }
    if me.stage == 1 {
        let anim = 41 + (this.shot_i % 4);
        me.play("etc", anim);
        let foes = me.foes_round(me.fixed(1) / 2);
        if foes.len > 0 { me.face(foes[this.shot_i % foes.len]); }
        me.shoot("level", #{ percent: me.info(0), sudden: 8 });
        this.shot_i += 1;
        this.shots_left -= 1;
        me.last(150);
        return;
    }
    me.play("etc", 45);
}

fn over(me) {
    if me.stage == 0 { me.enter(1); }
    else if me.stage == 1 {
        if this.shots_left > 0 { me.enter(1); } else { me.enter(2); }
    } else {
        me.done();
    }
}
