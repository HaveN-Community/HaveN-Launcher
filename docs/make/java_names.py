"""WHICH PICTURE OF JAVA IS WHICH PICTURE OF BEDROCK: writes src-tauri/src/java_names.txt for the launcher's converter (java.rs). Only names stand in it, no picture of anybody.
usage: java_names.py <folder> <out>   the folder holds lists of names, made on a Mac with the game:
   java.json       every picture of Java's own pack, several versions together ("block/oak_log", without .png); old.json: those of 1.12 and before ("blocks/log_oak")
   bed.json        every picture of Bedrock's own pack ("blocks/log_oak"); sizes.json: how big its creatures' pictures are; bed_names.json: the names of blocks.json and terrain_texture.json
A LINE OF THE TABLE:  <kind> <java> [<bedrock> ...]    kind: b block, i item, e creature, o anything else (whole paths). No bedrock name: it has the same one. Behind a creature stands how big Bedrock's picture is, "64x32".
                      a <path> <tile> ...  what Bedrock calls the tile of a picture of a block, for those that move (flipbook_textures.json), when it is not the picture's own name
                      f <path>   this one moves in Bedrock's own pack: who puts a still one in its place has to say so"""
import json, re, sys
IN, OUT = sys.argv[1:3]; load = lambda n: json.load(open(f"{IN}/{n}.json")); J, OLD, SIZE, NAMES = set(load("java")), set(load("old")), load("sizes"), load("bed_names")
BED = set(load("bed")) | {"blocks/" + n for n in ("sandstone_normal", "red_sandstone_normal", "rail_normal", "piston_top_normal")} | {"items/book_normal", "items/minecart_normal"}
COLOURS = "black blue brown cyan gray green light_blue light_gray lime magenta orange pink purple red white yellow".split(); bc = lambda c: "silver" if c == "light_gray" else c
WOOD = dict(oak="oak", spruce="spruce", birch="birch", jungle="jungle", acacia="acacia", dark_oak="big_oak"); T = {}; wrong = []
def put(kind, java, *bed):
    """bed: whole paths under textures/"""
    for b in bed:
        if b not in BED: wrong.append((java, b))
    T[kind, java] = [b for b in bed if b in BED]
B = lambda j, *b: put("b", j, *["blocks/" + x for x in b]); I = lambda j, *b: put("i", j, *["items/" + x for x in b]); E = lambda j, *b: put("e", j, *[x if x.startswith("models/") else "entity/" + x for x in b]); O = lambda j, *b: put("o", j, *b)
# ---------------------------------------------------------------- blocks: the same name first, then by rules
for p in sorted(J):
    if p.startswith("block/") and "blocks/" + p[6:] in BED: B(p[6:], p[6:])
for w, b in WOOD.items():
    B(w + "_planks", "planks_" + b); B(w + "_log", "log_" + b); B(w + "_log_top", "log_" + b + "_top"); B(w + "_leaves", "leaves_" + b); B(w + "_sapling", "sapling_" + ("roofed_oak" if w == "dark_oak" else w))
    d = {"oak": "wood"}.get(w, w); B(w + "_door_top", f"door_{d}_upper"); B(w + "_door_bottom", f"door_{d}_lower")
B("iron_door_top", "door_iron_upper"); B("iron_door_bottom", "door_iron_lower"); B("oak_trapdoor", "trapdoor")
for w in ("cherry", "mangrove", "pale_oak", "poplar"): B(w + "_log", w + "_log_side"); B(f"stripped_{w}_log", f"stripped_{w}_log_side")
for w, side in (("crimson", "crimson_log_side"), ("warped", "warped_stem_side")):
    B(w + "_stem", "huge_fungus/" + side); B(w + "_stem_top", "huge_fungus/" + side.replace("side", "top")); B(f"stripped_{w}_stem", f"huge_fungus/stripped_{w}_stem_side"); B(f"stripped_{w}_stem_top", f"huge_fungus/stripped_{w}_stem_top")
    for x in ("planks", "trapdoor"): B(f"{w}_{x}", f"huge_fungus/{w}_{x}")
    B(w + "_door_top", f"huge_fungus/{w}_door_top"); B(w + "_door_bottom", f"huge_fungus/{w}_door_lower"); B(w + "_nylium", w + "_nylium_top")
for c in COLOURS:
    k = bc(c); B(c + "_wool", "wool_colored_" + k); B(c + "_terracotta", "hardened_clay_stained_" + k); B(c + "_glazed_terracotta", "glazed_terracotta_" + k); B(c + "_concrete", "concrete_" + k); B(c + "_concrete_powder", "concrete_powder_" + k)
    B(c + "_stained_glass", "glass_" + k); B(c + "_stained_glass_pane_top", "glass_pane_top_" + k); B(c + "_shulker_box", "shulker_top_" + k); B(c + "_candle", f"candles/{c}_candle"); B(c + "_candle_lit", f"candles/{c}_candle_lit")
