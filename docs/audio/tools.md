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
| Как | под общим замком ПК (сессия `game-engine-sound`) |
| Состояние | **готово** 2026-12-14: 3 пакета `fsd50k-cc0-01..03` (2,87 ГБ) сверены по SHA-256, импортировано 6 718 записей (только CC0), библиотека ≈ 4,3 ГБ |

В игру попадают только готовые звуки, с записью происхождения рядом с файлом (`SOURCES.md` в папке)
и в `docs/art/audio_licenses.md`.

## Синтез речи для сравнения (С8)

Решение владельца: три локальные модели и ElevenLabs, слепое сравнение. Кандидаты и лицензии —
[tts_comparison.md](tts_comparison.md).

**Отступление, одобренное оркестратором:** вместо одного окружения — три в одной папке `<data>\tts`.
Зависимости несовместимы: `qwen-tts` 0.1.1 требует `transformers==4.57.3`, `chatterbox-tts` 0.1.7 —
`transformers==5.2.0` и `torch==2.6.0`. Общий кэш uv (`<data>\tts\uv-cache`, жёсткие ссылки), поэтому
PyTorch на диске не дублируется.

| Окружение | Пакет | PyTorch | Веса (Hugging Face) | Лицензия |
|---|---|---|---|---|
| `<data>\tts\venv-qwen` | `qwen-tts==0.1.1` | 2.6.0 (CUDA 12.4) | `Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign`, `Qwen/Qwen3-TTS-Tokenizer-12Hz` | Apache-2.0 |
| `<data>\tts\venv-voxcpm` | `voxcpm==2.0.3` | 2.8.0 (CUDA 12.8; нужен `torchcodec`) | `openbmb/VoxCPM2` | Apache-2.0 |
| `<data>\tts\venv-chatterbox` | `chatterbox-tts==0.1.7` | 2.6.0 (CUDA 12.4) | `ResembleAI/chatterbox` | MIT |
| — | ElevenLabs API, модель `eleven_v3` | — | готовые голоса premade: Callum, Liam, Daniel | тариф Creator, коммерческое использование разрешено |

- Python 3.12.13 (uv), веса — `<data>\tts\hf` (`HF_HOME`), загрузки без ограничения потоков.
- Точные версии пакетов — `<data>\tts\records\freeze-<окружение>.txt`, коммиты весов и лицензии по
  тегам — `<data>\tts\records\weights.json`.

Сводка установки (2026-12-15):

| Окружение | Ключевые пакеты |
|---|---|
| `venv-qwen` | `qwen-tts` 0.1.1, `torch` 2.6.0+cu124, `torchaudio` 2.6.0+cu124, `transformers` 4.57.3, `numpy` 2.5.5 |
| `venv-voxcpm` | `voxcpm` 2.0.3, `torch` 2.8.0+cu128, `torchaudio` 2.8.0+cu128, `torchcodec` 1.0.0, `transformers` 5.27.1, `numpy` 2.5.5 |
| `venv-chatterbox` | `chatterbox-tts` 0.1.7, `torch` 2.6.0+cu124, `torchaudio` 2.6.0+cu124, `transformers` 5.2.0, `numpy` 1.26.4 |

| Веса (Hugging Face) | Коммит | Лицензия (тег карточки) |
|---|---|---|
| `Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign` | `5ecdb67327fd37bb2e042aab12ff7391903235d3` | Apache-2.0 |
| `Qwen/Qwen3-TTS-Tokenizer-12Hz` | `7dd38ad4e9bad454aae9cd937d0cd577604fe229` | Apache-2.0 |
| `openbmb/VoxCPM2` | `7936080b41163874f38610f46f438e2c0757f9fd` | Apache-2.0 |
| `ResembleAI/chatterbox` | `5bb1f6ee58e50c3b8d408bc82a6d3740c2db6e18` | MIT |

На диске: окружения и кэш uv ≈ 8 ГБ, веса ≈ 23 ГБ (`<data>\tts\hf`). Генерация берёт веса только из
кэша (`HF_HUB_OFFLINE=1`).
- Ключ ElevenLabs — только в пользовательской переменной окружения `ELEVENLABS_API_KEY`; скрипты
  читают её из реестра и не печатают. В репозитории и документах ключа нет.
- Скрипты сравнения и фразы — `<data>\tts\compare\` (вне репозитория); страница слепого прослушивания —
  `<staging>/audio/tts_blind/` (вне git), ключ к ответам — `<data>\tts\compare\blind_key.json`.

## Журнал

| Дата | Что |
|---|---|
| 2026-12-14 | Установлены `music-production` v0.15.0 и Surge XT 1.3.4 (сумма сверена); запущена загрузка FSD50K |
| 2026-12-14 | FSD50K импортирован: 6 718 CC0-записей в <data>\sfx-skill\library |
| 2026-12-15 | Синтез речи: три окружения в <data>\tts, веса четырёх репозиториев (≈ 23 ГБ); первая загрузка весов Chatterbox оборвалась (сеть), докачано повторным запуском |
| 2026-12-15 | Слепое сравнение собрано: 72 клипа (4 системы × 18), страница `<staging>/audio/tts_blind/index.html`, ключ `<data>\tts\compare\blind_key.json`. По пути: в кэше весов дописаны `refs/main` на закреплённые коммиты; Qwen3 грузится из локальной папки (иначе лез в сеть); первая попытка упала от нехватки RAM (параллельная тяжёлая задача), после неё — правило 16 ГБ в README моста |
| 2026-12-15 | Распознавание речи: `<data>\tts\venv-asr` — faster-whisper 1.2.1 (MIT), CTranslate2 4.9.3, nvidia-cublas-cu12 12.9.2.10, nvidia-cudnn-cu12 9.29.0.40; модель `Systran/faster-whisper-large-v3` на ревизии `edaa852ec7e145841d8ffdb056a99866b5f0a478` (MIT). Звук декодируется через FFmpeg: встроенный PyAV несовместим (`metadata_errors`) |
