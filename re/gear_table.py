"""Writes content/remake/monster/gear.etc: which gear the monsters wear whose files don't say.
The original's code dressed them. Every piece was given to the monster whose motions have the same numbers of frames
(re/gear_match.py) and whose picture it completes (re/monster_look.py)."""
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
HEAD = """// What the monsters wear whose own files don't say: monsters, then their gear. The original's code dressed them;
// re/gear_table.py tells how each piece found its owner.
// Numbers after a piece fill the holes in the names of its pictures. A monster with an `[equipment]` of its own is not looked up.
[gear]
"""
parts = lambda folder, names: [f"{folder}/{n}" for n in names.split()]
expeller = lambda n, more="": parts(f"soldier/{n}expeller", " ".join(
    f"{n}expeller{p}" for p in ("glow head headend leftarm leg rightarm " + more).split()))
golem = lambda n, p="st": parts(f"golem/{n}", " ".join(p + x for x in ("head", "leftarm", "leg", "rightarm")))
magma = lambda n, p: parts(f"magma/{n}", " ".join(p + x for x in ("arm", "belly", "head", "leg1", "leg2")))
# The numbers fill the holes in the names of the pictures: `guard/leg%02d%02d.img`.
guard = lambda n: ["soldier/guard/guardglow", "soldier/guard/guardhandle"] + parts("soldier/guard", " ".join(
    f"{p}=0:{n}" for p in "guardhead guardhead2 guardleg guardshield guardweapon".split()))
