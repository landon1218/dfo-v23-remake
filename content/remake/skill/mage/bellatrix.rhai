// Teana Transformation: four Chasers whirl round her as she rises, and Teana (remake/form/teana.etc) comes down. Until
// her time is over or she has taken too much she has blows of her own, and all Chasers are hers.
// Skill alone, also out of a basic attack, is Sky Toss; back, ahead and Skill is Broad Swing.
// Columns: 0 duration, 1 what she can take, 2 defence, 3 attack speed, 4 move speed, 5 jump, 6-8 power of the three
// basic attacks, 9 of the running one, 10 of the one in a jump, 11 of a Chaser, 12-13 power and lift of Sky Toss,
// 14 power of Broad Swing, 15 of its blast (23024). Fixed: 0 how many Chasers it takes, 1 how often the running attack
// strikes, 2-3 how long Sky Toss and Broad Swing rest, 4 how long a Chaser stays, 5 the shortest time she stays, 6 how
// long she is safe after coming down, 7-10 speed and slowing of Sky Toss, plain and with ahead held.
const RISE = 1;
const DOWN = 2;
const TOSS = 3;
const SWING = 4;
const FX = "bellatrix/";

fn ready(me) { !me.lingers("bellatrix") && this.chasers(me).len >= me.fixed(0) }

fn start(me) {
    let move = me.recall("teana move");
    me.remember("teana move", 0);
    if move > 0 { return me.enter(move.to_int()); }
    switch me.stage {
        0 => {
            me.play("etc", 18);
            me.stop();
            me.invincible(5000);
            me.sound("WZ_TEANA");
            me.sound("TEANA_CHANGE_01");
            me.effect(global::FX + "changecast", 1);
            me.pour("bellatrixspiral", 0, 0, 0);
            me.effect(global::FX + "floor1", -1);
            me.wear(global::FX + "floor2", -1);
            me.remember("teana ring", 1);
        }
        global::RISE => {
            me.play("etc", 19);
            me.sound("TEANA_CHANGE_02");
            me.effect(global::FX + "changeup1", 1);
            me.effect(global::FX + "changeup2", 1);
        }
        global::DOWN => {
            me.stem("bellatrixspiral");
            me.remember("teana ring", 0);
            me.take_form("teana");
            me.linger(me.info(0));
            me.play("etc", 102);
            me.leap(0);
            me.shake(10, 350);
        }
        global::TOSS => {
            me.play("etc", 100);
            let ahead = if me.holds("forward") { 2 } else { 0 };
            me.slide(me.fixed(7 + ahead), me.fixed(8 + ahead));
            me.strike(21);
            me.power(me.info(12));
            me.raise(me.info(13));
            me.effect(global::FX + "upper", 1);
            me.sound("WZ_TEANA_FLY_ATK");
            me.sound("TEANA_FLYATK");
        }
        _ => {
            me.play("etc", 101);
            me.stop();
            me.strike(22);
            me.power(me.info(14));
            me.effect(global::FX + "swing1", 1);
            me.effect(global::FX + "swing2", 1);
            me.sound("WZ_TEANA_WIDE_ATK");
            me.sound("TEANA_ATK_01");
        }
    }
}

fn tick(me) {
    if me.stage == 0 && this.took != true && me.age > 1000 {
        // The Chasers go into her.
        this.took = true;
        let given = 0;
        for orb in this.chasers(me) {
            if given >= me.fixed(0) { break; }
            given += 1;
            orb.remember("gather x", 0);
            orb.remember("gather z", me.tuned("btx chaser gather height"));
            orb.remember("gather", 1);
        }
        me.last(me.age + 400);
    }
    // She goes up and comes down again with her own weight.
    if me.stage == global::RISE {
        let high = me.tuned("btx up height") * min(1.0, me.age / 500);
        me.set_height(high);
        if me.age > 1900 && this.flashed != true {
            this.flashed = true;
            me.flash([0, 100, 300, 80, 255, 255, 255]);
            me.effect(global::FX + "changeupflash1", 1, 0, 0);
            me.burst("character/mage/effect/particle/bellatrixglass.ptl", 0, 0, 0);
        }
    }
    if me.stage == global::DOWN && me.z <= 0 && this.landed != true && me.age > 60 {
        this.landed = true;
        me.resume();
        me.invincible(me.fixed(6));
        me.set_frame(2);
        me.effect(global::FX + "floor3", -1);
        me.burst("character/mage/effect/particle/bellatrixexp.ptl", 0, 0, 0);
    }
}

