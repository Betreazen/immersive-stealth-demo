extends SceneTree
## Генератор уровня «Солёная гавань»: собирает harbor_district.tscn и его материалы.
##
## Запуск (после импорта ассетов): godot --path game -s res://levels/harbor_district/tools/build_harbor_district.gd
## Нужен настоящий рендер, не --headless: данные MultiMesh фасадов хранит RenderingServer, и без
## GPU они не попадут в файл сцены (на секунду откроется окно).
##
## Геймплейная геометрия — только коробки Block (по ним запекается навмесь и работают телепорт,
## уступы и лаз). Модели Quaternius и Poly Haven ставятся поверх как оформление, без коллизий.
## Коробки под моделями (ящики, повозки, лотки) скрыты: коллизия есть, серой коробки не видно.
## Схема уровня и маршруты — docs/levels/harbor_district.md. Сцену можно править в редакторе,
## но повторный запуск генератора её перезапишет: крупные правки раскладки лучше делать здесь.

const OUTPUT := "res://levels/harbor_district/harbor_district.tscn"
const MATERIALS := "res://levels/harbor_district/materials/"
const THIRD_PARTY := "res://assets/third_party/"
const KIT := THIRD_PARTY + "quaternius/medieval_village_megakit/glTF/"
const PROPS := THIRD_PARTY + "quaternius/fantasy_props_megakit/glTF/"
const POLY := THIRD_PARTY + "polyhaven/"
const BLOCK_SCRIPT := "res://features/level_kit/block.gd"

## Фасады: высота этажа и шаг окон, м. Окна, подоконники, карнизы — простые острые формы поверх
## коробок; архитектурные модули MegaKit не используются (слишком «пластилиновые» для стиля).
const FLOOR_HEIGHT := 3.0
const WINDOW_SPACING := 2.6
const WINDOW_SIZE := Vector2(1.0, 1.9)
## Окно стоит на 3 см перед гранью коробки, обрамление выступает на 12 см.
const PANE_OFFSET := 0.03

const WARM := Color(1.0, 0.62, 0.32)
const COLD := Color(0.58, 0.66, 0.92)

var _root: Node3D
var _navigation: NavigationRegion3D
var _visuals: Node3D
var _props: Node3D
var _lamps: Node3D
var _actors: Node3D
var _routes: Node3D
var _block_script: Script
var _materials: Dictionary[StringName, Material] = {}
var _scenes: Dictionary[String, PackedScene] = {}
var _rng := RandomNumberGenerator.new()
var _window_quad: QuadMesh
var _unit_box: BoxMesh
var _glow_sphere: SphereMesh


func _initialize() -> void:
	if DisplayServer.get_name() == "headless":
		push_error("Генератор запускается без --headless: иначе окна фасадов (MultiMesh) не сохранятся")
		quit(1)
		return
	_rng.seed = 1867
	_block_script = load(BLOCK_SCRIPT)
	_build_materials()
	_build_root()
	_build_ground()
	_build_canal_and_harbor()
	_build_west_row()
	_build_warehouses()
	_build_street_cover()
	_build_plaza()
	_build_compound()
	_build_lamps()
	_build_actors()
	_build_mission_points()
	var packed := PackedScene.new()
	var error := packed.pack(_root)
	if error == OK:
		error = ResourceSaver.save(packed, OUTPUT)
	_strip_external_uids()
	print("harbor_district: %s, узлов %d" % [error_string(error), _count(_root)])
	_root.free()
	quit(0 if error == OK else 1)


# --- Материалы -----------------------------------------------------------------------------------

func _build_materials() -> void:
	DirAccess.make_dir_recursive_absolute(MATERIALS)
	var shader: Shader = load("res://materials/shaders/world_block.gdshader")
	_block_material(shader, &"cobble", "seaworn_stone_tiles", "cobblestone_floor_08", Color(0.8, 0.82, 0.85), Color(0.85, 0.85, 0.85), 2.5, 2.5, 0.45)
	_block_material(shader, &"quay", "seaworn_stone_tiles", "cobblestone_floor_04", Color(0.75, 0.8, 0.82), Color(0.8, 0.82, 0.8), 2.5, 2.0, 0.6)
	_block_material(shader, &"brick", "factory_brick", "roof_slates_02", Color(0.72, 0.6, 0.55), Color(0.55, 0.6, 0.7), 3.0, 2.5, 0.2)
	_block_material(shader, &"plaster", "worn_plaster_wall", "roof_slates_02", Color(0.72, 0.72, 0.68), Color(0.55, 0.6, 0.7), 3.0, 2.5, 0.2)
	_block_material(shader, &"patch", "red_brick_plaster_patch_02", "roof_slates_02", Color(0.75, 0.68, 0.62), Color(0.55, 0.6, 0.7), 3.0, 2.5, 0.2)
	_block_material(shader, &"stone", "seaworn_stone_tiles", "seaworn_stone_tiles", Color(0.78, 0.78, 0.76), Color(0.78, 0.78, 0.76), 2.5, 2.5, 0.25)
	_block_material(shader, &"planks", "weathered_planks", "weathered_planks", Color(0.7, 0.62, 0.55), Color(0.7, 0.62, 0.55), 2.0, 2.0, 0.3)
	_block_material(shader, &"hull", "weathered_planks", "weathered_planks", Color(0.32, 0.27, 0.24), Color(0.38, 0.33, 0.29), 2.0, 2.0, 0.2)
	_block_material(shader, &"rust", "rusty_metal_02", "rusty_metal_02", Color(0.6, 0.5, 0.45), Color(0.6, 0.5, 0.45), 2.0, 2.0, 0.1)
	_triplanar_material(&"hedge", "Grass005", Color(0.32, 0.42, 0.3), 1.5)
	_triplanar_material(&"lawn", "Grass005", Color(0.45, 0.52, 0.4), 3.0)
	_emissive_material(&"window_lit", Color(0.95, 0.58, 0.28), 0.9)
	_emissive_material(&"lamp_glow", Color(1.0, 0.7, 0.42), 6.0)
	_emissive_material(&"clock_face", Color(0.95, 0.9, 0.72), 1.6)
	var dark := StandardMaterial3D.new()
	dark.albedo_color = Color(0.03, 0.035, 0.045)
	dark.roughness = 0.25
	_save_material(&"window_dark", dark)
	_build_water_material()
	_build_painterly_material()
	_materials[&"beacon"] = load("res://materials/beacon.tres")
	_window_quad = QuadMesh.new()
	_window_quad.size = WINDOW_SIZE
	_unit_box = BoxMesh.new()
	_glow_sphere = SphereMesh.new()
	_glow_sphere.radius = 0.12
	_glow_sphere.height = 0.24


