# hh.ru

Плагин-заготовка `hh.ru`. Сейчас содержит **только хуки**, скопированные из
плагина `debugging`; скиллов и команд нет.

## Хуки

`hooks/hooks.json` регистрирует на каждое из 35 событий Claude Code отдельный
скомпилированный бинарник из `hooks/bin/` (Linux x86-64). Бинарники идентичны
бинарникам плагина `debugging`: читают JSON события из stdin, дописывают запись
в лог и выходят с кодом 0, ничего не печатая в stdout.

Лог по умолчанию — тот же, что у `debugging`:

```
/tmp/claude-debugging-hooks.log
```

Путь переопределяется переменной окружения `DEBUGGING_HOOK_LOG`.

Формат записи и полное описание поведения — в
`plugins/debugging/README.md`.

## Замечание

Если включить `debugging` и `hh-ru` одновременно, на каждое событие сработают
оба хука, и в общий лог попадут две записи. Если нужен отдельный лог для
`hh.ru`, это можно сделать, обернув вызов бинарника в `env
DEBUGGING_HOOK_LOG=/tmp/claude-hhru-hooks.log ...` в `hooks/hooks.json`.

## Установка

```bash
claude plugin marketplace add gvpaleev/delegate-marketplace
claude plugin install hh-ru@delegate-marketplace
```

## Проверка

```bash
claude plugin validate ./plugins/hh-ru
tail -f /tmp/claude-debugging-hooks.log
```
