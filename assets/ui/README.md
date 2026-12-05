# Карточка паузы

`pause-card.obj` — плоская карточка со скошенными углами, `pause-card.mtl`
связывает её с `pause-card.png`. Вариант `pause-card-hover.*` содержит подсветку кнопки выхода. Фон карточки непрозрачный. Мир остаётся видимым вокруг карточки.

Текст и оформление создаёт `tools/generate_pause_card.py`. Для повторного
создания на Ubuntu нужны Python 3, Pillow и DejaVu Sans:

```sh
/usr/bin/python3 tools/generate_pause_card.py
```

Скрипт использует системный файл
`/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf`; для другой системы путь
можно изменить в константе `FONT`. Для сборки и запуска Amber Python,
Pillow и установленный шрифт не требуются: готовые ассеты хранятся в репозитории.

Шрифт DejaVu Sans основан на Bitstream Vera; изменения DejaVu находятся
в общественном достоянии. Сам файл шрифта не поставляется. Условия
использования шрифта сохранены в `DejaVu-LICENSE.txt`.

Скрипт также создаёт `src/pause_layout.rs`: размеры плоскости и границы
кнопки из того же макета. После генерации выполнить `cargo fmt --all`.
Это сохраняет соответствие картинки и области клика при изменении дизайна.

Текстуру подсказки выхода `exit-prompt.png` можно обновить командой
`python3 tools/generate_exit_prompt.py`. Она использует тот же шрифт.

Подсказка смены Отражения `reflection-prompt.png` создаётся командой
`python3 tools/generate_reflection_prompt.py` и использует отдельный
`reflection-prompt.obj`/`.mtl` с тем же плоским экраном.


Подпись HUD энергии `rebma-energy.png` и плоскость с материалом создаются
`/usr/bin/python3 tools/generate_rebma_energy.py` с тем же DejaVu Sans.
Деления и статусный огонёк рисует код: заполнение означает остаток энергии.
Новые шрифты или зависимости для запуска не требуются.
