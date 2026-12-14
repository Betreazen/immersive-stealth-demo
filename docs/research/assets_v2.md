# Ассеты, второй заход: тяжёлая архитектура портового города XIX века

Дата: 14.12.2026. Движок: Godot 4.7.2, Forward+.
Почему второй заход: Medieval Village MegaKit от Quaternius отвергнут, он слишком мягкий, округлый и
«пластилиновый». Нужен другой вид:

- резкая и тяжёлая архитектура: кирпичные и каменные доходные дома с высокими узкими окнами,
  карнизы, чугунные балконы, шифер, дымоходы, склады, набережные, доки, краны, трубы, железные мостки,
  фонари;
- чёткие силуэты;
- текстуры с преувеличенным износом, похожие на рисованные.

Мир остаётся своим. Ничего не брали из коммерческих игр и не подражали им: ни файлов, ни названий, ни логотипов.

Что уже скачано в первом заходе, см. `assets.md`. Здесь это не повторяется.

---

## 0. Коротко

1. **Лучшее бесплатное попадание:** модульные фасады Poly Haven (CC0).
   - `modular_factory_facade`: кирпичный фабричный или складской фасад с арочными окнами в железных
     переплётах, карнизами и пилястрами;
   - `modular_urban_apartments_facade`: кирпичный доходный дом со sash-окнами, эркерами, карнизами и
     аттиком.

   Это настоящие модульные киты, по 71–73 типа деталей: цоколь, пояс, стена, окно, дверь, пилястра,
   угол, карниз, венец. Силуэты резкие, геометрия угловатая, текстуры собраны в trim-sheet. Вместе с
   железной пожарной лестницей и мостками (`modular_fire_escape`), фланцевыми трубами, водостоками,
   мостовым краном и люком из них можно собрать квартал. Скачано в staging.
2. **Ключ к нужному виду:** у этих фасадов всего 5–6 материалов (кирпич, trim-лист, окна, стекло,
   штукатурка). Если один раз перерисовать эти текстуры в «живописном» духе с преувеличенным износом,
   перерисованным окажется весь кит. Это дешевле, чем моделить свой кит с нуля.
3. **Бесплатно, но нужен аккаунт:** Quixel Megascans на Fab. С ноября 2026 года вся библиотека снова
   бесплатна, лицензия Fab Standard: «usage is not limited to Unreal Engine». Брать оттуда декали
   (подтёки, сажа, грязь), поверхности и портовые пропы. Скачать сможет только пользователь, у меня
   нет его Epic-аккаунта.
4. **Платный кандидат, если бюджет есть:** киты RFKits. Victorian Street Facades стоит около $12,
   Modular Victorian City Kit (Victorian Gothic Revival) — $49–75. Это викторианские фасады,
   склады, канал со шлюзами и мостами, файлы GLB/FBX. Модели процедурные (Blender-скрипты), стиль
   реалистичный, для «живописности» нужен тот же пост-процесс.
5. **Готового бесплатного кита в нужном «рисованно-реалистичном» стиле не существует.** Ближе всего
   связка «модульная геометрия Poly Haven + свои перерисованные текстуры + пост-эффект кистью».
   Путь со своим китом описан в разделе 6.

---

## 1. Tier A: бесплатно, свободная лицензия, без логина

