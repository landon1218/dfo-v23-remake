// Hand Cannon Mastery: boosts draw speed and physical attack % when wielding a Hand Cannon (weapon 4).
// Columns: 0 draw speed+ (0.1%), 1 phys attack+ (0.1%).
fn passive(me) {
    if me.weapon != 4 { return; }
    me.gift(#{ gun_draw: me.info(0) / 10, equipment_physical_attack: this.share(me.info(1) / 10) });
}