B("candle", "candles/candle"); B("candle_lit", "candles/candle_lit"); B("terracotta", "hardened_clay"); B("shulker_box", "shulker_top_undyed")
for j in J:      # (wheat_stage0 is wheat_stage_0 here)
    m = re.fullmatch(r"block/(\w+)_stage(\d)", j)
    if m and f"blocks/{m[1]}_stage_{m[2]}" in BED: B(j[6:], f"{m[1]}_stage_{m[2]}")
for j in J:
    if j.startswith("block/") and "blocks/deepslate/" + j[6:] in BED: B(j[6:], "deepslate/" + j[6:])
for s in ("stone", "andesite", "diorite", "granite"):
    if s != "stone": B(s, "stone_" + s); B("polished_" + s, f"stone_{s}_smooth")
for c, k in (("tube", "blue"), ("brain", "pink"), ("bubble", "purple"), ("fire", "red"), ("horn", "yellow")):
    for dead, end in (("", ""), ("dead_", "_dead")): B(f"{dead}{c}_coral", f"coral_plant_{k}{end}"); B(f"{dead}{c}_coral_block", f"coral_{k}{end}"); B(f"{dead}{c}_coral_fan", f"coral_fan_{k}{end}")
for f, b in dict(allium="flower_allium", azure_bluet="flower_houstonia", blue_orchid="flower_blue_orchid", cornflower="flower_cornflower", dandelion="flower_dandelion", lily_of_the_valley="flower_lily_of_the_valley", oxeye_daisy="flower_oxeye_daisy",
                 poppy="flower_rose", wither_rose="flower_wither_rose", orange_tulip="flower_tulip_orange", pink_tulip="flower_tulip_pink", red_tulip="flower_tulip_red", white_tulip="flower_tulip_white").items(): B(f, b)
