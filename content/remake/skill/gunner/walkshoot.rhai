// Moving Shot: with both guns out he walks as he likes and shoots with the attack key.
// Columns: 0 percent, 1 faster (0.1%), 2 longest time, 3-7 shots by weapon. Fixed: 0-4 hit stop by weapon, 5-9 stun %.
// Motions 25 to 33: both guns up, the left one or the right one shooting, each standing, going ahead and going back.
const USE = ["again"];

fn start(me) {
    this.part = 0;
    this.motion = -1;
    this.left = max(8, me.info(3 + max(0, min(4, me.weapon))));
    this.next = 0.0;
    this.voice(me, "GN_MOVESHOT", "R_FG_MVSHOT");
    let faster = 1 + me.info(1) / 1000.0;
    me.steer(143 * faster, 114 * faster);
    me.last(me.info(2));
    me.cool();
    this.pose(me);
}

fn pose(me) {
    let way = me.way_x * me.ahead;
    let n = 25 + this.part * 3 + if way > 0 { 1 } else if way < 0 { 2 } else if me.way_y != 0 { 1 } else { 0 };
    if n == this.motion { return; }
    this.motion = n;
    me.play("etc", n);
    this.undress(me);
    let what = ["ready", "left", "right"][this.part] + ["stay", "front", "back"][n % 3 - 1 + if n % 3 == 0 { 3 } else { 0 }];
    this.dress(me, "walkshoot/" + this.own(me, "", "at") + "body" + what, 1, 0, 0);
}

fn tick(me) {
    if me.pressed("jump") { return me.done(); }
    this.pose(me);
    if me.age < this.next || !(me.holds("attack") || me.pressed("attack")) { return; }
    this.left -= 1;
    this.next = me.age + me.gun("delay") / me.attack_speed / 2;
    this.part = if this.part == 1 { 2 } else { 1 };
    this.pose(me);
    let w = max(0, min(4, me.weapon));
    me.shoot("auto", #{ percent: me.info(0), hand: this.part == 1 });
    me.effect("walkshoot/shoot" + this.part, 1, 0, 0);
    if this.left <= 0 { me.done(); }
}

fn over(me) { if me.age >= me.info(2) { me.done(); } else { me.set_frame(0); } }
fn leave(me) { this.undress(me); }
