# delegate-marketplace

Маркетплейс плагинов для Claude Code, посвящённый делегированию работы субагентам.

## Состав

```
delegate-marketplace/
├── .claude-plugin/
│   └── marketplace.json          # каталог плагинов
├── plugins/
│   ├── delegate/
│   │   ├── .claude-plugin/
│   │   │   └── plugin.json       # манифест плагина
│   │   ├── skills/
│   │   │   └── delegate/
│   │   │       └── SKILL.md      # скилл: как делить задачу и писать брифы
│   │   └── commands/
│   │       └── delegate.md       # /delegate:delegate <task>
│   ├── debugging/
│   │   ├── .claude-plugin/
│   │   │   └── plugin.json       # манифест плагина
│   │   ├── hooks/
│   │   │   ├── hooks.json        # хук-логгер на все 35 событий
│   │   │   └── bin/              # 35 готовых бинарников (Linux x86-64)
│   │   ├── skills/
│   │   │   └── debugging/
│   │   │       └── SKILL.md      # скилл: систематическая отладка
│   │   └── commands/
│   │       └── debug.md          # /debugging:debug <bug>
│   └── hh-ru/
│       ├── .claude-plugin/
│       │   └── plugin.json       # манифест плагина
│       ├── hooks/
│       │   ├── hooks.json        # хуки, скопированные из debugging
│       │   └── bin/              # 35 готовых бинарников (Linux x86-64)
│       └── README.md
└── README.md
```

## Локальная установка

```bash
claude plugin validate ./
claude plugin marketplace add /home/genus/projects/delegate-marketplace
claude plugin install delegate@delegate-marketplace
claude plugin install debugging@delegate-marketplace
claude plugin install hh-ru@delegate-marketplace
```

В сессии после установки:

```
/delegate:delegate <task>
/debugging:debug <bug>
```

или просто попросить Claude воспользоваться скиллом `delegate` / `debugging`.

Плагин `debugging` также регистрирует хук-логгер на все события Claude Code;
он пишет в `/tmp/claude-debugging-hooks.log` (переопределяется через
`DEBUGGING_HOOK_LOG`). Подробности — в `plugins/debugging/README.md`.

Плагин `hh-ru` пока содержит только хуки, скопированные из `debugging`
(`plugins/hh-ru/README.md`); он пишет в тот же лог.

## Как добавить свой плагин

1. Создайте `plugins/<name>/` с `.claude-plugin/plugin.json`.
2. Добавьте компоненты в дефолтные каталоги: `skills/`, `commands/`, `agents/`, `hooks/hooks.json`, `.mcp.json`.
3. Добавьте запись в `.claude-plugin/marketplace.json`:
   ```json
   { "name": "<name>", "source": "./plugins/<name>", "description": "..." }
   ```
4. Проверьте: `claude plugin validate ./plugins/<name>` и `claude plugin validate ./`.

## Публикация

- Запушьте репозиторий на GitHub и добавьте его по shorthand `owner/repo`.
- Для стабильных версий фиксируйте `version` в `plugin.json`; для отслеживания коммитов — не задавайте `version` вовсе.
- Отдельные плагины можно держать в собственных репозиториях, указав в записи `source` типа `github`, `url` или `git-subdir`.
