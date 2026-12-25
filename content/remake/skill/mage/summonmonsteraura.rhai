// Summoned Creature Aura: those she has summoned are stronger near her.
// Columns: 0 how wide it reaches, 1 attack and 2 defense in 0.1%.
const AREA = "summonmonsterauraarea";
const MARK = "character/mage/effect/animation/summonmonsteraura";

fn buff_tick(me) {
    if !me.every(300) { return; }
    let reach = me.info(0) / 2;
    let about = 0;
    for sum in me.made(0) {
        if sum.is_object { continue; }
        let near = abs(sum.x - me.x) <= reach && abs(sum.y - me.y) <= reach;
        if near {
            about += 1;
            sum.boost("summonmonsteraura", 600, #{
                equipment_physical_attack: this.share(me.info(1) / 10),
                equipment_magical_attack: this.share(me.info(1) / 10),
                equipment_physical_defense: this.share(me.info(2) / 10),
                equipment_magical_defense: this.share(me.info(2) / 10),
            });
        }
        // Its marks come and go with it.
        if near == (sum.recall("in the aura") > 0) { continue; }
        sum.remember("in the aura", if near { 1 } else { 0 });
        if near { sum.wear(global::MARK + 2, -1); sum.effect(global::MARK + 1, 1); } else { sum.drop(global::MARK + 2); }
    }
    if (about > 0) == (this.seen == true) { return; }
    this.seen = about > 0;
    if this.seen { me.wear(global::AREA, -5); } else { me.drop(global::AREA); }
}
