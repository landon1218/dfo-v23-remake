// Sword Storm: swords rain down around an enemy group, then one after the other is drawn and used.
fn start(me) {
    me.armor("unbreakable");
    switch me.stage {
        0 => {
            me.stop();
            me.play("etc", 75);
            me.effect("hundredsword/ready", 1);
            this.home = [me.x, me.y, me.left];
            this.n = 0;
        }
        1 => {
            // From sword to sword, ever faster.
            let faster = lerp(me.fixed(1), me.fixed(2), this.n, me.fixed(3) - 1) / 100;
            let sword = this.swords[this.n];
            let kind = sword.kind;
            me.play("etc", 81 + kind);
            me.pace("fixed");
            me.haste(faster);
            me.gravity(0);
            // He appears at the sword and cuts through the middle.
            me.scene("hundredsword/dust", 0, 0, 0);
            me.shift_to(sword.x, sword.y);
            me.set_height(sword.z);
            me.face(sword.x < this.middle);
            for one in me.made(20051) { one.remember("used", this.n + 1); }
            me.effect("hundredsword/weaponslash" + (kind + 1) + "normal", 1);
            if kind == 4 { me.effect("hundredsword/weaponslash5dodge", 2); }
            me.weapon_sound(0);
            this.around(me, me.info(1) * 0.5, false);
            this.n += 1;
        }
        _ => {
            me.set_height(0);
            me.shift_to(this.home[0], this.home[1]);
            me.face(this.home[2]);
            me.play("etc", 86);
            me.strike(62);
            me.power(me.info(2));
            me.flash([320, 100, 50, 150, 255, 255, 255]);
        }
    }
}

// Where the two dozen swords stand and hang: one in the ground, one in the air, all around the middle.
fn scatter(me) {
    this.swords = [];
    let way = if this.home[2] { -1 } else { 1 };
    this.middle = this.home[0] + way * me.fixed(0);
    for n in 0..24 {
        let side = if n % 4 < 2 { -1 } else { 1 };
        this.swords.push(#{
            kind: me.pick(5), x: this.middle + side * me.random(50, 190), y: this.home[1] + me.random(-45, 45),
            z: if n % 2 == 0 { 0 } else { me.random(60, 130) },
        });
    }
}

// Everyone around the middle of the storm is struck.
fn around(me, power, hard) {
    let way = if this.home[2] { -1 } else { 1 };
    let x = (this.home[0] + way * me.fixed(0) - me.x) * me.ahead;
    me.make(20051, x, this.home[1] - me.y, 0, #{ power: power, hard: hard, reach: 230 });
}

fn frame(me, n) {
    if me.stage == 0 && n == 8 {
        this.scatter(me);
        for i in 0..24 {
            let sword = this.swords[i];
            me.make(20051, (sword.x - me.x) * me.ahead, sword.y - me.y, 0, #{
                sword: i + 1, kind: sword.kind, high: sword.z, from: [me.x, me.y, 90], after: i * 30,
            });
        }
    }
    if me.stage == 0 && n == 18 {
        this.around(me, me.info(0), true);
        me.shake(8, 500);
    }
    if me.stage == 2 && n == 2 {
        me.effect("hundredsword/finishslash", 1);
        me.effect("hundredsword/finishflash", 2);
        me.effect("hundredsword/finishfloor", -1);
        for i in 1..=4 { me.effect("hundredsword/finishcircle" + i, i + 2); }
        me.burst("character/swordman/effect/particle/hundredswordfinish.ptl", 180, 20, 0);
        me.shake(10, 800);
    }
}

fn over(me) {
    if me.stage == 0 || (me.stage == 1 && this.n >= 24) { me.enter(me.stage + 1); }
    else if me.stage == 1 { me.enter(1); }
    else { me.done(); }
}
