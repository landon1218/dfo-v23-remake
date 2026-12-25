// Air Bomb Mech: Gale Force (60041): it floats about its enemies, fires its guns (22224) with attack 0 and two missiles (22225) with 1.
// When its time is up it dives at someone and blows up (22226). `[etc motion]`: 1 and 2 are the dive, 3 to 8 the gun pointed
// down further and further, 9 the jets while it stays and 14 while it attacks.
fn buff_start(me) { me.wear(9, 1); }

fn buff_tick(me) {
    let m = me.master;
    let mine = m != () && m.level_of("robottempester") > 0;
    let life = if mine { m.info_of("robottempester", 5) } else { 15000 };
    if !me.alive || me.recall("boom") > 0 { return this.goes_off(me, m, mine); }
    if this.diving == true {
        if me.act_number < 0 { me.act(1); }
        if me.z > 5 && me.age < life + 2500 { return; }
        return this.goes_off(me, m, mine);
    }
    if me.age > life { return this.dive(me, m, mine); }
    if this.begins(me) {
        this.left = if me.attack_number == 0 { if mine { m.fixed_of("robottempester", 1) } else { 5 } } else { if mine { m.fixed_of("robottempester", 3) } else { 2 } };
        this.next = if me.attack_number == 0 { 260.0 } else { 440.0 };
        this.away = false;
        me.effect(14, 1);
        if me.attack_number == 0 {
            this.bend = this.aim(me);
            let n = (this.bend / 15).round().to_int();
            if n > 0 { me.play("etc", 2 + min(6, n)); }
        } else {
            me.sound("TEMPESTER_HATCH_OPEN");
            me.rest(1, if mine { m.fixed_of("robottempester", 5) } else { 5000 });
        }
    }
    if me.attack_number < 0 || this.away == true || this.time < this.next { return; }
    if this.left <= 0 {
        // These motions wait in a frame of ten seconds until it is done.
        this.away = true;
        return me.set_frame(me.frames - 1);
    }
    this.left -= 1;
    let given = #{ hers: true, target: me.target };
    if m != () { given.by = m; }
    if me.attack_number == 0 {
        this.next += if mine { m.fixed_of("robottempester", 0) } else { 150 };
        let turn = this.bend * PI() / 180;
        let at = [10 + 45 * turn.cos(), 68 - 45 * turn.sin()];
        me.effect("monster/gunner/robot/tempesteratani/effectgunshoot", 1, at[0], -at[1]);
        me.sound("TEMPESTER_GATLING");
        given.bend = this.bend;
        if m != () { given.power = m.info_of("robottempester", 1); }
        me.make(22224, at[0], 0, at[1], given);
    } else {
        me.sound("TEMPESTER_MISSILE");
        given.side = if this.left % 2 == 0 { -1 } else { 1 };
        if m != () { given.blast = m.info_of("robottempester", 2); }
        me.make(22225, -15, 0, 90, given);
        this.next += 150;
    }
}

// How far down its target is from its gun, in degrees.
fn aim(me) {
    let foe = me.target;
    if foe == () { return 45.0; }
    let far = max(1.0, abs(foe.x - me.x) - 10);
    let deep = me.z + 68 - (foe.z + foe.height / 2);
    max(0.0, min(90.0, (deep / far).atan() * 180 / PI()))
}

fn dive(me, m, mine) {
    this.diving = true;
    me.act(1);
    me.wear(2, 1);
    me.sound("TEMPESTER_RUSH");
    me.hover(false);
    let foe = me.target;
    let speed = if mine { m.fixed_of("robottempester", 4) } else { 400 };
    let way = if foe == () { [150.0, 0.0] } else { me.face(foe); [(foe.x - me.x) * me.ahead, foe.y - me.y] };
    let far = max(1.0, (way[0] * way[0] + way[1] * way[1] + me.z * me.z).sqrt());
    me.move_at(way[0] / far * speed, way[1] / far * speed, -me.z / far * speed);
    me.gravity(0);
    me.strike(0);
    if mine { me.power(m.info_of("robottempester", 3)); }
}

fn goes_off(me, m, mine) {
    if this.burst == true { return; }
    this.burst = true;
    let given = #{};
    if m != () { given = #{ by: m, power: m.info_of("robottempester", 4) }; }
    me.make(22226, 0, 0, 20, given);
    me.burst("monster/gunner/robot/particle/tempesterboom.ptl", 0, 0, 20);
    me.sound("TEMPESTER_DIE");
    me.fade(0);
}