fn frame(me, n) {
    if me.stage != global::SWING || n != 4 { return; }
    me.sound("FIRE_EXPLOSION_CREATE");
    me.make(23024, 130, 0, 30, #{ power: me.info(15) });
}

fn hit(me, foe) {
    foe.scene("character/mage/effect/animation/bellatrix/hit", 0, 1, foe.height / 2);
    if me.stage == global::SWING { foe.scene("character/mage/effect/animation/bellatrix/swingspark", 0, 1, foe.height / 2); }
}

fn over(me) {
    if me.stage == 0 { if this.took == true { me.enter(global::RISE); } else { me.pause(); } }
    else if me.stage == global::RISE { me.enter(global::DOWN); }
    else if me.stage == global::DOWN && this.landed != true { me.pause(); }
    else { me.done(); }
}

fn leave(me) {
    me.remember("teana ring", 0);
    me.drop(global::FX + "floor2");
    me.stem("bellatrixspiral");
    if me.stage < global::DOWN { me.invincible(0); }
}

fn buff_start(me) {
    this.left = me.info(1);
    this.rests = [0.0, 0.0];
    this.ways = [0, 0];
    me.boost("teana", 0, #{
        equipment_physical_defense: me.info(2), attack_speed: me.info(3), move_speed: me.info(4), jump_power: me.info(5),
    });
    me.wear(global::FX + "floorring", -1);
    // What Chasers there are become hers.
    for orb in this.chasers(me) {
        let slot = orb.recall("slot");
        let size = orb.recall("size");
        orb.remember("gone", 1);
        orb.fade(0);
        me.make(23037, 0, 0, 60, #{ life: me.fixed(4), worth: me.info(11) * size / 100, size: size, slot: slot.to_int() });
    }
}

fn buff_tick(me) {
    me.armor_for("super", 100);
    for n in 0..2 { this.rests[n] -= 1000.0 / 60; }
    if me.way_x != 0 && me.way_x != this.way {
        this.ways = [this.ways[1], me.way_x];
        this.since = me.age;
    }
    this.way = me.way_x;
    // Her blows have powers of their own.
    let n = me.attack_number;
    let blow = if me.doing("attack") { [6, 7, 8][min(n, 2)] } else if me.doing("dash attack") { 9 }
        else if me.doing("jump attack") { 10 } else { -1 };
    if blow != this.blow || me.frame < this.frame {
        this.blow = blow;
        this.struck = 0;
        if blow > 0 {
            let n = blow - 6;
            me.effect(global::FX + ["attack1", "attack2", "attack3", "dashattack", "jumpattack"][n], 1);
            me.sound("R_WZ_TEANA_" + ["ATK", "ATK", "ATK_FIN", "DASHATK", "JUMPATK"][n]);
            me.sound("TEANA_ATK_01");
        }
    }
    this.frame = me.frame;
    if blow > 0 { me.power(me.info(blow)); }
    // Running ahead she strikes more than once.
    if blow == 9 && me.frame >= 3 && this.struck < me.fixed(1) - 1 && me.every(100) {
        this.struck += 1;
        me.again();
    }
    if (me.doing("standing") || blow in 6..9) && me.z <= 0 && me.pressed("skill key") {
        let swing = this.ways[0] == -this.ways[1] && this.ways[1] != 0 && me.age - this.since < 500;
        let which = if swing { 1 } else { 0 };
        if this.rests[which] > 0 { return; }
        this.rests[which] = me.fixed(2 + which);
        me.remember("teana move", if swing { global::SWING } else { global::TOSS });
        me.perform("bellatrix");
    }
}

fn buff_hit(me, foe) { foe.scene("character/mage/effect/animation/bellatrix/hit", 0, 1, foe.height / 2); }

// Too much for her, but not before the shortest time is over.
fn buff_hurt(me, foe, amount) {
    this.left -= amount;
    if this.left <= 0 && me.age >= me.fixed(5) { me.stop_lingering(); }
}

fn buff_end(me) {
    me.leave_form("teana");
    me.unboost("teana");
    me.drop(global::FX + "floorring");
    me.effect(global::FX + "returnflash", 1);
    me.sound("TEANA_CHANGE_MAGE");
    for orb in me.made(23037) { orb.fade(200); }
}