Оценка стиля: 1 — не подходит, 5 — попадание в цель. Все Poly Haven: CC0, glTF с внешними JPG, PBR
(diff, nor_gl, arm), [лицензия](https://polyhaven.com/license). Превью у всех по схеме
`https://cdn.polyhaven.com/asset_img/thumbs/<id>.png?width=512&height=512`.

| Кандидат | Ссылка | Что это | Модульность | Полигоны и текстуры | Стиль | Почему такая оценка |
|---|---|---|---|---|---|---|
| **Modular Factory Facade** | [polyhaven.com/a/modular_factory_facade](https://polyhaven.com/a/modular_factory_facade) | Кирпичный фабричный фасад: арочные окна в железных переплётах, пилястры, 3 вида карнизов, венец, цоколь, двери | **Высокая**: 192 узла, 73 типа деталей (base, dado, wall, cornice01–03, crown, pier, corner large/small) | 175k треугольников на весь набор, trim-sheet + тайловый кирпич, 2K | **5** | Почти буквально «склад или фабрика XIX века у воды», резкие тяжёлые формы. Минус: рулонные гаражные ворота (`*_garage_*`) современные, их не использовать |
| **Modular Urban Apartments Facade** | [polyhaven.com/a/modular_urban_apartments_facade](https://polyhaven.com/a/modular_urban_apartments_facade) | Кирпичный доходный дом: sash-окна, эркеры под углом (angled), карниз, венец, штукатурный цоколь | **Высокая**: 147 узлов, 71 тип, есть детали для угловых эркеров | 118k треугольников, 2 trim-листа + штукатурка, 2K | **4** | Таунхаус XIX века с чёткими карнизами. Сейчас чистый и опрятный, износ надо добавить текстурой |
| **Modular Fire Escape** | [polyhaven.com/a/modular_fire_escape](https://polyhaven.com/a/modular_fire_escape) | Чугунные площадки с перилами, наклонная лестница, вертикальная лестница | Средняя: 7 деталей | 11k треугольников | **4** | Это готовые «железные мостки и балконы», которыми в стелсе можно ходить поверху |
| **Modular Industrial Pipes 01** | [polyhaven.com/a/modular_industrial_pipes_01](https://polyhaven.com/a/modular_industrial_pipes_01) | Фланцевые чугунные трубы, колена, тройник, крестовина, вентиль | Средняя: 8 деталей | 12k треугольников | **4** | Ржавые трубы на фланцах для заводских стен и доков |
| **Modular Metal Gutter** | [polyhaven.com/a/modular_metal_gutter](https://polyhaven.com/a/modular_metal_gutter) | Водостоки: желоб, воронка, колено, крюки | 12 деталей | 16k треугольников | **4** | Важная мелочь, по которой фасад читается как городской |
| **Overhead Crane** | [polyhaven.com/a/overhead_crane](https://polyhaven.com/a/overhead_crane) | Мостовой кран: балка 12.5 м на заклёпках, тележка, крюк | 3 детали | 90k треугольников | **4** | Индустриальная «тяжесть» для склада или эллинга. Портального портового крана среди CC0 нет |
| **Water Manhole Cover** | [polyhaven.com/a/water_manhole_cover](https://polyhaven.com/a/water_manhole_cover) | Чугунный люк | 1 | 6k треугольников | **4** | Деталь мостовой, бывает и стелс-точкой (лаз) |
| **Large Castle Door** | [polyhaven.com/a/large_castle_door](https://polyhaven.com/a/large_castle_door) | Тяжёлая двустворчатая дубовая дверь на кованых петлях | 3 детали | 13k треугольников | **4** | Ставится вместо современных гаражных ворот фабричного фасада и как дверь склада |
| **Lantern_01** | [polyhaven.com/a/Lantern_01](https://polyhaven.com/a/Lantern_01) | Ручной керосиновый фонарь «летучая мышь» | 1 | 34k треугольников | **4** | Фонарь в руке патрульного, на крюке, на борту лодки |
| Modular Pipes | [polyhaven.com/a/modular_pipes](https://polyhaven.com/a/modular_pipes) | Большой набор тонких труб с вентилями | Высокая | 47k | 3 | Больше похоже на сантехнику XX века. **Не скачано** |
| Modular Fort 01 | [polyhaven.com/a/modular_fort_01](https://polyhaven.com/a/modular_fort_01) | Каменные стены форта, башня, ворота, бойницы | Высокая | 28k, 36 МБ в 2K | 3 | Камень хороший, но зубцы и бойницы не из XIX века. Годится на стены набережной, если срезать зубцы. **Не скачано** |
| Airduct, rollershutter, utility box, security camera и т. п. | polyhaven.com (коллекция *hidden_alley*) | Современный город | — | — | 1–2 | Не та эпоха |
| Текстуры Poly Haven, 7 новых (см. раздел 3) | [polyhaven.com/textures](https://polyhaven.com/textures) | Тёмный кирпич, «поплывший» раствор, каменная кладка, гранит, рифлёный ржавый настил, крашеный ржавый металл | — | 2K | 4 | Фотоматериалы с сильным износом. Это основа для своих перерисованных материалов и trim-листов |
| ambientCG (Bricks, PavingStones, Metal, Facade) | [ambientcg.com](https://ambientcg.com/list?type=material) | Фото-PBR, CC0 | — | 1–8K | 3 | Аналог Poly Haven, нового не даёт. Брать точечно |
| Quaternius Pirate Kit, Kenney, KayKit | quaternius.com, kenney.nl, kaylousberg.itch.io | CC0 low-poly | Высокая | Очень низкие | 1 | Мультяшно, отвергнуто ещё в первом заходе |
| PSX Modular Brick Building (daniel-jurys) | [itch.io](https://daniel-jurys.itch.io/psx-modular-brick-building) | CC0, 3 двери, 2 окна, 1 стена | Низкая | PSX | 1 | Ретро-PSX, слишком мало |
| Buildings and streets pack (dream-search-repeat) | [itch.io](https://dream-search-repeat.itch.io/buildings-and-streets-pack) | «Public domain / basically CC0», тайлы улиц и домов | Средняя | Low-poly | 1–2 | Не тот уровень детализации, лицензия сформулирована нестрого |
| Medieval Kit CC0 (lichtbaer, RenderHub) | [renderhub.com/lichtbaer/medievalkit](https://www.renderhub.com/lichtbaer/medievalkit) | 101 модуль, glb, PBR-тайлы | Высокая | ≈ 74k треугольников | 2 | Средневековье. На странице лицензия противоречит сама себе (CC0 в описании и «Extended Use» в карточке), для скачивания, видимо, нужен вход |
| OpenGameArt: «High quality industrial asset pack», «Trimsheet set 1» (CC0) | [OGA industrial](https://opengameart.org/content/high-quality-industrial-asset-pack), [OGA trimsheet](https://opengameart.org/content/trimsheet-set-1-stonetrimv2aopng) | Баки, трубы, труба котельной / простой trim-лист 1K | — | — | 2 | Сайт отдал 403, содержимое проверить не удалось. По описанию это современная индустрия и «very simple and very square» trim |
| Smithsonian Open Access 3D (CC0) | [3d.si.edu](https://3d.si.edu) | Сканы музейных предметов | — | Сканы | 1–2 | Архитектуры и портовых пропов XIX века нет |

**Вывод по Tier A.** Скачаны все кандидаты с оценкой ≥ 4: 9 моделей и 7 текстур Poly Haven
(раздел 3). Других бесплатных источников без логина, которые дотягивали бы до 4 по стилю, не нашлось.

---

## 2. Tier B: бесплатно, но нужен аккаунт (скачивает пользователь)

| Кандидат | Ссылка | Лицензия и можно ли в Godot | Формат | Что брать | Стиль |
|---|---|---|---|---|---|
| **Quixel Megascans на Fab** | [fab.com → продавец Quixel / поиск «Megascans»](https://www.fab.com/sellers/Quixel). Новость: [cgchannel, 11.2026](https://cgchannel.com/2026/11/epic-has-made-megascans-free-again-for-good-this-time), [digitalproduction](https://digitalproduction.com/2026/11/13/quixel-megascans-free-again) | **Fab Standard License**, сводка: «Use the assets with any compatible tools (usage is not limited to Unreal Engine)», то есть Godot разрешён. Коммерческое использование в проектах разрешено. Нельзя распространять ассет отдельно («on a standalone basis»), поэтому исходники не класть в публичный репозиторий. Personal-тир для тех, у кого выручка до $100k в год. Нужен Epic-аккаунт | FBX / glTF у 3D, PNG/EXR у поверхностей. Скачивать на сайте fab.com, не через UE | **Декали**: leaks, grime, soot, puddles. **Поверхности**: брусчатка, гранит, кирпич, шифер, ржавое железо. **3D**: швартовые тумбы, цепи, якоря, бочки, ящики, камни набережной. **Trims**, если найдутся карнизы и молдинги | **4** (фотоскан, сводится в стиль пост-эффектом. Декали «подтёков» дают нужный преувеличенный износ) |
| **Sketchfab CC-BY сканы портового железа XIX века** | [Titan crane, Leixões (1885–95)](https://sketchfab.com/3d-models/titan-the-crane-5deb5f549fac49148186d42e851426c4), [Russia Dock capstan (London)](https://sketchfab.com/3d-models/russia-dock-capstan-3f2a786d3e874f778599ffe8c4eefa22) | CC BY 4.0. Атрибуция обязательна (автор, ссылка, лицензия в титрах). Движок не ограничен. Для скачивания нужен аккаунт Sketchfab | glTF / FBX / USDZ | Как референс и как основа для ретопологии. Сами модели тяжёлые: 454k и 1M треугольников | 3–4 (силуэты отличные, но нужна ретопология и запекание) |
| Sketchfab: прочие викторианские сканы (Skidoosh «Victorian buildings photogrammetry», «House with tower in London» и др.) | [пример](https://sketchfab.com/3d-models/victorian-buildings-photogrammetry-scan-2-3e5aabbaaea74f4eb353f625c9128b07) | Лицензия на странице не указана, нужно проверить. Многие не скачиваются | — | Только референс | 2–3 |
| BlenderKit (free-часть) | [blenderkit.com](https://www.blenderkit.com) | Royalty Free или CC0. «Everything you download is available for commercial use», перепродавать ассет в исходном виде нельзя. Аккаунт и аддон Blender нужны | .blend, экспорт в glTF руками | Отдельные пропы, материалы. Викторианских модульных китов не нашлось | 2–3 |
| Fab: бесплатные раздачи (раз в 2 недели) | [fab.com](https://www.fab.com), раздел «Limited-Time Free» на главной | Fab Standard, как выше. Взятое в раздачу остаётся навсегда | Чаще всего UE-проект, иногда FBX | Следить за ними: KitBash3D уже раздавал DieselPunk бесплатно (11.2025) | — |

---

## 3. Что скачано (staging, вне проекта Godot)

Папка: `<repo>\assets_staging\polyhaven\`. Всего **226.9 МБ**, glTF 2K.
Рядом с каждым ассетом лежит `LICENSE.txt`: CC0, ссылка, авторы, дата, что не скачивалось.
Скрипты и исполняемые файлы не запускались (их там и нет: только `.gltf`, `.bin`, `.jpg`). В git
ничего не добавлялось, `game/` не трогали. Проверено, что все `uri` в каждом `.gltf` указывают на
существующие файлы.

| Папка | Что | Авторы | Лицензия | Размер |
|---|---|---|---|---|
| `modular_factory_facade/` | Фабричный или складской кирпичный фасад, 192 детали, 6 материалов (brick, brick_doors, trim_01, windows, windows_glass, garage) | James Ray Cock | CC0 | 47.3 МБ |
| `modular_urban_apartments_facade/` | Доходный дом, 147 деталей, 5 материалов (trim_01, trim_02, plaster, objects, glass) | James Ray Cock | CC0 | 39.5 МБ |
| `modular_fire_escape/` | Железные площадки и лестницы | Juniix | CC0 | 16.0 МБ |
| `modular_industrial_pipes_01/` | Фланцевые трубы | Jorge Camacho | CC0 | 15.8 МБ |
| `modular_metal_gutter/` | Водостоки | Maxim Domnin | CC0 | 6.1 МБ |
| `overhead_crane/` | Мостовой кран | Timothy3D | CC0 | 18.5 МБ |
| `water_manhole_cover/` | Чугунный люк | Raunox | CC0 | 7.6 МБ |
| `large_castle_door/` | Тяжёлая дубовая дверь | Tina | CC0 | 11.0 МБ |
| `Lantern_01/` | Ручной фонарь | Rajil Jose Macatangay | CC0 | 2.9 МБ |
| `textures/dark_brick_wall/` | Тёмный закопчённый кирпич | Poly Haven | CC0 | 11.5 МБ |
| `textures/slumped_mortar_brick/` | Кирпич с «поплывшим» раствором (сильный износ) | Poly Haven | CC0 | 8.2 МБ |
| `textures/castle_brick_07/` | Крупная каменно-кирпичная кладка (стены набережной, цоколи) | Poly Haven | CC0 | 7.0 МБ |
| `textures/granite_wall/` | Гранитная облицовка набережной | Poly Haven | CC0 | 9.9 МБ |
| `textures/stacked_stone_wall/` | Бутовая кладка (подпорные стенки канала) | Poly Haven | CC0 | 9.4 МБ |
| `textures/metal_grate_rusty/` | Ржавый решётчатый настил (мостки) | Poly Haven | CC0 | 10.7 МБ |
| `textures/rusty_painted_metal/` | Крашеный ржавый металл (балки, краны, ограды) | Poly Haven | CC0 | 5.5 МБ |

Текстуры лежат тремя картами: `*_diff_2k.jpg`, `*_nor_gl_2k.jpg` (нормали OpenGL, Godot ждёт именно
их) и `*_arm_2k.jpg` (AO, Roughness, Metal).

**Заметки к импорту, когда дойдёт до переноса в `game/assets/third_party/`:**
- Фасадные киты лежат «раскладкой». Узлы стоят рядом друг с другом, как на превью. Каждую деталь
  нужно вынести в свою сцену или в `MeshLibrary` для `GridMap`: Advanced Import → Meshes → Save to
  File или скрипт, который пройдёт по узлам. Шаг сетки я не проверял, его надо снять по размерам
  деталей `wall_standard_standard` и `wall_pier_*` в редакторе.
- Детали `*_garage_*` и материал `*_garage` современные. Их не использовать, проём закрывать
  `large_castle_door` или своей дверью.
- Материалы при импорте вынести наружу (Use External), чтобы перерисовка текстур (раздел 5)
  применялась ко всему киту сразу.
- Коллизии оставить от грейбокса, как в первом заходе.

---

## 4. Tier C: платно, но сильное попадание

Цены на Fab показаны в тенге (так их отдаёт сайт), в долларах они примерные. Все кандидаты Fab идут
под Fab Standard License («not limited to Unreal Engine»). На Superhive лицензия royalty-free.

| Кандидат | Ссылка | Цена | Лицензия | Формат и пригодность для Godot | Модульность | Полигоны и текстуры | Стиль | Причина |
|---|---|---|---|---|---|---|---|---|
| **Victorian Street Facades** (RFKits) | [Fab](https://www.fab.com/listings/f7db5d18-235d-4eac-9911-2dbc07dd3a05), [Superhive](https://superhivemarket.com/products/victorian-street-facades) | 5 661 ₸ ≈ $11–12, на Superhive $11.99 за 1 место | Fab Standard / RF | **GLB**, FBX, USD, .blend. GLB открывается в Godot напрямую | 84 детали и 2 собранных здания (5-этажная контора, склад на 9 пролётов) | 238k треугольников, запечённые тайловые PBR 2K (в GLB 1K), в FBX маска сажи и сырости | **4** | Дешёвый способ проверить стиль: викторианская улица и склад, резкая геометрия. Превью: [jpg](https://media.fab.com/image_previews/gallery_images/14233d0b-4524-426c-ac3a-cabbac69ddbd/16f8a753-d506-4c3e-8a5c-de23eb991efb.jpg) |
| **Modular Victorian City Kit** (RFKits; на Superhive, судя по описанию, тот же кит называется Victorian Gothic Revival) | [Fab](https://www.fab.com/listings/16f5b284-e585-4949-8e26-f9daabac83e8), [Superhive](https://superhivemarket.com/products/victorian-gothic-revival) | 37 766 ₸ ≈ $70–75, на Superhive $49 за 1 место | Fab Standard / RF | GLB, FBX, USD, .blend, UE 5.8 | 600+ деталей, 19 зданий, улицы, **канал со шлюзами и мостами**, подпорные стены, склады | 5.76M треугольников на кит, PBR 2K. Для Godot нужны LOD (импортёр их генерирует) | **4** | Самый полный викторианский город: склады, канал, набережные. Уклон в готику (церкви, ратуши), это лишнее. Превью: [jpg](https://media.fab.com/image_previews/gallery_images/f252d73e-0e22-4ba5-9999-ea5a1b2d60f2/33c13261-0503-4e1c-8ab4-e08b3107a0df.jpg) |
| Victorian Industrial & Railway Kit (RFKits) | [Superhive](https://superhivemarket.com/products/victorian-industrial-railway-kit) | $34.99 за 1 место, $79.99 студия | RF | **Только .blend** (Blender 4.5–5.2), процедурные материалы. Для игры их надо запекать | 489 деталей: дебаркадер, кирпичный виадук, мельница с машинами | 17.6M треугольников, **без LOD**, «для рендера» | 4 по виду, 2 по пайплайну | Отличный референс, в игру требует много работы |
| KitBash3D Victorian / Industrial / Steampunk | [Victorian](https://kitbash3d.com/products/victorian), [Industrial](https://kitbash3d.com/products/industrial) | Цена на сайте не видна. По сторонним данным от ≈ $120 за кит, есть подписка $79/мес | Individual license, бессрочно | FBX/OBJ, движок не ограничен | Kitbash-здания, а не модульная сетка | 3.4M полигонов (Victorian), 103 модели | 3 | Хорошо для фона и дальних планов, вблизи от первого лица тяжело и нерегулярно |
| Stylized Medieval Trim Sheets (Mythforge Games) | [Fab](https://www.fab.com/listings/aec44718-e922-443b-8094-bf03879d13ee) | 7 077 ₸ ≈ $14 | Fab Standard | UE + опциональный PNG с нормалями OpenGL | 8 trim-листов: каменные молдинги, железо, кромки крыш, рамы окон и дверей, кирпич и штукатурка, верёвки и цепи. 80 полос | 2K | 3 | Готовая «рисованная» основа для своего кита (раздел 6), но средневековая. Брать только если не хочется рисовать trim самому |
| Victorian London Asset Pack (CGTrader) | [CGTrader](https://www.cgtrader.com/3d-models/architectural/architectural-street/victorian-london-asset-pack) | Отдельно цена не видна, в бандле с интерьером $350 | RF (no AI) | Проверить | 121 модуль | 565 материалов (тяжело) | 3–4 | Дорого, формат и оптимизация неизвестны |
| Port Pack (Unity Asset Store) | [Unity Asset Store](https://marketplace.unity.com/packages/3d/environments/industrial/port-pack-120327) | ≈ $50 | Unity Asset Store EULA, использование вне Unity проверить по EULA | .unitypackage (FBX внутри) | Исторический портовый кран, кнехты, пропы | — | 3 | Единственный найденный кран XIX века «как ассет». Лицензию для Godot надо проверить |
| Harboria (emaceart), LP Architects Harbor & Fishing Docks, Industrial Factory Kit | [itch](https://emaceart.itch.io/harboria), Fab | разные | — | Unity / UE | Высокая | Low-poly, стилизация | 2 | Слишком «игрушечно» |

Synty-подобные паки не рассматривались: они плоские, без текстур и пропорциями близки к чиби.

---

## 5. Главная рекомендация

**Основа: фасады Poly Haven + свои перерисованные материалы + пост-эффект.**

Почему:
1. Геометрия уже нужная: прямоугольная, тяжёлая, с выраженными карнизами, пилястрами, глубокими
   оконными откосами и железными переплётами. Это ровно то, чего не хватало у Quaternius.
2. Кит модульный, лицензия CC0, файлы уже скачаны. Можно ставить в `GridMap` и собирать улицу.
3. Внешний вид держат 11 материалов на два кита, остальное общее. Перерисовать 11 текстур 2K
   «под кисть» можно за 3–5 дней. Так получается **своё** лицо мира без моделинга.
4. Чего в ките нет (крыши, шифер, дымоходы, слуховые окна, набережная, кнехты, мостки над каналом),
   добавляется простыми угловатыми модулями (раздел 6) и пропами Megascans.

Порядок:
1. Импортировать два фасадных кита в тестовую сцену и снять сетку. Собрать один квартал: склад у воды
   и 3–4 доходных дома. Сравнить на скриншоте с греймоделью `demo_district`.
2. Включить пост-эффект (раздел 6.3) и свет из `assets.md`, п. 5. Уже по этому скриншоту решать,
   нужен ли платный кит.
3. Если нужна викторианская «вывеска» улицы, витрины и разнообразие фасадов, купить **Victorian Street
   Facades** (≈ $12). Это самый дешёвый способ получить больше вариантов. Полный City Kit ($49–75)
   брать, только если нужен канал со шлюзами и мостами готовым.
4. Зарегистрироваться на Fab и забрать из бесплатного Megascans декали подтёков, сажи и луж, а также
   портовые пропы (раздел 7).

---

## 6. Путь своего кита (если ассетов не хватит)

### 6.1 Что реально сделать одному человеку

| Этап | Объём | Срок |
|---|---|---|
| Стилевой лист: 3–4 скриншота-ориентира своего мира, палитра, правила износа | 1 страница | 1–2 дня |
| Метрика: сетка 0.5 м, модуль стены 2 или 4 м, этаж 3.5–4 м, толщина стены 0.5 м, высота окна 2.2 м при ширине 0.9 м | Шаблон-сцена в Blender | 1 день |
| **Trim-лист №1, «камень и кирпич»** (2048²): карнизы 3 профилей, тяги, подоконники, наличники, замковые камни, цоколь, кирпичные перемычки | 1 лист | 3–4 дня |
| **Trim-лист №2, «железо и дерево»**: ограды, балясины, кронштейны, рамы sash-окон, доски, заклёпочные полосы, двери | 1 лист | 3–4 дня |
| Тайловые материалы: кирпич тёмный и красный, камень набережной, шифер, штукатурка, брусчатка, доски причала | 6–8 штук на основе Poly Haven или Megascans, перерисованные | 4–5 дней |
| Модули архитектуры: стена (глухая, окно, дверь, витрина, погрузочная дверь склада), угол внешний и внутренний, пилястра, карниз, венец, цоколь, скаты крыши, конёк, слуховое окно, дымоход (3 высоты), балкон, эркер | 40–60 мешей | 2–3 недели |
| Порт и индустрия: стена набережной, ступени к воде, кнехт, кольцо, сходни, мостки, балка-подъёмник со шкивом, простой поворотный кран (кирпичная тумба + стрела), трубы и дымовая труба котельной | 20–30 мешей | 1.5–2 недели |
| **Итого** для квартала размера демо | ≈ 70–90 мешей, 2 trim-листа, 6–8 материалов | **5–7 недель** одного человека, если работать в полный день |

Если по времени не укладываться, свои модели нужны только для крыш, дымоходов и набережной. Всё
остальное даёт Poly Haven.

### 6.2 Как добиться «резко, тяжело, рисованно»

- **Геометрия.** Крупные фаски шириной 1–3 см, Weighted Normals, плоские грани без subdivision. Именно
  мягкие скругления давали «пластилин». Силуэт строится выносами: карниз выступает на 30–50 см,
  окна утоплены на 20–30 см, на верхних этажах рустовка, у стен есть цоколь. Чуть преувеличенные
  пропорции: окна выше, карнизы толще, дымоходы выше.
- **Trim-sheet-подход.** Почти все модули маппятся на 2 trim-листа и тайлы. Тогда перерисовка
  одного листа меняет весь город, а draw calls остаются низкими. В Blender trim-UV удобно раскладывать
  встроенными UV-инструментами и бесплатным аддоном TexTools.
- **«Рисованность» текстур.** Взять фото-PBR (Poly Haven или Megascans) и в Krita (бесплатно)
  обработать: oilify или G'MIC «Painting», ручные мазки поверх швов и сколов, засветить кромки и
  затемнить углубления (curvature и AO из запекания Blender как маски). Палитру сжать до 5–7 тонов.
  Альтернатива с 3D-кистью — ArmorPaint (open source) или Substance Painter (платно). Нормали
  ослабить и сгладить, детализацию держит цвет, а не рельеф.
- **Преувеличенный износ** делать в шейдере Godot, а не в текстуре:
  - мировая маска «грязь снизу» (по высоте от земли и шумом);
  - «подтёки сверху» (UV2 или вертикальная проекция);
  - «сажа» у дымоходов и окон.

  Сверху поставить узлом `Decal` пятна подтёков, сажи и плесени (свои или Megascans). Это даёт
  разнообразие без новых текстур.

### 6.3 Пост-процесс в Godot 4.7 (Forward+)

1. **Анизотропный фильтр Кувахары.** Есть готовая реализация, MIT:
   [godotshaders.com/shader/anisotropic-kuwahara-filter](https://godotshaders.com/shader/anisotropic-kuwahara-filter/)
   (порт решения Acerola). Шейдер `canvas_item` с `hint_screen_texture`, параметры `_KernelSize`,
   `_Sharpness`, `_Hardness`. Подключить можно двумя способами:
   - быстро: на полноэкранный `ColorRect` поверх 3D;
   - правильно: переписать в compute-шейдер `CompositorEffect` (тогда эффект не цепляет UI и работает
     до тонмаппинга).

   По коду это ≈ 30 выборок на подготовку и ещё цикл по ядру, поэтому ядро держать 3–5 при 1080p или
   считать эффект на половинном разрешении.
2. **Затемнение кромок.** Sobel по `hint_depth_texture` и `hint_normal_roughness_texture` даёт тонкие
   тёмные линии на изломах. Толщину уменьшать с расстоянием. Это и есть «хрусткий силуэт».
3. **Цвет.** LUT через `Environment.adjustment_color_correction`: холодные сине-зелёные тени, янтарный
   свет, приглушённая насыщенность. Лёгкая текстура холста multiply 5–8 %, виньетка.
4. Свет, туман и ореолы фонарей — как в `assets.md`, п. 5.

Порядок проверки: перерисованные материалы Poly Haven → Кувахара → кромки → LUT. После второго шага
уже видно, сходится ли стиль.

---

## 7. Что нужно сделать пользователю вручную

1. **Fab, бесплатно.** Войти Epic-аккаунтом на [fab.com](https://www.fab.com). В каталоге Megascans
   (фильтр «Megascans», цена «Free») забрать:
   - декали: leaking, grime, soot, puddle, moss;
   - поверхности: cobblestone, granite curb, slate roof, rusty iron;
   - 3D: mooring bollard, anchor, chain, wooden pallets/crates, harbour stones.

   Скачивать FBX или glTF 2K. Положить в `assets_staging\megascans\<имя>\` и рядом сохранить ссылку на
   листинг (лицензия Fab Standard). Исходники не выкладывать в публичный репозиторий.
2. **Sketchfab, бесплатно, CC BY.** Если нужен кран XIX века как референс или основа:
   [Titan crane](https://sketchfab.com/3d-models/titan-the-crane-5deb5f549fac49148186d42e851426c4),
   [Russia Dock capstan](https://sketchfab.com/3d-models/russia-dock-capstan-3f2a786d3e874f778599ffe8c4eefa22).
   Нужны аккаунт и строка в титрах (автор, ссылка, CC BY 4.0).
3. **Покупки, по желанию.** Сначала Victorian Street Facades (≈ $12, Fab или Superhive), и только после
   проверки стиля полный Modular Victorian City Kit / Victorian Gothic Revival ($49–75). Брать GLB.
4. Перенос из `assets_staging\` в `game\assets\third_party\` и импорт в редакторе. На этом ПК это
   тяжёлая задача, нужен `heavy.lock`.

---

## Источники

- Poly Haven: [лицензия](https://polyhaven.com/license), [API](https://api.polyhaven.com/assets?t=models), страницы ассетов по ссылкам выше.
- Fab: [Modular Victorian City Kit](https://www.fab.com/listings/16f5b284-e585-4949-8e26-f9daabac83e8), [Victorian Street Facades](https://www.fab.com/listings/f7db5d18-235d-4eac-9911-2dbc07dd3a05), [Stylized Medieval Trim Sheets](https://www.fab.com/listings/aec44718-e922-443b-8094-bf03879d13ee), [EULA](https://www.fab.com/eula), [лицензии и цены](https://dev.epicgames.com/documentation/en-us/fab/licenses-and-pricing-in-fab).
- Megascans бесплатно: [CG Channel](https://cgchannel.com/2026/11/epic-has-made-megascans-free-again-for-good-this-time), [Digital Production](https://digitalproduction.com/2026/11/13/quixel-megascans-free-again).
- Superhive: [Victorian Gothic Revival](https://superhivemarket.com/products/victorian-gothic-revival), [Victorian Street Facades](https://superhivemarket.com/products/victorian-street-facades), [Victorian Industrial & Railway Kit](https://superhivemarket.com/products/victorian-industrial-railway-kit).
- KitBash3D: [Victorian](https://kitbash3d.com/products/victorian), [лицензии](https://kitbash3d.com/pages/licenses).
- BlenderKit: [лицензии](https://www.blendkit.com/docs/licenses/).
- Sketchfab: [Titan crane](https://sketchfab.com/3d-models/titan-the-crane-5deb5f549fac49148186d42e851426c4), [Russia Dock capstan](https://sketchfab.com/3d-models/russia-dock-capstan-3f2a786d3e874f778599ffe8c4eefa22).
- Шейдер: [Anisotropic Kuwahara Filter (MIT)](https://godotshaders.com/shader/anisotropic-kuwahara-filter/).
