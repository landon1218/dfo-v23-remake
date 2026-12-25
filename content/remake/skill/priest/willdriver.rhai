// Will Driver: the Monk drives his giant weapon into the ground and fights with his fists as long as it stands there:
// he and his friends in its circle are faster and jump higher, his blows with bare hands are stronger, and Will Mastery
// adds what his kind of weapon gives. Pressed again he takes it back. Skills that need the weapon cannot be used
// meanwhile (`armed` in common.rhai), others only then (`planted`).
// Fixed: 0 to 2 faster on foot, faster blows and higher jumps in 0.1%, 3 how wide the circle is, 4 and 5 how long taking
// it back and resting after that take, 6 to 9 how much stronger each of his four blows is, in percent.
// Code: 00712390 state 0x1b (plant) and 0xa skill 0xd (take back); 0070d7d0 case 0x1b makes object 24002 at (37, 7, 0).
fn start(me) {
    if me.stage == 1 {
        for weapon in me.made(24002) { weapon.done(); }
        me.play("throw", 3);
        me.last(me.fixed(5));
        me.sound("WD_WEAPON");
        me.cool();
        return;
    }
    me.stop();
    this.back = this.planted(me);
    this.driven = false;
    if this.back {
        me.play("throw", 2);
        let ms = me.fixed(4) / me.cast_speed;
        me.within(ms);
        me.last(ms);
        me.casting(ms);
        me.sound("PR_RETAKE");
        return;
    }
    me.play("etc", 12);
    // Its last two frames are only for the weapon once it stands there.
    me.last(570);
    me.sound("PR_DRIVER");
}

fn frame(me, n) {
    if me.stage == 1 || this.back || this.driven || n < 3 { return; }
    this.driven = true;
    let kind = max(0, min(4, me.weapon));
    let mastery = ["willmasterycross", "willmasteryrosary", "willmasterytotem", "willmasteryscythe", "willmasterybattleaxe"][kind];
    let gives = [0, 0, 0];
    if me.level_of(mastery) > 0 { gives = [me.info_of(mastery, 0), me.info_of(mastery, 1), me.info_of(mastery, 2)]; }
    me.make(24002, 37, 7, 0, #{
        kind: kind, gives: gives, radius: me.fixed(3) / 2,
        walk: me.fixed(0), blows: me.fixed(1), jump: me.fixed(2),
    });
    me.linger(0);
    me.cool();
}

fn over(me) { if me.stage == 0 && this.back { me.enter(1); } else { me.done(); } }

fn buff_start(me) { me.take_form("fists"); }

fn buff_tick(me) {
    // The weapon stays behind when he goes on to another room; then he has it back.
    if me.age > 300 && me.made(24002).is_empty() { return me.stop_lingering(); }
    let blow = me.attack_number;
    if blow >= 0 { me.percent(100 + me.fixed(6 + min(blow, 3))); }
}

fn buff_end(me) { me.leave_form("fists"); }