ivan = lambda pieces, n: parts("goblin", " ".join(f"krazyivan_{p}={i}:{n}" for i, p in enumerate(pieces.split())))
kagel = lambda n: parts(f"goblin/skycastle/{n}", "belt face hair pants wrist")
TABLE = [
    ("babydragon/babydragon", ["babydragon/babydragon"]),
    ("casillas/casillas", ["casillas/casillas"]),
    ("dendroid/dendroid", ["dendroid/dendroid"]),
    ("dendroid/goliden", ["dendroid/goliden"]),
    ("dendroid/rodinglo", ["dendroid/rodinglo"]),
    ("draconian/lakius draconian/tower_lakius draconian/aurahunter_sius", ["draconian/lakius/armor"]),
    ("drake/drake", ["drake/drake_glow"]),
    ("ghoul/ghoulmorgan", ["ghoul/ghoulmorgan/ghoulthrowerclothes"]),
    ("magma/oilsellerolrek", parts("ghoul/ghouloilsellerolrek", "backpack_-100 backpack_100")),
    ("golem/stonegolem", golem("st")),
    ("golem/stoneblade_razor", golem("sg")),
    ("golem/bronzegolem", golem("br")),
    ("golem/claygolem", golem("cl")),
    ("golem/goldgolem", golem("gd")),
    ("golem/platany", golem("gd", "pt") + ["golem/gd/pthorn"]),
    ("hunter/hunter hunter/tower_hunter hunter/transformhunter hunter/warroom_champion_hunter "
     "hunter/warroom_super_champion_hunter", parts("hunter/ha", "blindfold clothes horn")),
    ("hunter/alex hunter/alex_2 hunter/chaos_alex hunter/warroom_boss_alex hunter/warroom_super_champion_alex",
     parts("hunter/hm", "clothes hair horn")),
    ("hunter/master", parts("hunter/hh", "claws clothes hair horn")),
    ("lordoflight/lordoflight", parts("lordoflight/lol", "armor glow wing")),
    ("magma/atlas magma/bossatlas magma/summon_atlas", magma("atlas", "atlas")),
    ("magma/goliath magma/bossgoliath magma/summon_goliath", magma("goliath", "goliath")),
    ("magma/incompletegoliath", magma("incompletegoliath", "incgoliath")),
    ("magma/titan magma/bosstitan magma/summon_titan", magma("titan", "titan")),
    ("skeleton/culadskeleton", parts("skeleton", "culadskeletonclothes culadskeletonshield culadskeletonsword-sita culadskeletonsword-ue")),
    ("skeleton/hydeskeleton", parts("skeleton", "hydeskeletonclothes hydeskeletonsword-sita hydeskeletonsword-ue")),
    ("skeleton/skullkane", parts("skeleton", "skullkaneclothes skullkanesword-sita skullkanesword-ue")),
    ("skeleton/szakskeleton", parts("skeleton", "szakskeletonclothes")),
    ("skeleton/zakasiyaskeleton", parts("skeleton", "zakasiyaskeletonsword-sita zakasiyaskeletonsword-ue")),
    ("skeleton/stoneskeleton", ["skeleton/stoneskeleton"]),
    ("soceress/flamesoceress soceress/chaos_flamesoceress soceress/vinoshu", parts("soceress", "acc01 cloth01 hair01 overhair01 overweapon01 weapon01")),
    ("soceress/icesoceress soceress/chaos_icesoceress soceress/summon_icesoceress soceress/keraha",
     parts("soceress", "acc02 cloth02 hair02 weapon02")),
    ("soceress/luis", parts("soceress", "luis_acc01 luis_cloth01 luis_hair01 luis_weapon01 luis_weapon02")),
    ("soldier/expeller soldier/summon_expeller", expeller("")),
    ("soldier/axeexpeller", expeller("axe")),
    ("soldier/axionexpeller", expeller("axion", "leftarmhandle")),
    ("soldier/heavenexpeller", expeller("heaven", "leftarmhandle")),
    ("soldier/legionexpeller", expeller("legion")),
    ("soldier/sandorexpeller", expeller("sandor")),
    ("soldier/tinswordmanexpeller", expeller("tsm")),
    ("soldier/guard_fire", guard(0)),
    ("soldier/guard_ice", guard(1)),
    ("soldier/guard_block soldier/summon_guard_block", guard(2)),
    ("soldier/guard_light", guard(3)),
    ("soldier/guard_wind", guard(4)),
    ("soldier/hammerking", parts("soldier/hammerking", "cloak1 cloak2 head1 head2 leg shield weapon")),
    ("spikeking/spikeking", parts("spikeking", "spikeking_acc spikeking_clothes spikeking_glow spikeking_hair")),
    ("goblin/bombkagel goblin/bombkagelland goblin/warroom_fastbombkagel", kagel("bombkagel")),
    ("goblin/surikenkagel goblin/surikenkagelland", kagel("surikenkagel")),
    ("goblin/bullseye", kagel("bullseye")),
    ("goblin/prag", parts("goblin", "acc2 gcc1 hcc3-3 tcc2-3")),
    ("goblin/goblinhodor", parts("goblin", "acc9 acc9-2 acc9-3 bcc9 hcc9 weapon9")),
    ("goblin/kinol goblin/tower_kinol goblin/warroom_boss_kinol", parts("goblin", "acc1 hcc1 lkinolpants weapon03-2")),
    ("goblin/bunkerworker", parts("goblin", "acc1 gcc1 hcc1 weapon03")),
    ("goblin/flaghillgab", parts("goblin", "acc3-2 bcc1 gcc1-3 tcc1")),
    ("goblin/flagseagab goblin/snowmountain_flagseagab", parts("goblin", "acc3 bcc1 gcc1-3 tcc1")),
    ("goblin/goblintaskmaster goblin/transformgoblintaskmaster goblin/warroom_goblintaskmaster "
     "goblin/warroom_champion_goblintaskmaster goblin/warroom_super_champion_elitegoblin",
     parts("goblin", "acc1 gcc1-2 hcc1 weapon03")),
    ("goblin/goblinthrowertaskmaster goblin/warroom_goblinthrowertaskmaster goblin/warroom_champion_goblinthrowertaskmaster",
     parts("goblin", "acc2 gcc1-2 hcc3 tcc2")),
    ("goblin/goblinkrazyivan goblin/summon_goblinkrazyivan", ivan("coat1 coat2 bomb", 0)),
    ("goblin/goblinkrazyivancaptain", ivan("coat1 coat2 bomb bomb2", 1)),
    ("goblin/warroom_boss_kinggalok", parts("goblin", "galokarmor morningstar")),
    ("crimebuffalo/crimebuffaloartifacter", ["crimebuffalo/buffaloartifacterruneblack"]),
    ("dollmaster/claymaster dollmaster/steelmaster dollmaster/stonemaster dollmaster/icedoll_sharedo dollmaster/golemmaster "
     "dollmaster/golemmaster2", ["dollmaster/dollmaster"]),
    ("dollmaster/masterdogri", ["dollmaster/masterdogri"]),
    ("lugaru/lugaru lugaru/kurogaru lugaru/sirogaru lugaru/penril lugaru/gardener_ral", ["lugaru/teeth"]),
    ("lugaru/bloodlugaru", ["lugaru/bloodteeth"]),
    ("lugaru/ciel", ["lugaru/tail", "lugaru/teeth"]),
    ("lugaru/heart", ["lugaru/heart_50up"]),
    ("spirit/lightspirit spirit/summon_lightspirit spirit/tower_lightspirit", ["spirit/light1glow"]),
    ("spirit/magelightspirit", ["spirit/magelightglow"]),
    ("spirit/darkspirit spirit/darkspiritglaia spirit/magedarkspirit spirit/summon_darkspirit spirit/tower_darkspirit",
     ["spirit/magedarkglow"]),
    ("spirit/firespirit spirit/firespiritofbraze spirit/magefirespirit spirit/summon_firespirit spirit/tower_firespirit",
     ["spirit/magefireglow"]),
    ("spirit/waterspirit spirit/snowmountain-waterspirit spirit/magewaterspirit spirit/summon_waterspirit "
     "spirit/tower_waterspirit", ["spirit/magewaterglow"]),
    ("spirit/lighthigherspirit spirit/magelighthigherspirit", ["spirit/magelighthigherglowdown", "spirit/magelighthigherglowup"]),
    ("spirit/darkhigherspirit spirit/magedarkhigherspirit", ["spirit/magedarkhigherglow", "spirit/magedarkhigherweapon"]),
    ("spirit/firehigherspirit spirit/magefirehigherspirit", ["spirit/magefirehigherglow"]),
    ("spirit/waterhigherspirit spirit/magewaterhigherspirit", ["spirit/magewaterhigherglow"]),
    ("statue/statue", ["statue/backlight"]),
    ("tau/tauarmy", parts("tau", "hair01 horn01 weapon01")),
    ("tau/tauguard", parts("tau", "armlet01 hair02 horn01 tattoo01 wrap01 weapon01")),
    ("tau/tauassaulter tau/tauassaulter_2", parts("tau", "armlet01 hair02 horn02 tattoo01 wrap01 weapon03")),
    ("tau/taubeast tau/transformtaubeast", parts("tau", "hair-beast horn-beast tattoo02 weapon02")),
    ("tau/rock_moud", parts("tau", "horn02 wrap02")),
    ("tau/shauta", parts("tau", "tangasacc01 tangashair01 tattoo01 wrap01 weapon03")),
    ("tau/taucaptain", parts("tau", "captainarmlet captainhair captainhorn captaintatoo captainwrap captainweapon")),
    ("tau/taumetacow", parts("tau", "metacowaxe metacowlight")),
]
if __name__ == "__main__":
    if len(sys.argv) > 1:  # one look of each, for monster_look.py
        print("\n".join(f"{mobs.split()[0]}.mob+" + ",".join(g.partition("=")[0] + ".equ" + "".join(g.partition("=")[1:]) for g in gear) for mobs, gear in TABLE))
        sys.exit()
    out = HEAD
    for mobs, gear in TABLE:
        for f in mobs.split(): assert os.path.isfile(f"{HERE}/pvf/monster/{f}.mob"), f
        out += "".join(f"`monster/{m}.mob`\n" for m in mobs.split())
        for g in gear:
            file, _, numbers = g.partition("=")
            assert os.path.isfile(f"{HERE}/pvf/equipment/monster/{file}.equ"), g
            out += f"\t`monster/{file}.equ`" + "".join(f" {n}" for n in numbers.split(":") if n) + "\n"
    with open(f"{HERE}/../content/remake/monster/gear.etc", "w", encoding="utf-8", newline="\n") as f: f.write(out + "[/gear]\n")
