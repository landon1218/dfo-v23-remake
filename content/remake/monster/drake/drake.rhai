// The dragon Spirazzi (1010), of whom only the head is there. The numbers in her `[int data]` say how far off her breath
// begins and her chains strike if nobody is there (0, 8), how long the breath goes on (1), from how near on it goes ahead
// and not aside (2), how often one chain follows another (3), of what level and how many the victims are that she calls
// (4, 14), how long nothing hurts her then (15) and how long she is defenceless after it (16), and where each of three
// chains starts, seen from where it strikes (9 to 13). When she calls them, what the roar does, that one blow does half as
// much again to the defenceless and that six chains follow each other is a guess.
fn buff_tick(me) {
    this.begins(me);
    if me.act_number == 2 { this.call_victims(me); return; }
    let n = me.attack_number;
    if n < 0 { this.calls(me); return; }
    if n == 1 {
        if this.at(me, 5) {
            me.effect(3, 1);
            me.shake(6, 2500);
            for foe in me.foes_round(1000) { me.afflict(foe, "stun", [30, me.char_level, 1500]); }
        }
    } else if n == 2 {
        this.breathe(me);
    } else if n == 3 && this.at(me, 12) {
        for i in 0..3 { this.chain(me, me.number(11 + i), 0); }
        me.shake(4, 300);
    } else if n == 4 && this.at(me, 12) {
        // Each is aimed when it comes.
        this.chains = 6;
        this.next = 0.0;
    }
    if n == 4 && (this.chains ?? 0) > 0 {
        this.next -= 1000.0 / 60;
        if this.next <= 0 { this.next = me.number(3) * 1.0; this.chains -= 1; this.chain(me, 0, 0); }
    }
}

fn chain(me, aside, after) {
    let foe = me.target;
    let way = if foe == () { [me.number(8) * 1.0, 0.0] } else { this.toward(me, 2000.0) };
    me.fling("monster/drake/particle/chain.ptl", 30511, way[0] + me.number(9), way[1] + aside, me.number(10));
}

fn breathe(me) {
    if this.part == 0 && this.at(me, me.frames - 1) {
        this.part = 1;
        this.time = 0.0;
        me.play("etc", 0);
        let foe = me.target;
        let way = if foe == () { [me.number(0) * 1.0, 0.0] } else { this.toward(me, 1500.0) };
        way[0] = max(150.0, way[0]);
        me.make(30395, way[0], way[1], 0, #{ ahead: way[0] <= me.number(2), life: me.number(1) });
    } else if this.part == 1 {
        // The head follows the fire: its fifteen pictures lie side by side.
        me.set_frame(min(me.frames - 1, (this.time / me.number(1) * me.frames).floor().to_int()));
        if this.time >= me.number(1) { this.part = 2; me.play("etc", 1); }
    }
}

// At two thirds and at one third of her health.
fn calls(me) {
    let share = me.hp / me.hp_max;
    let due = if share < 0.34 { 2 } else if share < 0.67 { 1 } else { 0 };
    if due <= (this.called ?? 0) || me.target == () { return; }
    if me.act(2) { this.called = due; this.sent = false; }
}

fn call_victims(me) {
    if this.sent == true || me.frame < 6 { return; }
    this.sent = true;
    me.shake(5, 800);
    me.invincible(me.number(15));
    for n in 0..me.number(14) {
        me.summon(1011, me.number(4), me.random(150, 900), me.random(-120, 120), 0);
    }
    me.boost("defenceless", me.number(15) + me.number(16), #{ equipment_physical_defense: "-50%", equipment_magical_defense: "-50%" });
}