func _block_material(shader: Shader, id: StringName, side: String, top: String, side_tint: Color,
		top_tint: Color, side_tile: float, top_tile: float, wetness: float) -> void:
	var material := ShaderMaterial.new()
	material.shader = shader
	for slot: String in ["side", "top"]:
		var texture_id := side if slot == "side" else top
		var files := _polyhaven_files(texture_id)
		material.set_shader_parameter(slot + "_albedo", load(files[0]))
		material.set_shader_parameter(slot + "_normal", load(files[1]))
		material.set_shader_parameter(slot + "_arm", load(files[2]))
	material.set_shader_parameter(&"side_tint", side_tint)
	material.set_shader_parameter(&"top_tint", top_tint)
	material.set_shader_parameter(&"side_tile_size", side_tile)
	material.set_shader_parameter(&"top_tile_size", top_tile)
	material.set_shader_parameter(&"top_wetness", wetness)
	_save_material(id, material)


## Пути к diff / nor_gl / arm текстуры Poly Haven в любом из скачанных разрешений.
func _polyhaven_files(texture_id: String) -> PackedStringArray:
	var directory := POLY + "textures/" + texture_id + "/"
	var result := PackedStringArray()
	for kind: String in ["diff", "nor_gl", "arm"]:
		for resolution: String in ["2k", "1k"]:
			var path := "%s%s_%s_%s.jpg" % [directory, texture_id, kind, resolution]
			if ResourceLoader.exists(path):
				result.append(path)
				break
	assert(result.size() == 3, "нет текстур " + texture_id)
	return result


func _triplanar_material(id: StringName, ambient_id: String, tint: Color, tile: float) -> void:
	var base := THIRD_PARTY + "ambientcg/%s/%s_1K-JPG_" % [ambient_id, ambient_id]
	var material := StandardMaterial3D.new()
	material.albedo_texture = load(base + "Color.jpg")
	material.albedo_color = tint
	material.normal_enabled = true
	material.normal_texture = load(base + "NormalGL.jpg")
	material.normal_scale = 0.5
	material.roughness_texture = load(base + "Roughness.jpg")
	material.ao_enabled = true
	material.ao_texture = load(base + "AmbientOcclusion.jpg")
	material.uv1_triplanar = true
	material.uv1_world_triplanar = true
	material.uv1_scale = Vector3.ONE / tile
	_save_material(id, material)


func _emissive_material(id: StringName, color: Color, energy: float) -> void:
	var material := StandardMaterial3D.new()
	material.albedo_color = color * 0.4
	material.emission_enabled = true
	material.emission = color
	material.emission_energy_multiplier = energy
	material.roughness = 0.6
	_save_material(id, material)


func _build_water_material() -> void:
	var noise := FastNoiseLite.new()
	noise.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	noise.frequency = 0.02
	var ripples := NoiseTexture2D.new()
	ripples.width = 512
	ripples.height = 512
	ripples.seamless = true
	ripples.as_normal_map = true
	ripples.bump_strength = 6.0
	ripples.noise = noise
	var material := ShaderMaterial.new()
	material.shader = load("res://materials/shaders/harbor_water.gdshader")
	material.set_shader_parameter(&"ripple_normal", ripples)
	_save_material(&"water", material)


func _build_painterly_material() -> void:
	var material := ShaderMaterial.new()
	material.shader = load("res://materials/shaders/painterly_filter.gdshader")
	material.render_priority = 100
	_save_material(&"painterly", material)


func _save_material(id: StringName, material: Material) -> void:
	var path := MATERIALS + String(id) + ".tres"
	material.resource_path = ""
	var error := ResourceSaver.save(material, path)
	assert(error == OK, "не сохранён материал " + path)
	_materials[id] = load(path)


# --- Корень, свет, окружение ---------------------------------------------------------------------

func _build_root() -> void:
	_root = Node3D.new()
	_root.name = "HarborDistrict"
	_root.set_script(load("res://levels/demo_district/level.gd"))

	var environment := WorldEnvironment.new()
	environment.name = "Environment"
	environment.environment = _build_environment()
	_add(_root, environment)

	var moon := DirectionalLight3D.new()
	moon.name = "Moon"
	moon.basis = Basis.looking_at(Vector3(0.45, -0.62, 0.64).normalized())
	moon.light_color = COLD
	moon.light_energy = 1.1
	moon.light_volumetric_fog_energy = 0.5
	moon.shadow_enabled = true
	moon.shadow_blur = 1.5
	moon.directional_shadow_max_distance = 90.0
	_add(_root, moon)

	_navigation = NavigationRegion3D.new()
	_navigation.name = "Navigation"
	var navmesh := NavigationMesh.new()
	navmesh.geometry_parsed_geometry_type = NavigationMesh.PARSED_GEOMETRY_STATIC_COLLIDERS
	navmesh.cell_size = 0.25
	navmesh.cell_height = 0.25
	navmesh.agent_height = 2.0
	navmesh.agent_radius = 0.5
	navmesh.agent_max_climb = 0.25
	_navigation.navigation_mesh = navmesh
	_add(_root, _navigation)
	_navigation.unique_name_in_owner = true

	_visuals = _group(_root, "Visuals")
	_props = _group(_visuals, "Props")
	_lamps = _group(_root, "Lamps")

	var filter := MeshInstance3D.new()
	filter.name = "PainterlyFilter"
	var quad := QuadMesh.new()
	quad.size = Vector2(2, 2)
	filter.mesh = quad
	filter.material_override = _materials[&"painterly"]
	filter.extra_cull_margin = 16384.0
	filter.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_add(_root, filter)


func _build_environment() -> Environment:
	var sky_material := PanoramaSkyMaterial.new()
	sky_material.panorama = load(POLY + "hdri/kloppenheim_07_puresky/kloppenheim_07_puresky_2k.hdr")
	sky_material.energy_multiplier = 0.35
	var sky := Sky.new()
	sky.sky_material = sky_material
	sky.radiance_size = Sky.RADIANCE_SIZE_64

	var grade := Gradient.new()
	grade.offsets = PackedFloat32Array([0.0, 0.25, 0.6, 1.0])
	grade.colors = PackedColorArray([
		Color(0.0, 0.01, 0.03), Color(0.19, 0.24, 0.3), Color(0.63, 0.6, 0.54), Color(1.0, 0.95, 0.84),
	])
	var lut := GradientTexture1D.new()
	lut.gradient = grade
	lut.width = 256

	var env := Environment.new()
	env.background_mode = Environment.BG_SKY
	env.sky = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	env.ambient_light_energy = 1.1
	env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	env.tonemap_mode = Environment.TONE_MAPPER_AGX
	env.tonemap_exposure = 1.35
	env.ssao_enabled = true
	env.ssao_radius = 1.2
	env.ssao_intensity = 1.8
	env.glow_enabled = true
	env.glow_intensity = 0.7
	env.glow_bloom = 0.06
	env.glow_hdr_threshold = 0.9
	env.fog_enabled = true
	env.fog_light_color = Color(0.1, 0.13, 0.2)
	env.fog_density = 0.006
	env.fog_sky_affect = 0.55
	env.fog_aerial_perspective = 0.3
	env.volumetric_fog_enabled = true
	env.volumetric_fog_density = 0.008
	env.volumetric_fog_albedo = Color(0.55, 0.62, 0.78)
	env.volumetric_fog_anisotropy = 0.5
	env.volumetric_fog_length = 80.0
	env.volumetric_fog_ambient_inject = 0.15
	env.volumetric_fog_sky_affect = 0.2
	env.adjustment_enabled = true
	env.adjustment_contrast = 1.08
	env.adjustment_saturation = 0.82
	env.adjustment_color_correction = lut
	var path := "res://levels/harbor_district/harbor_environment.tres"
	ResourceSaver.save(env, path)
	return load(path)


