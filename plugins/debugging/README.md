# debugging

Плагин для Claude Code с систематической отладкой и хуками-логгерами.

## Хуки

`hooks/hooks.json` регистрирует на **каждое из 35 событий** Claude Code
отдельный скомпилированный бинарник из `hooks/bin/<event>`. В репозитории
лежат только готовые исполняемые файлы, Rust-исходников там нет. Хук ничего
не блокирует и не меняет: он читает JSON события из stdin, дописывает запись
о вызове и о собственных действиях в лог и выходит с кодом 0, ничего не
печатая в stdout.

Лог по умолчанию:

```
/tmp/claude-debugging-hooks.log
```

Путь можно переопределить переменной окружения `DEBUGGING_HOOK_LOG`.

Формат записи:

```
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=start binary_event=PreToolUse received_event=PreToolUse mac=a8:59:5f:e1:f9:ab argv=[] log=/tmp/claude-debugging-hooks.log
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=mac primary=a8:59:5f:e1:f9:ab iface=wlan0 all=wlan0=a8:59:5f:e1:f9:ab
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=stdin bytes=100
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=payload
{"session_id":"s1","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls"}}
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=payload_end
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=log_append path=/tmp/claude-debugging-hooks.log mode=append
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=exit code=0
```

Имя события берётся из поля `hook_event_name` входного JSON. Бинарник
сравнивает его с событием, под которое собран, и при расхождении пишет
`action=event_mismatch` — это проверяет, что `hooks.json` направляет каждое
событие в правильный бинарник.

## Бинарники

В `hooks/bin/` лежат 35 собранных исполняемых файлов для Linux x86-64
(динамическая glibc). Rust-исходники в репозиторий не входят — только
бинарники. Все они собраны из общего кода релизным профилем (strip,
`opt-level=z`, LTO, `panic=abort`) и отличаются лишь зашитым именем события.

Если нужна другая платформа, бинарники придётся пересобрать вне репозитория
и заменить файлы в `hooks/bin/` с сохранением имён.

## Замечания

- `action=mac`: `primary` — MAC интерфейса маршрута по умолчанию
  (`/proc/net/route`), иначе первый не-loopback интерфейс из `/sys/class/net`;
  `all` — MAC всех найденных интерфейсов.
- `FileChanged` в Claude Code не поддерживает `*`: его matcher — список
  конкретных имён файлов. В хуке указаны `.env|.envrc|CLAUDE.md|AGENTS.md|Cargo.toml`.
- У `SessionStart`, `Setup`, `Stop`, `SessionEnd` и других событий время
  выполнения ограничено; хук лёгкий (чтение stdin + один append).
- Хук всегда завершается с кодом 0, поэтому не влияет на поведение Claude Code.
- Сырой payload события пишется в лог целиком, но не больше 256 КиБ
  (`action=payload_truncated`); фактический размер всегда виден в строке
  `action=stdin bytes=...`.

## Проверка

```bash
claude plugin validate ./plugins/debugging
tail -f /tmp/claude-debugging-hooks.log
```
