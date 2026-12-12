# debugging

Плагин для Claude Code с систематической отладкой и хуками-логгерами.

## Хуки

`hooks/hooks.json` регистрирует один и тот же Rust-хук на **все 35 событий**
Claude Code. Хук ничего не блокирует и не меняет: он читает JSON события из
stdin, дописывает запись о вызове и о собственных действиях в лог и выходит
с кодом 0, ничего не печатая в stdout.

Лог по умолчанию:

```
/tmp/claude-debugging-hooks.log
```

Путь можно переопределить переменной окружения `DEBUGGING_HOOK_LOG`.

Формат записи:

```
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=start argv=[] log=/tmp/claude-debugging-hooks.log
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=stdin bytes=100
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=payload
{"session_id":"s1","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls"}}
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=payload_end
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=log_append path=/tmp/claude-debugging-hooks.log mode=append
[2026-12-12T16:40:00.764Z] pid=1594328 event=PreToolUse action=exit code=0
```

Имя события берётся из поля `hook_event_name` входного JSON.

## Сборка

Исходник — `hooks/rust/` (чистый `std`, без внешних зависимостей). Собирать
вручную не обязательно: `hooks/run.sh` при первом вызове (и при изменении
исходника) собирает релизный бинарник в
`${XDG_CACHE_HOME:-~/.cache}/claude-debugging-hook/` и запускает его.

```bash
cargo build --release --manifest-path hooks/rust/Cargo.toml
cargo test --manifest-path hooks/rust/Cargo.toml
```

## Замечания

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
