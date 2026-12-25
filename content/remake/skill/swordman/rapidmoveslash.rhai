// Raging Dragon Slash: cut after cut in passing, each at a press of the key, the last one the hardest.
fn start(me) {
    if this.n == () {
        this.n = 0;
        this.most = me.fixed(0);
        if this.master_of(me, 0, "shortswordmastery", 0) { this.most += 1; }
    }
    let final_one = this.n + 1 >= this.most;
    me.turn();
    if me.stage == 0 {
        me.stop();
        me.play("etc", if final_one { 48 } else { 47 });
        this.sabre(me, "ready", final_one);
        me.sound(if this.n == 0 { "SM_MENGRYONG_START" } else if final_one { "SM_MENGRYONG_FIN" } else { "R_SM_MENGRYONG" });
        return;
    }
    me.play("etc", if final_one { 50 } else { 49 });
    this.sabre(me, "move", final_one);
    this.blow(me, if final_one { 46 } else { 45 }, me.info(if final_one { 1 } else { 0 }));
    if this.master_of(me, 5, "lightswordmastery", 2) {
        me.status("lightning", [
            me.info_of("lightswordmastery", 4) / 10, me.info_of("lightswordmastery", 5),
            me.info_of("lightswordmastery", 6), me.info_of("lightswordmastery", 7),
        ]);
    }
    me.slide(me.fixed(2), me.fixed(3));
    me.weapon_sound(0);
    me.effect("rapidmoveslash/move1", 4);
    me.effect("rapidmoveslash/move2", 6);
    let size = switch me.weapon { 3 => 1.0, 0 => 0.85, _ => 0.9 };
    me.effect(if final_one { "rapidmoveslash/slash2" } else { "rapidmoveslash/slash1" }, 5, 0, 0, size);
    this.n += 1;
}

// The blade of light: three layers behind him, three before him.
fn sabre(me, what, final_one) {
    if me.weapon != 5 { return; }
    for n in 1..=6 { me.effect("rapidmoveslash/light" + what + (if final_one { 2 } else { 1 }) + "-" + n, if n <= 3 { n - 4 } else { n - 3 }); }
}

fn tick(me) {
    if me.stage == 1 && this.n < this.most && me.frame >= 2 && me.pressed("skill") { me.enter(0); }
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