for f, b in dict(large_fern="fern", tall_grass="grass", peony="paeonia", rose_bush="rose", lilac="syringa", sunflower="sunflower").items(): B(f + "_bottom", f"double_plant_{b}_bottom"); B(f + "_top", f"double_plant_{b}_top")
MORE = """sunflower_front double_plant_sunflower_front|sunflower_back double_plant_sunflower_back|grass_block_top grass_top|grass_block_snow grass_side_snowed|grass_block_side grass_side|podzol_side dirt_podzol_side|podzol_top dirt_podzol_top|
farmland farmland_dry|farmland_moist farmland_wet|dirt_path_side grass_path_side|dirt_path_top grass_path_top|rooted_dirt dirt_with_roots|short_grass tallgrass|grass tallgrass|sandstone sandstone_normal|red_sandstone red_sandstone_normal|chiseled_sandstone sandstone_carved|
chiseled_red_sandstone red_sandstone_carved|cut_sandstone sandstone_smooth|cut_red_sandstone red_sandstone_smooth|stone_bricks stonebrick|chiseled_stone_bricks stonebrick_carved|cracked_stone_bricks stonebrick_cracked|mossy_stone_bricks stonebrick_mossy|
mossy_cobblestone cobblestone_mossy|smooth_stone stone_slab_top|smooth_stone_slab_side stone_slab_side|bricks brick|nether_bricks nether_brick|red_nether_bricks red_nether_brick|end_stone_bricks end_bricks|prismarine prismarine_rough|dark_prismarine prismarine_dark|
nether_quartz_ore quartz_ore|chiseled_quartz_block quartz_block_chiseled|chiseled_quartz_block_top quartz_block_chiseled_top|quartz_pillar quartz_block_lines|quartz_pillar_top quartz_block_lines_top|purpur_pillar purpur_pillar|packed_ice ice_packed|slime_block slime|
honey_block_top honey_top|honey_block_side honey_side|honey_block_bottom honey_bottom|honeycomb_block honeycomb|wet_sponge sponge_wet|note_block noteblock|cobweb web|dead_bush deadbush|spawner mob_spawner|sugar_cane reeds|lily_pad waterlily|nether_portal portal|
brown_mushroom mushroom_brown|red_mushroom mushroom_red|brown_mushroom_block mushroom_block_skin_brown|red_mushroom_block mushroom_block_skin_red|mushroom_stem mushroom_block_skin_stem|carved_pumpkin pumpkin_face_off|jack_o_lantern pumpkin_face_on|
pumpkin_stem pumpkin_stem_disconnected|attached_pumpkin_stem pumpkin_stem_connected|melon_stem melon_stem_disconnected|attached_melon_stem melon_stem_connected|torch torch_on|redstone_torch redstone_torch_on|redstone_lamp redstone_lamp_off|
rail rail_normal|rail_corner rail_normal_turned|powered_rail rail_golden|powered_rail_on rail_golden_powered|activator_rail rail_activator|activator_rail_on rail_activator_powered|detector_rail rail_detector|detector_rail_on rail_detector_powered|
repeater repeater_off|comparator comparator_off|dispenser_front dispenser_front_horizontal|dropper_front dropper_front_horizontal|observer_back_on observer_back_lit|piston_top piston_top_normal|furnace_front furnace_front_off|blast_furnace_front blast_furnace_front_off|
smoker_front smoker_front_off|lightning_rod_on lightning_rod_powered|tripwire trip_wire|tripwire_hook trip_wire_source|anvil anvil_base|anvil_top anvil_top_damaged_0|chipped_anvil_top anvil_top_damaged_1|damaged_anvil_top anvil_top_damaged_2|
end_portal_frame_top endframe_top|end_portal_frame_side endframe_side|end_portal_frame_eye endframe_eye|beehive_end beehive_top|fletching_table_front fletcher_table_side1|fletching_table_side fletcher_table_side2|fletching_table_top fletcher_table_top|
stonecutter_saw stonecutter2_saw|stonecutter_top stonecutter2_top|stonecutter_side stonecutter2_side|stonecutter_bottom stonecutter2_bottom|composter_compost compost|composter_ready compost_ready|campfire_fire campfire|soul_campfire_fire soul_campfire|item_frame itemframe_background|
kelp kelp_top|kelp_plant kelp_a kelp_b kelp_c kelp_d|tall_seagrass_bottom seagrass_doubletall_bottom_a seagrass_doubletall_bottom_b|tall_seagrass_top seagrass_doubletall_top_a seagrass_doubletall_top_b|turtle_egg turtle_egg_not_cracked|
dried_kelp_side dried_kelp_side_a dried_kelp_side_b|bamboo_stalk bamboo_stem|bamboo_stage0 bamboo_sapling|bamboo_large_leaves bamboo_leaf|bamboo_small_leaves bamboo_small_leaf|twisting_vines twisting_vines_bottom|twisting_vines_plant twisting_vines_base|
weeping_vines weeping_vines_bottom|weeping_vines_plant weeping_vines_base|cave_vines cave_vines_head|cave_vines_lit cave_vines_head_berries|cave_vines_plant cave_vines_body|cave_vines_plant_lit cave_vines_body_berries|big_dripleaf_side big_dripleaf_side1|big_dripleaf_tip big_dripleaf_side2|
azalea_leaves azalea_leaves|flowering_azalea_leaves azalea_leaves_flowers|pointed_dripstone_down_tip_merge pointed_dripstone_down_merge|pointed_dripstone_up_tip_merge pointed_dripstone_up_merge|pale_hanging_moss pale_hanging_moss_middle|
pale_moss_carpet_side_small pale_moss_carpet_side_tip|pale_moss_carpet_side_tall pale_moss_carpet_side_base|open_eyeblossom eyeblossom_blooming|closed_eyeblossom eyeblossom_dormant|open_eyeblossom_emissive eyeblossom_eyes_blooming|creaking_heart creaking_heart_side_inactive|
creaking_heart_awake creaking_heart_side_active|creaking_heart_dormant creaking_heart_side_dormant|creaking_heart_top creaking_heart_top_inactive|firefly_bush_emissive firefly_bush_firefly|conduit conduit_base|water_still water_still_grey|water_flow water_flow_grey|
command_block_front command_block_front_mipmap|command_block_back command_block_back_mipmap|command_block_side command_block_side_mipmap|command_block_conditional command_block_conditional_mipmap|
chain_command_block_front chain_command_block_front_mipmap|chain_command_block_back chain_command_block_back_mipmap|chain_command_block_side chain_command_block_side_mipmap|chain_command_block_conditional chain_command_block_conditional_mipmap|
repeating_command_block_front repeating_command_block_front_mipmap|repeating_command_block_back repeating_command_block_back_mipmap|repeating_command_block_side repeating_command_block_side_mipmap|repeating_command_block_conditional repeating_command_block_conditional_mipmap"""
for line in MORE.replace("\n", "").split("|"): a, *b = line.split(); B(a, *b)
for s in range(4):
    for f, b in (("top", "top"), ("bottom", "bottom"), ("tentacles", "tentacles"), ("north", "front"), ("south", "back")): B(f"dried_ghast_hydration_{s}_{f}", f"dried_ghast_state_{s + 1}_{b}")
# (pictures that are only for something else there: names that are the same by accident)
for x in ("water_overlay",): T.pop(("b", x), None)
# ---------------------------------------------------------------- items
for p in sorted(J):
    if p.startswith("item/") and "items/" + p[5:] in BED: I(p[5:], p[5:])
for t in "axe boots chestplate helmet hoe horse_armor leggings pickaxe shovel sword".split(): I("golden_" + t, "gold_" + t)
for t in "axe hoe pickaxe shovel sword".split(): I("wooden_" + t, "wood_" + t)
for w in ("oak", "spruce", "birch", "jungle", "acacia", "dark_oak"):
    I(w + "_door", "door_" + ("wood" if w == "oak" else w)); I(w + "_boat", *(["boat_darkoak", "boat_dark_oak"] if w == "dark_oak" else ["boat_" + w])); I(w + "_sign", "sign" if w == "oak" else "sign_" + w.replace("dark_oak", "darkoak"))
