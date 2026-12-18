// Mark the Target! paint ball (23018): flies forward, hits and marks the target with a visual cue and provocation.
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    me.plus(this.plus);
    me.move_at(460, 0, 0);
    me.last(this.life);
}

fn hit(me, foe) {
    foe.effect("character/mage/effect/animation/targetit", 1);
    foe.boost("targetit", this.mark_ms, #{ equipment_physical_defense: -50, equipment_magical_defense: -50 });
    me.done();
}

fn over(me) { me.done(); }
