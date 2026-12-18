// Summoned Creature Aura: passive aura boosting nearby ally summons' attack and defense.
// Columns: 0 range px, 1 attack+ (0.1%), 2 defense+ (0.1%).
fn buff_tick(me) {
    if !me.every(500) { return; }
    let r = me.info(0) / 2;
    let atk = this.share(me.info(1) / 10);
    let def = this.share(me.info(2) / 10);
    for sum in me.made(0) {
        if !sum.is_object && abs(sum.x - me.x) <= r {
            sum.boost("summonmonsteraura", 800, #{
                equipment_physical_attack: atk,
                equipment_magical_attack: atk,
                equipment_physical_defense: def,
                equipment_magical_defense: def,
            });
        }
    }
}
