# Звуковые инструменты: что установлено и где

Запись установок сессии звука (решение владельца по В9, 2026-12-14). Всё стороннее лежит вне
репозитория, кроме самих скиллов в `.claude/skills/`.

## Скилл `music-production` (музыка нотами)

| Что | Значение |
|---|---|
| Источник | `https://github.com/owoevan-dev/music-skill`, тег **v0.15.0**, коммит `a127762f4a2b3d42d671cd2ce8c9e0ce011e830a` (2026-12-12) |
| Лицензия | MIT; программы-хосты Surge (`surge_host.py`, `surgefx_host.py`, `vst3_host.py`) — GPL-3.0-or-later, запускаются отдельными процессами. Список стороннего — `.claude/skills/music-production/THIRD_PARTY.md` |
| Где | `.claude/skills/music-production/` (папка `skills/music-production` из репозитория + `THIRD_PARTY.md`) |
| Python | `<data>\music-skill\.venv` (Python 3.12.13 через uv, NumPy 2.1.2 по хешам из `requirements.txt`) |
| Окружение (runtime) | `<data>\music-skill\runtime`, ≈ 410 МБ: FluidSynth 2.6.3, FFmpeg 9.0.2 essentials, банк MuseScore MS Basic, Surge XT и Surge XT Effects, pedalboard 0.9.26 |
| Настройка | `%USERPROFILE%\.music-skill\local-config.json` — `studio.py` берёт её через `--config` или переменную `MUSIC_SKILL_CONFIG` |
| Проверка | `studio.py doctor --config …` — PASS: пути и закреплённые контрольные суммы сверены (2026-12-14) |
| Чего нет | полного каталога патчей Surge (3 008 шт., 217 МБ; ставится по 8 загрузок сразу — отложено, есть 50 отобранных); дополнительных банков инструментов (оркестр VSCO, литавры и др.) — ставить под конкретную пьесу: `fetch_soundbanks.py --only … --tier lite` |

Команда установки:

```text
uv venv --seed --python 3.12 <data>\music-skill\.venv
<data>\music-skill\.venv\Scripts\python -m pip install -r .claude\skills\music-production\requirements.txt
<data>\music-skill\.venv\Scripts\python .claude\skills\music-production\scripts\bootstrap.py ^
  --runtime <data>\music-skill\runtime --config %USERPROFILE%\.music-skill\local-config.json ^
  --archive-cache <data>\music-skill\archive-cache --no-surge-catalog
```

## Surge XT (синтезатор)

| Что | Значение |
|---|---|
| Версия | **1.3.4**, сборка «только плагины» для Windows x64 |
| Лицензия | GPL-3.0-or-later (Surge XT и Surge XT Effects). Звук, созданный с ними, — наш |
| Откуда | официальный релиз разработчиков: `https://github.com/surge-synthesizer/releases-xt/releases/download/1.3.4/surge-xt-win64-1.3.4-pluginsonly.zip` (на него ведёт сайт `https://surge-synthesizer.github.io/`) |
| Контрольная сумма | архив 49 093 875 байт, SHA-256 `564e162c560af07ad4ed47fe1bfcd827cf97a575de30d06c48249aad2e7c35e6`. Скачан нами 2026-12-14 и сверен с закреплённой суммой скилла (автор скилла снял её 2026-11-03): **совпадает**. Сам релиз своей суммы не публикует (API GitHub: `digest` пуст) |
| Бинарники | `Surge XT.vst3` SHA-256 `49794ad9…4e20`, `Surge XT Effects.vst3` SHA-256 `3b9f6c9b…3050`; проверены установщиком |
| Где | `<data>\music-skill\runtime\surge_xt\`, `<data>\music-skill\runtime\surge_xt_effects\`; архив — `<data>\music-skill\archive-cache\` |
| Что не делается | установщик не запускается, реестр и PATH не меняются |

## Библиотека записей FSD50K (CC0)

| Что | Значение |
|---|---|
| Источник | набор FSD50K (CC0-записи), отбор скилла `sound-effects` v0.5.0: `sfx.py samples --download-fsd50k` |
| Где | данные `<data>\sfx-skill\fsd50k-data`, библиотека `<data>\sfx-skill\library` (не путь по умолчанию: команды скилла запускать с `--library <data>\sfx-skill\library` или с переменной `SFX_SKILL_LIBRARY`) |
| Как | под `<pc-lock>\heavy.lock` (сессия `game-engine-sound`), в один поток |
| Состояние | **готово** 2026-12-14: 3 пакета `fsd50k-cc0-01..03` (2,87 ГБ) сверены по SHA-256, импортировано 6 718 записей (только CC0), библиотека ≈ 4,3 ГБ |

В игру попадают только готовые звуки, с записью происхождения рядом с файлом (`SOURCES.md` в папке)
и в `docs/art/audio_licenses.md`.

## Журнал

| Дата | Что |
|---|---|
| 2026-12-14 | Установлены `music-production` v0.15.0 и Surge XT 1.3.4 (сумма сверена); запущена загрузка FSD50K |
| 2026-12-14 | FSD50K импортирован: 6 718 CC0-записей в <data>\sfx-skill\library |