# --- Земля, вода, причалы ------------------------------------------------------------------------

func _build_ground() -> void:
	var ground := _group(_navigation, "Ground")
	# Плиты земли толщиной 3 м: их боковые грани — стенки канала и набережной.
	_box(ground, "WestBank", Vector3(-49, -3, -63), Vector3(-35, 0, 36), &"stone")
	_box(ground, "CanalHead", Vector3(-35, -3, -63), Vector3(-27, 0, -42), &"stone")
	_box(ground, "Quarter", Vector3(-27, -3, -30), Vector3(41, 0, 36), &"cobble")
	_box(ground, "CompoundEast", Vector3(-17, -3, -63), Vector3(41, 0, -30), &"cobble")
	_box(ground, "CompoundWest", Vector3(-27, -3, -63), Vector3(-17, 0, -40), &"cobble")
	_box(ground, "CanalBed", Vector3(-35, -4, -42), Vector3(-27, -3, 36), &"stone")
	_box(ground, "BoathouseBed", Vector3(-27, -4, -40), Vector3(-17, -3, -30), &"stone")
	_box(ground, "HarborBed", Vector3(-49, -4, 36), Vector3(41, -3, 75), &"stone")

	# Границы карты невидимы: за ними туман и задники. Высота 34 м — выше досягаемости рывка.
	var bounds := _group(_navigation, "Bounds")
	_box(bounds, "North", Vector3(-50, -4, -64), Vector3(42, 30, -63), &"stone", false)
	_box(bounds, "West", Vector3(-50, -4, -64), Vector3(-49, 30, 76), &"stone", false)
	_box(bounds, "East", Vector3(41, -4, -64), Vector3(42, 30, 76), &"stone", false)
	_box(bounds, "South", Vector3(-50, -4, 75), Vector3(42, 30, 76), &"stone", false)

	# Задники: дома прямо из воды канала (запад), склады (восток), скала над усадьбой (север).
	var backdrop := _group(_navigation, "Backdrop")
	_box(backdrop, "CanalHouses1", Vector3(-49, 0, 14), Vector3(-35, 9, 36), &"brick")
	_box(backdrop, "CanalHouses2", Vector3(-49, 0, -10), Vector3(-35, 12, 14), &"plaster")
	_box(backdrop, "CanalHouses3", Vector3(-49, 0, -42), Vector3(-35, 9, -10), &"patch")
	_box(backdrop, "CanalHouses4", Vector3(-49, 0, -63), Vector3(-35, 12, -42), &"brick")
	_box(backdrop, "EastWarehouses", Vector3(31, 0, -63), Vector3(41, 12, 30), &"brick")
	_box(backdrop, "NorthCliff", Vector3(-35, 0, -63), Vector3(31, 16, -60.5), &"stone")
	_facade("CanalHouses1/Canal", Vector3(-35, 0, 36), Vector3(-35, 0, 14), Vector3.RIGHT, 0.0, 3, 9.0, &"stone", 0.3, 3)
	_facade("CanalHouses2/Canal", Vector3(-35, 0, 14), Vector3(-35, 0, -10), Vector3.RIGHT, 0.0, 2, 12.0, &"brick", 0.25, 4)
	_facade("EastWarehouses/Alley", Vector3(31, 0, 30), Vector3(31, 0, -2), Vector3.LEFT, 0.0, 2, 12.0, &"stone", 0.15, 5)

	# Газоны двора — только вид, без коллизии.
	_plane("LawnWest", Vector3(-11, 0.015, -42), Vector3(-3, 0.015, -38), &"lawn")
	_plane("LawnEast", Vector3(-1, 0.015, -42), Vector3(5, 0.015, -38), &"lawn")


func _build_canal_and_harbor() -> void:
	var canal := _group(_navigation, "Canal")
	_box(canal, "Footbridge", Vector3(-35, -0.5, 20), Vector3(-27, 0, 24), &"planks")
	_box(canal, "BoatNorth", Vector3(-34, -3, -20), Vector3(-32, -2.2, -14), &"hull")
	_box(canal, "BoatSouth", Vector3(-31, -3, 2), Vector3(-29, -2.2, 8), &"hull")
	# Выход из канала на набережную: ящик у стенки (1.5 м + 1.5 м забирания).
	_crate_stack(canal, "CanalClimbCrate", Vector3(-28.5, -3, -6), Vector3(-27, -1.5, -4.5))

	var harbor := _group(_navigation, "Harbor")
	_box(harbor, "Pier", Vector3(-6, -0.4, 36), Vector3(-2, 0, 47), &"planks")
	_box(harbor, "PierLanding", Vector3(-8, -0.4, 36), Vector3(-6, 0, 38.5), &"planks")
	_ramp(harbor, "WaterStairs", Vector3(-16, -3, 37.25), Vector3(-8, 0, 37.25), 2.5, 0.6, &"stone")
	_box(harbor, "MooredShip", Vector3(12, -3, 44), Vector3(30, 2.5, 50), &"hull")
	_box(harbor, "CraneTower", Vector3(19, 0, 32), Vector3(20.5, 14, 33.5), &"rust")
	_box(harbor, "CraneJib", Vector3(6, 13.4, 32.4), Vector3(25, 14, 33.1), &"rust")
	for z: float in [37.0, 39.5, 42.0, 44.5, 46.8]:
		for x: float in [-5.8, -2.2]:
			_cylinder(Vector3(x, -3, z), 0.18, 3.2, &"hull")
	_cylinder(Vector3(9, 7.2, 32.75), 0.03, 6.2, &"rust")
	_prop(KIT + "Prop_Crate.gltf", Vector3(9, 6.2, 32.75), 15.0, Vector3(1.3, 0.95, 1.3))
	for i in 4:
		_cylinder(Vector3(15 + i * 4.5, 2.5, 47), 0.15, 14.0 - i * 2.0, &"hull")

	var water := MeshInstance3D.new()
	water.name = "Water"
	var plane := PlaneMesh.new()
	plane.size = Vector2(90, 117)
	water.mesh = plane
	water.position = Vector3(-4, -2.7, 16.5)
	water.material_override = _materials[&"water"]
	water.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_add(_visuals, water)

	# Набережная: швартовые тумбы, канаты, бочки и ящики у воды.
	for x: float in [-20.0, -11.0, 2.0, 14.0, 26.0]:
		_cylinder(Vector3(x, 0, 35.4), 0.25, 0.7, &"rust")
	_prop(PROPS + "Rope_1.gltf", Vector3(-19.4, 0, 35.2), 30.0)
	_prop(PROPS + "Chain_Coil.gltf", Vector3(13.2, 0, 35.0), 70.0)
	_barrels(harbor, "QuayBarrels", Vector3(-13, 0, 31.2))
	_crate_stack(harbor, "QuayCrates", Vector3(10.5, 0, 30.3), Vector3(13.5, 1.2, 31.8))


