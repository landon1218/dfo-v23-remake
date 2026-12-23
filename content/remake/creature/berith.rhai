// Guard: less gets through to its owner for `[int data]` 5 ms.
fn start(me) {
    me.disarm();
    let share = this.values[0];
    me.master.boost("guard", this.numbers[5], #{ physical_cut: share, magical_cut: share });
    me.master.effect("creature/berith/animation/ef_guard", 1);
}