for w in ("crimson", "warped"): I(w + "_sign", "sign_" + w)
for c in COLOURS:
    k = bc(c); I(c + "_dye", *([f"dye_powder_{k}_new"] if c in ("black", "blue", "brown", "white") else ["dye_powder_" + k])); I(c + "_candle", f"candles/{c}_candle"); I(c + "_harness", f"harness/harness_{c}"); I(c + "_bed", "bed_" + k)
    I(c + "_bundle", "bundle_" + c); I(c + "_bundle_open_front", f"bundle_{c}_open_front"); I(c + "_bundle_open_back", f"bundle_{c}_open_back")
T = {k: v for k, v in T.items() if not (k[0] == "i" and k[1].endswith("_bed") and "item/" + k[1] not in J)}
for m, b in dict(copper="copper", diamond="diamond", golden="gold", iron="iron", netherite="netherite", stone="stone", wooden="wood").items():
    I(m + "_spear", f"spear/{b}_spear")
    if m in ("copper", "diamond", "golden", "iron", "netherite"): I(m + "_nautilus_armor", f"nautilus_armor/{b}_nautilus_armor")
for p in J:
    if p.startswith("item/") and p.endswith("_spawn_egg"): n = p[5:-10]; I(p[5:], "spawn_eggs/spawn_egg_" + n.replace("tropical_fish", "tropicalfish"))
    m = re.fullmatch(r"item/music_disc_(\w+)", p)
    if m and "items/record_" + m[1] in BED: I(p[5:], "record_" + m[1])
for k in range(16): I(f"light_{k:02}", f"light_block_{k}")
MORE = """golden_apple apple_golden|golden_carrot carrot_golden|iron_door door_iron|bucket bucket_empty|water_bucket bucket_water|lava_bucket bucket_lava|milk_bucket bucket_milk|cod_bucket bucket_cod|salmon_bucket bucket_salmon|pufferfish_bucket bucket_pufferfish|
tropical_fish_bucket bucket_tropical|axolotl_bucket bucket_axolotl|tadpole_bucket bucket_tadpole|powder_snow_bucket bucket_powder_snow|sulfur_cube_bucket bucket_sulfur_cube|beef beef_raw|cooked_beef beef_cooked|chicken chicken_raw|cooked_chicken chicken_cooked|
porkchop porkchop_raw|cooked_porkchop porkchop_cooked|mutton mutton_raw|cooked_mutton mutton_cooked|rabbit rabbit_raw|cooked_rabbit rabbit_cooked|cod fish_raw|cooked_cod fish_cooked|salmon fish_salmon_raw|cooked_salmon fish_salmon_cooked|pufferfish fish_pufferfish_raw|
tropical_fish fish_clownfish_raw|baked_potato potato_baked|poisonous_potato potato_poisonous|melon_slice melon|glistering_melon_slice melon_speckled|popped_chorus_fruit chorus_fruit_popped|ink_sac dye_powder_black|glow_ink_sac dye_powder_glow|bone_meal dye_powder_white|
lapis_lazuli dye_powder_blue|cocoa_beans dye_powder_brown|wheat_seeds seeds_wheat|melon_seeds seeds_melon|pumpkin_seeds seeds_pumpkin|beetroot_seeds seeds_beetroot|book book_normal|enchanted_book book_enchanted|writable_book book_writable|written_book book_written|
bow bow_standby|fishing_rod fishing_rod_uncast|minecart minecart_normal|chest_minecart minecart_chest|furnace_minecart minecart_furnace|hopper_minecart minecart_hopper|tnt_minecart minecart_tnt|command_block_minecart minecart_command_block|map map_empty|
filled_map map_filled|slime_ball slimeball|scute turtle_shell_piece|turtle_scute turtle_shell_piece|heart_of_the_sea heartofthesea_closed|nautilus_shell nautilus|nether_brick netherbrick|redstone redstone_dust|sugar_cane reeds|totem_of_undying totem|fire_charge fireball|
firework_rocket fireworks|firework_star fireworks_charge|fermented_spider_eye spider_eye_fermented|dragon_breath dragons_breath|glass_bottle potion_bottle_empty|potion potion_bottle_drinkable|splash_potion potion_bottle_splash|lingering_potion potion_bottle_lingering|
bell villagebell|candle candles/candle|ocean_monument_map map_monument|woodland_mansion_map map_mansion|buried_trial_chambers_map map_trial_chambers|buried_ancient_city_map map_ancient_city|buried_mineshaft_map map_mineshaft|desert_pyramid_map map_desert_pyramid|
desert_village_map map_desert_village|plains_village_map map_plains_village|savanna_village_map map_savanna_village|snowy_village_map map_snowy_village|taiga_village_map map_taiga_village|swamp_hut_map map_swamp_hut|jungle_pyramid_map map_jungle_temple|
warm_ocean_ruins_map map_warm_ocean_ruins|abandoned_camp_map map_abandoned_campsite|armor_stand armor_stand|iron_chain chain"""
for line in MORE.replace("\n", "").split("|"):
    a, *b = line.split()
    if all("items/" + x in BED for x in b): I(a, *b)
    else: print("no item", a, b)