func _build_west_row() -> void:
	var row := _group(_navigation, "WestRow")
	_box(row, "ChandlerShop", Vector3(-22, 0, 16), Vector3(-8, 6, 30), &"brick")
	_box(row, "Tenement", Vector3(-22, 0, -4), Vector3(-8, 9, 12), &"plaster")
	_box(row, "Tavern", Vector3(-22, 0, -14), Vector3(-8, 6, -8), &"patch")
	_facade("ChandlerShop/Street", Vector3(-8, 0, 30), Vector3(-8, 0, 16), Vector3.RIGHT, 0.0, 2, 6.0, &"stone", 0.4, 3)
	_facade("ChandlerShop/Harbor", Vector3(-22, 0, 30), Vector3(-8, 0, 30), Vector3.BACK, 0.0, 2, 6.0, &"stone", 0.35, 3)
	_facade("Tenement/Street", Vector3(-8, 0, 12), Vector3(-8, 0, -4), Vector3.RIGHT, 0.0, 3, 9.0, &"brick", 0.45, 4)
	_facade("Tenement/Quay", Vector3(-22, 0, -4), Vector3(-22, 0, 12), Vector3.LEFT, 0.0, 3, 9.0, &"brick", 0.3, 4)
	_facade("Tavern/Street", Vector3(-8, 0, -8), Vector3(-8, 0, -14), Vector3.RIGHT, 0.0, 2, 6.0, &"stone", 0.7, 2)
	_facade("Tavern/Plaza", Vector3(-8, 0, -14), Vector3(-22, 0, -14), Vector3.FORWARD, 0.0, 2, 6.0, &"stone", 0.6, 3)
	_chimney(row, Vector3(-19, 9, 8))
	_chimney(row, Vector3(-12, 9, -1))
	_chimney(row, Vector3(-20, 6, 26))
	# Квартал на набережной: укрытия по пути патруля.
	_barrels(row, "QuayBarrelsA", Vector3(-22.8, 0, 8))
	_crate_stack(row, "QuayCratesB", Vector3(-23.5, 0, -2.5), Vector3(-22, 1.2, -1))
	_crate_stack(row, "QuayCratesC", Vector3(-23.5, 0, 19), Vector3(-22, 1.2, 21.5))


func _build_warehouses() -> void:
	var east := _group(_navigation, "Warehouses")
	_box(east, "FishWarehouse", Vector3(8, 0, 16), Vector3(26, 6, 30), &"brick")
	_box(east, "BondedWarehouse", Vector3(8, 0, -17), Vector3(26, 9, 8), &"brick")
	_facade("FishWarehouse/Street", Vector3(8, 0, 16), Vector3(8, 0, 30), Vector3.LEFT, 0.0, 2, 6.0, &"stone", 0.3, 3)
	_facade("FishWarehouse/Harbor", Vector3(8, 0, 30), Vector3(26, 0, 30), Vector3.BACK, 0.0, 2, 6.0, &"stone", 0.25, 4)
	_facade("FishWarehouse/Yard", Vector3(26, 0, 16), Vector3(8, 0, 16), Vector3.FORWARD, 0.0, 2, 6.0, &"stone", 0.2, 4)
	_facade("BondedWarehouse/Street", Vector3(8, 0, -17), Vector3(8, 0, 8), Vector3.LEFT, 0.0, 3, 9.0, &"stone", 0.25, 4)
	_facade("BondedWarehouse/Yard", Vector3(8, 0, 8), Vector3(26, 0, 8), Vector3.BACK, 0.0, 3, 9.0, &"stone", 0.2, 4)
	_facade("BondedWarehouse/Plaza", Vector3(26, 0, -17), Vector3(8, 0, -17), Vector3.FORWARD, 0.0, 3, 9.0, &"stone", 0.3, 4)
	# Крыша таможенного склада: дымоходы и световые фонари — укрытия от дозорного на крыше.
	_chimney(east, Vector3(17, 9, -4))
	_chimney(east, Vector3(24.5, 9, -15.5))
	_box(east, "SkylightA", Vector3(14, 9, -1), Vector3(16.5, 10.2, 1.5), &"rust")
	_box(east, "SkylightB", Vector3(18, 9, -9), Vector3(20.5, 10.2, -6.5), &"rust")
	_chimney(east, Vector3(10, 6, 27))

	# Двор крана между складами: дощатая эстакада над проходом патруля (засада сверху).
	var yard := _group(_navigation, "CraneYard")
	_box(yard, "Gantry", Vector3(9, 2.6, 11), Vector3(25, 3.5, 13), &"planks")
	for x: float in [9.2, 24.5]:
		for z: float in [11.2, 12.5]:
			_box(yard, "GantryPost", Vector3(x, 0, z), Vector3(x + 0.3, 2.6, z + 0.3), &"planks")
	_crate_stack(yard, "GantryCrateHigh", Vector3(20, 0, 13), Vector3(21.5, 2.4, 14.5))
	_crate_stack(yard, "GantryCrateLow", Vector3(20, 0, 14.5), Vector3(21.5, 1.2, 16))
	_barrels(yard, "YardBarrels", Vector3(11, 0, 15))


func _build_street_cover() -> void:
	# Укрытия на Таможенной улице через 4–6 м, попеременно у западной и восточной стороны.
	var street := _group(_navigation, "Street")
	_crate_stack(street, "CratesHarbor", Vector3(4.5, 0, 25.25), Vector3(7.5, 1.2, 26.75))
	_barrels(street, "BarrelsChandler", Vector3(-6.2, 0, 21))
	_wagon(street, "WagonFish", Vector3(5.5, 0, 15), 0.0)
	_stall(street, "StallTenement", Vector3(-6.2, 0, 10), 90.0)
	_crate_stack(street, "CratesBonded", Vector3(5.5, 0, 4.25), Vector3(7, 1.2, 5.75))
	_wagon(street, "WagonTenement", Vector3(-5.5, 0, 0), 180.0)
	_barrels(street, "BarrelsBonded", Vector3(6, 0, -5))
	_crate_stack(street, "CratesTavern", Vector3(-7.2, 0, -11.5), Vector3(-5.7, 1.2, -8.5))


func _build_plaza() -> void:
	var plaza := _group(_navigation, "Plaza")
	# Будка таможни: промежуточная опора западного маршрута по крышам (трактир → будка → стена).
	_box(plaza, "CustomsBooth", Vector3(-16, 0, -20), Vector3(-12, 3, -17), &"patch")
	_box(plaza, "Trough", Vector3(-7.5, 0, -20.5), Vector3(-5, 1.2, -19.5), &"stone")
	_wagon(plaza, "WagonPlaza", Vector3(15, 0, -20.5), 90.0)
	_crate_stack(plaza, "CratesAlley", Vector3(23, 0, -22.5), Vector3(24.5, 1.2, -21))
	# Восточный переулок: ниши у стены складов, где можно переждать дозорного.
	_crate_stack(plaza, "AlleyCratesSouth", Vector3(29.5, 0, 1), Vector3(31, 1.2, 4))
	_barrels(plaza, "AlleyBarrels", Vector3(30.2, 0, -12))
	_crate_stack(plaza, "AlleyCratesNorth", Vector3(29.5, 0, -24), Vector3(31, 1.2, -21))


