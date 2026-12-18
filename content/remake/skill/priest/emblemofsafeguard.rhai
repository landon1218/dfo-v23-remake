// Emblem of Protection: raises physical/magical defense, vitality, and spirit of allies in range.
// Columns: 0 duration ms, 1 phys def+, 2 mag def+, 3 vit+, 4 spi+, 5 max shared damage.
// Fixed: 0 range diameter, 1 rest after, 2 damage share %. Code: 00712390 state 0xa skill 0x14.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("emblemofsafeguard/cast1", 1);
        me.wear("emblemofsafeguard/cast2", 2);
        me.sound("R_PR_GUARD");
        me.sound("ROL_GET");
        return;
    }
    me.drop("emblemofsafeguard/cast1");
    me.drop("emblemofsafeguard/cast2");
    me.effect("emblemofsafeguard/blast", 1);
    me.sound("EOS_OUT");
    for friend in this.party_near(me, me.fixed(0)) {
        friend.boost("emblemofsafeguard", me.info(0), #{
            equipment_physical_defense: me.info(1),
            equipment_magical_defense: me.info(2),
            vitality: me.info(3),
            spirit: me.info(4),
        });
        friend.effect("emblemofsafeguard/buff", 1);
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) {
    me.drop("emblemofsafeguard/cast1");
    me.drop("emblemofsafeguard/cast2");
}
