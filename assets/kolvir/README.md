# Материалы Колвира

`stone-stair`, `stone-rock`, `stone-terrace`, `stone-fragile`, `stone-gate` и
`stone-gold` — единичные кубы с UV-текстурами для платформ и архитектуры.
`mountain` — низкополигональный горный хребет, `boulder` — неровный камень,
`ice` — снежная/ледяная глыба, `cloud` — облако. `flag` — тонкая плита для
знамён. `sky` — отдельная панорама Колвира для небесной сферы.
Все OBJ/MTL/PNG создаются скриптом:

```sh
python3 tools/generate_kolvir_assets.py
```

Скрипту нужны Python 3 и Pillow. Готовые файлы хранятся в репозитории, для
сборки и запуска Amber Python не требуется.