func _build_compound() -> void:
	var compound := _group(_navigation, "Compound")
	# Стены усадьбы 4.5 м. Ворота 5 × 4.5 м под надвратной башней (крыша 6 м).
	_box(compound, "WallSouthWest", Vector3(-27, 0, -25), Vector3(-4, 4.5, -24), &"stone")
	_box(compound, "WallSouthEast", Vector3(4, 0, -25), Vector3(26, 4.5, -24), &"stone")
	_box(compound, "GatePillarWest", Vector3(-4, 0, -25.5), Vector3(-2.5, 6, -23.5), &"brick")
	_box(compound, "GatePillarEast", Vector3(2.5, 0, -25.5), Vector3(4, 6, -23.5), &"brick")
	_box(compound, "GateLintel", Vector3(-2.5, 4.5, -25.5), Vector3(2.5, 6, -23.5), &"brick")
	_box(compound, "WallWestNorth", Vector3(-27, -3, -63), Vector3(-26, 4.5, -37), &"stone")
	# Шлюз: поднятый щит оставляет над дном канала лаз 1.4 м — только в приседе.
	_box(compound, "SluiceGate", Vector3(-27, -1.6, -37), Vector3(-26, 4.5, -32), &"rust")
	_box(compound, "WallWestSouth", Vector3(-27, -3, -32), Vector3(-26, 4.5, -25), &"stone")
	_box(compound, "WallEastNorth", Vector3(25, 0, -63), Vector3(26, 4.5, -34), &"stone")
	_box(compound, "ServantsGateLintel", Vector3(25, 3, -34), Vector3(26, 4.5, -31), &"stone")
	_box(compound, "WallEastSouth", Vector3(25, 0, -31), Vector3(26, 4.5, -25), &"stone")
	_prop(POLY + "models/large_iron_gate/large_iron_gate_1k.gltf", Vector3(-2.4, 0, -23.9), -110.0, Vector3(0.85, 1.5, 1.0))

	# Особняк: каменный цоколь до уровня террасы, два жилых этажа над ним, часовая башня.
	_box(compound, "MansionPodium", Vector3(-13, 0, -60), Vector3(13, 4.5, -48), &"stone")
	_box(compound, "Mansion", Vector3(-13, 4.5, -60), Vector3(13, 10.5, -48), &"plaster")
	_box(compound, "ClockTower", Vector3(-2.5, 10.5, -57), Vector3(2.5, 19, -52), &"brick")
	_facade("Mansion/Front", Vector3(-13, 0, -48), Vector3(13, 0, -48), Vector3.BACK, 4.5, 2, 10.5, &"brick", 0.75, 0)
	_facade("Mansion/West", Vector3(-13, 0, -48), Vector3(-13, 0, -60), Vector3.LEFT, 4.5, 2, 10.5, &"brick", 0.5, 0)
	_clock_face(Vector3(0, 16.2, -51.95))
	_chimney(compound, Vector3(-9, 10.5, -55))
	_chimney(compound, Vector3(9, 10.5, -55))
	_box(compound, "Terrace", Vector3(-9, 0, -48), Vector3(9, 4.5, -44), &"stone")
	_box(compound, "TerraceLanding", Vector3(9, 0, -48), Vector3(13, 4.5, -44), &"stone")
	# Балкон второго этажа над маршрутом цели: засада сверху.
	_box(compound, "Balcony", Vector3(-3, 7.2, -48), Vector3(3, 7.5, -46.5), &"stone")
	_railing("BalconyRail", Vector3(-3, 7.5, -46.55), Vector3(3, 7.5, -46.55))
	_railing("TerraceRailWest", Vector3(-9, 4.5, -44.05), Vector3(-1.5, 4.5, -44.05))
	_railing("TerraceRailEast", Vector3(1.5, 4.5, -44.05), Vector3(9, 4.5, -44.05))
	# Парадная лестница (пандус 18°) с восточного края двора на террасу.
	_ramp(compound, "GrandStairs", Vector3(11.5, 0, -30), Vector3(11.5, 4.5, -44), 3.0, 0.6, &"stone")
	_box(compound, "CarriageHouse", Vector3(16, 0, -60), Vector3(25, 6, -48), &"brick")
	_facade("CarriageHouse/Front", Vector3(16, 0, -48), Vector3(25, 0, -48), Vector3.BACK, 0.0, 2, 6.0, &"stone", 0.3, 2)

	# Лодочный сарай: бассейн за шлюзом, мостки, крыша 4 м — засада над часовым.
	_box(compound, "BoathouseRoof", Vector3(-26, 3.7, -41), Vector3(-14, 4, -29), &"planks")
	for corner: Vector2 in [Vector2(-25.8, -40.8), Vector2(-14.4, -40.8), Vector2(-25.8, -29.4), Vector2(-14.4, -29.4)]:
		var bottom := -3.0 if corner.x < -17.0 else 0.0
		_box(compound, "BoathousePost", Vector3(corner.x, bottom, corner.y), Vector3(corner.x + 0.3, 3.7, corner.y + 0.3), &"planks")
	_box(compound, "MooredLaunch", Vector3(-24, -3, -38), Vector3(-20, -2, -35), &"hull")
	_crate_stack(compound, "BoathouseClimbCrate", Vector3(-18.5, -3, -32), Vector3(-17, -1.5, -30.5))

	# Двор: фонтан, живые изгороди, ящики у калитки, карета у каретного сарая.
	_box(compound, "Fountain", Vector3(-2.5, 0, -36.5), Vector3(2.5, 0.9, -31.5), &"stone")
	_box(compound, "FountainColumn", Vector3(-0.6, 0, -34.6), Vector3(0.6, 3.2, -33.4), &"stone")
	_box(compound, "HedgeWest", Vector3(-13, 0, -40), Vector3(-12, 1.3, -30), &"hedge")
	_box(compound, "HedgeEast", Vector3(6, 0, -41), Vector3(7, 1.3, -33), &"hedge")
	_crate_stack(compound, "CratesServants", Vector3(21, 0, -30), Vector3(22.5, 1.2, -28.5))
	_wagon(compound, "Carriage", Vector3(19, 0, -42), 0.0)
	# Подъём на террасу с запада: ящики у стены, увитой плющом (1.2 → 2.6 → 4.5).
	_crate_stack(compound, "TerraceCrateLow", Vector3(-12, 0, -47), Vector3(-10.5, 1.2, -45.5))
	_crate_stack(compound, "TerraceCrateHigh", Vector3(-10.5, 0, -47), Vector3(-9, 2.6, -45.5))
	for z: float in [-47.5, -46.0, -44.6]:
		_prop(KIT + "Prop_Vine4.gltf", Vector3(-9.05, 4.3, z), -90.0)


# --- Свет ----------------------------------------------------------------------------------------

