// What the original keeps in code rather than data. Source: client 006be940, 006c3fb0, 006cfc30.
// Attacks are shots, so there are no combo frames.
[combo frames]
[attack step] 0 0 0 0
// A running attack comes to a halt over this many frames.
[dash attack brake] 8

[guns] `etc/gunnerdefaultguninfo.etc`
// How fast the gun is drawn, and the wait between shots, compared to the file above.
[gun rates] 1 1
// Where aiming looks from: ahead and height. Source: the table at 00d68ff4.
[shoulder] 47 119
// Where bullets leave, as ahead and height for revolver, automatic, musket, hand cannon and bowgun.
[muzzle level] 86 117 87 121 108 122 100 109 75 114
[muzzle low] 80 76 80 79 97 66 92 70 80 76
[muzzle air] 53 64 51 64 66 50 66 52 53 60
// What the first of two hands adds: level, low and in the air. Source: 00d690f0.
[first hand] 38 -7 34 -5 7 7
// The flash at the muzzle for each kind of gun.
[flash] `pistol` `pistol` `musket` `handcannon` `bowgun`

// The clothes shown where no avatar is worn (the *_default.equ files).
[outfit] 47400 48600 49000 49800 50200

// What one hears from the fighter. Source: the fields of each class set in its setup code.
[voice]
`dash attack`	`R_GN_SLIDING`
`hurt`	`R_GN_DMG`
`die`	`R_GN_DIE`
`jump`	`GN_JUMP`
`back step`	`GN_BACK_STEP`
`no mana`	`GN_NOTGOOD`
`cooling down`	`GN_NOTGOOD`
`throw`	`GN_THROW`
[/voice]

// What shows that one has become this sub-class: worn on top of everything else, or specks that rise from this place
// (ahead, before, up) all the time.
[sub-class look]
1	`equipment/character/gunner/growtype/ranger.equ`	0 0 0
2	`equipment/character/gunner/growtype/launcher.equ`	0 0 0
4	`equipment/character/gunner/growtype/spitfire.equ`	0 0 0
1	`character/gunner/effect/particle/ranger.ptl`	0 1 0
[/sub-class look]
