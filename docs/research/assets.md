# Бесплатные визуальные ассеты для стелс-демо

Дата сбора: 14.12.2026. Целевой движок: Godot 4.7.2, рендер Forward+.
Целевой вид: стилизованный «живописный» реализм, мрачный портовый город XIX века (кирпич и штукатурка,
брусчатка, чугунные фонари, ящики, бочки, повозки, доки, стена с воротами, особняк с террасой).
Мир собственный: ничего из коммерческих игр не брали и ничему конкретному не подражали.

Всё скачано без логина и лежит в `game/assets/third_party/` (346 МБ, 747 файлов). У каждого пака
рядом лежит `LICENSE.txt` с текстом лицензии, ссылкой на источник и пометкой о том, что вырезано.
Все лицензии CC0, атрибуция нигде не обязательна. Скрипты и исполняемые файлы из архивов не
запускались, файлы в git не добавлялись, существующие сцены и скрипты не правились.

## 1. Что скачано

| Что | Источник | Лицензия | Атрибуция | Путь (от `game/assets/third_party/`) | Размер | Формат |
|---|---|---|---|---|---|---|
| Medieval Village MegaKit, Standard: 176 модульных деталей (стены из штукатурки, кирпича и бутового камня, углы, двери, рамы, окна, ставни, полы, перекрытия, выносы этажей, крыши из черепицы и досок, слуховые окна, балконы, наружные и внутренние лестницы, кованая ограда, дымоходы, повозка, ящик, плющ) | [quaternius.com](https://quaternius.com/packs/medievalvillagemegakit.html) / [itch.io](https://quaternius.itch.io/medieval-village-megakit) | CC0 1.0 | не нужна (желательно «Quaternius») | `quaternius/medieval_village_megakit/glTF/` + `wear_masks/` | 79 МБ | glTF + PNG 2K–4K |
| Fantasy Props MegaKit, Standard: 94 пропа (бочки, ящики, фермерские ящики, мешок, ведро, верёвки, цепь, настенный фонарь, факел, свечи, люстра, лавка, стол, стул, шкафы, книги, тележка-лоток, сундук, ключи, монеты, оружейная стойка, наковальня, верстак) | [quaternius.com](https://quaternius.com/packs/fantasypropsmegakit.html) / [itch.io](https://quaternius.itch.io/fantasy-props-megakit) | CC0 1.0 | не нужна | `quaternius/fantasy_props_megakit/glTF/` | 45 МБ | glTF + PNG (4 trim-набора) |
| Universal Base Characters, Standard: 2 тела «Superhero» (М/Ж) с головой, глазами и бровями, 8 причёсок и бровей, привязанных к кости головы | [quaternius.com](https://quaternius.com/packs/universalbasecharacters.html) / [itch.io](https://quaternius.itch.io/universal-base-characters) | CC0 1.0 | не нужна | `quaternius/universal_base_characters/base_characters/`, `hairstyles/` | 45 МБ | glTF, скелет 65 костей |
| Modular Character Outfits – Fantasy, Standard: 4 готовых костюма (Ranger М/Ж с капюшоном, наплечником, поясами и сапогами; Peasant М/Ж), по 2 запасных цвета на каждую ткань | [quaternius.com](https://quaternius.com/packs/modularcharacteroutfitsfantasy.html) / [itch.io](https://quaternius.itch.io/modular-character-outfits-fantasy) | CC0 1.0 | не нужна | `quaternius/modular_character_outfits_fantasy/Outfits/`, `color_variants/` | 84 МБ | glTF + PNG 4K, тот же скелет |
| Universal Animation Library, Standard: 43 клипа, есть манекен | [quaternius.com](https://quaternius.com/packs/universalanimationlibrary.html) / [itch.io](https://quaternius.itch.io/universal-animation-library) | CC0 1.0 | не нужна | `quaternius/universal_animation_library/UAL1_Standard.glb` | 7.8 МБ | GLB (без root motion) |
| Universal Animation Library 2, Standard: 43 клипа | [quaternius.com](https://quaternius.com/packs/universalanimationlibrary2.html) / [itch.io](https://quaternius.itch.io/universal-animation-library-2) | CC0 1.0 | не нужна | `quaternius/universal_animation_library_2/UAL2_Standard.glb` | 7.8 МБ | GLB |
| Модели Poly Haven: `street_lamp_01` (викторианский фонарный столб), `street_lamp_02` (настенный фонарь), `large_iron_gate` (кованые двустворчатые ворота), `modular_wooden_pier` (модульный деревянный пирс со сваями), `wooden_barrels_01` (бочки и их обломки), `wooden_crate_01` (дощатый ящик) | [polyhaven.com](https://polyhaven.com/models) | CC0 | не нужна (желательно: Josh Dean, Rico Cilliers, James Ray Cock) | `polyhaven/models/<id>/` | 24 МБ | glTF + JPG 1K |
| Текстуры Poly Haven, PBR (diff, nor_gl, arm): `factory_brick` 2K, `cobblestone_floor_08` 2K, `worn_plaster_wall` 2K, `red_brick_plaster_patch_02` 1K, `cobblestone_floor_04` 1K (мокрая брусчатка со мхом), `weathered_planks` 1K, `rusty_metal_02` 1K, `roof_slates_02` 1K (шиферная кровля), `seaworn_stone_tiles` 1K (камень набережной и стен) | [polyhaven.com](https://polyhaven.com/textures) | CC0 | не нужна (желательно: Rob Tuytel, Dimitrios Savva, Dario Barresi) | `polyhaven/textures/<id>/` | 37 МБ | JPG |
| HDRI Poly Haven, ночное небо без земли: `kloppenheim_07_puresky` (пасмурно, луна в разрыве облаков) и `kloppenheim_02_puresky` (ясно, луна и звёзды) | [polyhaven.com](https://polyhaven.com/hdris) | CC0 | не нужна (желательно: Greg Zaal, Jarod Guest) | `polyhaven/hdri/<id>/` | 10 МБ | HDR 2K |
| ambientCG `Ground094C` (сырая тёмная земля для двора и проулков), `Grass005` (газон усадьбы) | [ambientcg.com](https://ambientcg.com/a/Ground094C), [ambientcg.com](https://ambientcg.com/a/Grass005) | CC0 1.0 | не нужна | `ambientcg/<id>/` | 8.7 МБ | JPG 1K (Color, NormalGL, Roughness, AO) |

Лицензии проверены на самих страницах: у каждого пака Quaternius на странице стоит ссылка на CC0, и
в архиве лежит License_Standard.txt с текстом CC0. Для Poly Haven смотрели
[polyhaven.com/license](https://polyhaven.com/license): «Our assets are all licensed as CC0», «You do not
need to give credit». Для ambientCG — [docs.ambientcg.com/license](https://docs.ambientcg.com/license/).

**Как скачивалось.** У Quaternius бесплатная Standard-версия отдаётся через itch.io по схеме «pay what
you want → No thanks, just take me to the downloads». Логин не нужен, я прошёл её обычными
HTTP-запросами. У Poly Haven файлы брались через публичный API `api.polyhaven.com/files/<id>`, у
ambientCG — прямые ZIP по ссылке `ambientcg.com/get?file=...`.

**Что вырезано, чтобы паки оставались компактными:** FBX и OBJ дубли, сборки для Unity и Unreal,
исходники `.blend`, `.usdc` и `.mtlx`, нормали в DirectX-формате, карты displacement с ambientCG,
версии анимаций с root motion (`*_RM`), «Legacy»-версия костюмов, отдельные модульные части костюмов
(в `Outfits/` лежат те же части в собранном виде) и общая папка `Textures` (glTF ссылаются на свои
копии). У ambientCG удалены готовые `.tres`: они ссылались на удалённую карту высот и содержали
невалидные uid.

**Правки внутри паков.** В `universal_base_characters/base_characters/` glTF ссылаются на
`T_Eye_Normal_png.png` и `T_Hair_1_Normal_png.png`, а в архиве эти файлы лежат без суффикса `_png`.
Это ошибка в исходном паке. Я переименовал файлы под ссылки и удалил два неиспользуемых дубля. Сами
`.gltf` не менял. Скрипт проверил, что каждый `uri` во всех `.gltf` указывает на существующий файл.

## 2. Как паки ложатся в стиль

- **Medieval Village MegaKit** — основа застройки. Текстуры нарисованы вручную в trim-sheet-подходе
  (см. `Preview.jpg`), то есть это уже готовая «живописная» стилизация. Сейчас кит выглядит как
  солнечная фахверковая деревня. Сдвиг в XIX век:
  - брать стены `Wall_UnevenBrick_*` и `Wall_Plaster_*`, а `Wall_Plaster_WoodGrid` (фахверк) и
    деревянные крыши использовать только на окраине или в доках;
  - перекрасить штукатурку в холодный серо-охристый, а кирпич в закопчённый тёмно-красный
    (`T_RedBrick_BaseColor.png` уже есть в паке);
  - заменить материал черепицы на шифер `roof_slates_02` (раскладку UV деталей крыши придётся
    проверить, см. п. 3);
  - добавить высоты: 3–4 этажа вместо 1–2, узкие фасады, дымоходы `Prop_Chimney*` и ограда
    `Prop_MetalFence_Ornament` для усадьбы.

  Модульная сетка 2 × 2 м, высота этажа около 3 м. Это совпадает с греймодульной геометрией
  `demo_district` (дома высотой 9 м, игрок 1.8 м).
- **Fantasy Props MegaKit.** Бочки, ящики, мешки, верёвки, цепи, ведра, настенные фонари, лотки,
  тележка, лавки — всё это нужно для дока и двора. Из «фэнтези» (зелья, свитки, котёл, монеты,
  оружие) берём немногое или ничего. Стиль совпадает с MegaKit: один автор, общие trim-текстуры.
- **Poly Haven модели** — реалистичный фотоскан. Чугунные фонари и кованые ворота дают
  викторианскую «подпись», которой нет у Quaternius. Чтобы они не выбивались из рисованного
  окружения, нужен общий пост-эффект (п. 5) и приглушение деталей: нормали слабее, шероховатость
  выше, цвет сведён к палитре. Пирс подходит под доки как есть. Бочки и ящик — запасной вариант,
  если quaternius-пропы окажутся слишком «мультяшными» рядом с камерой от первого лица.
- **Текстуры Poly Haven и ambientCG** — фотореалистичные PBR. Их роль — покрыть крупные плоскости,
  которых нет в ките или которые в ките слишком «деревенские»: мостовая, набережная, кровля,
  стена усадьбы, мокрые участки, двор. Для живописности их обрабатывают (п. 5). Брать 1K–2K
  намеренно: мелкие детали всё равно сглаживаются при стилизации.
- **Персонажи Quaternius.** Стилизованные, крупные пропорции. Охранник — Ranger (капюшон, кожаные
  ремни, наплечник) в тёмных тонах из `color_variants/`. Горожане и цель — Peasant. Чтобы цель
  выглядела дворянином, его стоит перекрасить в тёмно-зелёный или бордовый и добавить стойку из
  анимаций `Walk_Formal_Loop`, `Idle_FoldArms_Loop`. Тело «Superhero» мускулистее, чем «Regular»,
  под которое шились костюмы. Под одеждой его не видно, но от тела нужна только голова (п. 3).
- **HDRI.** `kloppenheim_07_puresky` — основная ночь: пасмурно, луна пробивается сквозь облака, то
  есть мрачно. `kloppenheim_02_puresky` — запасная ясная лунная ночь. Обе без земли, поэтому подходят
  как небо. Превью у Poly Haven ярко экспонированы, в игре энергию неба нужно сильно уменьшить.

## 3. Что сделать при импорте в Godot 4.7.2

**Общее.** Первое открытие проекта импортирует около 750 файлов, включая текстуры 4K. Это займёт
несколько минут и на этом ПК считается тяжёлой задачей: стоит взять `<pc-lock>\heavy.lock`, как
`tools/cargo.sh`. Импорт в редакторе я не запускал: это отдельный шаг, он создаёт `.import` и кэш
в `.godot/`.

**Масштаб.** Везде 1 единица = 1 м, ничего масштабировать не нужно.

| Модель | Размер |
|---|---|
| Стена MegaKit | 2.0 × 3.12 × 0.41 м (с нахлёстом) |
| Пол MegaKit | 2 × 2 м |
| Ящик Prop_Crate | 1.08 м |
| Повозка Prop_Wagon | 1.95 × 1.53 × 4.0 м |
| Фонарный столб street_lamp_01 | 3.9 м |
| Ворота large_iron_gate | 2.95 × 2.93 м |
| Персонажи | ~1.82 м |

Укрытия в грейбоксе — 1.5 × 1.2 × 1.5 м. Чтобы получить такое укрытие, ящики Quaternius надо
масштабировать в 1.2–1.4 раза или ставить штабелем.

**Материалы.**
- glTF импортируется в `StandardMaterial3D` автоматически. У MegaKit roughness и ORM лежат в канале
  metallicRoughness, у пропов — ORM.
- Материалы стоит один раз вынести наружу: Advanced Import Settings → Materials → «Use External» и
  путь в `game/materials/...`. Тогда все 176 деталей разделяют несколько материалов, и стилизацию
  или перекраску можно делать в одном месте.
- У деталей MegaKit есть второй UV-канал (`TEXCOORD_1`). В платной версии он служит для масок
  износа. Сами маски `T_TopWear.png`, `T_BottomWear.png`, `T_BrushedNoise.png` и
  `T_Noise_Terrain.png` лежат в `wear_masks/` и подходят для своего шейдера грязи у основания стен и
  подтёков сверху (UV2).
- Пропы Fantasy Props используют вершинный цвет (`COLOR_0`). В `StandardMaterial3D` он
  игнорируется, пока не включён `vertex_color_use_as_albedo`.
- Для текстур Poly Haven и ambientCG материалы создаются вручную:
  - Poly Haven: albedo = `*_diff`, normal = `*_nor_gl` (формат OpenGL, Godot ждёт именно его),
    ORM = `*_arm` (AO/Rough/Metal: `ao_texture_channel=R`, `roughness_texture_channel=G`,
    `metallic_texture_channel=B`);
  - ambientCG: NormalGL, Roughness и AO;
  - большие плоскости — с triplanar (`uv1_triplanar`) или с масштабом UV, чтобы не было видно
    повторов.
- Крыши MegaKit развёрнуты под свою текстуру черепицы, поэтому шифер на них может лечь криво.
  Проще перекрасить `T_RoundTiles_BaseColor` в серо-синий, а шифер Poly Haven использовать на
  простых плоскостях крыш грейбокса.
- Размер текстур: у костюмов они 4K, у персонажей с этим стоит быть экономнее. В Import dock
  поставить `Process → Size Limit = 2048` или 1024 для охраны, сжатие VRAM оставить по
  умолчанию (BPTC/S3TC), mipmaps включены.

**Коллизии и навигация.** Совет: оставить текущие коллизии грейбокса (`StaticBody3D` + `BoxShape3D`)
как геймплейные, а визуальные меши ставить поверх без коллизий. На этих простых формах держатся
логика уступов, телепорта, лаза в приседе и навмеш. Мешевые коллизии от детальных моделей их
сломают: зацепы за наличники, щели между модулями, дыры в навмеше. Если коллизия всё же нужна от
меша: Advanced Import Settings → Meshes → Physics → Static, shape `Simple Convex` или `Box` для
пропов и `Trimesh` только для пола и стен. NavigationMesh печь по коллайдерам (Parsed Geometry =
Static Colliders), а не по визуальным мешам.

**Производительность.** При импорте оставить `Generate LODs` (по умолчанию включено). Модули
MegaKit собирать в отдельные сцены домов и при необходимости переводить в MultiMesh или
GridMap/MeshLibrary. Для улиц добавить `OccluderInstance3D` (occlusion culling).

**Анимации и сборка охранника.**
1. У всех паков персонажей один и тот же скелет: 65 костей с именами UE-манекена (`root`, `pelvis`,
   `spine_01..03`, `neck_01`, `Head`, `clavicle_l`, `upperarm_l`, `thigh_l`, …). Я сравнил хэш
   списка костей у UAL1, костюмов и базовых тел, он совпадает. Поэтому анимации UAL играют на
   костюмах напрямую, ретаргетинг между разными скелетами не нужен.
2. По инструкции Quaternius (`universal_animation_library/Godot_Setup.png`): открыть
   `UAL1_Standard.glb` → Advanced Import → Skeleton3D → Retarget → Bone Map → New BoneMap → Profile
   → New SkeletonProfileHumanoid → Reimport. То же сделать для `UAL2_Standard.glb` и для glTF
   костюма и головы. Тогда все скелеты приведены к профилю Godot, и библиотеки анимаций
   переносимы (в том числе на будущие модели с другим ригом, например Mixamo).
3. Анимации сохранить в файлы `AnimationLibrary` (Advanced Import → Animation → Save to File) и
   подключить их к `AnimationPlayer` или `AnimationTree` охранника. Клипы с суффиксом `_Loop`
   импортёр Godot по имени делает зацикленными.
4. Сборка охранника. Костюм (`Outfits/Male_Ranger.gltf`) не содержит головы, голову даёт
   `base_characters/Superhero_Male_FullBody.gltf` (меши `Face*` и тело одним мешем), а причёску и
   брови — `hairstyles/*.gltf`. Самый чистый способ — один раз в Blender свести эти части на один
   Armature, удалить полигоны тела ниже шеи (иначе тело пробивает одежду, об этом предупреждает
   README автора) и экспортировать один glTF. Без Blender: в Godot перенести `MeshInstance3D` головы
   и причёски под `Skeleton3D` костюма и выставить им `skeleton`, а тело ниже шеи скрыть маской
   альфы в материале. Капюшон у Ranger — отдельный меш, его можно включать и выключать.
5. Нужные клипы для стелса:
   - UAL1: `Idle_Loop`, `Walk_Loop`, `Jog_Fwd_Loop`, `Sprint_Loop`, `Crouch_Idle_Loop`,
     `Crouch_Fwd_Loop`, `Death01`, `Hit_Chest`, `Hit_Head`, `Idle_Torch_Loop` (охранник с
     факелом), `Idle_Talking_Loop` (болтающие охранники), `Interact`, `PickUp_Table`,
     `Sitting_*`, `Sword_Idle`, `Sword_Attack`, `Pistol_*`, `Punch_*`, `Roll`, `Jump_*`,
     `Walk_Formal_Loop` (цель);
   - UAL2: `Idle_Lantern_Loop` (патруль с фонарём), `Idle_FoldArms_Loop` (часовой у ворот),
     `Idle_Rail_Loop` (облокотился на перила террасы), `Hit_Knockback`, `ClimbUp_1m`,
     `Sword_Block`, `Sword_Regular_*`, `LayToIdle`.
6. Чего нет в бесплатных версиях: шаги вбок (strafe) и развороты на месте, «оглядывается»,
   «насторожился», жертва тихого убийства, перенос тела. Замены: поиск — процедурный поворот
   головы через `LookAtModifier3D` или `SkeletonModifier3D` поверх `Idle`; смерть от тихого
   убийства — `Hit_*` с переходом в ragdoll (`PhysicalBoneSimulator3D`, кости генерируются из
   Skeleton3D); тревога — `Hit_Knockback` или `Idle_No_Loop` на ускоренном воспроизведении.

**HDRI и небо.** Импортировать `.hdr` как Texture2D → `Sky` с `PanoramaSkyMaterial` → в
`WorldEnvironment` выставить `background_mode = Sky`. Для ночи энергию неба опустить до 0.05–0.2,
ambient light брать от неба с энергией 0.2–0.4, затем подстроить под существующий туман
(`fog_light_color` уже синий в `demo_district.tscn`). Луну дать отдельным `DirectionalLight3D`
(холодный голубой, 0.1–0.3 энергии, тени включены) и совместить по направлению с луной на HDRI.

## 4. Пробелы: чего не нашлось среди бесплатных CC0

- **Именно викторианская архитектура:** высокие подъёмные окна (sash windows), карнизы,
  эркеры, кованые балконы с балюстрадой, лепные фризы, вывески лавок, трубы с колпаками. MegaKit
  средневековый, XIX век он даёт только намёком. Балюстраду террасы особняка придётся собирать из
  `Balcony_*` и `Prop_MetalFence_*` или моделировать.
- **Порт:** причальные тумбы (кнехты), сходни, краны XIX века, лодки и корабли своего времени.
  Корабли Poly Haven (`dutch_ship_*`, `ship_pinnace`) — XVII век, а `ship_pinnace` весит 21 МБ уже в
  1K, поэтому не брались. Есть Quaternius Pirate Kit (CC0, glTF) с причалами и кораблями, но он
  low-poly без текстур и в стиль не попадает.
- **Повозки:** есть `Prop_Wagon` (MegaKit) и `Stall_Cart_Empty` (лоток на колёсах). Кареты или
  кэба нет.
- **Униформа стражи XIX века:** мундир, кивер или цилиндр, плащ, фонарь в руке. Ranger из бесплатной
  версии — ближайшая замена. Огнестрела в бесплатных паках нет, только анимации пистолета.
- **Анимации** strafe и поиска (см. выше). Платные версии UAL Pro не брались по условию задачи.
- **Вода и погода:** шейдер воды для доков, дождь, лужи, туман клубами. Это делается шейдерами и
  частицами в Godot, моделей для этого не нужно.
- **Отвергнуто:**
  - KayKit (CC0) — «чиби»-пропорции, не подходит к мрачному тону;
  - Kenney (CC0) — плоский low-poly без текстур, не подходит;
  - Sketchfab — скачивание требует аккаунт;
  - OpenGameArt — лицензии у каждого автора свои, а CC0-паков нужного стиля и качества,
    сопоставимых с найденными, там нет. Сознательно не использовалось.
- **Не проверено:** импорт в редакторе Godot и визуальный осмотр моделей в сцене. Это первый шаг
  при интеграции.

## 5. Как получить «живописный» вид

1. **Свет важнее текстур.** Тёмно-синяя лунная заливка и тёплые островки фонарей (OmniLight3D,
   2000–2500 K, оранжевый, с тенями только у ближайших). Включить `volumetric_fog` в Forward+ с
   небольшой плотностью и с `light_energy` фонарей в тумане — это даёт «ореолы». Добавить SSAO,
   SSIL (или SDFGI для неба), glow с мягким порогом для фонарей и окон. Tonemap AgX или ACES.
   Мрачность задаётся контрастом тёплого и холодного, а не общей темнотой: игрок должен читать
   силуэты.
2. **Пост-эффект кистью.** Полноэкранный фильтр Кувахары, лучше анизотропный (ищется как
   «anisotropic Kuwahara»). Реализуется через `CompositorEffect` (compute-шейдер в Forward+) или
   через `MeshInstance3D` с `QuadMesh` и `shader_type spatial; render_mode unshaded;` с
   `hint_screen_texture`. Радиус 3–6 px при 1080p. Фильтр сглаживает фотодетали Poly Haven до мазков
   и сводит рисованный кит и фотосканы в один стиль. Поверх наложить лёгкую текстуру холста или
   бумаги (multiply 5–10 %) и затемнение краёв (vignette).
3. **Контуры и края.** Тонкие тёмные линии по разрывам глубины и нормалей (Sobel по
   `hint_depth_texture` и `hint_normal_roughness_texture`) с толщиной, зависящей от расстояния.
   Мягче, чем «cel outline».
4. **Цветокоррекция.** Единый LUT (`Environment.adjustment_color_correction`, 3D-текстура или
   градиент) с ограниченной палитрой: холодный сине-зелёный в тенях, охра и янтарь в свете,
   приглушённая насыщенность. Чтобы получить LUT, проще всего отгрейдить скриншот в Krita или GIMP
   поверх нейтрального LUT-квадрата.
5. **Текстуры.**
   - На фотосканах Poly Haven уменьшить `normal_scale` до 0.3–0.6, поднять roughness, чуть
     размыть albedo.
   - Можно один раз прогнать `*_diff` через фильтр «oilify» или «painting» (G'MIC в GIMP, Krita)
     и сохранить рядом как свою производную. Это разрешено CC0, оригинал лучше оставить.
   - На деталях MegaKit — маски износа из `wear_masks/` по UV2: грязь и сажа снизу, подтёки сверху.
   - Мокрая брусчатка `cobblestone_floor_04` с уменьшенной roughness в лужах даёт отражения
     фонарей.
6. **Персонажи.** Свой spatial-шейдер со «ступенчатым» диффузом (2–3 мягкие ступени через
   `light()`) и холодным rim-светом, чтобы силуэт охранника читался в темноте. Это помогает и
   геймплею стелса.
7. **Небо.** HDRI с пониженной энергией, лёгкое размытие (sky `radiance_size` поменьше) и общий LUT.
   Нарисованное небо-матпейнт поверх не нужно.

Рекомендуемый порядок работ: материалы-оверрайды и свет → Кувахара и LUT → контуры → обработка
текстур. После первых двух шагов уже будет видно, насколько разнородные паки «склеились».
