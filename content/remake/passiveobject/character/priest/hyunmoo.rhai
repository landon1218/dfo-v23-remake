// Black Tortoise object (24019): radiates MP regen aura, stalks enemies, and leaps to bite & hold them while shredding defenses.
// Stages: 0 appear, 1 roam/stalk, 2 lunge attack, 3 hold prey, 4 release & cool down.
fn start(me) {
    if me.stage == 0 {
        this.cd = 0.0;
        this.prey = ();
        this.total = 0.0;
        me.wear(18, -1);
        me.sound("HYUN_OUT");
        return;
    }
    if me.stage == 1 {
        me.play("etc", 1);
        me.stop();
        return;
    }
    if me.stage == 2 {
        me.play("etc", 5);
        me.strike(0);
        me.slide(220, 400);
        return;
    }
    if me.stage == 3 {
        me.stop();
        me.disarm();
        me.play("etc", 9);
        let rate = switch this.prey.rank { 1 => this.champ, 2 => this.named, 3 => this.boss, _ => 1.0 };
        me.last(max(500, this.hold_ms * rate));
        return;
    }
    if this.prey != () {
        me.release(this.prey);
        this.prey = ();
    }
    me.play("etc", 13);
    this.cd = this.cd_ms;
}

fn tick(me) {
    this.total += 1000.0 / 60;
    if this.total >= this.life {
        if this.prey != () { me.release(this.prey); }
        return me.done();
    }
    if this.cd > 0 { this.cd -= 1000.0 / 60; }
    if me.every(250) {
        for friend in me.friends_round(this.aura_r) {
            friend.boost("hyunmoo_mp", 400, #{ mp_regen_speed: this.mp_regen });
        }
    }
    if me.stage == 3 && this.prey != () {
        if !this.prey.alive { return me.enter(4); }
        this.prey.boost("hyunmoo_def", 300, #{ equipment_physical_defense: -this.pdef_down, equipment_magical_defense: -this.mdef_down });
        return;
    }
    if me.stage != 1 { return; }
    let foes = me.foes(this.sight, this.sight, 240);
    if foes.len == 0 || this.cd > 0 {
        me.stop();
        return;
    }
    let target = foes[0];
    me.face(target);
    let dx = abs(target.x - me.x);
    let dy = target.y - me.y;
    if dx <= 120 && abs(dy) <= 30 {
        me.enter(2);
    } else {
        let vy = if abs(dy) > 10 { (if dy > 0 { 1 } else { -1 }) * this.vy } else { 0 };
        me.move_at(this.vx, vy, 0);
    }
}

fn hit(me, foe) {
    if me.stage != 2 || this.prey != () { return; }
    if me.hold(foe, 30, 0, 0) {
        this.prey = foe;
        me.enter(3);
    }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); }
    else if me.stage == 2 { this.cd = this.cd_ms; me.enter(1); }
    else if me.stage == 3 { me.enter(4); }
    else if me.stage == 4 { me.enter(1); }
}

fn leave(me) {
    if this.prey != () { me.release(this.prey); }
}