func _build_lamps() -> void:
	# Тени только у четырёх источников: луна и три фонаря у ключевых мест.
	_street_lamp(Vector3(-9, 0, 33.5), true)
	_street_lamp(Vector3(-7.4, 0, 19), false)
	_street_lamp(Vector3(7.4, 0, 3), false)
	_street_lamp(Vector3(-7.4, 0, -12.5), false)
	_street_lamp(Vector3(7.5, 0, -21), false)
	_street_lamp(Vector3(-22.6, 0, 14), false)
	_street_lamp(Vector3(-22.6, 0, -16), false)
	_street_lamp(Vector3(-10, 0, -29), false)
	_street_lamp(Vector3(16, 0, -36), false)
	_light(Vector3(0, 6.7, -22.9), true, 3.0, 12.0)
	_light(Vector3(0, 7.0, -45.2), true, 5.0, 16.0)
	_light(Vector3(-7, 6.2, -45.5), false, 2.5, 9.0)
	_light(Vector3(7, 6.2, -45.5), false, 2.5, 9.0)
	_wall_lantern(Vector3(-27, 0.6, 22), Vector3.LEFT)
	_wall_lantern(Vector3(8, 4.6, 29.4), Vector3.LEFT)
	_wall_lantern(Vector3(17, 4.6, 8), Vector3.BACK)
	_wall_lantern(Vector3(31, 2.4, -6), Vector3.LEFT)
	_wall_lantern(Vector3(31, 2.4, -28), Vector3.LEFT)
	_wall_lantern(Vector3(-14, 2.6, -29), Vector3.BACK)
	_wall_lantern(Vector3(20.5, 3.2, -48), Vector3.BACK)
	_wall_lantern(Vector3(-8, 3.0, -11), Vector3.RIGHT)
	_light(Vector3(21, 4.2, 47), false, 1.4, 8.0)


func _street_lamp(at: Vector3, shadows: bool) -> void:
	_box(_navigation.get_node(^"Street") if _navigation.has_node(^"Street") else _navigation, "LampPost",
			at + Vector3(-0.15, 0, -0.15), at + Vector3(0.15, 3.9, 0.15), &"rust", false)
	_prop(POLY + "models/street_lamp_01/street_lamp_01_1k.gltf", at, 0.0)
	_glow(at + Vector3(0, 3.45, 0))
	_light(at + Vector3(0, 3.45, 0), shadows, 2.4, 11.0)


func _wall_lantern(at: Vector3, outward: Vector3) -> void:
	_prop(POLY + "models/street_lamp_02/street_lamp_02_1k.gltf", at, rad_to_deg(atan2(outward.x, outward.z)))
	_glow(at + outward * 0.55 + Vector3(0, 0.55, 0))
	_light(at + outward * 0.6 + Vector3(0, 0.5, 0), false, 1.6, 8.0)


func _light(at: Vector3, shadows: bool, energy: float, reach: float) -> void:
	var light := OmniLight3D.new()
	light.name = "Lamp"
	light.position = at
	light.light_color = WARM
	light.light_energy = energy
	light.light_volumetric_fog_energy = 1.6
	light.shadow_enabled = shadows
	light.omni_range = reach
	light.omni_attenuation = 1.4
	_add(_lamps, light)


func _glow(at: Vector3) -> void:
	var bulb := MeshInstance3D.new()
	bulb.name = "Glow"
	bulb.mesh = _glow_sphere
	bulb.material_override = _materials[&"lamp_glow"]
	bulb.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	bulb.position = at
	_add(_lamps, bulb)


# --- Персонажи -----------------------------------------------------------------------------------

func _build_actors() -> void:
	_actors = _group(_root, "Actors")
	_actors.unique_name_in_owner = true
	_routes = _group(_actors, "Routes")
	_guard("QuayPatrol", [[Vector3(-24.5, 0, 27), 3.0], [Vector3(-24.5, 0, -20), 4.0]])
	_guard("StreetPatrol", [[Vector3(1.5, 0, 25), 4.0], [Vector3(1.5, 0, -12), 4.0]])
	_guard("GateSentry", [[Vector3(-3.5, 0, -21.5), 6.0], [Vector3(3.5, 0, -21.5), 6.0]])
	_guard("RoofWatch", [
		[Vector3(12, 9, 4), 4.0], [Vector3(22, 9, 4), 2.0], [Vector3(22, 9, -12), 4.0], [Vector3(12, 9, -12), 2.0],
	])
	_guard("AlleyWatch", [
		[Vector3(15, 0, 12), 3.0], [Vector3(28.5, 0, 12), 0.0], [Vector3(28.5, 0, -29), 5.0], [Vector3(28.5, 0, 11.5), 0.0],
	])
	_guard("CourtyardPatrol", [
		[Vector3(-8, 0, -28), 2.0], [Vector3(8, 0, -28), 2.0], [Vector3(8, 0, -42), 3.0], [Vector3(-8, 0, -42), 3.0],
	])
	_guard("BoathouseGuard", [[Vector3(-15.5, 0, -35), 5.0], [Vector3(-8.5, 0, -35), 3.0]])
	var target := _guard("HarbourmasterVane", [[Vector3(-6, 4.5, -46.6), 6.0], [Vector3(6, 4.5, -46.6), 6.0]])
	target.set(&"archetype", &"noble")
	target.set(&"coat", load("res://materials/noble_coat.tres"))
	target.set(&"is_mission_target", true)
	_root.set_editable_instance(target, true)
	var visual := target.get_node(^"Visual")
	visual.set(&"show_hood", false)


func _guard(guard_name: String, points: Array) -> Node3D:
	var route := Node3D.new()
	route.name = guard_name
	route.set_script(load("res://features/guard/patrol_route.gd"))
	_add(_routes, route)
	var labels := "ABCDEFGH"
	for i in points.size():
		var point := Marker3D.new()
		point.name = labels[i]
		point.set_script(load("res://features/guard/patrol_point.gd"))
		var row: Array = points[i]
		point.position = row[0]
		point.set(&"wait_seconds", row[1])
		_add(route, point)
	var guard := (load("res://features/guard/guard.tscn") as PackedScene).instantiate() as Node3D
	guard.name = guard_name
	var first: Array = points[0]
	guard.position = first[0]
	_add(_actors, guard)
	guard.set(&"patrol_route", route)
	return guard


func _build_mission_points() -> void:
	var spawn := Marker3D.new()
	spawn.name = "PlayerSpawn"
	spawn.position = Vector3(-4, 0, 45)
	_add(_root, spawn)

	var extraction := Area3D.new()
	extraction.name = "Extraction"
	extraction.set_script(load("res://features/mission/extraction_zone.gd"))
	extraction.position = Vector3(-4, 0, 42)
	extraction.collision_layer = 16
	extraction.collision_mask = 2
	extraction.monitorable = false
	_add(_root, extraction)
	var shape := CollisionShape3D.new()
	shape.name = "Shape"
	var box := BoxShape3D.new()
	box.size = Vector3(5, 3, 10)
	shape.shape = box
	shape.position = Vector3(0, 1.5, 0)
	_add(extraction, shape)
	var beacon := _group(extraction, "Beacon")
	var pillar := MeshInstance3D.new()
	pillar.name = "Pillar"
	var mesh := CylinderMesh.new()
	mesh.top_radius = 0.12
	mesh.bottom_radius = 0.12
	mesh.height = 3.0
	pillar.mesh = mesh
	pillar.material_override = _materials[&"beacon"]
	pillar.position = Vector3(0, 1.5, 3)
	_add(beacon, pillar)
	var light := OmniLight3D.new()
	light.name = "Light"
	light.light_color = Color(1, 0.8, 0.45)
	light.light_energy = 2.5
	light.omni_range = 9.0
	light.position = Vector3(0, 3.2, 3)
	_add(beacon, light)
	extraction.set(&"beacon", beacon)
	_root.set(&"player_spawn", spawn)
	_root.set(&"extraction_zone", extraction)


