// The light of Sun Burst (23015) with its five layers: two over her, three under her (client 005cffc0).
fn start(me) {
    for n in 1..=2 { me.effect("passiveobject/character/mage/animation/sunburstlayer" + n, n); }
    for n in 3..=5 { me.effect("passiveobject/character/mage/animation/sunburstlayer" + n, n - 6); }
    me.sound("SUN_BURST");
}
