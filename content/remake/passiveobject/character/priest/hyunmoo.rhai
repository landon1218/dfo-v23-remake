// Black Tortoise (24019): it stalks the enemies in its sight and leaps at them; whoever it catches it holds with weaker
// defense, champions and bosses shorter. Friends near it recover MP faster.
// Stages: 0 it appears, 1 it looks around and walks, 2 it leaps, 3 it holds its prey, 4 it lets go, 5 it vanishes.
// Its maker gives life, hold_ms, mp_regen, pdef_down, mdef_down, aura_r, vx, vy, cd_ms, sight, champ, named, boss.
fn start(me) {
    this.undress(me);
    switch me.stage {
        0 => {
            me.toughen(this.hp);
            this.rested = 0.0;
            this.total = 0.0;
            this.walks = false;
            me.disarm();
            me.wear(18, -100);
            me.wear(19, -101);
            this.dress(me, 0, 1, 0, 0);
            me.sound("HYUN_OUT");
        }
        1 => this.stand(me, false),
        2 => {
            me.play("etc", 5);
            this.dress(me, 6, 1, 0, 0);
            me.sound("HYUN_JUMP");
            me.strike(0);
            me.slide(220, 400);
        }
        3 => {
            me.stop();
            me.disarm();
            me.play("etc", 9);
            this.dress(me, 10, 1, 0, 0);
            this.dress(me, 11, -1, 0, 0);
            this.dress(me, 12, -2, 0, 0);
            me.sound("HYUN_LOCK");
            let share = [1.0, this.champ, this.named, this.boss][max(0, min(this.prey.rank, 3))];
            me.last(max(500, this.hold_ms * share));
        }
        4 => {
            this.free(me);
            me.play("etc", 13);
            this.dress(me, 14, 1, 0, 0);
            this.dress(me, 15, -1, 0, 0);
            me.sound("HYUN_UNLOCK");
            this.rested = this.cd_ms;
        }
        _ => {
            this.free(me);
            me.stop();
            me.disarm();
            me.play("etc", 16);
            this.dress(me, 17, 1, 0, 0);
            me.drop(18);
            me.drop(19);
        }
    }
}

fn stand(me, walks) {
    this.undress(me);
    this.walks = walks;
    me.play("etc", if walks { 3 } else { 1 });
    this.dress(me, if walks { 4 } else { 2 }, 1, 0, 0);
    if !walks { me.stop(); }
}

fn free(me) {
    if this.prey != () { me.release(this.prey); }
    this.prey = ();
}

fn tick(me) {
    if me.stage == 5 { return; }
    this.total += 1000.0 / 60;
    if this.total >= this.life { return me.enter(5); }
    if this.rested > 0 { this.rested -= 1000.0 / 60; }
    if me.every(250) {
        for friend in me.friends_round(this.aura_r) {
            for n in 1..=2 { friend.glow("passiveobject/character/priest/animation/hyunmoobuff" + n, n * 2 - 3, 500); }
            friend.boost("hyunmoo_mp", 400, #{ mp_regen_speed: this.mp_regen });
        }
    }
    if me.stage == 3 && this.prey != () {
        if !this.prey.alive { return me.enter(4); }
        this.prey.boost("hyunmoo_def", 300, #{
            equipment_physical_defense: -this.pdef_down, equipment_magical_defense: -this.mdef_down,
        });
        return;
    }
    if me.stage != 1 { return; }
    let foes = me.foes(this.sight, this.sight, 240);
    if foes.len == 0 || this.rested > 0 {
        if this.walks { this.stand(me, false); }
        return;
    }
    let target = foes[0];
    me.face(target);
    let deep = target.y - me.y;
    if abs(target.x - me.x) <= 120 && abs(deep) <= 30 { return me.enter(2); }
    if !this.walks { this.stand(me, true); }
    me.move_at(this.vx, if abs(deep) <= 10 { 0 } else if deep > 0 { this.vy } else { -this.vy }, 0);
}

fn hit(me, foe) {
    if me.stage != 2 || this.prey != () { return; }
    if me.hold(foe, 30, 0, 0) {
        this.prey = foe;
        me.enter(3);
    }
}

fn over(me) {
    switch me.stage {
        0 | 4 => me.enter(1),
        1 => this.stand(me, this.walks),
        2 => {
            this.rested = this.cd_ms;
            me.enter(1);
        }
        3 => me.enter(4),
        _ => me.done(),
    }
}

fn leave(me) { this.free(me); }
