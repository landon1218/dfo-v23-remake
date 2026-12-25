// Super Armor: blows do not stop her for a while, and her body is harder. Columns: 0 how long, 1 physical defense of
// gear, 2 vitality. Fixed: 0 slower moving in percent.
fn start(me) {
    if !this.spell(me, 300) { return; }
    me.armor_for("super", me.info(0));
    me.boost("super armor", me.info(0), #{
        equipment_physical_defense: me.info(1), vitality: me.info(2), move_speed: this.share(-me.fixed(0)),
    });
    me.sound("FT_SUPERARMOR");
    me.sound("BUFF_SUPERARMOR");
}

fn over(me) { this.after_spell(me); }