# --- Оформление: фасады и пропы ------------------------------------------------------------------

## Фасад вдоль грани коробки от `from` до `to` (по земле), наружу — `outward`: высокие окна (часть
## светится тёплым светом), двери на первом этаже через `door_every` окон, тяги между этажами, цоколь
## и карниз. Всё собирается в три MultiMesh на фасад: мало вызовов отрисовки, легко заменить целиком.
## `path` — «Здание/Грань»: группа в Visuals.
func _facade(path: String, from: Vector3, to: Vector3, outward: Vector3, base_y: float, floors: int,
		top_y: float, trim: StringName, lit_ratio: float, door_every: int) -> void:
	var group := _visual_group(path)
	var along := to - from
	along.y = 0.0
	var length := along.length()
	var direction := along / length
	var facing := Basis(Vector3.UP, atan2(outward.x, outward.z))
	var count := int(floor((length - 0.8) / WINDOW_SPACING))
	var margin := (length - count * WINDOW_SPACING) * 0.5
	var lit: Array[Transform3D] = []
	var dark: Array[Transform3D] = []
	var trims: Array[Transform3D] = []
	var middle := (from + to) * 0.5
	for level in floors:
		var floor_y := base_y + level * FLOOR_HEIGHT
		for i in count:
			var at := from + direction * (margin + WINDOW_SPACING * (i + 0.5))
			at.y = floor_y
			var is_door := level == 0 and base_y == 0.0 and door_every > 0 and i % door_every == door_every / 2
			if is_door:
				dark.append(Transform3D(facing * Basis.from_scale(Vector3(1.3, 2.5 / WINDOW_SIZE.y, 1)), at + outward * PANE_OFFSET + Vector3(0, 1.25, 0)))
				trims.append(_trim_box(facing, at + Vector3(0, 2.62, 0), outward, Vector3(1.7, 0.24, 0.16)))
				continue
			var pane := at + outward * PANE_OFFSET + Vector3(0, 1.0 + WINDOW_SIZE.y * 0.5, 0)
			(lit if _rng.randf() < lit_ratio else dark).append(Transform3D(facing, pane))
			trims.append(_trim_box(facing, at + Vector3(0, 0.95, 0), outward, Vector3(1.3, 0.1, 0.24)))
			trims.append(_trim_box(facing, at + Vector3(0, 1.0 + WINDOW_SIZE.y + 0.11, 0), outward, Vector3(1.3, 0.22, 0.16)))
		if level > 0:
			trims.append(_trim_box(facing, Vector3(middle.x, floor_y - 0.08, middle.z), outward, Vector3(length + 0.1, 0.16, 0.1)))
	trims.append(_trim_box(facing, Vector3(middle.x, top_y - 0.4, middle.z), outward, Vector3(length + 0.3, 0.4, 0.3)))
	if base_y == 0.0:
		trims.append(_trim_box(facing, Vector3(middle.x, 0.0, middle.z), outward, Vector3(length + 0.1, 0.6, 0.06)))
	_multimesh(group, "LitWindows", _window_quad, lit, &"window_lit", false)
	_multimesh(group, "DarkWindows", _window_quad, dark, &"window_dark", false)
	_multimesh(group, "Trim", _unit_box, trims, trim, true)


## Брусок обрамления, прижатый к грани: `bottom` — середина нижней кромки на плоскости грани.
func _trim_box(facing: Basis, bottom: Vector3, outward: Vector3, size: Vector3) -> Transform3D:
	return Transform3D(facing * Basis.from_scale(size), bottom + Vector3(0, size.y * 0.5, 0) + outward * (size.z * 0.5))


func _multimesh(group: Node3D, node_name: String, mesh: Mesh, transforms: Array[Transform3D],
		material: StringName, shadows: bool) -> void:
	if transforms.is_empty():
		return
	var multimesh := MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.mesh = mesh
	multimesh.instance_count = transforms.size()
	for i in transforms.size():
		multimesh.set_instance_transform(i, transforms[i])
	var node := MultiMeshInstance3D.new()
	node.name = node_name
	node.multimesh = multimesh
	node.material_override = _materials[material]
	if not shadows:
		node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_add(group, node)


## Кованые перила: стойки через 1 м и поручень (только вид, без коллизии).
func _railing(rail_name: String, from: Vector3, to: Vector3) -> void:
	var group := _visual_group("Compound/" + rail_name)
	var along := to - from
	var facing := Basis(Vector3.UP, atan2(-along.z, along.x))
	var parts: Array[Transform3D] = []
	var posts := int(ceil(along.length()))
	for i in posts + 1:
		var at := from + along * (float(i) / posts)
		parts.append(Transform3D(Basis.from_scale(Vector3(0.05, 1.0, 0.05)), at + Vector3(0, 0.5, 0)))
	parts.append(Transform3D(facing * Basis.from_scale(Vector3(along.length(), 0.06, 0.08)), (from + to) * 0.5 + Vector3(0, 1.0, 0)))
	_multimesh(group, "Rail", _unit_box, parts, &"rust", true)


## Группа оформления в Visuals по пути «Здание/Грань» (создаётся при первом обращении).
func _visual_group(path: String) -> Node3D:
	var node := _visuals
	for part in path.split("/"):
		var child := node.get_node_or_null(NodePath(part)) as Node3D
		node = child if child != null else _group(node, part)
	return node


## Дымоход: коробка с коллизией (укрытие на крыше) и колпак-труба сверху.
func _chimney(parent: Node3D, at: Vector3) -> void:
	_box(parent, "Chimney", at + Vector3(-0.5, 0, -0.6), at + Vector3(0.5, 2.6, 0.6), &"brick")
	_cylinder(at + Vector3(-0.2, 2.6, 0), 0.14, 0.5, &"rust")
	_cylinder(at + Vector3(0.2, 2.6, 0), 0.14, 0.4, &"rust")


func _clock_face(at: Vector3) -> void:
	var face := MeshInstance3D.new()
	face.name = "ClockFace"
	var disc := CylinderMesh.new()
	disc.top_radius = 1.4
	disc.bottom_radius = 1.4
	disc.height = 0.1
	face.mesh = disc
	face.material_override = _materials[&"clock_face"]
	face.position = at
	face.rotation_degrees.x = 90.0
	_add(_visuals, face)
	var light := OmniLight3D.new()
	light.name = "ClockLight"
	light.position = at + Vector3(0, 0, 1.0)
	light.light_color = Color(0.95, 0.88, 0.7)
	light.light_energy = 1.2
	light.omni_range = 6.0
	_add(_lamps, light)


