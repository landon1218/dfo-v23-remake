// Aracloso (422). Attack 0 spits a web (30100), 1 sends out four missiles (30200), 2 and 5 are a leap at which she rolls
// (`[etc motion]` 1, 2), 3 calls spiders, 4 is a burrow (3) from which her legs come up (4, 5). `[int data]`: she burrows
// once she has lost so much (0) within so many ms (1). Which spiders she calls (421) and how many is a guess.
fn buff_tick(me) {
    this.begins(me);
    this.watch_wounds(me);
    let n = me.attack_number;
    if n == 0 {
        if this.at(me, 0) { me.effect(0, 1); }
        if this.at(me, 2) { me.fling("monster/spider/particle/web.ptl", 30100, 70, 1, 30); }
    } else if n == 1 {
        if this.at(me, 2) {
            for i in 1..=4 { me.fling("monster/spider/particle/bossmissile" + i + ".ptl", 30200, 0, 1, 40); }
        }
    } else if n == 2 || n == 5 {
        this.roll(me, if n == 2 { 2200 } else { 700 });
    } else if n == 3 {
        if this.at(me, 3) && me.made(421).len < 6 {
            for i in 0..3 { me.summon(421, me.char_level, me.random(-150, 150), me.random(-60, 60), 0); }
        }
    } else if n == 4 {
        this.burrow(me);
    }
}

fn roll(me, ms) {
    if this.part == 0 {
        if this.at(me, 1) { this.leap(me, 200, 0.7); }
        if this.air == true && me.rising < 0 {
            this.part = 1;
            this.time = 0.0;
            me.play("etc", 1);
            me.strike(0);
        }
    } else if this.part == 1 {
        if this.lands(me) { me.shake(5, 300); }
        if this.air == true { return; }
        me.slide(280, 0);
        // From wall to wall, striking anew now and then.
        if me.blocked { me.turn_round(); }
        if this.time % 500 < 1000.0 / 60 { me.again(); }
        if this.time >= ms { this.part = 2; me.stop(); me.disarm(); me.play("etc", 2); }
    }
}

fn watch_wounds(me) {
    let lost = (this.hp ?? me.hp) - me.hp;
    this.hp = me.hp;
    this.clock = (this.clock ?? 0.0) + 1000.0 / 60;
    if this.wounds == () { this.wounds = []; }
    if lost > 0 { this.wounds.push([this.clock, lost]); }
    while !this.wounds.is_empty() && this.wounds[0][0] < this.clock - me.number(1) { this.wounds.shift(); }
    if this.wounds.is_empty() || me.attack_number == 4 { return; }
    let sum = 0.0;
    for one in this.wounds { sum += one[1]; }
    if sum >= me.number(0) && me.attack(4) { this.wounds = []; }
}

fn burrow(me) {
    if this.part == 0 && this.at(me, me.frames - 1) {
        this.part = 1;
        this.time = 0.0;
        me.invincible(1300);
    } else if this.part == 1 && this.time > 1000 {
        // Up again where her prey is.
        this.part = 2;
        let way = this.toward(me, 500.0);
        me.shift(way[0], way[1]);
        me.play("etc", 4);
        me.strike_as("attack", 0);
        me.shake(8, 500);
    } else if this.part == 1 {
        me.set_frame(me.frames - 1);
    }
}