# ---------------------------------------------------------------- creatures and what is drawn like one
for p in sorted(J):
    if p.startswith("entity/") and "entity/" + p[7:] in BED: E(p[7:], p[7:])
MORE = """arrow arrows|projectiles/arrow arrows|armorstand/wood armor_stand|armorstand/armorstand armor_stand|elytra models/armor/elytra|equipment/wings/elytra models/armor/elytra|bear/polarbear polarbear polar_bear|bear/polarbear_baby polar_bear/polar_bear_baby|bell/bell_body bell/bell|
cat/all_black cat/allblackcat|cat/black cat/tuxedo|cat/british_shorthair cat/britishshorthair|cat/red cat/redtabby|cat/siamese cat/siamesecat|cat/cat_all_black cat/allblackcat|cat/cat_black cat/tuxedo|cat/cat_british_shorthair cat/britishshorthair|cat/cat_red cat/redtabby|
cat/cat_siamese cat/siamesecat|cat/cat_calico cat/calico|cat/cat_jellie cat/jellie|cat/cat_persian cat/persian|cat/cat_ragdoll cat/ragdoll|cat/cat_tabby cat/tabby|cat/cat_white cat/white|chicken chicken chicken/chicken|chicken/temperate_chicken chicken chicken/chicken|
chicken/chicken_temperate chicken chicken/chicken|chicken/cold_chicken chicken/chicken_cold|chicken/warm_chicken chicken/chicken_warm|cow/cow cow/cow cow/cow_v2|cow/temperate_cow cow/cow_v2|cow/cow_temperate cow/cow_v2|cow/cold_cow cow/cow_cold|cow/warm_cow cow/cow_warm|
cow/red_mooshroom cow/mooshroom cow/mooshroom_v2|cow/mooshroom_red cow/mooshroom cow/mooshroom_v2|cow/brown_mooshroom cow/brown_mooshroom cow/brown_mooshroom_v2|cow/mooshroom_brown cow/brown_mooshroom cow/brown_mooshroom_v2|pig/pig pig/pig pig/pig_v3|pig/temperate_pig pig/pig_v3|
pig/pig_temperate pig/pig_v3|pig/cold_pig pig/pig_cold|pig/warm_pig pig/pig_warm|end_crystal/end_crystal endercrystal/endercrystal|end_crystal/end_crystal_beam endercrystal/endercrystal_beam|enderdragon/dragon dragon/dragon|enderdragon/dragon_eyes dragon/dragon_eyes|
enderdragon/dragon_exploding dragon/dragon_exploding|fox/snow_fox fox/arctic_fox|fox/fox_snow fox/arctic_fox|frog/frog_cold frog/cold_frog|frog/frog_temperate frog/temperate_frog|frog/frog_warm frog/warm_frog|ghast/happy_ghast happy_ghast/happy_ghast|
ghast/happy_ghast_baby happy_ghast/ghastling|ghast/happy_ghast_ropes happy_ghast/happy_ghast_ropes|hoglin/zoglin zoglin/zoglin|hoglin/zoglin_baby zoglin/zoglin_baby|horse/donkey horse2/donkey|horse/mule horse2/mule|horse/horse_skeleton horse2/horse_skeleton|
horse/horse_zombie horse2/horse_zombie|illager/pillager pillager|illager/vindicator vindicator|illager/vex vex/vex|illager/vex_charging vex/vex_charging|illager/evoker_fangs illager/fangs|iron_golem/iron_golem_crackiness_low iron_golem/cracked_low|iron_golem/iron_golem_crackiness_medium iron_golem/cracked_medium|iron_golem/iron_golem_crackiness_high iron_golem/cracked_high|wither/wither_armor wither_boss/wither_armor_blue|iron_golem/iron_golem iron_golem iron_golem/iron_golem|iron_golem iron_golem iron_golem/iron_golem|
llama/brown llama/llama_brown|llama/creamy llama/llama_creamy|llama/gray llama/llama_gray|llama/white llama/llama_white|llama/llama_spit llama/spit|minecart/minecart minecart|panda/aggressive_panda panda/panda_aggressive|panda/brown_panda panda/panda_brown|
panda/lazy_panda panda/panda_lazy|panda/playful_panda panda/panda_playful|panda/weak_panda panda/panda_sneezy|panda/panda_weak panda/panda_sneezy|panda/worried_panda panda/panda_worried|phantom/phantom phantom|piglin/zombified_piglin piglin/zombie_piglin|
piglin/zombified_piglin_baby piglin/zombie_piglin_baby|zombie_pigman pig/pigzombie|rabbit/black rabbit/blackrabbit|shulker/shulker shulker/shulker_undyed|shulker/shulker_light_gray shulker/shulker_silver|skeleton/bogged_overlay skeleton/bogged_clothes|skeleton/parched parched/parched|
snow_golem/snow_golem snow_golem|snowman snow_golem|squid/squid squid|squid/glow_squid glow_squid/glow_squid|squid/glow_squid_baby glow_squid/glow_squid_baby|strider/strider_cold strider/strider_suffocated|turtle/big_sea_turtle sea_turtle|turtle/turtle sea_turtle|
turtle/turtle_baby turtle/sea_turtle_baby|wandering_trader/wandering_trader wandering_trader|witch/witch witch|wither/wither wither_boss/wither|wither/wither_invulnerable wither_boss/wither_invulnerable|zombie/zombie_villager zombie_villager/zombie_villager|zombie/frostbite frostbite/frostbite|
blaze/blaze blaze|dolphin/dolphin dolphin|endermite/endermite endermite|silverfish/silverfish silverfish|guardian/guardian guardian|guardian/guardian_elder guardian_elder|guardian/guardian_beam guardian_beam|experience/experience_orb experience_orb|
enchantment/enchanting_table_book enchanting_table_book|lead_knot/lead_knot lead_knot|trident/trident trident|trident/trident_riptide trident_riptide|beacon/beacon_beam beacon_beam|end_portal/end_portal end_portal|projectiles/wind_charge wind_charge|shield_base_nopattern shield|
armadillo/armadillo armadillo|player/wide/steve steve|player/slim/alex alex|villager/villager villager2/villager|villager/villager_baby villager2/villager_baby|zombie_villager/zombie_villager zombie_villager2/zombie-villager|zombie_villager/zombie_villager_baby zombie_villager2/zombie-villager_baby|
copper_golem/exposed_copper_golem copper_golem/copper_golem_exposed|copper_golem/weathered_copper_golem copper_golem/copper_golem_weathered|copper_golem/oxidized_copper_golem copper_golem/copper_golem_oxidized|copper_golem/exposed_copper_golem_eyes copper_golem/copper_golem_eyes_exposed|copper_golem/weathered_copper_golem_eyes copper_golem/copper_golem_eyes_weathered|copper_golem/oxidized_copper_golem_eyes copper_golem/copper_golem_eyes_oxidized|bed/light_gray bed/silver|camel/camel_husk camel_husk/camel_husk|boat/cherry boat/cherry_boat|boat/mangrove boat/mangrove_boat|
boat/bamboo boat/bamboo_raft|boat/pale_oak boat/pale_oak_boat|boat/poplar boat/poplar_boat|boat/dark_oak boat/boat_darkoak|chest_boat/dark_oak boat/chest_boat_darkoak|signs/oak sign|signs/dark_oak sign_darkoak|signs/cherry cherry_sign|signs/mangrove mangrove_sign|
signs/bamboo bamboo_sign|signs/pale_oak pale_oak_sign|equipment/wolf_body/armadillo_scute wolf/wolf_armor"""
for line in MORE.replace("\n", "").split("|"): a, *b = line.split(); E(a, *b)
for w in ("oak", "spruce", "birch", "jungle", "acacia"): E("boat/" + w, "boat/boat_" + w)
for w in ("oak", "spruce", "birch", "jungle", "acacia", "cherry", "mangrove", "bamboo", "pale_oak", "poplar"): E("chest_boat/" + w, "boat/chest_boat_" + w)
for w in ("spruce", "birch", "jungle", "acacia", "crimson", "warped"): E("signs/" + w, "sign_" + w)
for w in ("oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "crimson", "warped", "cherry", "mangrove", "bamboo", "pale_oak", "poplar"): E("signs/hanging/" + w, w + "_hanging_sign")
for c in COLOURS: E("llama/decor/" + c, "llama/decor/decor_" + bc(c)); E("equipment/llama_body/" + c, "llama/decor/decor_" + bc(c)); E(f"equipment/happy_ghast_body/{c}_harness", "harness/harness_" + c)
for x in ("llama/decor/trader_llama", "equipment/llama_body/trader_llama"): E(x, "llama/decor/trader_llama_decor")
for h in "black brown chestnut creamy darkbrown gray white markings_blackdots markings_white markings_whitedots markings_whitefield".split(): E("horse/horse_" + h, "horse2/horse_" + h)
for m in ("diamond", "gold", "iron"): E("horse/armor/horse_armor_" + m, "horse2/armor/horse_armor_" + m); E("equipment/horse_body/" + m, "horse2/armor/horse_armor_" + m)
for m in ("copper", "netherite"): E("equipment/horse_body/" + m, "horse2/armor/horse_armor_" + m)
for m, b in dict(chainmail="chain", copper="copper", diamond="diamond", gold="gold", iron="iron", netherite="netherite").items():
    E("equipment/humanoid/" + m, f"models/armor/{b}_1"); E("equipment/humanoid_leggings/" + m, f"models/armor/{b}_2")
    for n in (1, 2): O(f"models/armor/{m}_layer_{n}", f"models/armor/{b}_{n}")
    if m in ("copper", "netherite"): E("equipment/nautilus_body/" + m, "nautilus/armor/nautilus_armor_" + m)
E("equipment/humanoid/turtle_scute", "models/armor/turtle_1"); O("models/armor/turtle_layer_1", "models/armor/turtle_1"); T.pop(("o", "models/armor/copper_layer_1"), 0); T.pop(("o", "models/armor/copper_layer_2"), 0)
for m in ("diamond", "gold", "iron"): E("equipment/nautilus_body/" + m, "nautilus/armor/nautilus_armor_" + m)
for b in ("desert", "jungle", "plains", "savanna", "snow", "swamp", "taiga"): E("villager/type/" + b, "villager2/biomes/biome_" + b); E("villager/baby/" + b, f"villager2/biomes/biome_{b}_baby"); E("zombie_villager/type/" + b, f"zombie_villager2/biomes/biome-{b}-zombie"); E("zombie_villager/baby/" + b, f"zombie_villager2/biomes/biome_{b}_baby")
for p in "armorer butcher cartographer cleric farmer fisherman fletcher leatherworker librarian mason nitwit shepherd toolsmith weaponsmith".split():
    for v in ("villager", "zombie_villager"): E(f"{v}/profession/{p}", f"{v}2/professions/{p.replace('mason', 'stonemason')}")
for l in ("diamond", "emerald", "gold", "iron", "stone"): E("villager/profession_level/" + l, "villager2/levels/level_" + l)
for p in J:
    if p.startswith("entity/banner/") and "entity/banner/banner_" + p[14:] in BED: E(p[7:], "banner/banner_" + p[14:])
for p in J:
    if p.startswith("entity/decorated_pot/") and "blocks/" + p[21:] in BED: T["e", p[7:]] = ["blocks/" + p[21:]]
T["e", "enderdragon/dragon_fireball"] = ["items/dragon_fireball"]
for t in ("barrier", "structure_void"): T["i", t] = ["blocks/" + t]
E("banner_base", "banner/banner_base"); E("banner/base", "banner/banner")
for e, b in dict(base="base", cage="cage", closed_eye="closed", open_eye="open", wind="wind_horizontal", wind_vertical="wind_vertical").items(): T["e", "conduit/" + e] = ["blocks/conduit_" + b]
# (drawn another way there, or put together by the launcher itself: java.rs)
for x in ("zombie/drowned", "sheep/sheep", "bat", "vex/vex", "vex/vex_charging", "illager/vex", "illager/vex_charging", "fox/fox", "fox/snow_fox", "fox/fox_snow", "dolphin", "dolphin/dolphin", "dolphin/dolphin_baby", "turtle/big_sea_turtle", "turtle/turtle", "enderman/enderman", "spider/spider", "spider/cave_spider", "blaze", "blaze/blaze", "slime/magmacube", "cat/tabby", "cat/calico", "chest/normal", "chest/trapped", "chest/ender", "chest/trapped_double", "chest/copper_exposed", "chest/copper_oxidized", "chest/copper_weathered", "wolf/wolf_tame"): T.pop(("e", x), None)
E("cat/tabby", "cat/tabby"); E("cat/calico", "cat/calico")
# ---------------------------------------------------------------- the rest: the screen over the game, the sky, effects
U = lambda j, *b: O(j, *["ui/" + x for x in b]); H = "gui/sprites/hud/"
for j, b in dict(container="heart_background", container_blinking="heart_blink", full="heart", half="heart_half", full_blinking="heart_flash", half_blinking="heart_flash_half", absorbing_full="absorption_heart", absorbing_half="absorption_heart_half", poisoned_full="poison_heart",
                 poisoned_half="poison_heart_half", poisoned_full_blinking="poison_heart_flash", poisoned_half_blinking="poison_heart_flash_half", withered_full="wither_heart", withered_half="wither_heart_half", withered_full_blinking="wither_heart_flash",
                 withered_half_blinking="wither_heart_flash_half", frozen_full="freeze_heart", frozen_half="freeze_heart_half", frozen_full_blinking="freeze_heart_flash", frozen_half_blinking="freeze_heart_flash_half", vehicle_full="horse_heart", vehicle_half="horse_heart_half").items():
    U(H + "heart/" + j, b); h = j.replace("absorbing_", "absorbing_hardcore_").replace("poisoned_", "poisoned_hardcore_").replace("withered_", "withered_hardcore_").replace("frozen_", "frozen_hardcore_") if "_" in j and not j.startswith(("full", "half")) else "hardcore_" + j
    if "gui/sprites/hud/heart/" + h in J and "ui/hardcore/" + b in BED: U(H + "heart/" + h, "hardcore/" + b)
for j, b in dict(food_full="hunger_full", food_half="hunger_half", food_empty="hunger_background", food_full_hunger="hunger_effect_full", food_half_hunger="hunger_effect_half", food_empty_hunger="hunger_effect_background", armor_full="armor_full", armor_half="armor_half", armor_empty="armor_empty", air="bubble",
                 air_bursting="bubble_pop", air_empty="bubble_empty", crosshair="cross_hair", hotbar_selection="selected_hotbar_slot", effect_background="effect_background", effect_background_ambient="effect_background_ambient").items(): U(H + j, b)
for p in J:
    if p.startswith("mob_effect/"):
        n = p[11:]; b = {"hero_of_the_village": "village_hero", "dolphins_grace": "dolphins_grace"}.get(n, n) + "_effect"
        if "ui/" + b in BED: U(p, b)
for p in sorted(J):
    if p.startswith(("painting/", "colormap/", "environment/", "map/", "misc/")) and p in BED: O(p, p)
O("environment/celestial/sun", "environment/sun"); O("environment/celestial/end_flash", "environment/end_flash"); O("misc/enchanted_glint_item", "misc/enchanted_item_glint"); O("painting/paintings_kristoffer_zetterstrand", "painting/kz")
for k in range(10): O(f"block/destroy_stage_{k}", f"environment/destroy_stage_{k}"); O(f"blocks/destroy_stage_{k}", f"environment/destroy_stage_{k}")
# ---------------------------------------------------------------- packs of 1.12 and before have Bedrock's names nearly everywhere
OLDER = {"blocks/fire_layer_0": "blocks/fire_0", "blocks/fire_layer_1": "blocks/fire_1", "blocks/water_still": "blocks/water_still_grey", "blocks/water_flow": "blocks/water_flow_grey", "blocks/tallgrass": "blocks/tallgrass", "items/fish_cod_raw": "items/fish_raw",
         "items/fish_cod_cooked": "items/fish_cooked", "items/bed": "items/bed_red", "items/oak_boat": "items/boat_oak", "items/spruce_boat": "items/boat_spruce", "items/birch_boat": "items/boat_birch", "items/jungle_boat": "items/boat_jungle", "items/acacia_boat": "items/boat_acacia",
         "items/dark_oak_boat": "items/boat_darkoak", "items/dragon_breath": "items/dragons_breath", "items/beetroot_seeds": "items/seeds_beetroot", "items/wooden_armorstand": "items/armor_stand", "items/book_normal": "items/book_normal", "items/minecart_normal": "items/minecart_normal"}
skip = ("blocks/destroy_stage", "blocks/leaves_", "blocks/command_block"); n = 0
for p in sorted(OLD):
    if p.startswith(("blocks/", "items/")):
        b = OLDER.get(p, p)
        if b in BED and ("o", p) not in T: T["o", p] = [b]; n += 1
T = {k: v for k, v in T.items() if v}
# ---------------------------------------------------------------- write
def line(k, j, v):
    top = dict(b="blocks/", i="items/", e="entity/", o="")[k]; short = [x[len(top):] if x.startswith(top) else "/" + x for x in v]
    if k == "e": s = [SIZE.get(x) for x in v]; short = [f"{x}:{z[0]}x{z[1]}" if z else x for x, z in zip(short, s)]; return " ".join([k, j, *short])
    if k == "o" and j.startswith(("blocks/", "items/")) and v == [j]: return "o " + j
    return f"{k} {j}" if short == [j] else " ".join([k, j, *short])
L = [line(k, j, v) for (k, j), v in sorted(T.items())]; tiles = {}
for tile, paths in NAMES["terr"].items():
    if len(paths) == 1: tiles.setdefault(paths[0].removeprefix("textures/"), []).append(tile)
used = {x for v in T.values() for x in v if x.startswith("blocks/")}
L += [f"a {p[7:]} {' '.join(t)}" for p, t in sorted(tiles.items()) if p in used and t != [p.split("/")[-1]]]
L += ["f " + x["flipbook_texture"].removeprefix("textures/blocks/") for x in load("flip") if x["flipbook_texture"].removeprefix("textures/") in used]
open(OUT, "w", encoding="utf-8").write("\n".join(L) + "\n"); jb = {p for p in J if p.startswith("block/")}; got = {"block/" + j for k, j in T if k == "b"} | {j for k, j in T if k == "o"}
print("lines", len(L), "blocks", sum(k == "b" for k, _ in T), "of", len(jb), "items", sum(k == "i" for k, _ in T), "creatures", sum(k == "e" for k, _ in T), "the rest", sum(k == "o" for k, _ in T)); print("names that Bedrock does not have:", wrong[:60])
print("blocks left out:", " ".join(sorted(p[6:] for p in jb - got if not p.endswith("_particle") and "_bed_" not in p))[:3500])
both = {}
for (k, j), v in T.items():
    for b in v: both.setdefault(b, []).append(k + " " + j)
print("one picture from several:", {b: l for b, l in both.items() if len([x for x in l if not x.startswith("o blocks") and not x.startswith("o items")]) > 1 and not b.startswith(("entity/", "models/", "ui/", "painting", "environment"))})