## Штабель ящиков: скрытая коробка-коллизия и модели ящиков по её объёму (ячейка ~1.5 × 1.2 м).
func _crate_stack(parent: Node3D, stack_name: String, low: Vector3, high: Vector3) -> void:
	_box(parent, stack_name, low, high, &"planks", false)
	var size := high - low
	var columns := maxi(1, roundi(size.x / 1.5))
	var rows := maxi(1, roundi(size.z / 1.5))
	var levels := maxi(1, roundi(size.y / 1.2))
	var cell := Vector3(size.x / columns, size.y / levels, size.z / rows)
	for cx in columns:
		for cz in rows:
			for cy in levels:
				var at := low + Vector3((cx + 0.5) * cell.x, cy * cell.y, (cz + 0.5) * cell.z)
				var scale := Vector3(cell.x / 1.08, cell.y / 1.06, cell.z / 1.08)
				_prop(KIT + "Prop_Crate.gltf", at, 90.0 * _rng.randi_range(0, 3), scale)


func _barrels(parent: Node3D, cluster_name: String, center: Vector3) -> void:
	_box(parent, cluster_name, center + Vector3(-0.7, 0, -0.7), center + Vector3(0.7, 1.15, 0.7), &"planks", false)
	for offset: Vector2 in [Vector2(-0.35, -0.35), Vector2(0.35, -0.35), Vector2(-0.35, 0.35), Vector2(0.35, 0.35)]:
		_prop(PROPS + "Barrel.gltf", center + Vector3(offset.x, 0, offset.y), _rng.randf_range(0, 360), Vector3(1, 1.28, 1))


func _wagon(parent: Node3D, wagon_name: String, center: Vector3, yaw: float) -> void:
	var along_z := absf(sin(deg_to_rad(yaw))) < 0.5
	var half := Vector3(1.0, 0, 2.0) if along_z else Vector3(2.0, 0, 1.0)
	_box(parent, wagon_name, center - half, center + half + Vector3(0, 1.5, 0), &"planks", false)
	var forward := Basis(Vector3.UP, deg_to_rad(yaw)) * Vector3.BACK
	_prop(KIT + "Prop_Wagon.gltf", center + forward * 1.14, yaw)


func _stall(parent: Node3D, stall_name: String, center: Vector3, yaw: float) -> void:
	var along_z := absf(sin(deg_to_rad(yaw))) > 0.5
	var half := Vector3(0.5, 0, 0.95) if along_z else Vector3(0.95, 0, 0.5)
	_box(parent, stall_name, center - half, center + half + Vector3(0, 1.3, 0), &"planks", false)
	_prop(PROPS + "Stall_Empty.gltf", center, yaw)
	_prop(PROPS + "Bag.gltf", center + Vector3(0.9, 0, 0.9), 20.0)


# --- Низкоуровневые помощники --------------------------------------------------------------------

## Коробка Block по двум углам. `shown = false` — только коллизия (под моделью или граница карты).
func _box(parent: Node3D, box_name: String, low: Vector3, high: Vector3, material: StringName,
		shown: bool = true) -> StaticBody3D:
	var block := StaticBody3D.new()
	block.set_script(_block_script)
	block.name = box_name
	block.collision_mask = 0
	block.position = Vector3((low.x + high.x) * 0.5, low.y, (low.z + high.z) * 0.5)
	block.set(&"size", high - low)
	block.set(&"material", _materials[material])
	block.visible = shown
	_add(parent, block)
	return block


## Наклонная плита: верхняя грань идёт от `low` до `high` (центры торцов).
func _ramp(parent: Node3D, ramp_name: String, low: Vector3, high: Vector3, width: float,
		thickness: float, material: StringName) -> void:
	var run := high - low
	var z_axis := run.normalized()
	var x_axis := Vector3.UP.cross(z_axis).normalized()
	var y_axis := z_axis.cross(x_axis)
	if y_axis.y < 0.0:
		x_axis = -x_axis
		y_axis = -y_axis
	var block := _box(parent, ramp_name, Vector3.ZERO, Vector3(width, thickness, run.length()), material)
	block.transform = Transform3D(Basis(x_axis, y_axis, z_axis), (low + high) * 0.5 - y_axis * thickness)


func _cylinder(base: Vector3, radius: float, height: float, material: StringName) -> void:
	var post := MeshInstance3D.new()
	post.name = "Post"
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = height
	mesh.radial_segments = 12
	post.mesh = mesh
	post.material_override = _materials[material]
	post.position = base + Vector3(0, height * 0.5, 0)
	_add(_visuals, post)


func _plane(plane_name: String, low: Vector3, high: Vector3, material: StringName) -> void:
	var floor_mesh := MeshInstance3D.new()
	floor_mesh.name = plane_name
	var plane := PlaneMesh.new()
	plane.size = Vector2(high.x - low.x, high.z - low.z)
	floor_mesh.mesh = plane
	floor_mesh.material_override = _materials[material]
	floor_mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	floor_mesh.position = (low + high) * 0.5
	_add(_visuals, floor_mesh)


func _prop(path: String, at: Vector3, yaw_deg: float, scale: Vector3 = Vector3.ONE,
		parent: Node3D = null) -> Node3D:
	if not _scenes.has(path):
		_scenes[path] = load(path)
	var instance := _scenes[path].instantiate() as Node3D
	instance.name = path.get_file().get_basename()
	instance.transform = Transform3D(Basis(Vector3.UP, deg_to_rad(yaw_deg)) * Basis.from_scale(scale), at)
	_add(parent if parent != null else _props, instance)
	return instance


func _group(parent: Node, group_name: String) -> Node3D:
	var node := Node3D.new()
	node.name = group_name
	_add(parent, node)
	return node


func _add(parent: Node, child: Node) -> void:
	parent.add_child(child, true)
	child.owner = _root


## Ссылки на внешние ресурсы оставляем только путями. UID ассетов живут в их .import-файлах, а те
## в каждой рабочей копии свои: чужой UID дал бы предупреждение при загрузке сцены.
func _strip_external_uids() -> void:
	var pattern := RegEx.create_from_string(" uid=\"uid://[a-z0-9]+\"(?= path=)")
	var files := PackedStringArray([OUTPUT, "res://levels/harbor_district/harbor_environment.tres"])
	for file in DirAccess.get_files_at(MATERIALS):
		if file.ends_with(".tres"):
			files.append(MATERIALS + file)
	for path in files:
		var lines := FileAccess.get_file_as_string(path).split("\n")
		for i in lines.size():
			if lines[i].begins_with("[ext_resource"):
				lines[i] = pattern.sub(lines[i], "")
		var out := FileAccess.open(path, FileAccess.WRITE)
		out.store_string("\n".join(lines))
		out.close()


func _count(node: Node) -> int:
	var total := 1
	for child in node.get_children():
		total += _count(child)
	return total
