# Coevon's interface in Russian. The same ids as zh-CN.ftl, which is the original; the window and the
# background service read the same file. Translated from the English, with the original beside it.

app-name = Coevon

## Feature map
nav-guide = Карта функций
nav-guide-tip = Изучить проект и выбрать, что можно менять ИИ
guide-intro = Разрешите изменения для нужных функций. Код доступен в подробностях.
guide-count = Функций · { $count }
guide-search = Поиск функции, страницы или файла
guide-plan = Что изменить
guide-locked = Всё заблокировано. Выберите функцию.
guide-green = Можно менять
guide-red = Заблокировано
guide-diagnose = Проверка проекта
guide-diag-search = Поиск запросов, полей и файлов
guide-diag-issues = Несовпадения · { $errors }   Нужно проверить · { $review }
guide-diag-count = Совпавшие запросы приложения · { $messages }   Веб-запросы · { $web }
guide-diag-note = Раскройте строку для перехода к коду. Проверяются имена, поля, некоторые типы, пути и переводы. Проверьте результат при запуске.
guide-diag-limited = Часть проверок или результатов ограничена.
guide-diag-changed = Состав функций изменился. Выберите заново, что можно менять.
guide-diag-none = Поддерживаемые запросы не найдены. Это не подтверждает исправность проекта.
guide-diag-empty = Совпадений нет.
guide-diag-refresh = Проверить снова
guide-diag-source = Запрос или ссылка
guide-diag-receiver = Определение запроса
guide-diag-schema = Ожидаемые поля
guide-diag-handler = Обработчик
guide-diag-candidate = Возможное совпадение
guide-diag-missing = Нет полей · { $keys }
guide-diag-extra = Лишние поля · { $keys }
guide-diag-matched = Запрос совпадает
guide-diag-unknownmethod = Получатель не знает такой запрос. Проверьте имя.
guide-diag-missingfields = Не хватает обязательных полей.
guide-diag-rejectedfields = Получатель отклонит лишние поля.
guide-diag-extrafields = Получатель может проигнорировать эти необъявленные поля.
guide-diag-conditionalfields = Только часть ветвей передаёт нужные поля.
guide-diag-unverified = По коду нельзя проверить имя или поля запроса.
guide-diag-ambiguousserver = Найдено несколько возможных получателей.
guide-diag-ambiguoussender = Найдено несколько возможных отправителей.
guide-diag-noserver = Получатель не найден.
guide-diag-nosender = Получатель найден, но место отправки из приложения определить не удалось.
guide-diag-requestenvelope = Похоже, в запросе не хватает поля верхнего уровня. Проверьте метод и параметры.
guide-diag-replyid = Окно ожидает ответ по номеру. Проверьте, что отправлено поле id именно этого запроса.
guide-diag-reply = Где окно читает номер ответа
guide-trace-open = Найти ошибку
guide-trace-paste = Вставьте строки с именами файлов и номерами строк
guide-trace-local = Поиск на этом устройстве. Сначала удалите личные данные.
guide-trace-find = Найти
guide-trace-back = Назад
guide-trace-note = В порядке появления в сообщении. Сверьте версию кода, номера строк могли измениться.
guide-trace-empty = Места в проекте не найдены. Проверьте пути, добавьте имена файлов и номера строк.
guide-trace-range = В файле нет такой строки. Проверьте версию.
guide-trace-unavailable = Не удалось прочитать файл или он слишком велик.
guide-trace-steps = Шаги, где указан этот файл
guide-trace-limited = Показаны первые 64 места.
guide-trace-long = Объём превышает 256 КиБ. Вставьте только стек вызовов.
guide-diag-unmatchedrequest = Нет обработчика с таким методом и путём.
guide-diag-ambiguousrequest = Найдено несколько обработчиков. Уточните, какой используется.
guide-diag-unresolvedimport = Локальный компонент или функция не найдены.
guide-diag-skippedfile = Не удалось прочитать или разобрать файл.
guide-diag-dynamicrequest = Метод или путь определяется при выполнении.
guide-diag-methodmismatch = Этот путь найден только для { $methods }.
guide-diag-unobserved = Без вызова из приложения · { $count }
guide-diag-nodesktopcall = В проверенном коде приложения вызов не найден. Он может использоваться в тестах или других клиентах.
guide-diag-draft = Не вошли в первую карту · { $count }
guide-diag-withoutfunctions = При создании карты функции не распознаны.
guide-diag-unreached = При создании карты не нашлось пути от шагов к этому файлу.
guide-diag-notindexed = При создании карты не удалось прочитать файл.
guide-diag-translationcount = Прочитано сообщений · { $count }. Языковых файлов · { $files }
guide-diag-invalidtranslation = Не удалось разобрать перевод. Проверьте скобки, отступы и формы числа.
guide-diag-duplicatetranslation = Сообщение определено дважды в одном файле.
guide-diag-missingtranslation = Сообщение есть на другом языке. Проверьте, нужен ли перевод.
guide-diag-translationvariables = В разных языках используются разные подстановки.
guide-diag-varmissing = Нет подстановок · { $keys }
guide-diag-varextra = Лишние подстановки · { $keys }
guide-diag-translation = Языковой файл
guide-diag-reference = Для сравнения
guide-diag-typemismatch = Тип значения не совпадает с ожидаемым.
guide-diag-types = Поле { $field } ожидает { $expected } и получает { $actual }.
guide-type-text = текст
guide-type-number = число
guide-type-boolean = логическое значение
guide-type-list = список
guide-type-object = объект
guide-type-null = пустое значение
guide-pending = Ещё закрыто
guide-unpick = Снять выбор
guide-picked = Выбрано · { $names }
guide-lock = Заблокировать эту функцию
guide-unlock = Разрешить ИИ изменить функцию в копии
guide-readonly = Только просмотр
guide-allowed = Можно менять { $names }
guide-affects = Может затронуть { $names }
guide-handles = Обрабатывает запросы от { $names }
guide-shows = Показывает { $names }
guide-requests = Отправляет запросы в { $names }
guide-page-name = Страница «{ $name }»
guide-api-name = Интерфейс «{ $name }»
guide-check = После правки проверьте также { $names }
guide-affected-all = На карте · { $count } затронутых функций
guide-impact-limited = Список неполный. Проверьте код и тесты.
guide-filter-all = Все
guide-filter-pages = Страницы
guide-filter-api = API
guide-filter-selected = Выбранные
guide-filter-impact = Выбор и влияние
guide-allowed-count = Выбрано функций — { $count }. Проверьте их в разделе «Выбранные».

guide-goal = Что нужно изменить?
guide-original = Исходная цель
guide-placeholder = Например, после оплаты отправлять только один чек
guide-trial = Пробный запуск
guide-undo = Отменить изменение
guide-undo-tip = Сначала проверим конфликты. Для отмены потребуется подтверждение.
guide-undo-pick = Какое изменение отменить?
guide-undo-preview = Проверить возможность отмены
guide-nothing = Нет изменений для отмены
guide-preview-note = Пробуем в копии. Проект обновится после подтверждения слияния.
guide-details = Подробнее
guide-raw = Выгрузить полный diff Git
guide-raw-saved = Файл сохранён в папке задачи
guide-evidence = Основания
guide-inspect-map = Карта кода
guide-rebuild-map = Перестроить карту
guide-rebuild-map-tip = Создать и открыть новый черновик по текущему коду. Исходная карта сохранится.
guide-clear = Заблокировать всё
guide-reading = Поиск функций и страниц…
guide-empty = Совпадений нет. Откройте карту кода.
guide-more = Ещё (осталось { $count })
guide-file-count = Файлы для правки · { $count }
guide-locked-files = Заблокированные общие файлы
guide-stays-locked = Общие файлы с { $names } остаются заблокированы.
guide-shared-only = Нет доступных файлов у одной из функций. Проверьте общие файлы или снимите выбор.
guide-shared-file = Файл { $file } заблокирован другой функцией. Проверьте выбор.
guide-no-links = Других связей не найдено. Проверьте работу приложения.
guide-incomplete = Пропущено файлов · { $skipped }. Ссылок без пары · { $unmatched }. Видны не все связи.
guide-limited = Показана лишь часть связей. Сверьтесь с картой кода.
guide-not-mapped = В коде есть функция, но шага на карте пока нет. Можно смотреть, но нельзя разрешать правки.
guide-pin = Добавить на карту
guide-pin-info = Изменится только указанная карта. Код останется прежним. После сохранения все функции будут заблокированы, а цель сохранится.
guide-pin-inside = Карта находится в проекте. Её изменение останется незакоммиченным.
guide-pin-added = Добавлено на карту. Чтобы попробовать изменение, нажмите «Заблокировано».
guide-stale = Карта изменилась. Снова откройте проект.
guide-unavailable = Функции недоступны. Можно открыть карту кода.
guide-retry = Обновить
guide-enable = Включить пробный режим
guide-enable-note = Coevon создаст копию и проверит границы правок и результаты проверки перед слиянием.
guide-confirm = Проверка перед запуском
guide-confirm-copy = Создать пробную копию
guide-copy = Исходный проект не изменится
guide-confirm-note = После создания копии запустите ИИ в задачах. Лишние правки не пройдут приёмку.
guide-role-details = Модели, проверка и файлы
guide-review-pending = Сначала завершите текущую проверку.
guide-note-required = Опишите изменение в пределах 2000 символов.

guide-explain = Объяснить с ИИ
guide-explain-tip = Проверьте контекст и выберите модель в чате. Отправка может быть платной.
guide-explain-which = О какой функции рассказать? Снимать блокировку не нужно.
guide-draft = Просмотреть вопрос
guide-keep-draft = Чат сохранён. Сначала завершите ответ или черновик.
guide-prompt = Объясни { $names } простыми словами. Дай короткие имена, действия пользователя, затронутые страницы и одну ручную проверку. Ссылайся только на приложенные данные, отмечай сомнения, не меняй файлы.

guide-report = Отчёт о проверке
guide-clean = Проверено. Все изменения в разрешённых пределах.
guide-unknown = Границы правок ещё не проверены.
guide-scope-error = Не удалось проверить границы. Откройте подробности.
guide-stop = Слияние заблокировано
guide-resolve = Сначала восстановите заблокированные файлы
guide-preflight-failed = Пробная копия не создана
guide-preflight-help = Не удалось проверить локальные инструменты или разрешения. Откройте подробности и проверьте настройки ниже.
guide-switch-help = Этот инструмент не прошёл проверку изоляции файлов. При смене на Codex права будут проверены заново без запуска модели и изменения настроек по умолчанию.
guide-switch = На этот раз использовать Codex для роли «{ $role }»
guide-preflight-ok = Локальные проверки пройдены. Создание копии не запускает ИИ.
guide-outside = В копии без разрешения изменено { $names }. Проверьте подробности.
guide-changed = { $names } · изменено файлов { $count }
guide-file-change = Изменено файлов · { $count }
guide-said = Со слов исполнителя · { $note }
guide-no-tests = Тесты не заданы. Проверьте вручную.
guide-failed = Не прошли тесты · { $names }
guide-test-count = Подтверждено проверок · { $passed } / { $total }
guide-manual = В тестовой среде проверьте «{ $names }», сравните с целью и повторите ранее работавшее действие.
guide-page-check = В тестовой среде откройте { $page }, проверьте «{ $names }», обновите страницу и сравните результат.

guide-connect = Подключить ИИ
guide-editor-pick = Выберите программу
guide-global = Обновятся личные настройки. Все окна программы смогут читать проект через Coevon. Старый файл будет сохранён в резервной копии.
guide-local = Настройка Claude Code только для вас в этом проекте. Запросы доступны лишь для чтения.
guide-editor-none = Не найдены Cursor, Windsurf и Claude Code. Установите и откройте одну из программ, затем повторите.
guide-editor-save = Настроить чтение
guide-editor-saved = Настройки сохранены. Перезапустите программу и проверьте, что Coevon включён.
guide-editor-same = Проект уже настроен. Изменений нет.
guide-backup = Резервная копия в { $file }
guide-editor-missing = Программа не найдена. Проверьте установку.
guide-editor-home = Не найдена домашняя папка.
guide-editor-invalid = Настройки сохранены без изменений. Проверьте путь и формат JSON.
guide-editor-conflict = Есть другое подключение или настройки изменились. Ничего не перезаписано.
guide-editor-rollback-incomplete = Не удалось отменить часть изменений. Проверьте эти файлы перед повторной попыткой.
guide-editor-claude = Coevon не запускает Claude Code для настройки. Посмотрите конфигурацию этого проекта только для чтения через mcp-config и добавьте её вручную привычным доверенным способом.
guide-agent-intro = Краткие инструкции помогут ИИ найти точку входа, оценить влияние и прочитать нужные строки. Указания проекта сохранятся.
guide-agent-fallback = Инструменты не найдены. Можно добавить общий AGENTS.md.
guide-agent-protect = Разрешить прямую правку только выбранных файлов
guide-agent-select = Сначала выберите функции на карте. Для общего файла нужны все связанные функции.
guide-agent-limit = Выбранные файлы для прямой правки в { $tools } · { $count }. Включите хуки в инструменте. Команды и другие способы записи не проверяются.
guide-agent-saved-scope = Для { $tools } сохранено файлов · { $count }. Оставьте флажок снятым, чтобы сохранить выбор.
guide-agent-current = Ранее разрешённые файлы
guide-agent-local-paths = Ограничения хранятся в этих файлах проекта. Проверьте локальные пути перед коммитом.
guide-agent-mcp = Подключить также два инструмента MCP для чтения
guide-agent-project-mcp = Добавит в проект настройки MCP для чтения. Проверьте локальные пути перед коммитом.
guide-agent-apply = Настроить проект
guide-agent-off = Снять ограничения
guide-agent-off-note = Снять ограничения прямой правки Coevon, оставив инструкции и подключения для чтения.
guide-agent-remove = Удалить инструкции
guide-agent-remove-note = Удалить инструкции и локальные пути Coevon. Карта, ваши указания и подключения MCP сохранятся.
guide-agent-removed = Настройки обновлены. Перезапустите ИИ-инструмент.
guide-agent-ready = Локальный запрос выполнен. Откройте ИИ-инструмент заново и проверьте настройки проекта.
guide-agent-probe = Локальная проверка не пройдена. Проверьте Coevon и карту.
guide-agent-stale = Карта или сохранённый выбор изменились. Проверьте доступные функции.
guide-agent-no-hook = Ограничения прямой правки доступны для Codex и Claude Code.

guide-topic-refund = Возвраты
guide-topic-checkout = Оформление заказа
guide-topic-login = Вход
guide-topic-payment = Платежи
guide-topic-email = Почта
guide-topic-order = Заказы
guide-topic-cart = Корзина
guide-topic-search = Поиск
guide-topic-profile = Профиль
guide-topic-settings = Настройки
guide-topic-database = База данных

## Navigation
nav-explore = Обзор
nav-work = Работа с агентами
nav-graph = Карта
nav-flow = Поток
nav-modules = Интерфейсы
nav-todo = Список дел
nav-changes = Изменения
nav-tasks = Задачи

## Title bar
title-decisions = Ждёт вас
title-decisions-count = { $count ->
    [0] Ждёт вас: ничего
    [one] Ждёт вас: { $count } элемент
    [few] Ждёт вас: { $count } элемента
    [many] Ждёт вас: { $count } элементов
   *[other] Ждёт вас: { $count } элемента
}
title-business = Новое требование
title-open-project = Открыть проект
title-switch-project = Сменить проект: { $name }

## More
menu-more = Ещё
menu-open-project = Открыть проект…
menu-open-map = Открыть файл карты…
menu-reload = Перечитать
menu-choose-repo = Выбрать репозиторий кода…
menu-reveal = Показать в проводнике
menu-roles = Роли и модели
menu-agents = Агенты рабочей области
menu-activity = Вопросы, предложения по карте и размещение функций
menu-extensions = Расширения
menu-strict = Строгий процесс: требования, распределение, поэлементная приёмка
menu-appearance = Оформление
menu-theme-system = Как в системе
menu-theme-light = Светлое
menu-theme-dark = Тёмное
menu-motion = Анимация
menu-motion-system = Как в настройках анимации системы
menu-motion-on = Анимация включена
menu-motion-reduced = Меньше анимации
menu-language = Язык · Language
menu-map-language = Язык карты
menu-map-language-auto = Как в интерфейсе
menu-language-system = Как в системе
menu-keys = Сочетания клавиш

## Changes
changes-files = { $count ->
    [one] { $count } файл изменён
    [few] { $count } файла изменено
    [many] { $count } файлов изменено
   *[other] { $count } файла изменено
}

## Background service
host-strict-off = Строгий процесс выключен. Включите его в «Ещё › Расширения» и попробуйте снова.
host-language-unknown = Этот язык недоступен, поэтому интерфейс остаётся прежним.

## Tips
nav-graph-tip = Карта (Ctrl+1)
nav-flow-tip = Поток (Ctrl+2)
nav-modules-tip = Интерфейсы (Ctrl+3)
nav-todo-tip = Список дел (Ctrl+4)
nav-changes-tip = Ещё не зафиксированные изменения, кто бы их ни сделал (Ctrl+5)
nav-tasks-tip = Задачи (Ctrl+6)
title-decisions-tip = То, что ждёт вас; выберите пункт, чтобы перейти туда, где он решается (Ctrl+J)
title-business-tip = Опишите, что нужно, языком бизнеса и сначала получите план на проверку (Ctrl+N)
title-open-project-tip = Открыть проект
title-project-tip = { $name }: перейти к другому проекту или открыть его
title-pane = Боковая панель: свойства и чат
title-pane-tip = Боковая панель: свойства и чат (Ctrl+I)
title-search = Поиск шагов, интерфейсов, файлов или функций
menu-open-project-tip = Выберите папку с кодом: откроется её карта, или карта будет набросана по коду, без модели
menu-open-map-tip = Когда карта хранится отдельно от кода
menu-choose-repo-tip = Когда карта лежит не в репозитории кода, выберите репозиторий, к которому она относится
menu-strict-tip = Добавляет «Задачи» и «Новое требование»; карта, список дел и изменения остаются как были
menu-language-tip = Язык интерфейса; слова на карте принадлежат проекту и остаются как написаны

## Changes page
list-sep = ,{" "}
changes-title = Изменения
changes-reading = Чтение кода
changes-reading-said = Когда код прочитан, незафиксированные изменения этого репозитория показываются здесь по шагам. Большой репозиторий читается несколько десятков секунд.
changes-unseen = Изменения сейчас недоступны
drill-changes-incomplete = Некоторые изменения могут не отображаться. Coevon автоматически повторит попытку.
changes-none = Изменений пока нет
changes-none-said = Когда вы или любой агент (Claude Code, Codex, Cursor…) меняете код в этом репозитории без фиксации, это появляется здесь за секунды, а шаг на карте помечается как изменённый.
changes-sub = { $files ->
    [one] { $files } файл изменён
    [few] { $files } файла изменено
    [many] { $files } файлов изменено
   *[other] { $files } файла изменено
} · в { $steps ->
    [one] { $steps } шаге
    [few] { $steps } шагах
    [many] { $steps } шагах
   *[other] { $steps } шага
}
changes-sub-outside = {" "}· { $count ->
    [one] { $count } файл
    [few] { $count } файла
    [many] { $count } файлов
   *[other] { $count } файла
} вне карты
changes-pulled-said = { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
} · в { $steps ->
    [one] { $steps } шаге
    [few] { $steps } шагах
    [many] { $steps } шагах
   *[other] { $steps } шага
}
changes-pulled-outside = {" "}· { $count } вне карты
changes-pulled = Только что получено
changes-seen = Понятно
changes-seen-tip = Убирает отметки с карты
changes-on-map = Показать на карте
changes-on-map-tip = Выбрать этот шаг на карте
changes-last-order = Последняя заявка: { $label }
changes-order-scope = Она охватывает { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
}. При копировании следующей заявки охват заменяется.
changes-out-of-scope = { $count ->
    [one] Изменён { $count } файл вне заявки
    [few] Изменено { $count } файла вне заявки
    [many] Изменено { $count } файлов вне заявки
   *[other] Изменено { $count } файла вне заявки
}
changes-out-of-scope-tip = Заявка разрешает агенту менять только перечисленные в ней файлы; изменения за её пределами проверьте отдельно.
changes-in-scope = Все изменения в пределах заявки
changes-no-function = Изменение вне какой-либо функции
changes-lines = { $file } · строки { $from }–{ $to }
changes-outside-order = Вне заявки
changes-see-code = Код
changes-see-code-tip = Войти в эту функцию, чтобы увидеть её код и то, что её вызывает
changes-open-file = Открыть файл
changes-off-map = Изменения вне карты
changes-off-map-said = Эти файлы изменились, но не относятся ни к одному шагу карты.
changes-check-problems = { $count ->
    [one] Проверка карты нашла { $count } проблему
    [few] Проверка карты нашла { $count } проблемы
    [many] Проверка карты нашла { $count } проблем
   *[other] Проверка карты нашла { $count } проблемы
}
changes-check-said = Обычно функцию переименовали или перенесли, и её место на карте не находится. Передайте эту заявку агенту: обновления карты, которые он вернёт, по одному появятся над картой, а вы выберете нужные.
changes-copy-follow = Скопировать заявку на обновление карты
changes-copy-follow-tip = Скопировать для агента: привести карту в соответствие с кодом

## To-do
todo-tab = Список дел
todo-history-tab = Журнал изменений
todo-copy-selected = Скопировать выбранное
todo-copy-selected-tip = Скопировать отмеченные пункты (Ctrl+Shift+C)
todo-clear = Очистить
todo-clear-tip = Убрать из списка все пункты
todo-strict-on = Включить строгий процесс
todo-strict-on-tip = Также включается и выключается в «Ещё › Расширения»
todo-title = Список дел
todo-strict-tasks = { $count ->
    [one] У проекта { $count } запись задачи из строгого процесса.
    [few] У проекта { $count } записи задач из строгого процесса.
    [many] У проекта { $count } записей задач из строгого процесса.
   *[other] У проекта { $count } записи задач из строгого процесса.
}
todo-selected = Выбрано { $selected } из { $total }
todo-empty = Список дел пуст
todo-empty-said = Выберите шаги на карте и нажмите «В список дел» или составьте план в чате и перенесите его сюда.
todo-go-graph = Выбрать шаги на карте
todo-check-dispatch = Распределить { $item }
todo-check-select = Выбрать { $item }
todo-place = Найти { $item } на карте
todo-place-tip = Найти на карте
todo-not-on-map = Этот пункт ещё не привязан к шагу карты.
todo-approved-change = Одобренное изменение карты
todo-plan-item = Пункт плана
todo-up = Переместить { $item } вверх
todo-down = Переместить { $item } вниз
todo-remove = Убрать { $item } из списка
todo-role-tip = Роль, отвечающая здесь
todo-no-role = Нет роли
todo-no-role-tip = Перед распределением решите, кто отвечает
todo-places = { $count ->
    [one] { $count } место
    [few] { $count } места
    [many] { $count } мест
   *[other] { $count } места
}
todo-writes-map = Обновляет карту
todo-keeps-map = Не меняет карту
todo-fix-map = Поправить карту
todo-draw-map = Нарисовать карту
todo-map-only-tip = Меняет только файл карты. По готовности возвращается как обновление карты на вашу проверку и вступает в силу после неё
todo-steps = { $count ->
    [one] { $count } шаг
    [few] { $count } шага
    [many] { $count } шагов
   *[other] { $count } шага
}
todo-note-placeholder = Что сейчас не так и чем это должно стать
todo-note-name = Заметка об изменении для { $item }
todo-approved-fixed = Это одобрено, и здесь это не переписать. Чтобы изменить, отправьте новое предложение.
todo-raw = Показать исходные данные
todo-files = Файлы, которые можно менять (добавлено: { $count })
todo-files-placeholder = Ещё файлы, относительно репозитория, по одному на строку
todo-files-name = Файлы, которые { $item } может менять
todo-give = Скопировать для агента
todo-give-tip = Скопировать отмеченные пункты одной заявкой с её охватом (Ctrl+Shift+C)
todo-hand-over = Передать агенту
todo-hand-over-said = Отмеченные пункты становятся одной заявкой с охватом: менять только перечисленные в ней файлы. Вставьте её своему агенту: подойдут Claude Code, Codex и Cursor.
todo-pick-one = Сначала отметьте хотя бы один пункт.
todo-changes-show = Пока агент работает, изменяемые им шаги видны на странице «Изменения».
todo-dispatch = Это распределение
todo-dispatch-empty = Отметьте пункты для распределения; здесь появится доля каждой роли.
todo-review = Проверить и распределить
todo-preparing = Проверка охвата задачи…
todo-review-next = Дальше вы увидите файлы каждой роли и то, что будет отправлено. Worktree создаются только после вашего подтверждения.
todo-give-own-tip = Не распределять: скопировать одну заявку с охватом для своего агента (Ctrl+Shift+C)
todo-pick-first = Сначала отметьте в списке дел, что копировать.
todo-order-label = Список дел, { $count ->
    [one] { $count } пункт
    [few] { $count } пункта
    [many] { $count } пунктов
   *[other] { $count } пункта
}
todo-copied = { $count ->
    [one] Скопирован { $count } пункт.
    [few] Скопировано { $count } пункта.
    [many] Скопировано { $count } пунктов.
   *[other] Скопировано { $count } пункта.
}
todo-copied-paste = { $count ->
    [one] Скопирован { $count } пункт; вставьте его своему агенту.
    [few] Скопировано { $count } пункта; вставьте их своему агенту.
    [many] Скопировано { $count } пунктов; вставьте их своему агенту.
   *[other] Скопировано { $count } пункта; вставьте их своему агенту.
}
todo-remove-ask = Убрать { $item }?
todo-remove-said = Его заметка и охват тоже удалятся. Отменить нельзя.
todo-remove-do = Убрать
todo-clear-ask = Очистить список дел?
todo-clear-said = { $count ->
    [one] Будет удалён { $count } пункт. Отменить нельзя.
    [few] Будут удалены { $count } пункта. Отменить нельзя.
    [many] Будут удалены { $count } пунктов. Отменить нельзя.
   *[other] Будут удалены { $count } пункта. Отменить нельзя.
}
todo-history-empty = Журнала изменений пока нет
todo-history-empty-said = Слитые задачи и изменения, записанные вручную, показываются здесь по времени.
todo-more = Ещё
todo-qa =
    В: { $question }
    О: { $answer }
todo-no-note = Без заметки
todo-locate = Найти { $id }

## Page header
header-stages-steps = { $stages ->
    [one] { $stages } раздел
    [few] { $stages } раздела
    [many] { $stages } разделов
   *[other] { $stages } раздела
} · { $steps ->
    [one] { $steps } шаг
    [few] { $steps } шага
    [many] { $steps } шагов
   *[other] { $steps } шага
}
header-modules = { $modules ->
    [one] { $modules } интерфейс
    [few] { $modules } интерфейса
    [many] { $modules } интерфейсов
   *[other] { $modules } интерфейса
} · { $links ->
    [one] { $links } связь
    [few] { $links } связи
    [many] { $links } связей
   *[other] { $links } связи
}
header-graph-tip = Основной путь идёт слева направо; каждый интерфейс стоит под разделом, который использует его больше всего
header-flow-tip = В порядке выполнения
header-all-edges = Все связи
header-all-edges-tip = Рисовать каждую связь между шагами и интерфейсами
header-requirements = Статус требований
header-requirements-tip = Отмечать каждый шаг статусом его требования: в работе, ждёт вас, не прошло, готово
header-add-module = Добавить интерфейс
header-add-module-name = Добавить модуль интерфейса

## Assembly tray
tray-empty = Шагов пока нет: выберите «Добавить в новый проект…» на шаге другого репозитория
tray-count = { $steps ->
    [one] { $steps } шаг
    [few] { $steps } шага
    [many] { $steps } шагов
   *[other] { $steps } шага
} · на месте: { $landed }
tray-project = Новый проект «{ $name }»
tray-open = Открыть
tray-open-tip = Открыть карту нового проекта
tray-next = Следующий не на месте: { $id }
tray-next-tip = Шаг, код которого ещё не в новом проекте
tray-undo = Отменить
tray-undo-tip = Отменить последнее изменение сборки (Ctrl+Z)
tray-redo = Повторить
tray-redo-tip = Повторить (Ctrl+Y)
tray-copy = Скопировать заявку на сборку
tray-copy-tip = Перечисляет только файлы и функции, которые берёт каждый модуль, — для вашего агента
tray-name = Лоток сборки
tray-undone = Отменено: { $what }
tray-redone = Повторено: { $what }

## Find in the repo group
library-empty-group = Группа репозиториев пуста. Сначала добавьте репозитории в «Группа репозиториев» в меню проекта.
library-placeholder = Названия, описания или имена функций на любом языке
library-title = Поиск в группе репозиториев
library-compare = Сравнить
library-compare-tip = Выберите от двух до четырёх шагов, чтобы сравнить размер, интерфейсы, тесты, вызывающих и последнее изменение
library-close = Закрыть
library-picked = { $count ->
    [one] Выбран { $count } шаг
    [few] Выбрано { $count } шага
    [many] Выбрано { $count } шагов
   *[other] Выбрано { $count } шага
}
library-picked-max = ; не больше четырёх
library-picked-more = ; выберите ещё один, чтобы сравнить
library-none = Ничего не найдено. Попробуйте другие слова или имя функции.
library-found = { $count ->
    [one] Найден { $count }
    [few] Найдено { $count }
    [many] Найдено { $count }
   *[other] Найдено { $count }
}
library-kind-stage = Раздел
library-kind-step = Шаг
library-kind-module = Интерфейс
library-tick = Сравнить { $repo } { $id } { $title }
library-row-name = { $title }, { $where }
compare-size = Размер
compare-size-said = { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
} · { $functions ->
    [one] { $functions } функция
    [few] { $functions } функции
    [many] { $functions } функций
   *[other] { $functions } функции
} · строк: { $lines }
compare-interfaces = Интерфейсы
compare-takes-from = Берёт из
compare-tests = Тесты
compare-tests-said = { $count ->
    [one] Её называет { $count } тестовый файл
    [few] Её называют { $count } тестовых файла
    [many] Её называют { $count } тестовых файлов
   *[other] Её называют { $count } тестового файла
}
compare-no-tests = Тесты не найдены
compare-callers = Вызывается из
compare-callers-said = примерно мест: { $count }
compare-changed = Последнее изменение
compare-license = Лицензия
compare-no-license = Файл лицензии не найден
compare-share-alike = {" "}(требует распространять производные работы на тех же условиях)
compare-unknown-license = Файл лицензии есть, но какая это лицензия, не распознано
compare-open = Открыть
compare-open-tip = Открыть карту этого репозитория с выбранным шагом
compare-open-name = Открыть { $repo } { $id }
compare-title = Рядом
compare-approximate = Тесты и вызывающие ищутся по имени функции, поэтому числа приблизительные; строки считаются по файлам, где лежит код шага.

## Repo group
group-drop = Добавить в группу репозиториев
group-cloning = Клонирование…
group-checking = Проверка обновлений…
group-pulling = Получение…
group-not-here = Нет на этом компьютере
group-dirty = Есть незафиксированные изменения
group-diverged = С обеих сторон новые коммиты
group-behind = { $count ->
    [one] Отстаёт на { $count } коммит
    [few] Отстаёт на { $count } коммита
    [many] Отстаёт на { $count } коммитов
   *[other] Отстаёт на { $count } коммита
}
group-pulled = Только что получены новые коммиты
group-no-map = Карты пока нет
group-latest = Актуально
group-system = Карта системы: репозитории группы вместе
group-system-tip = Каждый репозиторий — отдельная группа; связи между ними выводятся из кода (сетевые интерфейсы, сообщения); отмеченные «возможно» не точны
group-current = Текущий: { $name }
group-find = Поиск в группе репозиториев…
group-find-tip = Библиотека модулей: разделы, шаги и интерфейсы всех репозиториев — по названию, описанию или имени функции
group-manage = Управление группой репозиториев…
group-start = Группа репозиториев: просмотреть несколько репозиториев вместе…
group-missing-here = Этого репозитория нет на компьютере. Клонируйте его по адресу Git в группе репозиториев.
group-added = Добавлено в группу репозиториев: { $names }.
group-no-git = { $names }: там нет репозитория Git.
group-already = Эти репозитории уже в группе.
group-add-folder = Добавить папку…
group-add-folder-tip = Репозиторий или папка с несколькими; папки можно и перетащить в окно
group-clone = Клонировать по адресу Git…
group-clone-tip = Клонирование выполняет ваш собственный Git; приложение не хранит учётные записи и токены
group-check = Проверить обновления
group-check-tip = Спросить удалённый репозиторий каждого репозитория о новых коммитах; ваш код не меняется
group-pull-all = Получить всё
group-pull-all-tip = Только перемотка вперёд; репозитории с незафиксированными изменениями или новыми коммитами с обеих сторон остаются как есть, с объяснением причины
group-hourly = Проверять каждый час
group-hourly-tip = Фоном спрашивать каждый удалённый репозиторий о новых коммитах; ваш код не меняется; новое показывается рядом с репозиторием
group-save = Сохранить в файл…
group-save-tip = Только названия и адреса Git, никаких путей этого компьютера; положите файл в репозиторий команды, и другие откроют ту же группу
group-load = Открыть файл группы репозиториев…
group-load-tip = Группа, сохранённая кем-то другим; отсутствующие здесь репозитории перечислены, их можно клонировать одним щелчком
group-title = Группа репозиториев
group-close = Закрыть
group-said = Несколько репозиториев вместе: у каждого своя карта, переключение в меню проекта (Ctrl+Shift+1…9). Если убрать репозиторий из группы, его папка не удаляется.
group-empty = Группа репозиториев пуста. Добавьте папку или клонируйте по адресу Git.
group-row = { $name } ({ $short })
group-row-current = { $name } ({ $short }) · текущий
group-open = Открыть
group-open-tip = Открыть карту этого репозитория
group-pull = Получить
group-pull-tip = Только перемотка вперёд
group-fetch = Клонировать
group-fetch-tip = Клонировать по его адресу Git в выбранную папку
group-fetch-name = Клонировать { $name }
group-remove = Убрать
group-remove-ask = Убрать { $name } из группы репозиториев?
group-remove-said = Он только убирается из группы; папка и код остаются как есть.
group-remove-tip = Убрать из группы; папка остаётся
group-open-name = Открыть { $name }
group-pull-name = Получить { $name }
group-remove-name = Убрать { $name }
group-map-only = Только карта
group-map-only-name = { $name }: только карта
group-map-only-tip = Для очень больших репозиториев: показывать карту без чтения кода, чтобы экономить память; страница «Изменения», вход под карту и связи на карте системы для него отключены
group-url-placeholder = https://… или git@…
group-url = Адрес Git
group-branch-placeholder = Ветка (необязательно)
group-branch = Ветка
group-clone-title = Клонировать по адресу Git
group-clone-where = Выбрать место…
group-cancel = Отмена
group-clone-said = Клонирование выполняет ваш собственный Git. Приложение не хранит учётные записи и токены; Git сам попросит войти, когда понадобится.
group-cloning-said = Клонирование { $name }; по завершении он появится в группе репозиториев.
group-file-name = gruppa-repozitoriev
group-saved = Сохранено. Положите файл в репозиторий команды, и другие откроют ту же группу.
group-still-missing = Ещё нет на этом компьютере: { $names }. Выберите «Клонировать» в списке.
group-all-here = Все репозитории группы есть на этом компьютере.
group-drawing = Рисуем карту системы: читаем карту и код каждого репозитория, чтобы найти связи…
group-not-drawn = Карта системы не нарисована.
group-drawn = Карта системы: { $repos ->
    [one] { $repos } репозиторий
    [few] { $repos } репозитория
    [many] { $repos } репозиториев
   *[other] { $repos } репозитория
}, { $links ->
    [one] { $links } связь
    [few] { $links } связи
    [many] { $links } связей
   *[other] { $links } связи
}
group-drawn-maybe = , из них только «возможно»: { $count }
group-drawn-lost = ; не удалось поместить на шаг: { $count }
group-drawn-unread = ; { $names } — только карта, поэтому связи не выводились
group-drawn-end = .

## Putting a new project together
how-as-is = Использовать как есть
how-rework = Переработать
how-reference = Только для справки
assembly-need-group = Сначала добавьте этот репозиторий в группу репозиториев (меню проекта › Группа репозиториев); потом его шаги можно будет брать в новый проект.
assembly-to-last = Добавить в последний новый проект: { $name }
assembly-to-new = Создать новый проект…
assembly-name-placeholder = Название нового проекта (необязательно; иначе — имя папки)
assembly-name = Название нового проекта
assembly-add-title = Добавить { $steps } в новый проект
assembly-add-do = Добавить
assembly-cancel = Отмена
assembly-add-said = Карта нового проекта — это план сборки: у каждого шага записаны репозиторий и коммит, откуда он взят; затем укажите, как он используется и что добавить или убрать.
assembly-same-file = { $id } и { $with } оба приносят { $file }: до заявки решите — переименовать, объединить или оставить один
assembly-step-warning = { $id }: { $said }
assembly-added-warn = Добавлено в { $project }: { $steps }. Внимание: { $warnings }.
assembly-added = Добавлено в { $project }: { $steps }. Откройте его, чтобы указать, как используется каждый, и скопировать заявку на сборку.
assembly-warning-sep = ;{" "}
assembly-how = Как используется
assembly-add = Добавить
assembly-remove = Убрать
assembly-reading = Читаем код исходного репозитория, чтобы найти функции, которые он берёт с собой…
assembly-plan-title = Как используется { $id } { $title }
assembly-save = Сохранить
assembly-from = Из { $step } в { $source }, коммит { $commit }.
assembly-functions = Функции, которые он берёт с собой
assembly-cannot = Сейчас это не вычислить; заявка на сборку перечислит их как обычно.
assembly-took = { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
}, около { $lines } строк
assembly-took-needs = ; он также вызывает функции { $steps } в источнике
assembly-took-end = . Снимите отметку с того, что оставить.
assembly-function = { $file }  { $name } (строки { $from }–{ $to })
assembly-keep = Взять { $name }
assembly-writing = Составляем заявку на сборку: читаем код каждого исходного репозитория, чтобы понять, что берёт каждый модуль…
assembly-source-files = { $name }: { $files }
assembly-source-more = { $name }: { $files } и другие (файлов: { $count })
assembly-source-changed = Исходный репозиторий изменился: { $said }. Пока проект собирается, исходные репозитории не должны меняться; проверьте, кто его изменил.
assembly-copied = Заявка на сборку скопирована; вставьте её своему агенту. Он должен читать только перечисленные в заявке файлы.
assembly-order-label = Заявка на сборку
assembly-not-written = Заявка на сборку не составлена.
assembly-copy = Скопировать заявку на сборку
assembly-copy-tip = Перечисляет только файлы и функции, которые берёт каждый модуль, — для вашего агента

## Details pane
details-what-s-wrong-now = Что сейчас не так и чем это должно стать (можно оставить пустым и заполнить после копирования)
details-notes = Заметки
details-how-change = Как изменить
details-copy-change-order = Скопировать заявку на изменение
details-copy-change-order-paste = Скопировать заявку на изменение, чтобы вставить агенту (Ctrl+C)
details-add-do = В список дел
details-add-do-list-hand = Добавить в список дел, чтобы позже передать агенту вместе (Ctrl+Enter)
details-preview-change-order = Предпросмотр заявки на изменение
details-goals-pick-any = Цели (можно несколько)
details-write-change-order = Написать заявку на изменение
details-properties = Свойства
details-click-step-or-interface = Щёлкните шаг или интерфейс, чтобы увидеть его код и то, куда дойдёт изменение.
details-how-do-i-select = Как выбрать несколько?
details-shift-click-select-run = Shift+щелчок выбирает отрезок; Ctrl+щелчок добавляет по одному.
details-text = : { $note }
details-interface-module = Модуль интерфейса · { $group } · { $kind }
details-from = {" "}· из { $source }
details-enter-step = Войти в этот шаг
details-enter-interface = Войти в этот интерфейс
details-see-functions-in-step = Показать функции этого шага и их вызовы (или дважды щёлкните его, или нажмите Enter)
details-see-functions-use-or = Показать функции, которые его используют (или дважды щёлкните его, или нажмите Enter)
details-stage-reviewed = Раздел { $id } просмотрен
details-you-ve-looked-at = Вы просмотрели, как разбит этот раздел и его шаги; он больше не отмечен как черновик
details-draft-worked-out-from = { $id } { $name } — черновик, выведенный из кода; его ещё никто не проверял.
details-functions = Функции
details-lines = { $file } · строки { $line }–{ $end }
details-line = { $file } · строка { $line }
details-back-map-with-selected = Назад к карте, с выбранным { $id }
details-belongs = Относится к
details-function-isn-t-in = Эта функция не входит ни в один шаг карты.
details-agent-changing-function = Агент меняет эту функцию.
details-function-has-changes-not = В этой функции есть незафиксированные изменения.
details-ask = Спросить
details-ask-about-function-step = Спросить об этой функции и шаге, в котором она находится
details-copy-change-order-for = Скопировать заявку на изменение этой функции, чтобы вставить агенту
details-add-do-list-under = Добавить в список дел, под шагом, к которому она относится
details-open-in-vs-code = Открыть в VS Code
details-code = Код { $str }
details-code-2 = Код
details-only-first-200-lines = Показаны только первые 200 строк; остальное — в VS Code.
details-none = Нет
details-no = Нет: { $label }
details-previous-step = Предыдущий шаг
details-next-step = Следующий шаг
details-waiting-for-you = Ждёт вас
details-text-2 = { $asks }
details-count = { $count ->
    [one] { $count } место на проверку
    [few] { $count } места на проверку
    [many] { $count } мест на проверку
   *[other] { $count } места на проверку
}
details-no-code-marked = Код не указан
details-text-3 = { $count }
details-found-automatically = Найдено автоматически: { $at }
details-written-in-map = Записано в карте
details-conditions = Условия
details-facts = { $facts ->
    [one] { $facts } пункт
    [few] { $facts } пункта
    [many] { $facts } пунктов
   *[other] { $facts } пункта
}
details-agent-work = Работа агентов
details-working = { $working ->
    [one] { $working } задача
    [few] { $working } задачи
    [many] { $working } задач
   *[other] { $working } задачи
}
details-none-2 = Нет
details-acceptance-criteria = Критерии приёмки
details-not-written-yet = Ещё не написаны
details-total = { $total ->
    [one] Написан
    [few] Все { $total } написаны
    [many] Все { $total } написаны
   *[other] Все { $total } написаны
}
details-written = Написано { $written } из { $total }
details-history = История
details-count-2 = { $count ->
    [one] { $count } запись
    [few] { $count } записи
    [many] { $count } записей
   *[other] { $count } записи
}
details-used-by = Используется в
details-no-steps = Нет шагов
details-settings = Настройки
details-run-evidence = Свидетельства работы
details-evidence = { $evidence ->
    [one] { $evidence } запись
    [few] { $evidence } записи
    [many] { $evidence } записей
   *[other] { $evidence } записи
}
details-taking-brings = Взять его — значит взять
details-files = { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
} · около { $lines ->
    [one] { $lines } строки
    [few] { $lines } строк
    [many] { $lines } строк
   *[other] { $lines } строки
}
details-open-see = Открыть, чтобы увидеть
details-reach = Охват
details-reaches-nothing-else = Больше ничего не затрагивает
details-reach-2 = { $reach ->
    [one] { $reach } место
    [few] { $reach } места
    [many] { $reach } мест
   *[other] { $reach } места
}
details-no-code-location-recorded = Место в коде ещё не записано.
details-working-out = Вычисляем…
details-can-be-worked-out = Вычислить можно, когда код будет прочитан; откройте снова через минуту.
details-files-2 = { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
}, около { $lines ->
    [one] { $lines } строки
    [few] { $lines } строк
    [many] { $lines } строк
   *[other] { $lines } строки
}, { $t ->
    [one] { $t } функция
    [few] { $t } функции
    [many] { $t } функций
   *[other] { $t } функции
}
details-uses-outside = ; использует { $outside ->
    [one] { $outside } библиотечную функцию
    [few] { $outside } библиотечные функции
    [many] { $outside } библиотечных функций
   *[other] { $outside } библиотечной функции
}
details-also-needs-these-steps = ; ещё нужны шаги:{" "}
details-depends-on-no-other = ; не зависит от других шагов.
details-can-t-be-worked = Сейчас это не вычислить.
details-timing = Тайминг
details-state = Состояние
details-settings-2 = Настройки
details-records = Записи
details-pins = Выводы
details-interrupts = Прерывания
details-priority = { $get }  приоритет { $get2 }
details-no-step-uses-yet = Пока ни один шаг его не использует.
details-via = Через
details-attached = Подключено
details-requirements = Требования ({ $count })
details-version = Версия { $version }
details-item-by-item-review = Поэлементная приёмка { $passed }/{ $total }
details-n-r = 
    {""}{ $r ->
    [one] ещё { $r }
    [few] ещё { $r }
    [many] ещё { $r }
   *[other] ещё { $r }
}
details-acceptance-conditions = Условия приёмки
details-not-dispatched-yet = Ещё не распределено.
details-version-2 = Версия { $version } · { $titled }
details-task-dispatched-from-version = Задача, распределённая по версии { $version }
details-view-task = Открыть задачу
details-view-task-2 = Открыть задачу: { $name }, { $state }
details-open-questions = Открытые вопросы ({ $count })
details-answer-sent = Ответ отправлен
details-related-map-proposals-waiting = Связанные предложения по карте ждут одобрения ({ $count })
details-proposal-handled = Предложение обработано
details-code-changed-so-old = Код изменился, поэтому старый результат устарел и не считается пройденным; перезапустите тесты и импортируйте их, чтобы снова получить красный или зелёный.
details-some-bound-tests-failed = Часть привязанных тестов упала или завершилась ошибкой, поэтому это не пройдено.
details-all-bound-tests-pass = Все привязанные тесты проходят на текущем коде.
details-state-no-results-imported = Состояние: для привязанных тестов ещё не импортировано результатов.
details-review = Приёмка { $result }: { $checkLabel } · { $reason }
details-claimed-agent-says = Взято (со слов агента):{" "}
details-latest-progress-agent-says = Последний прогресс (со слов агента):{" "}
details-code-changed-so-old-2 = Код изменился, поэтому старый результат не считается пройденным; перезапустите тесты и импортируйте их, чтобы снова получить красный или зелёный.
details-no-results-imported-yet = Для привязанных тестов ещё не импортировано результатов.
details-latest-review = Последняя приёмка
details-no-agent-says-s = Ни один агент не сообщает, что работает над этим шагом.
details-past-decisions = Прошлые решения ({ $count })
details-q = В:{" "}
details-options = Варианты:{" "}
details-text-4 = О:{" "}
details-your-note = Ваша заметка
details-question = Вопрос
details-asked = { $provider } спросил
details-asked-in-task = Спрошено в задаче «{ $named }»
details-asked-in-task-2 = Спрошено в задаче
details-also-on = Также в { $join }
details-how-are-these-criteria = Как используются эти критерии?
details-they-re-written-on = Они записываются на этом шаге и сохраняются вместе с картой. При приёмке каждый оценивается как пройден, не пройден или не определить; шаг без критериев принимается по общему стандарту сдачи.
details-save-acceptance-criteria = Сохранить критерии приёмки
details-there-are-changes-not = Есть изменения, ещё не записанные в карту.
details-map-changed-or-step = Карта изменилась или этого шага в ней больше нет, поэтому ничего не сохранено. Заполненное вами осталось.
details-writing-map = Записываем в карту…
details-written-map-stays-after = Записано в карту; сохранится после повторного открытия.
details-not-saved-what-you = Не сохранено; заполненное вами осталось:{" "}
details-reload-press-save =
    {""}
    Перечитайте карту (F5) и снова нажмите «Сохранить».
details-no-tests-bound-yet = Тесты ещё не привязаны. Привяжите тестовые случаи из отчёта JUnit, и импортированные результаты будут показаны на каждом шаге красным, зелёным или как устаревшие.
details-count-3 = { $count ->
    [one] Привязан { $count } тестовый случай
    [few] Привязано { $count } тестовых случая
    [many] Привязано { $count } тестовых случаев
   *[other] Привязано { $count } тестового случая
}: красный, если хоть один упал, зелёный, если прошли все; после изменения кода старые результаты помечаются устаревшими и не считаются пройденными.
details-bound-tests-one-per = Привязанные тесты (по одному на строку, в виде classname::name из JUnit)
details-save-bindings = Сохранить привязки
details-import-test-results = Импортировать результаты тестов
details-junit-xml-file-in = Файл JUnit XML в рабочей области, например build/test-results.xml
details-import = Импортировать
details-written-map = Записано в карту.
details-importing = Импорт…
details-imported-refreshing-red-green = Импортировано; обновляем красный и зелёный на карте.
details-not-imported = Не импортировано:{" "}
details-saved-with-time-was = Сохраняется со временем прикрепления и показывается как есть.
details-open-code = Открыть код { $a }
details-open = Открыть { $fullPath }
details-copy-code-location = Скопировать место в коде { $a }
details-code-location-copied = Место в коде скопировано
details-copy-code-location-2 = Скопировать место в коде
details-anchors = { $anchors ->
    [one] ещё { $anchors }
    [few] ещё { $anchors }
    [many] ещё { $anchors }
   *[other] ещё { $anchors }
}
details-count-4 = { $count ->
    [one] { $count } пункт
    [few] { $count } пункта
    [many] { $count } пунктов
   *[other] { $count } пункта
} · { $join }
details-one-continuous-run = {" "}· сплошной отрезок
details-code-count = Код ({ $count ->
    [one] { $count } файл
    [few] { $count } файла
    [many] { $count } файлов
   *[other] { $count } файла
})
details-trace-along-data-control = Проследить по данным и потоку управления
details-text-5 = { $text } { $n }
details-trace-n = Проследить { $text }, { $n ->
    [one] { $n } место
    [few] { $n } места
    [many] { $n } мест
   *[other] { $n } места
}
details-what-changing-would-reach = Куда дойдёт изменение здесь (D)
details-what-depends-on-u = От чего это зависит (U)
details-downstream = Вниз по потоку
details-upstream = Вверх по потоку
details-level = Уровень { $key }: { $join }{ $ids }
details-in-all = , всего { $count }

## Map data
mapdata-model = , модель { $modelText }.
mapdata-claude-code-sends-list = Claude Code отправляет список и нужное содержимое проекта в Anthropic через Proxy Guard
mapdata-claude-code-sends-list-unix = Claude Code отправляет список и нужное содержимое проекта в Anthropic
mapdata-gemini-agy-sends-list = Gemini (agy) отправляет список и нужное содержимое проекта в Google (не через Claude Proxy Guard)
mapdata-gemini-agy-sends-list-unix = Gemini (agy) отправляет список и нужное содержимое проекта в Google
mapdata-codex-sends-list-project = Codex отправляет список и нужное содержимое проекта в OpenAI
mapdata-runs-list = { $displayName } выполняет список
mapdata-claude-code-sends-plan = Claude Code отправляет план и нужное содержимое проекта в Anthropic через Proxy Guard
mapdata-claude-code-sends-plan-unix = Claude Code отправляет план и нужное содержимое проекта в Anthropic
mapdata-gemini-agy-sends-plan = Gemini (agy) отправляет план и нужное содержимое проекта в Google (не через Claude Proxy Guard)
mapdata-gemini-agy-sends-plan-unix = Gemini (agy) отправляет план и нужное содержимое проекта в Google
mapdata-codex-sends-plan-project = Codex отправляет план и нужное содержимое проекта в OpenAI
mapdata-carries-out-plan = { $displayName } выполняет план
mapdata-text = { $label } ({ $agentName })
mapdata-map-empty = Карта пуста

## Change orders: how to change, and what for
action-optimize = Улучшить эту часть
action-change = Изменить, как это работает
action-before = Добавить шаг перед
action-after = Добавить шаг после
action-config = Изменить настройки интерфейса
action-remove = Убрать
action-ask = Сначала спросить
goal-accurate = Точнее
goal-faster = Быстрее
goal-cheaper = Дешевле
goal-steadier = Стабильнее
goal-lighter = Экономнее к ресурсам
goal-maintainable = Проще в поддержке

## Tasks
tasks-read-tasks-again = Перечитать задачи
tasks-phases = Фазы
tasks-you = Вы
tasks-pick-task = Выберите задачу
tasks-task-s-progress-its = Здесь будут ход задачи, свидетельства и то, что нужно решить вам.
tasks-no-tasks-yet = Задач пока нет
tasks-in-do-list-tick = В списке дел отметьте пункты и выберите «Проверить и распределить». После подтверждения задача появится здесь.
tasks-open-do-list = Открыть список дел
tasks-couldn-t-read-tasks = Не удалось прочитать задачи: { $error }
tasks-project-has-no-tasks = У этого проекта пока нет задач.
tasks-text = { $count ->
    [one] { $count } задача
    [few] { $count } задачи
    [many] { $count } задач
   *[other] { $count } задачи
}
tasks-waiting-for-you = Ждёт вас ({ $count })
tasks-in-progress = В работе
tasks-waiting-for-you-2 = Ждёт вас
tasks-finished = Завершено
tasks-older-task = Старая задача
tasks-record-only = Только просмотр
tasks-requirement = Требование: { $goal }{ $wanted }
tasks-round = Раунд { $n }
tasks-text-2 = { $title } (ещё { $more })
tasks-text-3 = { $id } { $card }{ $origin }
tasks-waiting-for-you-3 = , ждёт вас: { $title }
tasks-text-4 = , ещё { $more }
tasks-back-task-list = Назад к списку задач
tasks-round-2 = Раунд { $attempt }
tasks-open-task-worktree-in = Открыть worktree задачи в VS Code
tasks-open-in-file-explorer = Открыть в проводнике
tasks-worktree-folder-no-longer = Папки worktree больше нет.
tasks-copy-worktree-path = Скопировать путь worktree
tasks-worktree-path-copied = Путь worktree скопирован
tasks-task-questions-map-proposals = Вопросы задачи, предложения по карте и размещение функций
tasks-hand-over-phase = Передать фазу…
tasks-send-back-start-new = Вернуть и начать новый раунд…
tasks-copy-task-summary = Скопировать сводку задачи
tasks-external-tracker-reference = Ссылка на внешний трекер…
tasks-past-task-records = Записи прошлых задач
tasks-more-task-actions = Другие действия с задачей
tasks-from-requirement-version = Из требования · версия { $version }
tasks-task-does = Эта задача делает:{" "}
tasks-older-task-2 = Это старая задача
tasks-you-can-see-its = Вы можете посмотреть её запись и текущие изменения, но продолжить её отсюда нельзя.
tasks-now = Сейчас
tasks-no-new-action-yet = Новых действий пока нет
tasks-step-quick-runs-end = Этот шаг быстрый и идёт до конца; остановить его на полпути нельзя.
tasks-what-do-now = Что делать сейчас
tasks-who-s-next-which = Здесь написано, чья очередь и какую кнопку нажать. Каждый шаг ждёт вашего согласия.
tasks-stopping = Останавливаем…
tasks-stop-keep-worktree = Остановить и сохранить worktree
tasks-check-unfinished-runs = Проверить незавершённые запуски
tasks-start-new-round = Начать новый раунд…
tasks-review-what-will-be = Проверить, что будет слито
tasks-revert-merge = Откатить это слияние…
tasks-first-prepares-revert-commit = Сначала готовит коммит отката на вашу проверку; целевая ветка меняется только после вашего подтверждения
tasks-go = Перейти к { $next }
tasks-start = Запустить { $provider }
tasks-start-independent-review = Запустить независимую приёмку
tasks-review-by-hand = Принять вручную
tasks-review-by-hand-2 = Принять вручную
tasks-phase-s-usage = Расход этой фазы: { $text }
tasks-review-you = Приёмка: вы
tasks-review = Приёмка: { $job } ({ $checker })
tasks-review-2 = Приёмка: { $checker }
tasks-phase = Фаза { $role } { $state }, { $duty }
tasks-text-5 = { $role }: { $duty }
tasks-changed-files = Изменённые файлы
tasks-no-changes = Без изменений
tasks-text-6 = { $n ->
    [one] { $n } файл
    [few] { $n } файла
    [many] { $n } файлов
   *[other] { $n } файла
}
tasks-none-out-bounds = { $files }, за пределы не выходит
tasks-some-out-bounds = { $files }, есть выход за пределы
tasks-running = Выполняется
tasks-not-yet = Ещё нет
tasks-passed = Пройдено
tasks-sent-back = Возвращено
tasks-waiting-for-your-review = Ждёт вашей приёмки
tasks-not-reviewed-yet = Ещё не принято
tasks-progress = Ход работы
tasks-check = Проверка
tasks-setup = Настройка
tasks-activity = Активность
tasks-no-records-yet = Записей пока нет
tasks-pages = Страниц: { $pages }
tasks-text-7 = { $log ->
    [one] { $log } запись
    [few] { $log } записи
    [many] { $log } записей
   *[other] { $log } записи
}
tasks-delivery-note = Отчёт о сдаче
tasks-delivered = Сдано
tasks-not-delivered-yet = Ещё не сдано
tasks-review-evidence = Свидетельства приёмки
tasks-red-lines = Красные линии
tasks-text-8 = { $total ->
    [one] Пройдена
    [few] Все { $total } пройдены
    [many] Все { $total } пройдены
   *[other] Все { $total } пройдены
}
tasks-passed-2 = Пройдено { $passed } из { $total }
tasks-check-failed = Проверка не удалась
tasks-checking = Проверка
tasks-not-checked-yet = Ещё не проверено
tasks-required-tests = Обязательные тесты
tasks-text-9 = { $count ->
    [one] { $count } тест
    [few] { $count } теста
    [many] { $count } тестов
   *[other] { $count } теста
}
tasks-item-by-item-review = Поэлементная приёмка
tasks-steps-compared = Сравнение шагов
tasks-not-compared-yet = Ещё не сравнено
tasks-comparing = Сравниваем
tasks-outside-plan = { $count ->
    [one] { $count } шаг
    [few] { $count } шага
    [many] { $count } шагов
   *[other] { $count } шага
} вне плана
tasks-all-within-plan = Всё в рамках плана
tasks-frozen-settings = Зафиксированные параметры
tasks-set-at-dispatch-they = Заданы при распределении; не меняются
tasks-not-passed = Не пройдено
tasks-not-relevant-phase = Не относится к этой фазе
tasks-can-t-be-verified = Невозможно проверить
tasks-no-verdict-yet = Вердикта пока нет
tasks-needs-reason-at-sign = При подписании нужна причина
tasks-reason-written = Причина записана
tasks-verdict-missing = Нет вердикта
tasks-text-10 = { $count ->
    [one] Проверен
    [few] Все { $count } проверены
    [many] Все { $count } проверены
   *[other] Все { $count } проверены
}
tasks-checked = Проверено { $done } из { $count }
tasks-task-has-no-item = У этой задачи нет поэлементной приёмки: она пришла из записанного вручную дела, технического плана или версии до обновления. При подписании учитывается только вердикт приёмки каждой фазы.
tasks-when-does-item-pass = Когда пункт считается пройденным?
tasks-item-passes-when-at = Пункт пройден, когда хотя бы одна фаза признаёт его пройденным и ни одна не признаёт непройденным. Если все фазы считают его неотносящимся или не могут проверить, при подписании нужна письменная причина.
tasks-item = Пункт { $key }
tasks-no-phase-has-given = Ни одна фаза ещё не вынесла вердикт.
tasks-text-11 = { $role }: { $verdictLabel }{ $v }
tasks-after-delivery-compares-steps = После сдачи здесь сравниваются шаги, которые план собирался менять, с шагами, которые реально изменились.
tasks-comparing-steps-actually-changed = Сравниваем реально изменённые шаги…
tasks-find-step-on-map = Найти этот шаг на карте
tasks-none = Нет.
tasks-clear-marks-on-map = Снять отметки с карты
tasks-see-these-steps-on = Показать эти шаги на карте
tasks-what-if-steps-outside = А если изменились шаги вне плана?
tasks-steps-changed-outside-plan = Шаги, изменённые вне плана, — только подсказка и не мешают подписанию; изменение файлов, которые нельзя было менять, по-прежнему проверяется красными линиями.
tasks-item-2 = Пункт { $key }: { $text }
tasks-why-item-can-be = Почему этот пункт можно подписать без проверки
tasks-these-items-weren-t = Эти пункты не проверены; для подписания нужна причина
tasks-write-reason-sign-off = Написать причину и подписать
tasks-every-phase-judged-not = Все фазы сочли его неотносящимся или не смогли проверить. Для подписания нужна письменная причина; она попадёт в запись задачи.
tasks-latest = Последние
tasks-newer = Новее
tasks-older = Старше
tasks-earliest = Самые первые
tasks-page = Страница { $page } из { $pages }
tasks-waiting-for-first-action = Ждём первую запись о действии
tasks-text-12 = 
    {""}{ $moreFiles ->
    [one] ещё { $moreFiles } файл
    [few] ещё { $moreFiles } файла
    [many] ещё { $moreFiles } файлов
   *[other] ещё { $moreFiles } файла
}
tasks-see-raw-data = Исходные данные { $facts }
tasks-only-first-2-000 = Показаны только первые 2000 символов.
tasks-read-worktree-changes = Прочитать изменения worktree
tasks-see-phase-s-changes = Изменения фазы
tasks-files-phase-delivered = Файлы, которые сдала эта фаза
tasks-changes-are-read-once = Изменения читаются после завершения запуска.
tasks-reading-actual-changes-since = Читаем фактические изменения с момента распределения…
tasks-no-changes-2 = Изменений нет.
tasks-text-13 = { $changes ->
    [one] ещё { $changes } файл
    [few] ещё { $changes } файла
    [many] ещё { $changes } файлов
   *[other] ещё { $changes } файла
}
tasks-phase-hasn-t-delivered = Эта фаза ещё ничего не сдала.
tasks-text-14 = { $count ->
    [one] { $count } изменённый файл
    [few] { $count } изменённых файла
    [many] { $count } изменённых файлов
   *[other] { $count } изменённого файла
}
tasks-passed-3 = Пройдено
tasks-sent-back-2 = Возвращено
tasks-round-3 = { $who } · раунд { $attempt }
tasks-phase-hasn-t-been = Эта фаза ещё не принималась.
tasks-reason-for-passing-or = Причина приёмки или возврата
tasks-say-what-you-checked = Напишите, что вы проверили или что нужно изменить
tasks-i-ve-checked-under = Проверено: { $t ->
    [one] { $t } файл
    [few] { $t } файла
    [many] { $t } файлов
   *[other] { $t } файла
} в разделе «Изменённые файлы»
tasks-choose-verdict = Выберите вердикт
tasks-verdict-for-item = Вердикт по пункту { $key }
tasks-basis-what-you-looked = Основание: что вы смотрели и как оценили
tasks-basis-for-item = Основание по пункту { $key }
tasks-mark-rest-as-passed = Отметить остальные как пройденные, с причиной выше
tasks-pass-by-hand = Принять вручную
tasks-send-back-by-hand = Вернуть вручную
tasks-read-worktree-changes-first = Сначала прочитайте изменения worktree. Ручная приёмка действует только для того, что вы видели.
tasks-check-changes-first-then = Сначала проверьте изменения, затем поставьте отметку выше.
tasks-every-acceptance-condition-needs = Для каждого условия приёмки нужны вердикт и основание.
tasks-fill-in-reason-first = Сначала заполните причину.
tasks-one-item-was-judged = Один пункт признан непройденным, поэтому фазу можно только вернуть.
tasks-checking-task-s-evidence = Проверяем свидетельства задачи…
tasks-red-lines-are-checked = Красные линии проверяются после завершения этого шага.
tasks-no-required-tests-were = При распределении обязательные тесты не заданы.
tasks-tests-can-be-seen = Тесты можно будет посмотреть и запустить после завершения этого шага.
tasks-couldn-t-read-test = Не удалось прочитать результаты тестов.
tasks-reading-test-results = Читаем результаты тестов…
tasks-exit-code = Код выхода { $code }
tasks-report = Отчёт { $getFileName }
tasks-archmap-s-own-map = Это собственная проверка карты в Coevon; она сама запускается при приёмке, команду указывать не нужно.
tasks-saved-command-contains-credentials = Сохранённая команда содержит учётные данные, поэтому здесь не показывается. Можно запустить исходную команду или ввести новую целиком, чтобы заменить её.
tasks-program = Программа
tasks-for-example-python = Например, python
tasks-arguments = Аргументы
tasks-for-example-m-pytest = Например, -m pytest -q
tasks-time-limit-in-seconds = Предел времени, секунд
tasks-program-2 = Программа ({ $name })
tasks-arguments-2 = Аргументы ({ $name })
tasks-time-limit-in-seconds-2 = Предел времени, секунд ({ $name })
tasks-save-run = Сохранить и запустить
tasks-enter-program-s-name = Введите имя программы или полный путь к ней.
tasks-can-t-find-program = Программа «{ $name }» не найдена. Укажите полный путь или сначала установите её.
tasks-arguments-have-unmatched-quote = В аргументах непарная кавычка; проверьте их.
tasks-at-most-512-arguments = Не больше 512 аргументов, ни одного слишком длинного и ни одного с нулевым символом.
tasks-run-again = Запустить снова
tasks-tests-can-only-run = Тесты могут напрямую запускать только программы .exe. Для скрипта .cmd вроде npm укажите программой node, а аргументом — запускаемый им скрипт.
tasks-program-must-be-inside = Программа должна быть внутри папки проекта или указана полным путём.
tasks-text-15 = { $provider } · { $reviewModel } · { $s }
tasks-role = Роль
tasks-implementation = Реализация
tasks-text-16 = { $provider } · { $model } · { $s }
tasks-review-3 = Приёмка
tasks-delivered-first = Сдаётся раньше
tasks-allowed-files = Разрешённые файлы
tasks-frozen-at-dispatch-they = Зафиксированы при распределении; во время работы не меняются.
tasks-see-frozen-prompt-settings = Показать зафиксированный промпт и параметры
tasks-update-note = Описание обновления
tasks-commit-message = Сообщение коммита
tasks-apply-map-update = Применить обновление карты
tasks-apply-confirmed-map-update = Применить подтверждённое обновление карты
tasks-commit-merge-update-external = Создать коммит, слить и обновить внешнюю карту
tasks-commit-fast-forward-merge = Создать коммит и слить перемоткой вперёд
tasks-confirm-commit-fast-forward = Подтвердить коммит и слияние перемоткой вперёд
tasks-fill-in-message-first = Сначала заполните сообщение.
tasks-target-branch = Целевая ветка { $target }
tasks-merges-only-what-was = Сливает только принятое
tasks-applies-only-confirmed-map = Применяет только подтверждённое обновление карты
tasks-text-17 = { $count ->
    [one] { $count } изменённый файл
    [few] { $count } изменённых файла
    [many] { $count } изменённых файлов
   *[other] { $count } изменённого файла
}
tasks-external-map-updated-too = Внешняя карта тоже обновится
tasks-external-map = Внешняя карта
tasks-original-backed-up-task = Сначала оригинал сохраняется в папку задачи.
tasks-see-map-changes = Изменения карты
tasks-cancel-merge = Отменить слияние
tasks-revert-merge-2 = Откатить это слияние
tasks-can-t-revert-now = Сейчас откатить нельзя
tasks-text-18 = { $when }  { $subject }
tasks-these-files-were-changed = Эти файлы снова менялись после слияния. Сначала разберитесь с этими изменениями, потом откатывайте.
tasks-changes-target-branch = Меняет целевую ветку
tasks-revert-commit-added-on = В целевую ветку добавляется коммит отката, возвращающий файлы ниже к состоянию до слияния. Незафиксированные изменения в рабочей области не затрагиваются.
tasks-merge-put-back-before = Слияние возвращается к состоянию до него. Незафиксированные изменения в рабочей области не затрагиваются.
tasks-put-back = { $count ->
    [one] Будет возвращён { $count } файл
    [few] Будут возвращены { $count } файла
    [many] Будут возвращены { $count } файлов
   *[other] Будут возвращены { $count } файла
}
tasks-external-map-also-goes = Внешняя карта тоже вернётся к версии до слияния; текущий файл сначала сохраняется отдельно.
tasks-revert-commit-will-say = В коммите отката будет написано:{" "}
tasks-revert-commit-ordinary-commit = Коммит отката — обычный коммит. Если позже понадобится, Git может откатить и его.
tasks-why-you-re-reverting = Почему вы откатываете (попадёт в журнал задачи)
tasks-for-example-after-release = Например: после выпуска страница возврата показывала не то
tasks-why-you-re-reverting-2 = Почему вы откатываете
tasks-confirm-reverting-merge = Подтвердить откат этого слияния
tasks-merge-was-reverted = Слияние откачено
tasks-write-why-you-re = Сначала напишите, почему вы откатываете.
tasks-usage = Расход: { $line }
tasks-why-start-new-round = Зачем начинать новый раунд
tasks-say-what-needs-change = Напишите, что нужно изменить. Это получит агент следующего раунда.
tasks-send-back-start-new-2 = Вернуть и начать новый раунд
tasks-new-round = Новый раунд
tasks-worktree-its-changes-are = Worktree и его изменения сохраняются. Сдача и приёмка прошлого раунда остаются только записями; сдавать и принимать нужно заново.
tasks-limits-for-new-round = Пределы нового раунда: оставьте, чтобы сохранить, измените, чтобы задать новые, очистите — без предела.
tasks-no-limit = Без предела
tasks-leave-empty-for-no = Пусто — без предела
tasks-most-actions = Макс. действий
tasks-most-minutes = Макс. минут
tasks-agent-hand-over = Агент, которому передать
tasks-model-hand-over = Модель, которой передать
tasks-reasoning-effort = Глубина рассуждений
tasks-model-default = По умолчанию для модели
tasks-why-hand-over = Почему передаёте
tasks-hand-over-phase-2 = Передать фазу · { $role }
tasks-confirm-hand-over = Подтвердить передачу
tasks-pass-phase-another-agent = Передать эту фазу другому агенту, чтобы он продолжил. Причина и то, что передаётся, попадут в запись задачи; приёмка остаётся прежней.
tasks-tracker-name = Название трекера
tasks-task-number-or-link = Номер или ссылка задачи
tasks-or-paste-reference-json = Или вставьте JSON ссылки
tasks-external-tracker-reference-2 = Ссылка на внешний трекер
tasks-save-reference = Сохранить ссылку
tasks-import-json = Импортировать JSON
tasks-reference-kept-only-on = Ссылка хранится только на этом компьютере и не синхронизируется в сети. Вердикт приёмки всегда определяют записи Coevon.
tasks-task-record = Запись задачи
tasks-copy = Копировать
tasks-copied-what-s-shown = Показанное скопировано
tasks-reading = Чтение…
tasks-text-19 = {" "}и ещё { $count }
tasks-default-effort = Глубина по умолчанию

## Kit
kit-working = Выполняется
kit-by-hand = Вручную
effort-minimal = Минимальная
effort-low = Низкая
effort-medium = Средняя
effort-high = Высокая
effort-xhigh = Очень высокая
effort-max = Максимальная
kit-you-implement = Вы реализуете
kit-implements = { $who } реализует
kit-you-review = вы принимаете
kit-reviews = { $who } принимает
kit-job-reviews = { $job } ({ $checker }) принимает
kit-duty-sep = ,{" "}
# Words a role's name holds, to pick its icon: the back end, design or the front end, the user.
role-word-backend = Бэкенд
role-word-design = проектир
role-word-user = Пользователь
# The built-in roles (assets/team.json), shown in the person's language; a project that renames one keeps its words.
team-role-backend = Бэкенд
team-role-design = Общее проектирование, фронтенд
team-duty-backend = Бэкенд и реализация: бизнес-код, тесты, сборки, а после пройденной приёмки — развёртывание и запись о нём. Не меняет фронтенд и не принимает продуктовых решений за пользователя. Строгость — в доказательствах, исправлениях и записях: найденную проверкой проблему по умолчанию исправляет или пропускает с пометкой; останавливает работу только там, где отправленное нельзя вернуть, и не ставит барьеров «на всякий случай». После изменения записывает его на карту командами touched и record; если разделы, шаги или интерфейсы нужно разделить иначе, говорит об этом в отчёте о сдаче, а структуру карты меняет общее проектирование.
team-duty-design = Общая структура и деление на шаги (архитектурная карта), фронтенд и документы передачи для бэкенда; принимает каждую сдачу бэкенда, итог только один из двух: «Пройдено» или «Возвращено с заявкой на изменение». Не меняет код бэкенда напрямую: что бэкенду нужно изменить, записывает для него заявкой на изменение.

## Run overlay
run-workspace = Эта рабочая область
run-task = Задача «{ $named }»
run-task-2 = Задача
run-text = { $join }: { $text }
run-in-plan-changed = По плану, изменён
run-in-plan-not-changed = По плану, не изменён
run-changed-outside-plan = Изменён вне плана
run-workspace-2 = { $agent } · эта рабочая область
run-task-3 = { $agent } · задача «{ $of }»
run-reading = Чтение
run-waiting-for-review = Ждёт приёмки
run-not-passed = Не пройдено
run-can-t-tell = Нельзя сказать
run-tests-pass = Тесты проходят
run-tests-fail = Тесты падают
run-tests-expired = Тесты устарели
run-running = Выполняется
run-waiting = Ожидает
run-sent-back-redo = Возвращено на доработку
run-passed-review = Приёмка пройдена
run-done = Готово
run-ran-end-no-verdict = Дошло до конца, без вердикта
run-stopped = Остановлено
run-failed = Сбой
run-merged = Слито
run-running-2 = Выполняется
run-done-2 = Готово
run-waiting-2 = Ожидание
run-created = Создано
run-inputs-outputs = Вход и выход
run-what-takes-in-hands = Что принимает и что отдаёт, форматы и границы
run-invariants = Инварианты
run-conditions-must-hold-at = Условия, которые должны выполняться всегда
run-performance-budget = Бюджет производительности
run-limits-on-time-memory = Пределы по времени, памяти и числу вызовов
run-things-must-never-do = Чего нельзя делать ни в коем случае
run-approved-difference = Одобренное различие{" "}
run-general-delivery-standard = { $key } · общий стандарт сдачи
run-new-step-stage = Новый шаг { $id } (раздел { $field }): { $field2 }
run-new-interface-module = Новый модуль интерфейса { $id }: { $field }
run-retire-step-moved = Вывести шаг { $id } из употребления, перенесён в { $field }
run-stage-s-handoff-becomes = Передача раздела { $field } становится: { $field2 }
run-text-2 = { $flag }{ $field } { $field2 } → { $field3 }
run-text-3 = : { $label }
run-kind = Тип { $kind }
run-group = Группа { $group }
run-code = Код{" "}
run-modules = Модули{" "}
run-via = Через{" "}
run-depends-on = Зависит от{" "}
run-proposal-needs-at-least = В предложении должно быть хотя бы одно различие
run-difference-has-no-key = У различия нет ключа
run-difference-key-has-spaces = В ключе различия { $key } пробелы в начале или в конце
run-difference-key-used-twice = Ключ различия { $key } используется дважды
run-operation-in-change-isn = Операция «{ $op }» в изменении { $key } не распознана
run-change-has-content-isn = В изменении { $key } есть нераспознанное содержимое: { $join }
run-difference-has-no-id = У различия { $key } нет id
run-difference-s-id-has = В id различия { $key } пробелы в начале или в конце
run-difference-in-use-or = Различие { $key }: { $id } занят или выведен из употребления
run-difference-isn-t-valid = Различие { $key }: { $id } — недопустимый id раздела или шага
run-difference-has-no-title = У различия { $key } нет title
run-difference-has-no-what = У различия { $key } нет what
run-difference-new-step-needs = Различие { $key }: новому шагу нужно место в коде
run-difference-isn-t-valid-2 = Различие { $key }: { $id } — недопустимый id модуля
run-difference-has-no-name = У различия { $key } нет name
run-difference-code-location-can = Различие { $key }: место в коде не может быть пустым
run-difference-code-location-must = Различие { $key }: место в коде должно быть внутри корня исходников ({ $reference })
run-difference-doesn-t-say = В различии { $key } не сказано, какой шаг вывести из употребления (id)
run-difference-step-can-t = Различие { $key }: шаг { $id } нельзя вывести из употребления
run-difference-handoff-refers-stage = Различие { $key }: передача ссылается на несуществующий раздел
run-difference-has-no-handoff = У различия { $key } нет подписи передачи
run-difference-needs-both-ends = Различию { $key } нужны оба конца потока, from и to
run-difference-remove-must-be = Различие { $key }: remove должно быть «да» или «нет»
run-difference-unknown-kind-flow = Различие { $key }: неизвестный вид потока { $group }
run-difference-several-differences-change = Различие { $key }: несколько различий меняют один и тот же поток
run-difference-depends-on-must = Различие { $key }: depends_on должно быть списком непустых строк
run-difference-refers-difference-doesn = Различие { $key } ссылается на несуществующее различие
run-difference-retirement-destination-doesn = Различие { $key }: место назначения не существует или выведено из употребления
run-difference-via-must-be = Различие { $key }: via должно быть списком непустых строк
run-difference-modules-must-be = Различие { $key }: modules должно быть списком непустых строк
run-difference-refers-interface-module = Различие { $key } ссылается на несуществующий модуль интерфейса
run-difference-flow-refers-something = Различие { $key }: поток ссылается на несуществующее или выведенное из употребления
run-difference-flow-remove-doesn = Различие { $key }: удаляемого потока не существует
run-remove = Удалить{" "}
run-add = Добавить{" "}
run-loop = цикл
run-jump = переход

panels-step-by-step-review = Пошаговая приёмка

## Run panels
panels-agent-says = { $agent } (со слов агента)
panels-asked = { $who } спросил · { $join }
panels-task = {" "}· задача «{ $of }»
panels-or-write-your-own = Или напишите свой ответ
panels-write-answer = Написать ответ
panels-answer-write-into-map = Ответить и записать в историю карты
panels-you-picked-option-also = Вы выбрали вариант и написали ответ; используется ваш ответ. Очистите поле, чтобы использовать вариант.
panels-pick-option-first-or = Сначала выберите вариант или напишите свой ответ.
panels-open-map-first = Сначала откройте карту.
panels-writing-map-history = Записываем в историю карты…
panels-map-history = историю карты
panels-map-history-task = историю карты задачи «{ $of }»
panels-written-from-now-on =
    Записано в { $where }: { $answer }
    Теперь это решение будет видно при поиске { $join } через where и при любой переделке.
panels-not-written-map = Не записано в карту:{" "}
panels-edit-as-form = Править как форму
panels-edit-json = Править JSON
panels-difference-key-key = Ключ различия (key)
panels-keys-differences-depends-on = Ключи различий, от которых зависит (необязательно, по одному на строку)
panels-stage-stage = Раздел (stage)
panels-step-id-id = Id шага (id)
panels-title-title = Заголовок (title)
panels-what-does-what = Что делает (what)
panels-code-locations-one-per = Места в коде (по одному на строку)
panels-modules-involved-optional-one = Затронутые модули (необязательно, по одному на строку)
panels-module-id-id = Id модуля (id)
panels-name-name = Название (name)
panels-kind-optional-kind = Тип (необязательно, kind)
panels-group-optional-group = Группа (необязательно, group)
panels-what-does-optional-what = Что делает (необязательно, what)
panels-code-locations-optional-one = Места в коде (необязательно, по одному на строку)
panels-via-modules-optional-one = Через модули (необязательно, по одному на строку)
panels-step-id-retire-id = Id шага, выводимого из употребления (id)
panels-moved-destination = Перенесён в (destination)
panels-kind-flow-group = Вид потока (group)
panels-from-from = Откуда (from)
panels-text = Куда (to)
panels-label-label = Подпись (label)
panels-remove-existing-flow-remove = Удалить существующий поток (remove)
panels-entry-empty = Эта запись пуста
panels-entry-has-undefined-operation = В этой записи неизвестная операция или особые поля; продолжайте править её как JSON.
panels-json-can-t-be = JSON не читается; исправьте его, прежде чем вернуться к форме: { $message }
panels-use-entry = Использовать эту запись
panels-entry-can-t-be = Эта запись не читается, ничего не изменено: { $message }
panels-map-difference-proposal = Предложение различий карты { $name }
panels-version = {" "}· версия { $version }
panels-submitted-on = Отправил { $who } · для { $join }
panels-approve = Одобрить
panels-reject = Отклонить
panels-restore-original-proposal = Восстановить исходное предложение
panels-reading-map-proposal-s = Читаем карту задачи этого предложения…
panels-can-t-approve = Одобрить нельзя:{" "}
panels-every-difference-has-been = Все различия удалены; выберите «Восстановить исходное предложение» или «Отклонить».
panels-text-2 = { $key }  { $describe }
panels-edit = Править
panels-delete = Удалить
panels-edit-entry = Править эту запись
panels-take-entry-out-proposal = Убрать эту запись из предложения
panels-entry-edited-dashed-lines = Запись { $index } изменена, пунктир на карте обновлён; при одобрении используется изменённое содержимое.
panels-entry = Запись { $index }: { $err }
panels-one-entry-taken-out = Одна запись убрана, пунктир на карте обновлён; при одобрении она не учитывается.
panels-approving = Одобряем…
panels-rejecting = Отклоняем…
panels-sent-waiting-for-result = Отправлено; ждём результата…
panels-not-sent-what-you = Не отправлено; заполненное вами осталось.
panels-approved-proposal-added-do = Предложение { $name } одобрено ({ $count ->
    [one] { $count } запись
    [few] { $count } записи
    [many] { $count } записей
   *[other] { $count } записи
}) и добавлено в список дел; при приёмке проверяется, что каждая выполнена.
panels-rejected-proposal-version-won = Предложение { $name } отклонено; эта версия не попадёт в список дел.
panels-not-approved = Не одобрено:{" "}
panels-not-rejected = Не отклонено:{" "}
panels-can-t-read-map = Не удаётся прочитать карту задачи этого предложения:{" "}
panels-proposal-s-original-content = Исходное содержимое предложения восстановлено, пунктир на карте тоже.
panels-log = Журнал
panels-call-trace = Трассировка вызовов
panels-serial = Последовательный порт
panels-can-capture = Захват CAN
panels-write-file-path-first = Сначала напишите путь к файлу.
panels-file-must-be-in = Файл должен быть в рабочей области { $repo }.
panels-path-can-t-contain = Путь не может содержать «..».
panels-no-evidence-attached-yet = Свидетельств пока нет.
panels-from = От { $who }
panels-not-known-which-commit = {" "}· неизвестно, к какому коммиту относится
panels-attach-evidence-file = Прикрепить файл-свидетельство
panels-file-in-workspace-such = Файл в рабочей области, например logs/run.log
panels-kind = Тип
panels-attach = Прикрепить
panels-map-no-longer-has = На карте больше нет модуля { $module }.
panels-attaching = Прикрепляем…
panels-attached-refreshing-evidence-list = Прикреплено к { $module }; обновляем список свидетельств.
panels-not-attached = Не прикреплено:{" "}
panels-text-3 = { $count ->
    [one] { $count } пункт пройден.
    [few] Все { $count } пункта пройдены.
    [many] Все { $count } пунктов пройдены.
   *[other] Все { $count } пункта пройдены.
}
panels-items-didn-t-pass = { $failed } из { $count } пунктов не пройдены или не оценены, поэтому сдача пройдена не полностью
panels-steps-didn-t-pass = ; непройденные шаги отмечены красным на карте и в потоке.
panels-content-changed = Содержимое изменилось
panels-moved = Перемещено
panels-can-t-be-found = Не найдено
panels-ambiguous-needs-confirming = Неоднозначно, нужно подтвердить
panels-needs-another-check = Нужна повторная проверка
panels-out-scope = Вне охвата
panels-map-changes = Изменения карты
panels-check-again = Проверить снова
panels-work-out-again-from = Пересчитать по текущему коду worktree задачи
panels-task-s-map-compared = Карта этой задачи в сравнении с распределением
panels-code-locations-all-still = Все места в коде по-прежнему совпадают.
panels-changed-code-locations = Изменённые места в коде ({ $count })
panels-implementation-changed = Изменилась реализация
panels-signature-changed = Изменилась сигнатура
panels-calls-changed = Изменились вызовы
panels-moved-2 = Перемещено
panels-text-4 = { $ownerId }{ $anchorId }  { $anchorStatus }
panels-steps-modules-changed = Изменённые шаги и модули:{" "}
panels-out-scope-these-files = Вне охвата: эти файлы не входят в разрешённый набор — { $join }
panels-no-new-functions-off = Новых функций вне карты нет.
panels-new-functions-off-map = Новые функции вне карты ({ $count })
panels-into-step = В шаг…
panels-write-function-into-chosen = Записать эту функцию в места кода выбранного шага (в карте задачи, сливается вместе со сдачей)
panels-not-part-flow = Не часть потока
panels-mark-as-not-part = Отметить как не часть потока: следующие изменения карты и touched больше не будут её показывать
panels-marking-as-not-part = Отмечаем { $code } как не часть потока…
panels-adding = Добавляем { $code } в { $step }…
panels-marked-as-not-part = Отмечено как не часть потока: { $code }. Следующие изменения карты и touched больше не будут это показывать.
panels-added-s-in-task = Добавлено в { $step }: { $code }. Это в карте задачи и сливается вместе со сдачей.
panels-not-written-task-s = Не записано в карту задачи:{" "}
panels-checking-task-worktree = Проверяем worktree задачи…
panels-couldn-t-read-map = Не удалось прочитать изменения карты:{" "}

## Chat
chat-ask = Вопрос
chat-technical-plan = Технический план
chat-requirement = Требование
chat-show-every-conversation-in = Показать все разговоры этого проекта
chat-new-conversation = Новый разговор
chat-message-draft = Черновик сообщения
chat-add-project-file-or = Добавить файл проекта (или введите @путь)
chat-open-commands-or-type = Открыть команды (или введите / в пустом черновике)
chat-see-what-will-be = Что будет отправлено
chat-what-agent-gets-time = Что агент получит на этот раз
chat-send = Отправить
chat-send-read-only-ctrl = Отправить только для чтения (Ctrl+Enter)
chat-stop = Остановить
chat-conversation = Разговор
chat-say-how-plan-should = Напишите, как изменить план
chat-ask-about-project-answers = Спросите об этом проекте; ответы только для чтения и не меняют файлы
chat-say-how-you-d = Напишите, как вы хотите это изменить, и получите технический план
chat-in-your-own-words = Своими словами: кому что нужно сделать
chat-text = { $providerName } · { $c } · { $effortName }
chat-choose-model = { $providerName }: выберите модель · { $effortName }
chat-model-settings = Настройки модели: { $full }
chat-choose-read-only-agent = Выбрать агента только для чтения, модель и глубину рассуждений
chat-neighbors = Соседи
chat-past-decisions = Прошлые решения
chat-file = Файл
chat-other = Другое
chat-what-agent-gets-time-2 = Что агент получит на этот раз: { $count ->
    [one] { $count } пункт
    [few] { $count } пункта
    [many] { $count } пунктов
   *[other] { $count } пункта
}, { $size }
chat-gets-what-s-listed = { $who } получает перечисленное ниже и этот разговор. Он также может читать файлы этого репозитория, но не менять их.
chat-gets-only-what-s = { $who } получает только перечисленное ниже и этот разговор; читать файлы и запускать команды он не может.
chat-once-you-pick-steps = Когда вы выберете шаги или файлы, каждый будет показан здесь с размером.
chat-looks-like-secret = Похоже на секрет
chat-no-steps-or-files = Шаги или файлы не выбраны.
chat-in-all-limit-over = Всего { $size }, предел { $size2 }. Сверх предела ничего не обрезается — просто не отправляется.
chat-message-body-draft-last = Тело сообщения — это черновик и последние четыре раунда разговора; при доработке плана добавляется предыдущая версия; к требованию добавляются доступные роли, а также id и названия на карте.
chat-attachment-looks-like-holds = Вложение похоже на секрет
chat-has-what-looks-like = В { $join } есть что-то похожее на ключ или пароль. После отправки агенту это не вернуть. Всё равно отправить?
chat-send-anyway = Всё равно отправить
chat-start-new-conversation = Начать новый разговор?
chat-reply-being-written-will = Ответ, который сейчас пишется, будет остановлен. Старый разговор и неотправленный черновик сохранятся.
chat-stop-start = Остановить и начать
chat-remove-from-context = Убрать { $step } из контекста
chat-remove-file = Убрать файл { $file }
chat-add-selected-steps-context = Добавить выбранные шаги в контекст
chat-revising-current-plan-write = Дорабатываем текущий план; напишите замечания.
chat-cancel-feedback = Отменить замечания
chat-path-within-project = Путь в проекте
chat-project-file = Файл проекта
chat-pick-file-map-knows = Выберите файл, известный карте, или введите другой путь в проекте.
chat-read-only-agent = Агент только для чтения
chat-model = Модель
chat-refresh-models = Обновить модели
chat-waiting-for-reply = Ждём ответа
chat-ask-about-project = Спросить об этом проекте
chat-answers-look-only-at = Ответы опираются только на то, что вы дали, и не меняют файлы.
chat-see-plan-first-then = Сначала посмотрите план, потом решайте, менять ли
chat-pick-steps-add-them = Выберите шаги и добавьте их в контекст; план может сразу перейти в список дел.
chat-start-from-business-goal = Начните с бизнес-цели
chat-you-ll-see-goal = Сначала вы увидите цель, поток и условия приёмки. Ничего не распределяется, пока вы не подтвердите.
chat-earlier = Раньше
chat-later = Позже
chat-asked-for = Запрошено: { $requested }
chat-dispatched = Распределено
chat-text-2 = { $name } { $state }{ $task }
chat-model-service-says-round = Сервис модели сообщает, что в этом раунде использовалась эта модель
chat-chose = Выбрано: { $requested }
chat-model-service-didn-t = Сервис модели не сообщил, какую модель использовал; это та, которую выбрали вы
chat-not-finished = Не завершено
chat-version = { $t } · версия { $version }
chat-copy-original-text = Скопировать исходный текст
chat-original-text-copied = Исходный текст скопирован
chat-business-goal = Бизнес-цель
chat-how-people-will-use = Как этим будут пользоваться
chat-what-counts-as-done = Что считается готовым
chat-past-versions-are-for = Прошлые версии — только для справки.
chat-round-s-usage = Расход этого раунда: { $line }
chat-give-feedback = Дать замечания
chat-move-do = Перенести в список дел
chat-plan-has-no-work = В этом плане нет пунктов работы, распределённых по ролям, поэтому переносить в список дел нечего.
chat-technical-breakdown = Технический разбор
chat-alternatives = Альтернативы
chat-differences-between-versions = Различия между версиями
chat-what-was-sent = Что отправлено
chat-requested-model = Запрошенная модель { $requested } · { $t }
chat-selected-steps = Выбранные шаги{"  "}
chat-attachments = Вложения{"  "}
chat-run-evidence = Свидетельства работы
chat-records-looked-at = Просмотренные записи
chat-find-on-map = Найти { $id } на карте
chat-item-isn-t-tied = Этот пункт ещё не привязан к шагу карты.
chat-after-adding-do-list = После добавления в список дел укажите файлы, которые он может менять.
chat-add-only-item-do = Добавить в список дел только этот пункт
chat-version-same = Эта версия такая же.
chat-choose-model-2 = Выберите модель
chat-default-reasoning-effort = Глубина рассуждений по умолчанию
chat-current-plan = Текущий план
chat-past-plan = Прошлый план
chat-effort = Глубина { $name }

## Map layout
layout-main-path = Основной путь
layout-off-main-path = Вне основного пути
layout-interface-modules = Модули интерфейсов
layout-used-by-no-step = Не используется ни одним шагом

## Map
graph-exit = Выход
graph-text = { $kind }: { $label }
graph-used-by = { $name } ({ $kind })
    {""}{ $what }
    Используется в { $count ->
    [one] { $count } шаге
    [few] { $count } шагах
    [many] { $count } шагах
   *[other] { $count } шага
}
graph-run-evidence-attached-see =
    {""}
    Прикреплено свидетельств работы: { $evidenceCount }; смотрите их в панели свойств или на странице «Интерфейсы»
graph-draft-worked-out-from =
    {""}
    Черновик: выведен из кода, ещё не проверен
graph-click-select-whole-stage =
    {""}
    Щёлкните, чтобы выбрать весь раздел
graph-state = Состояние:{" "}
graph-review = Приёмка { $resultLabel }: { $checkLabel } · { $reason }
graph-not-passed-in-all = {" "}(всего не пройдено: { $failedCount })
graph-code-changed-so-old = : код изменился, поэтому старые результаты не считаются пройденными
graph-click-question-mark-answer = { $count ->
    [one] { $count } открытый вопрос
    [few] { $count } открытых вопроса
    [many] { $count } открытых вопросов
   *[other] { $count } открытого вопроса
}; щёлкните знак вопроса, чтобы ответить
graph-link = Связь
graph-text-2 = { $laneLabel } · { $count ->
    [one] { $count } шаг
    [few] { $count } шага
    [many] { $count } шагов
   *[other] { $count } шага
}
graph-parallel = {" "}· параллельно
graph-draft-not-reviewed-yet = {" "}· черновик, ещё не проверен
graph-progress = Ход:{" "}
graph-progress-agent-says = Ход (со слов агента):{" "}
graph-step-has-uncommitted-changes = В этом шаге есть незафиксированные изменения в рабочей области; щёлкните, чтобы увидеть, какие функции изменились
graph-changed = Изменено
graph-click-answer = { $id } · { $count ->
    [one] { $count } открытый вопрос
    [few] { $count } открытых вопроса
    [many] { $count } открытых вопросов
   *[other] { $count } открытого вопроса
}; щёлкните, чтобы ответить
graph-expired = Устарело
graph-open-questions = { $id } { $title } · открытые вопросы
graph-map-difference-proposal-waiting = Предложение различий карты ждёт одобрения { $name }
graph-version = {" "}· версия { $ver }
graph-with-unapproved-edits = {" "}(с неодобренными правками)
graph-submitted-by = Отправил { $who }
graph-fix-before-can-be = { $issues ->
    [one] { $issues } проблему
    [few] { $issues } проблемы
    [many] { $issues } проблем
   *[other] { $issues } проблемы
} нужно исправить до одобрения; щёлкните, чтобы увидеть причину
graph-click-edit-approve-or = Щёлкните, чтобы править, одобрить или отклонить
graph-new-step-invalid-stage = Новый шаг (недопустимый раздел)
graph-new-interface = Новый интерфейс { $id }
graph-retired-moved = Выведен из употребления, перенесён в { $field }
graph-handoff-becomes = Передача становится: { $field }
graph-new-loop = Новый цикл
graph-new-jump = Новый переход
graph-text-3 = :{" "}
graph-via = {" "}· через { $short }
graph-shared = {" "}· общий, { $used ->
    [one] { $used } шаг
    [few] { $used } шага
    [many] { $used } шагов
   *[other] { $used } шага
}
graph-text-4 = {" "}· { $used ->
    [one] { $used } шаг
    [few] { $used } шага
    [many] { $used } шагов
   *[other] { $used } шага
}
graph-receive-read = Принимает / читает
graph-write = Пишет
graph-call = Вызывает
graph-configure = Настраивает
graph-changed-2 = Изменено
graph-not-passed = Не пройдено
graph-waiting-for-you = Ждёт вас
graph-not-dispatched-yet = Ещё не распределено
graph-not-finished = Не завершено
graph-reverted = Откачено
graph-state-unknown = Состояние неизвестно
graph-requirement = Требование: { $goal }
graph-version-2 = версия { $version }
graph-step-also-part = Этот шаг относится ещё к { $more ->
    [one] { $more } требованию
    [few] { $more } требованиям
    [many] { $more } требованиям
   *[other] { $more } требования
}
graph-click-see-step-s =
    {""}
    Щёлкните, чтобы увидеть историю этого шага
graph-open-questions-2 = Открытые вопросы
graph-claimed-agent-says = Взято (со слов агента)
graph-proposals-waiting-for-approval = Предложения, ждущие одобрения
graph-preview-reach = Предпросмотр охвата
graph-only-outside-agents-in = Только внешние агенты этой рабочей области
graph-only-task = Только задача «{ $named }»
graph-only-one-task = Только одна задача
graph-requirement-2 = Требование:{" "}

## Main window
main-search = Поиск
main-clear-search-trace-selection = Очистить поиск, трассировку и выбор
main-map-flow-interfaces-do = Карта, поток, интерфейсы, список дел, изменения; при строгом процессе — ещё задачи
main-repo-group-s-repositories = Репозитории группы, по номеру
main-find-in-repo-group = Поиск в группе репозиториев: разделы, шаги и интерфейсы всех репозиториев
main-back-previous-or-next = Назад к предыдущей или следующей открытой карте, в том числе между репозиториями; при входе вглубь — на уровень вверх
main-move-between-steps = Переход между шагами
main-open-or-close-current = Открыть или закрыть вкладки текущей страницы
main-shift-arrow-keys-shift = Shift+стрелки / Shift+щелчок
main-select-run-flow = Выбрать отрезок потока
main-ctrl-click-ctrl-space = Ctrl+щелчок / Ctrl+пробел
main-add-selection-one-at = Добавлять к выбору по одному
main-select-whole-stage = Выбрать весь раздел
main-trace-downstream-upstream = Проследить вниз / вверх по потоку
main-add-do-list-in = Добавить в список дел; в чате — отправить
main-copy-ticked-do-items = Скопировать отмеченные дела
main-show-or-hide-right = Показать или скрыть правую панель
main-open-another-map = Открыть другую карту
main-read-map-again = Перечитать карту
main-move-between-search-content = Переход между поиском, содержимым и правой панелью
main-shift-f10-menu-key = Shift+F10 / клавиша меню
main-context-menu = Контекстное меню
main-map-drag-wheel = Карта: перетаскивание / колесо
main-pan-shift-wheel-sideways = Прокрутка (Shift+колесо — по горизонтали)
main-map-ctrl-wheel-0 = Карта: Ctrl+колесо, + / -, 0
main-zoom-fit-window = Масштаб, по размеру окна
main-map-double-click-empty = Карта: двойной щелчок по пустому месту
main-fit-window = По размеру окна
main-zoom-fit-window-2 = Масштаб { $text }, по размеру окна
main-reading-again-failed-so = Перечитать не удалось, поэтому показано прежнее: { $message }
main-map-updated = Карта обновлена { $version }
main-map-version = Версия карты { $version }
main-match-code = ⚠ { $count ->
    [one] { $count } место не совпадает
    [few] { $count } места не совпадают
    [many] { $count } мест не совпадают
   *[other] { $count } места не совпадают
} с кодом
main-map-file-changed-was = Файл карты изменился и перечитан.
main-pick-folder-with-code = Выберите папку с кодом
main-see-sample-project = Посмотреть пример проекта
main-open-map-file-kept = Открыть отдельно хранящийся файл карты…
main-start-from-project = Начните с проекта
main-pick-folder-with-code-2 = Выберите папку с кодом: если у неё есть карта, она откроется; если нет, карта будет набросана по коду, без модели, а вы её проверите.
main-map-can-t-be = Эту карту не открыть
main-file-wasn-t-changed = Файл не изменялся. Исправьте его и нажмите «Перечитать» или откройте другой проект.
main-open-another-project = Открыть другой проект…
main-project = Проект: { $folderName }
main-copy-map-file-s = Скопировать путь к файлу карты
main-map-file-location-copied = Путь к файлу карты скопирован
main-reason = Причина: { $problem }
main-text = { $traceName } { $count }
main-no = Нет: { $traceName }
main-text-2 = { $count ->
    [one] { $count } совпадение
    [few] { $count } совпадения
    [many] { $count } совпадений
   *[other] { $count } совпадения
}
main-no-2 = { $join }{ $sel }: нет — { $traceName }.
main-copied-change-order-for = Заявка на изменение { $label } скопирована; вставьте её своему агенту.
main-file-not-found = Файл не найден: { $path }
main-can-t-open = Не удаётся открыть: { $message }
main-trace-downstream = Проследить вниз по потоку
main-trace-upstream = Проследить вверх по потоку
main-add-do-list = Добавить в список дел
main-copy-ids = Скопировать id
main-copied = Скопировано: { $label }
main-how-use = Как использовать…
main-add-new-project = Добавить в новый проект…
main-open-code = Открыть код
main-show-in-flow = Показать в потоке
main-show-on-map = Показать на карте
main-show-in-interfaces = Показать в «Интерфейсах»
main-select-use = Выбрать { $count ->
    [one] { $count } шаг, который его использует
    [few] { $count } шага, которые его используют
    [many] { $count } шагов, которые его используют
   *[other] { $count } шага, которые его используют
}
main-code-repository =
    { $label }
    Репозиторий кода { $repo }
main-others = {" "}и другие

## Interfaces
modules-text = { $name }, { $kind }
modules-run-evidence-latest = Свидетельства работы: { $count } · последнее { $formatLabel } { $time }
modules-run-evidence = { $title } ({ $id }) · свидетельства работы ({ $count })
modules-pick-module-in-list = Сначала выберите модуль в списке, затем смотрите или прикрепляйте свидетельства.
modules-run-evidence-kept-by = Свидетельства работы { $title } ({ $id }): хранятся по времени и по коммиту; откройте любое, чтобы увидеть текст.
modules-module-run-evidence = Свидетельства работы модуля
modules-text-2 = { $count ->
    [one] { $count } вывод
    [few] { $count } вывода
    [many] { $count } выводов
   *[other] { $count } вывода
}
modules-interrupts = Прерывания { $join }
modules-dma = DMA { $join }
modules-via = Через { $join }
modules-text-3 = { $count ->
    [one] { $count } шаг
    [few] { $count } шага
    [many] { $count } шагов
   *[other] { $count } шага
}: { $join }{ $users }
modules-id-required = ID (обязательно)
modules-for-example-uart-debug = Например, uart-debug, payment-api
modules-module-id-required = ID модуля, обязательно
modules-name-required = Название (обязательно)
modules-for-example-debug-serial = Например, отладочный последовательный порт, платёжный API
modules-module-name-required = Название модуля, обязательно
modules-kind-optional = Тип (необязательно)
modules-for-example-serial-port = Например, последовательный порт, API-сервис, база данных
modules-module-kind-optional = Тип модуля, необязательно
modules-group-optional = Группа (необязательно)
modules-for-example-leave-empty = Например, { $join }; пусто — «Другое»
modules-leave-empty-for-other = Пусто — «Другое»
modules-module-group-optional = Группа модуля, необязательно
modules-what-does-optional = Что делает (необязательно)
modules-what-module-offers-who = Что даёт этот модуль и кто им пользуется
modules-module-description-optional = Описание модуля, необязательно
modules-code-locations-optional-one = Места в коде, необязательно: по одному пути на строку, относительно корня исходников карты, или файл:символ
modules-paths-relative-map-s = Пути относительно корня исходников карты (для этой карты — корня репозитория) в виде файл или файл:символ.
modules-paths-relative-map-s-2 = Пути относительно корня исходников карты { $root }/ в виде файл или файл:символ; drivers/uart.c означает { $root }/drivers/uart.c.
modules-related-steps-optional = Связанные шаги (необязательно)
modules-related-steps-pick-any = Связанные шаги; можно несколько
modules-related-steps-optional-picked = Связанные шаги (необязательно, выбрано: { $count })
modules-map-has-no-steps = На карте ещё нет шагов.
modules-add-module = Добавить модуль
modules-add = Добавить
modules-adding = Добавляем…
modules-map-s-open-has = Открытая карта изменилась, поэтому эта форма больше ничего не запишет. Закройте её и добавьте заново в новой карте.
modules-enter-module-id = Введите ID модуля.
modules-module-id-can-t = В ID модуля не может быть пробелов.
modules-map-already-has-module = На карте уже есть модуль или шаг с ID { $id }; выберите другой.
modules-enter-module-name = Введите название модуля.
modules-code-locations-must-be = Места в коде должны быть путями относительно корня исходников карты, не абсолютными и без ..: { $trim }
modules-not-added = Не добавлено: { $message }

## Drill
drill-lines-are-calls-worked = Линии — это вызовы, выведенные из кода; их никто не проверял.
drill-where-you-are = Где вы находитесь
drill-reading-code-again = {" "}· перечитываем код
drill-couldn-t-read-level = Не удалось прочитать этот уровень
drill-try-again = Попробовать снова
drill-reading-code = Чтение кода…
drill-first-time-takes-few = В первый раз это занимает несколько секунд; потом переход между уровнями мгновенный.
drill-text = { $join } · { $at }
drill-agent-changing = Агент её меняет
drill-function = Функция { $shortName }, { $where }
drill-text-2 = , { $changed }
drill-enter-see-what-calls = . Войдите, чтобы увидеть, что она вызывает
drill-lines =
    { $str }
    { $str2 } строки { $int }–{ $int2 }
drill-uses-interfaces =
    {""}
    Использует интерфейсы: { $modules }
drill-text-3 = { $str }  { $where }
drill-enter = Войти в { $str }
drill-lines-are-calls-worked-2 = Линии — это вызовы, выведенные из кода; их никто не проверял
drill-glow-agent-changing = Свечение: агент её меняет
drill-green-frame-uncommitted-changes = Зелёная рамка: незафиксированные изменения
drill-no-functions-found = Функции не найдены
drill-worked-out-from-code = { $n ->
    [one] { $n } функция
    [few] { $n } функции
    [many] { $n } функций
   *[other] { $n } функции
} · выведено из кода
drill-from = Из { $id }
drill-previous-step-enter = Предыдущий шаг { $id } { $title }; войти
drill-text-4 = В { $id }
drill-next-step-enter = Следующий шаг { $id } { $title }; войти
drill-whole-file = Весь файл · { $int ->
    [one] { $int } функция
    [few] { $int } функции
    [many] { $int } функций
   *[other] { $int } функции
}
drill-file-enter = Файл { $fileName }, { $int ->
    [one] { $int } функция
    [few] { $int } функции
    [many] { $int } функций
   *[other] { $int } функции
}; войти
drill-function-can-t-be = Эта функция не найдена в коде
drill-function-can-t-be-2 = { $title }: эта функция не найдена в коде; это место на карте нужно обновить
drill-with-name = { $title }: с таким именем { $count }
drill-functions-are-named-pick = Функций с именем { $title }: { $count }; выберите одну, чтобы войти
drill-text-5 = { $count ->
    [one] { $count } функция
    [few] { $count } функции
    [many] { $count } функций
   *[other] { $count } функции
}
drill-text-6 = { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
}
drill-step-has-no-code = У этого шага нет места в коде
drill-worked-out-from-code-2 = {" "}· выведено из кода
drill-more-not-drawn = ; ещё { $more } не нарисовано
drill-stage-has-not-drawn = В этом разделе ещё { $more ->
    [one] { $more } функция не нарисована
    [few] { $more } функции не нарисованы
    [many] { $more } функций не нарисовано
   *[other] { $more } функции не нарисованы
}; войдите в один из его шагов, чтобы увидеть все его функции.
drill-file-has-not-drawn = В этом файле ещё { $more ->
    [one] { $more } функция не нарисована
    [few] { $more } функции не нарисованы
    [many] { $more } функций не нарисовано
   *[other] { $more } функции не нарисованы
}; до них можно дойти через вызывающие их функции.
drill-step-has-no-code-2 = У этого шага нет места в коде с точностью до функции.
drill-no-step-uses-yet = Пока ни один шаг его не использует
drill-used-by-worked-out = Используется в { $list ->
    [one] { $list } шаге
    [few] { $list } шагах
    [many] { $list } шагах
   *[other] { $list } шага
} · { $total ->
    [one] { $total } функция
    [few] { $total } функции
    [many] { $total } функций
   *[other] { $total } функции
} · выведено из кода
drill-calls = Её вызывают
drill-common = Общие: { $names }{ $common }
drill-called-from-many-places = { $count ->
    [one] { $count } общая функция, которую она вызывает
    [few] { $count } общие функции, которые она вызывает
    [many] { $count } общих функций, которые она вызывает
   *[other] { $count } общей функции, которые она вызывает
}: вызываются из многих мест, поэтому свёрнуты. Откройте, чтобы выбрать одну и войти
drill-calls-2 = Она вызывает
drill-library-functions-or-code = Ещё { $outside ->
    [one] { $outside } вызов ведёт
    [few] { $outside } вызова ведут
    [many] { $outside } вызовов ведут
   *[other] { $outside } вызова ведут
} в библиотечные функции или код вне проекта; не нарисованы.
drill-who-calls = Кто её вызывает
drill-nobody-found-calling = Вызывающих не найдено
drill-what-calls = Что она вызывает
drill-calls-no-function-in = Она не вызывает функций этого проекта
drill-uses = Использует { $name }
drill-enter-interface-see-functions = Войти в интерфейс { $name }, чтобы увидеть использующие его функции
drill-function-has-no-recorded = У этой функции нет записанных вызовов; видно только её код.
drill-code-only-no-calls = Только код, без вызовов
drill-called-from-calls-worked = Вызывается из { $callerCount ->
    [one] { $callerCount } места
    [few] { $callerCount } мест
    [many] { $callerCount } мест
   *[other] { $callerCount } места
} · вызывает { $calleeCount } · выведено из кода
drill-tests = Тесты · { $count }
drill-folded-open-pick-one = { $count ->
    [one] { $count } тест
    [few] { $count } теста
    [many] { $count } тестов
   *[other] { $count } теста
} ({ $verb }), свёрнуты. Откройте, чтобы выбрать один и войти
drill-or = {" "}или{" "}
drill-maybe = Возможно, { $names }
drill-function-may-be-code = Функция ({ $verb }) может быть { $names }; в коде несколько функций с таким именем, выберите одну, чтобы войти
drill-more-not-drawn-2 = Ещё { $more } не нарисовано.
drill-brief-more = ещё { $more ->
    [one] { $more } функция
    [few] { $more } функции
   *[other] { $more } функций
    }
drill-evidence = Основания для связей · { $count }
drill-unverified = Исключено неподтверждённых совпадений · { $count }
drill-rust-module = Путь к модулю указывает на это определение. Вызов добавлен.
drill-rust-macro = Здесь используется одноимённый макрос. Вызов функции не подтверждён.
drill-rust-method = Здесь вызывается метод объекта. Отдельная одноимённая функция может быть не связана с ним.
drill-cross-language = Используются разные языки. Связь между ними не подтверждена.
drill-call-site = Показать место вызова
drill-definition = Показать определение
drill-brief-outside-calls = { $outside ->
    [one] { $outside } вызов
    [few] { $outside } вызова
   *[other] { $outside } вызовов
    } функций библиотеки или внешнего кода
drill-more = {" "}и ещё { $count }

## Dispatch review
review-back-do = Назад к списку дел
review-dispatch-review-sheet = Лист проверки распределения
review-branch = { $count ->
    [one] { $count } дело
    [few] { $count } дела
    [many] { $count } дел
   *[other] { $count } дела
} · { $count2 ->
    [one] { $count2 } роль
    [few] { $count2 } роли
    [many] { $count2 } ролей
   *[other] { $count2 } роли
} · ветка { $branch }
review-checking-permissions-on-computer = Проверяем права на этом компьютере…
review-check-again = Проверить снова
review-confirm-create-tasks = Подтвердить и создать задачи
review-limits-for-each-round = Пределы на каждый раунд
review-what-happens-at-limit = Что будет при достижении предела?
review-when-one-reached-round = Когда предел достигнут, раунд останавливается и возвращается к вам: дать ещё раунд, принять как есть или остановить. Пусто — без предела. Каждый агент считает действия и минуты.
review-deal-with-first = Сначала нужно решить: { $count ->
    [one] { $count } проблему
    [few] { $count } проблемы
    [many] { $count } проблем
   *[other] { $count } проблемы
}
review-checking-permissions-on-computer-2 = Проверяем права на этом компьютере
review-step-sends-no-model = На этом шаге запросы к модели не отправляются.
review-permission-check-passed-on = Проверка прав на этом компьютере пройдена
review-freezing-only-creates-separate = Фиксация только создаёт отдельные worktree и не запускает ни одной модели. Реализацию и приёмку вы запускаете сами в «Задачах».
review-scope-complete = Охват полный
review-checking-permissions-on-computer-3 = Дальше проверим права на этом компьютере; на этом шаге запросы к модели не отправляются.
review-items-picked = Выбранные пункты
review-agent-can-t-implement = Этот агент не может реализовывать
review-how-review-works = Как устроена приёмка
review-implementing-agent = Агент реализации
review-how-s-reviewed = Как принимается
review-review-model = Модель приёмки
review-review-effort = Глубина приёмки
review-who-reviews = Кто принимает
review-you = Вы
review-reviewing-role = { $name }: принимающая роль
review-choose-or-type-model = Выберите или введите модель
review-order = Порядок
review-what-s-sent = Что отправляется
review-role-may-change-only = Эта роль может менять только отмеченные файлы; выход за них останавливают красные линии.
review-no-files-pick-go = Выбирать нечего. Вернитесь к списку дел и добавьте файлы, которые этот пункт может менять.
review-no-required-tests-add = Обязательных тестов нет. При необходимости добавьте их здесь; команды настраиваются в «Задачах».
review-test-name-for-example = Название теста, например billing-check
review-add-required-test = { $name }: добавить обязательный тест
review-only-one-role-so = Роль одна, порядок задавать не нужно.
review-once-ticked-role-starts = Если отмечено, эта роль начнёт только после того, как та роль сдаст работу.
review-implementation = Реализация · { $provider } · { $model }
review-at-start-gets-work = В начале получает: что сделать, какие файлы можно менять, свою роль, шаги и отчёт о сдаче предыдущей фазы. Меняет только в собственном worktree этой задачи.
review-see-implementation-prompt-will = Посмотреть промпт реализации, который будет зафиксирован
review-copy-prompt = Скопировать промпт
review-prompt-copied = Промпт скопирован
review-review-by-hand = Приёмка · вручную
review-you-look-at-delivery = Вы смотрите отчёт о сдаче, изменения и результаты обязательных тестов на этом компьютере. В модель ничего не отправляется.
review-review = Приёмка · { $provider } · { $reviewModel }
review-at-review-gets-phase = При приёмке получает: цель фазы, шаги, код, отчёт о сдаче и результаты обязательных тестов.
review-looks-at-code-directly = Смотрит код напрямую: Codex читает текущий код; до запуска фоновая служба подтвердила, что он ничего не может изменить.
review-sees-only-what-s = Видит только отправленное: ещё бизнес-цель, файлы, которые можно менять, и фактические изменения (включая выбранные изменения карты); открыть папку кода он не может.

## Map entry
entry-repository-already-has-map = У этого репозитория уже есть карта; она открыта.
entry-read-code-draft-map = Прочитать код и набросать карту
entry-open-map = Открыть карту
entry-make-map-for-repository = Сделать карту репозитория
entry-repository-reads-code-only = Репозиторий: { $repo }. Только читает код и не обращается к моделям; карта хранится в папке данных Coevon, в репозиторий ничего не пишется.
entry-another-dialog-still-open = Открыт другой диалог; закройте его, затем делайте карту.
entry-text = { $names }…
entry-something-unexpected-happened-didn = Произошло непредвиденное, и работа не завершилась. Причина записана в журнал.
entry-background-service-isn-t = Фоновая служба не подключена, поэтому сейчас карту не сделать. Попробуйте снова после переподключения.
entry-stopped-no-map-was = Остановлено; карта не сделана.
entry-stopping = Останавливается…
entry-stopped-word = Остановлено
entry-read-again = Прочитать снова
entry-stage-now = { $stage } · { $time }
entry-stage-listing = Составляется список файлов
entry-stage-reading = Читается код
entry-stage-unreadable = Ищется файл, который не читается
entry-stage-relating = Собираются функции и вызовы
entry-stage-drafting = Набрасывается карта
entry-stage-checking = Проверяется карта
entry-stage-unreadable-why = Чтение кода сломалось на одном файле; ищется, на каком. Потом он пропускается, а в следующий раз сразу.
entry-background-service-disconnected-map = Фоновая служба отключилась, и карта не сделана. Попробуйте снова после переподключения.
entry-map-wasn-t-made = Карта не сделана.
entry-map-wasn-t-made-2 = Карта не сделана; причина в сообщениях.
entry-map-was-made-but = Карта сделана, но открыть её не удалось. Откройте её через «Открыть карту».
entry-keep-in-background = Продолжить в фоне
entry-can-keep-working = Можно свернуть это окно и продолжить работу. Когда карта будет готова, вверху окна появится кнопка для её открытия. Текущий проект останется на экране.
entry-drafting-pill = Создаётся черновик карты
entry-show-progress = Развернуть
entry-draft-ready-pill = Карта готова
entry-draft-empty-what = { $name } · В коде не найдено функций для карты. Шагов пока нет.
entry-draft-failed-pill = Не удалось создать карту
entry-draft-ready-announce = Карта проекта { $name } готова. Её можно открыть вверху окна.
entry-drafting-what = { $name } · { $stage }
entry-draft-ready-what = { $name } · { $stages ->
    [one] { $stages } раздел
    [few] { $stages } раздела
    [many] { $stages } разделов
   *[other] { $stages } раздела
}, { $steps ->
    [one] { $steps } шаг
    [few] { $steps } шага
    [many] { $steps } шагов
   *[other] { $steps } шага
}
entry-from-map-you-can = ; охват собственных исходных файлов проекта — { $covered } из { $files }
entry-draft-made-was-worked = Черновик готов: { $stages ->
    [one] { $stages } раздел
    [few] { $stages } раздела
    [many] { $stages } разделов
   *[other] { $stages } раздела
}, { $steps ->
    [one] { $steps } шаг
    [few] { $steps } шага
    [many] { $steps } шагов
   *[other] { $steps } шага
}{ $share }. Он выведен из кода, и его ещё никто не проверял.
entry-no-function-in-code = Ни одну функцию кода не удалось нарисовать на карте.
entry-map-with-no-steps = { $why } Создана карта без шагов; её может нарисовать агент.
entry-not-made-reason-in = Не сделано. Причина — в сообщениях внизу окна.
entry-didn-t-succeed = Не удалось
entry-text-2 = { $name }  { $word }
entry-draw-architecture-map-was = «Нарисовать карту архитектуры» добавлено в список дел.
entry-have-agent-draw-map = Попросить агента нарисовать карту
entry-map-has-no-steps = На этой карте ещё нет шагов
entry-draft-from-code-or-agent = Можно составить черновик по коду без модели, обычно меньше чем за минуту (для большого проекта — несколько минут), или попросить агента нарисовать карту.
entry-draft-from-code = Составить черновик по коду
entry-agent-reads-code-architecture = Агент читает код по методу карты архитектуры и рисует разделы, шаги и интерфейсы. По готовности это возвращается как обновление карты на вашу проверку и вступает в силу после неё.
entry-map-drawing-work-in = Работа по рисованию карты в списке дел
entry-once-you-review-dispatch = Когда вы проверите и распределите её, агент начнёт рисовать. По готовности это вернётся как обновление карты на вашу проверку, а разделы и шаги появятся здесь.
entry-map-being-drawn = Карта рисуется
entry-once-agent-finishes-you = Когда агент закончит и вы проверите, разделы и шаги появятся здесь.
entry-see-progress = Посмотреть ход
entry-background-service-isn-t-2 = Фоновая служба не подключена, поэтому сейчас ничего не распределить. Попробуйте снова после переподключения.
entry-nothing-fix-yet-have = Исправлять пока нечего. Сначала попросите агента нарисовать карту.
entry-map-drawing-work-already = Рисование карты уже идёт; посмотреть ход
entry-map-fixing-work-already = Исправление карты уже идёт; посмотреть ход
entry-have-agent-fix-map = Попросить агента поправить карту
entry-update-map-was-added = «Обновить карту» добавлено в список дел; меняются только эти шаги, не совпадающие с кодом.
entry-more =
    {""}
    …и ещё { $shown }
entry-see-which-ones = Посмотреть какие
entry-match-code = { $count ->
    [one] { $count } место на карте не совпадает
    [few] { $count } места на карте не совпадают
    [many] { $count } мест на карте не совпадают
   *[other] { $count } места на карте не совпадают
} с кодом
entry-usually-function-was-renamed = Обычно функцию переименовали, перенесли в другой файл или удалили. Попросите агента изменить только эти шаги; по готовности это вернётся как обновление карты на вашу проверку.

## Sample project
sample-sample-project-click-try = Это пример проекта; щёлкайте и пробуйте что угодно. В следующий раз он откроется как был.
sample-sample-project-couldn-t = Пример проекта не удалось открыть: { $message }

## Activity
activity-can-t-read-task = Не удаётся прочитать карту задачи: { $message }
activity-window-has-closed-open = Это окно закрыто; откройте его снова.
activity-changed-functions-not-on = Изменённые функции вне карты
activity-no-changed-functions-are = Сейчас изменённых функций вне карты нет.
activity-put-each-function-into = Поместите каждую функцию в шаг или укажите, что она ни к какому шагу не относится. Результат записывается в карту задачи и сливается вместе со сдачей.
activity-no-open-questions-map = Нет открытых вопросов, предложений по карте или функций для размещения.
activity-task-s-own-map = Собственная карта этой задачи
activity-current-project-s-map = Карта текущего проекта
activity-checking-current-content = Проверяем текущее содержимое…
activity-read-only = Только чтение
activity-waiting-for-your-answer = Ждёт вашего ответа
activity-asked = { $agent } спросил · { $join }
activity-write-your-own-answer = Напишите свой ответ
activity-waiting-for-approval = Ждёт одобрения
activity-reading-map-proposal = Читаем карту предложения…
activity-for-now-can-only = Пока его можно только смотреть, но не одобрять.
activity-approved = Одобрено
activity-rejected = Отклонено
activity-state = Состояние { $kind }
activity-s-in-do-list = Это в списке дел.
activity-add-do-list-again = Снова добавить в список дел
activity-choose-where-belongs = Выберите, куда относится…
activity-belongs-no-step = Не относится ни к одному шагу
activity-where-belongs = Куда относится { $code }
activity-confirm = Подтвердить
activity-confirm-where-belongs = Подтвердить, куда относится { $code }
activity-confirm-belongs-no-step = Подтвердить, что она не относится ни к одному шагу?
activity-once-confirmed-map-stops = После подтверждения карта больше не будет просить разместить эту функцию.
activity-worth-look = Стоит посмотреть

## Roles and agents
team-new-dispatches-use-these = Новые распределения сначала используют эти настройки. Их ещё можно изменить при проверке распределения; уже зафиксированные задачи не затрагиваются.
team-restore-default = Вернуть по умолчанию
team-go-back-map-s = Вернуться к настройкам карты
team-restore-default-2 = { $name }: вернуть по умолчанию
team-couldn-t-read-activity = Не удалось прочитать активность: { $message }
team-refresh = Обновить
team-workspace-has-no-agent = В этой рабочей области ещё нет активности агентов.
team-task = Задача «{ $of }»
team-steps = Шаги{"  "}
team-actual-model-can-t = Фактическая модель  проверить нельзя
team-model-agent-reports = Модель со слов агента  { $reportedModel }
team-model-configured = Настроенная модель  { $configuredModel }
team-unverified = Не проверено

## Activity
activity-unknown-source = Неизвестный источник

## Map updates
mapupdate-copied-order-for-agent = Заявка для агента скопирована. Когда агент сдаст изменения, они по одному появятся над картой, а вы решите, какие оставить.
mapupdate-map-update-agent-handed = Обновление карты от агента не прошло проверку
mapupdate-drop = Отбросить
mapupdate-delete-map-update-map = Удалить это обновление карты; карта останется как есть
mapupdate-agent-handed-in-map = Агент сдал обновление карты: { $count ->
    [one] { $count } изменение
    [few] { $count } изменения
    [many] { $count } изменений
   *[other] { $count } изменения
}
mapupdate-look-before-deciding-which = Посмотрите, прежде чем решать, что оставить; то, что вы не примете, карту не затронет. После принятия карта всё равно должна пройти проверку.
mapupdate-be-accepted = Нельзя принять: { $count } — { $refused }
mapupdate-go-through-them = Просмотреть по одному
mapupdate-accept-all = Принять всё
mapupdate-accept-every-change = Принять все изменения
mapupdate-drop-all = Отбросить всё
mapupdate-keep-none-them-map = Не оставлять ничего; карта останется как есть
mapupdate-map-update = Обновление карты
mapupdate-all-map-updates-are = Все обновления карты обработаны.
mapupdate-agent-withdrew-map-update = Агент отозвал это обновление карты.
mapupdate-none = (нет)
mapupdate-before = Было
mapupdate-after = Стало
mapupdate-accept = Принять
mapupdate-accept-2 = Принять: { $title }
mapupdate-drop-2 = Отбросить
mapupdate-drop-3 = Отбросить: { $title }

## Drilling in
drillin-lines = строки { $int }–{ $int2 }
drillin-line = строка { $int }
drillin-reply-being-written-ask = Сейчас пишется ответ. Спросите об этой функции, когда он закончится или вы его остановите.
drillin-about-function = О функции { $str } ({ $str2 } { $lines }):{" "}
drillin-copied-change-order-for = Заявка на изменение { $str } скопирована; вставьте её своему агенту.
drillin-function-isn-t-in = Эта функция не входит ни в один шаг карты, поэтому в список дел её не добавить; скопируйте заявку на изменение и передайте агенту напрямую.
drillin-function = Функция { $str } ({ $str2 } { $lines }): { $note }
drillin-added-do-list = Добавлено в список дел.
drillin-path-too-long-click = Этот путь слишком длинный. Щёлкните строку пути, чтобы вернуться на более ранний уровень, и спуститесь снова.
drillin-file-can-t-be = Этот файл больше не найден; возможно, его перенесли.

## Drafts
draft-aside-tests = Тесты
draft-aside-examples = Примеры
draft-aside-others = Сторонний код
draft-aside-docs = Документация
draft-aside-generated = Сгенерированный код
draft-aside-build = Скрипты сборки
draft-left-root = (корневой каталог репозитория)
draft-unreadable-root = корневой каталог репозитория
draft-whole-map-marked-as = Вся карта отмечена как просмотренная и больше не помечена как черновик.
draft-stages-marked-as-reviewed = Разделы { $join } отмечены как просмотренные.
draft-map-s-steps-reach = Из шагов карты можно перейти к собственным исходным файлам проекта. Доступно { $covered } из { $files } ({ $files2 } %), без учёта тестов, примеров и сторонних библиотек.{" "}
draft-not-reviewed-yet = { $count ->
    [one] { $count } раздел ещё не просмотрен.
    [few] { $count } раздела ещё не просмотрены.
    [many] { $count } разделов ещё не просмотрены.
   *[other] { $count } раздела ещё не просмотрены.
}{" "}
draft-draft-worked-out-from = Черновик: выведен из кода, ещё не проверен
draft-open-step-see-its = { $left }{ $reach }Откройте шаг, чтобы увидеть его функции и исходный код.
draft-where-doesn-t-reach = Куда не доходит
draft-see-which-code-map = Посмотреть, до какого кода карта не доходит и что оставлено вне карты как тесты и примеры
draft-have-agent-improve = Попросить агента улучшить
draft-copy-order-for-your = Скопировать заявку для агента: дать названия, написать описания, поправить разделы; каждое изменение вернётся к вам на проверку
draft-all-reviewed = Всё просмотрено
draft-mark-whole-map-as = Отметить всю карту как просмотренную; она больше не помечена как черновик
draft-about-draft = О черновике
draft-map-s-steps-reach-2 = Шаги карты достигают всех исходных файлов.
draft-files-calls-don-t = Файлы, до которых не доходят вызовы
draft-text = { $dir } · { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
}
draft-not-listed = Не показано ещё папок: { $count }.
draft-not-drawn-into-map = Не нарисовано на карте
draft-text-2 = { $why }: { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
}
draft-draw-them-in-add = Чтобы нарисовать их, добавьте шаги на карту или попросите агента улучшить карту.
draft-place = { $name } ({ $top })
draft-inventory = Подсчёт ведётся по списку исходных файлов. Из { $indexed } файлов с функциями в шагах указано { $anchored }, ещё { $via } доступны через прямые вызовы.
draft-without-functions = Файлы без проиндексированных функций ({ $count })
draft-unreached-functions = Файлы с функциями вне цепочек вызовов ({ $count })
draft-reach-counts = Процент показывает, какая доля собственных исходных файлов проекта с определениями функций достижима из шагов карты. Тесты, примеры, сторонние библиотеки, документация, сгенерированный код, скрипты сборки и нечитаемые файлы исключены.
draft-unreadable-in = { $top } · { $count ->
    [one] { $count } файл
    [few] { $count } файла
    [many] { $count } файлов
   *[other] { $count } файла
}
draft-unreadable = { $count ->
    [one] При чтении кода пропущен { $count } нечитаемый файл
    [few] При чтении кода пропущено { $count } нечитаемых файла
    [many] При чтении кода пропущено { $count } нечитаемых файлов
   *[other] При чтении кода пропущено { $count } нечитаемого файла
}. Такие файлы исключены из расчёта ({ $where }).{" "}
draft-unreadable-title = Файлы, которые не удалось прочитать
draft-unreadable-why = Средство чтения кода останавливается на этих файлах, поэтому карта пока их не включает. Сами файлы не изменены.

## Background service
hostui-draft-still-running = Ещё создаётся черновик карты проекта { $name }
hostui-closing-stops-draft = При закрытии создание черновика остановится. Незавершённая карта не сохранится.
hostui-copied = Скопировано
hostui-checked = Проверено { $fromUnixTimeMilliseconds }
hostui-not-checked-yet = Ещё не проверено
hostui-click-check-again = Щёлкните, чтобы проверить снова
hostui-check-again = { $text }, проверить снова
hostui-can-t-watch-agent = Не удаётся следить за активностью агентов; при возвращении в окно она всё равно обновляется: { $message }
hostui-added-do-list-in = Добавлено в список дел (всего { $host ->
    [one] { $host } пункт
    [few] { $host } пункта
    [many] { $host } пунктов
   *[other] { $host } пункта
}).
hostui-reply-being-written-ask = Сейчас пишется ответ. Спросите о выбранном или подайте требование, когда он закончится или вы его остановите.
hostui-nothing-waiting-for-you = Ничего не ждёт вас
hostui-when-something-needs-your = Когда что-то потребует вашего решения, оно появится здесь.
hostui-still-running = { $count ->
    [one] Ещё выполняется { $count } задача
    [few] Ещё выполняются { $count } задачи
    [many] Ещё выполняется { $count } задач
   *[other] Ещё выполняется { $count } задачи
}
hostui-reply-still-being-written = Ответ ещё пишется
hostui-close-anyway = { $what }; всё равно закрыть?
hostui-closing-stops-agents-first = При закрытии сначала останавливаются агенты. Файлы задач и сделанные изменения сохраняются; позже можно начать новый раунд и продолжить.
hostui-stop-close = Остановить и закрыть

## Flow
flow-requirement = { $id } { $title }, требование: { $reqText }
flow-text = { $count ->
    [one] { $count } вопрос
    [few] { $count } вопроса
    [many] { $count } вопросов
   *[other] { $count } вопроса
}
flow-tests-expired-code-changed = Тесты устарели: код изменился, поэтому старые результаты не считаются пройденными
flow-tests-failed-some-bound = Тесты упали: часть привязанных тестов упала или завершилась ошибкой
flow-tests-passed-all-bound = Тесты пройдены: все привязанные тесты проходят на текущем коде
flow-parallel = Параллельно
flow-hands-out = Отдаёт { $handoff }
flow-off-main-path = {" "}(вне основного пути)

## Selection
selection-ask-about-selection-read = Спросить о выбранном; только чтение, задача не создаётся
selection-raise-requirement = Подать требование
selection-raise-requirement-about-selection = Подать требование по выбранному; агент вернётся с планом, который можно распределить
selection-add-do-list-ctrl = Добавить в список дел (Ctrl+Enter)
selection-copy-change-order-ctrl = Скопировать заявку на изменение (Ctrl+C)
selection-clear-selection = Снять выбор
selection-actions-on-selection = Действия с выбранным
selection-trace = Проследить: { $text }

## Activity strip
strip-task-activity = Активность задач
strip-background-service-disconnected = Фоновая служба отключилась
strip-reconnect = Переподключиться
strip-reconnect-then-check-tasks = Переподключиться, затем проверить состояние задач
strip-stop-keep = Остановить и сохранить
strip-stop-round-changes-so = Остановить этот раунд; сделанные изменения сохраняются
strip-running = { $count ->
    [one] { $count } задача выполняется
    [few] { $count } задачи выполняются
    [many] { $count } задач выполняется
   *[other] { $count } задачи выполняются
}
strip-waiting-for-you = { $count ->
    [one] { $count } задача ждёт вас
    [few] { $count } задачи ждут вас
    [many] { $count } задач ждут вас
   *[other] { $count } задачи ждут вас
}
strip-switch-task = { $text }, сменить задачу

## Engine
engine-installation-incomplete-archmap-exe = Установка неполная: нет coevon.exe. Переустановите.
engine-reading-map-failed-engine = Не удалось прочитать карту: движок ничего не вернул.
engine-map-data-can-t = Данные карты не читаются: { $message }
engine-map-switched = Карта сменилась; откройте её снова.
engine-unknown-map-edit = Неизвестная правка карты
engine-open-map-workspace-question = Сначала откройте карту рабочей области, где задан вопрос.
engine-open-map-workspace-proposal = Сначала откройте карту рабочей области, где находится предложение.
engine-map-file-not-found = Файл карты не найден: { $mapPath }
engine-map-engine-can-t = Движок карты не запускается.
engine-map-operation-failed-exit = Операция с картой не удалась (код выхода { $exitCode })

## Background service link
host-installation-incomplete-archmap-host = Установка неполная: нет coevon-host.exe. Переустановите.
host-background-service-can-t = Фоновая служба не запускается. Закройте окно и откройте снова; если не поможет, переустановите.
host-background-service-isn-t = Фоновая служба не отвечает. Закройте окно и откройте снова.
host-window-background-service-are = Версии окна и фоновой службы различаются. Переустановите.
host-background-service-quit-as = Фоновая служба завершилась сразу после запуска. Закройте окно и откройте снова; если не поможет, переустановите.
host-background-service-disconnected-s = Фоновая служба отключилась; неизвестно, выполнился ли этот шаг. Переподключитесь и проверьте состояние задачи.
host-background-service-quit = Фоновая служба завершилась: { $detail }
host-background-service-quit-2 = Фоновая служба завершилась.
host-background-service-isn-t-2 = Фоновая служба не подключена; переподключитесь.
host-background-service-disconnected-so = Фоновая служба отключилась, поэтому этот шаг не отправлен. Переподключитесь и попробуйте снова.

## Changes view
diff-previous-page-changes = Предыдущая страница изменений
diff-next-page-changes = Следующая страница изменений
diff-only-first-48-kib = Показаны только первые 48 КиБ изменений. Всё целиком — в VS Code.
diff-from-line = Со строки { $value }
diff-new-file = {" "}(новый файл)
diff-deleted = {" "}(удалён)
diff-was = {" "}(было { $line })
diff-binary-file-content-not = Двоичный файл, содержимое не показывается

## Rich text
markdown-long-so-only-first = Это длинно, поэтому показаны только первые { $maxLines } строк. Скопируйте оригинал, чтобы увидеть всё.
markdown-image-not-loaded = [Изображение: { $alt }, не загружено]
markdown-text = { $text } ({ $target })
markdown-open-link-in-browser = Открыть эту ссылку в браузере?
markdown-copy-code = Скопировать код
markdown-code-copied = Код скопирован

## Waiting for you
decisions-task = Задача
decisions-agent-question = Вопрос агента
decisions-map-proposal = Предложение по карте
decisions-plan = План
decisions-limit-reached = Достигнут предел
decisions-deal-with = К рассмотрению
decisions-involves = Затрагивает{" "}
decisions-more = {" "}и ещё { $count }

## Tags
tags-pinned = Закреплено
tags-open = Открыто
tags-closed = Свёрнуто
tags-alt = { $open } (Alt+{ $index })
tags-close = Свернуть
tags-open-2 = Развернуть
tags-unpin = Открепить { $name }
tags-pin-so-stays-open = Закрепить { $name }, чтобы оставалось открытым, когда открываются другие вкладки

## Notifications
notify-waiting-for-you-new = Ждёт вас: новых { $count }, всего { $count2 }
notify-waiting-for-you = Ждёт вас: { $count ->
    [one] { $count } пункт
    [few] { $count } пункта
    [many] { $count } пунктов
   *[other] { $count } пункта
}
notify-waiting-for-you-nothing = Ждёт вас: ничего
notify-something-new-waiting-for = Новое ждёт вашего решения (всего { $count })
notify-new-things-are-waiting = Новых решений ждёт: { $count } (всего { $count2 })
notify-open-archmap-see = Откройте Coevon, чтобы посмотреть

## Tips
tips-click-step-try = Щёлкните шаг, чтобы попробовать
tips-right-pane-says-what = Правая панель покажет, что он делает, где его код и куда дойдёт изменение.
tips-once-selected = После выбора шага или интерфейса
tips-you-can-ask-what = Можно спросить, что он делает, или подать по нему требование.

## App
app-something-went-wrong-in = В окне произошла ошибка; задачи не затронуты. Причина записана в журнал, можно продолжать работу; если повторяется, перезапустите Coevon

## Pane splitter
splitter-resize-right-pane = Изменить ширину правой панели

## Rich text
markdown-no-description = без описания

## Words named in XAML
pane-chat = Чат и планы
pane-close = Закрыть правую панель
pane-close-tip = Закрыть правую панель (Ctrl+I)
zoom-out = Уменьшить
zoom-out-tip = Уменьшить (-)
zoom-fit-tip = По размеру окна (0)
zoom-in = Увеличить
zoom-in-tip = Увеличить (+)
flow-answer-tip = Открыть, чтобы ответить
flow-changed-tip = В этом шаге есть незафиксированные изменения в рабочей области
modules-tab = Модули
modules-kind-environment-variable = Переменные окружения
modules-kind-external-http = Внешний HTTP
modules-kind-external-address = Внешние адреса
modules-kind-external-service = Внешние сервисы
modules-kind-http-client = HTTP-клиенты
modules-kind-public-interface = Внешние интерфейсы
modules-kind-http-service = HTTP-сервисы
modules-kind-database = Базы данных
modules-kind-database-table = Таблицы БД
modules-kind-data = Данные
modules-kind-peripheral = Периферия
modules-kind-host-extension = Точки расширения хоста
modules-kind-mcp = Серверы MCP
modules-kind-cli = Точки входа CLI
modules-kind-script = Скрипты
modules-kind-workflow = Процесс разработки
modules-kind-plugin-entry = Точки входа плагинов
modules-kind-device-tree = Узлы дерева устройств
modules-kind-service = Сервисы
modules-kind-process = Процессы
modules-kind-background = Фоновые контексты
modules-kind-extension-context = Контексты расширений
modules-kind-content-script = Скрипты содержимого
modules-kind-extension-page = Страницы расширений
modules-kind-browser-api = API браузера
modules-kind-host-api = API хоста
modules-kind-site-access = Доступ к сайтам
modules-kind-command = Команды
modules-kind-extension-host = Хосты расширений
modules-kind-view = Представления
modules-kind-custom-editor = Пользовательские редакторы
modules-kind-settings = Настройки
modules-kind-config = Конфигурация
modules-kind-language = Языки
modules-kind-shortcut = Сочетания клавиш
modules-kind-plugin-class = Основные классы плагинов
modules-kind-main-thread = Главный поток
modules-kind-ui = Интерфейс
modules-kind-agent-extension = Расширения агентов
modules-kind-slash-command = Команды со слешем
modules-kind-subagent = Субагенты
modules-kind-hook = Хуки
modules-kind-clock = Тактовые генераторы
modules-kind-system = Система
modules-kind-interrupt-controller = Контроллеры прерываний
modules-kind-serial = Последовательные порты
modules-kind-flash = Внешняя флеш-память
modules-kind-storage = Хранилище
modules-kind-timer = Таймеры
modules-kind-ethernet = Ethernet
modules-kind-memory-card = Карты памяти
modules-kind-external-memory = Внешняя память
modules-kind-audio = Аудио
modules-kind-display = Дисплей
modules-kind-camera = Камеры
modules-kind-watchdog = Сторожевые таймеры
modules-kind-rtc = Часы реального времени
modules-kind-compute = Вычислительные блоки
modules-kind-middleware = Промежуточное ПО
modules-kind-debug-timebase = Отладка и база времени
modules-pins-tab = Таблица выводов
modules-attach-evidence = Прикрепить свидетельство
modules-attach-evidence-tip = Прикрепить журнал, трассировку вызовов, захват последовательного порта или CAN к выбранному модулю
modules-add-module-tip = Вручную записать модуль интерфейса в карту
modules-evidence-tip = Выберите модуль, чтобы увидеть его свидетельства ниже и в панели свойств
modules-pin = Вывод
modules-signal = Сигнал
modules-mode = Режим
modules-module = Модуль
modules-none-yet = Модулей интерфейсов пока нет
modules-none-said = Здесь перечисляются периферия, внешние сервисы и базы данных, с которыми работает программа. Сначала можно добавить один вручную.

## How a step relates to a module (the map's own words)
how-receive = принимает
how-read = читает
how-write = пишет
how-configure = настраивает
how-use = использует
how-interrupt = прерывание

## Next steps
guide-stopping-waiting-for-wrap = Останавливаем; ждём, пока завершится
guide-wait-for-finish-you = Дождитесь завершения; при необходимости можно остановить
guide-wait-for-step-finish = Дождитесь завершения этого шага
guide-activity-log-follows-every = Журнал активности следит за каждым действием. Пока задача выполняется, её нельзя менять.
guide-first-check-run-didn = Сначала проверьте запуск, который завершился ненормально
guide-program-running-has-quit = Выполнявшая его программа завершилась, поэтому в worktree может быть недоделанная работа. После проверки решите, начинать ли новый раунд.
guide-you-can-start = Можно запустить { $after }
guide-once-started-agent-can = ИИ работает в копии. Изменения вне разрешённых файлов блокируют слияние. Работу можно остановить с сохранением изменений.
guide-next-start = Дальше: запустить { $after }
guide-choose-phase-then-start = Выберите эту фазу, затем запустите реализацию.
guide-review = Принять { $after }
guide-look-at-red-lines = Сначала посмотрите красные линии, отчёт о сдаче и изменения, затем принимайте.
guide-next-review = Дальше: принять { $after }
guide-choose-phase-then-review = Выберите эту фазу, затем принимайте.
guide-write-reason-start-new = Написать причину и начать новый раунд
guide-after-stopping-round-can = После остановки раунд нельзя продолжить с того же места; изменения в worktree сохраняются.
guide-see-why-was-sent = Посмотреть, почему вернули, и начать новый раунд
guide-review-evidence-says-what = В свидетельствах приёмки написано, что не прошло. Напишите, что изменить, и начните новый раунд.
guide-review-what-will-be = Проверить, что будет слито
guide-every-phase-passed-review = Все фазы прошли приёмку. Перед слиянием повторно проверяется квитанция; коммит создаётся только после вашего подтверждения.
guide-nothing-committed-target-branch = Коммит не создаётся и целевая ветка не меняется, пока вы не подтвердите.
guide-deal-with-reason-then = Разобраться с причиной и проверить снова
guide-not-merged-into-target = В целевую ветку ещё не слито. Разобравшись с причинами ниже, можно снова проверить и подтвердить то же содержимое.
guide-see-what-was-found = Посмотреть, что обнаружено после слияния
guide-code-already-on-target = Код уже в целевой ветке. Посмотрите причину и разберитесь с ней поскорее.
guide-nothing-for-you-do = От вас ничего не требуется
guide-revert-has-been-checked = Откат проверен; его можно посмотреть в журнале активности.
guide-records-evidence-are-kept = Записи и свидетельства сохраняются; их можно посмотреть в любое время.

## Activity log
tl-service = Служба
tl-action-background-service-recorded = Действие, записанное фоновой службой
tl-actual-changes-background-service = Фактические изменения, проверенные фоновой службой через Git
tl-compiler = Компилятор
tl-what-compiler-reported = Что сообщил компилятор
tl-action-you-confirmed = Действие, которое подтвердили вы
tl-agent-says = Со слов агента
tl-what-agent-said-about = То, что агент сказал о себе; фоновая служба это не проверяла
tl-unnamed-action = Действие без названия
tl-running-command = Выполняется команда
tl-ran-command = Выполнена команда
tl-changing-files = Меняются файлы
tl-calling-tool = Вызывается инструмент
tl-called-tool = Вызван инструмент
tl-used-tool = Использован инструмент
tl-searching-web = Поиск в интернете
tl-searched-web = Выполнен поиск в интернете
tl-model-working = Модель работает
tl-tool-request-blocked = Запрос инструмента заблокирован
tl-refused = Отказано
tl-succeeded = Успешно
tl-failed-exit-code = Сбой · код выхода { $code }
tl-run-s-usage = Расход этого запуска
tl-limit-reached-round-stopped = Достигнут предел; раунд остановлен
tl-round-s-phase-limits = Пределы фаз этого раунда обновлены
tl-dispatch-confirmed-scope-prompts = Распределение подтверждено; охват и промпты зафиксированы
tl-required-test-command-saved = Команда обязательного теста сохранена
tl-implementation-started = Реализация запущена
tl-checked-changed = Проверено: изменено { $files_count ->
    [one] { $files_count } файл
    [few] { $files_count } файла
    [many] { $files_count } файлов
   *[other] { $files_count } файла
}
tl-phase-delivered = Фаза сдана
tl-review-done = Приёмка завершена
tl-review-interrupted = Приёмка прервана
tl-required-test-started = Обязательный тест запущен
tl-required-test-finished = Обязательный тест завершён
tl-didn-t-pass-exit = Не пройдено · код выхода { $code }
tl-no-result = Нет результата
tl-required-test-expired = Обязательный тест устарел
tl-required-test-interrupted = Обязательный тест прерван
tl-review-results-confirmed = Результаты приёмки подтверждены
tl-ready-merge = Готово к слиянию
tl-item = Пункт { $as_str }: { $as_str2 }
tl-per-item-sign-off = Записаны причины поэлементного подписания
tl-task-stopped-worktree-kept = Задача остановлена; worktree сохранён
tl-last-run-didn-t = Последний запуск завершился ненормально
tl-phase-handed-over = Фаза передана { $to }
tl-external-tracker-references-updated = Ссылки на внешний трекер обновлены
tl-actual-model = Фактическая модель
tl-claimed-steps = Взял шаги
tl-reported-progress = Сообщил о ходе
tl-asked-question = Задал вопрос
tl-proposed-map-change = Предложил изменение карты
tl-sent-report = Прислал отчёт
tl-checkpoint-recorded = Записана контрольная точка
tl-merge-confirmed = Слияние подтверждено
tl-reverting-merge-confirmed = Откат слияния подтверждён
tl-merge-reverted = Слияние откачено
tl-revert-refused = Откат отклонён
tl-revert-record-not-verified = Запись об откате не проверена
tl-merged-into-target-branch = Слито в целевую ветку
tl-merged-check-afterwards-found = Слито; последующая проверка нашла проблему
tl-needs-attention = Требует внимания
tl-external-map-updated = Внешняя карта обновлена
tl-applied = Применено
tl-task-committed-not-merged = Коммит задачи создан; в целевую ветку ещё не слит
tl-waiting-merge = Ждёт слияния
tl-merge-refused = Слияние отклонено
tl-s = { $ms },{ $ms2 } с
tl-min-s = { $minutes } мин { $ms } с

## Service calls
calls-do-item-has-changed = Это дело изменилось; проверьте его, прежде чем продолжать.
calls-map-was-switched-refresh = Карта сменилась; обновите активность.
calls-map-s-activity-list = Список активности карты неполон; перечитайте его.
calls-map-being-made-for = Дождитесь завершения или остановки текущего черновика, прежде чем начинать следующий.
calls-repository-isn-t-in = Этого репозитория нет в группе репозиториев или на этом компьютере
calls-added-from = добавлен { $step } из { $repo }
calls-changed-how-used = изменено, как используется { $step }
calls-repository-isn-t-in-2 = Этого репозитория нет в группе репозиториев или на этом компьютере.
calls-path-too-long-go = Этот путь слишком длинный; вернитесь к карте и войдите снова.
calls-record-has-no-source = У этой записи нет места в исходниках, которое можно открыть.
calls-only-items-business-plan = Файлы можно добавлять только к пунктам бизнес-плана.
calls-dispatch-review-sheet-has = Лист проверки распределения закрыт.
calls-role-can-t-be = Эта роль не найдена.
calls-role-s-settings-can = Настройки этой роли не найдены.
calls-phase-depends-on-isn = Фаза, от которой зависит, недопустима.
calls-enter-test-name = Введите название теста.
calls-review-sheet-changed-before = Лист проверки изменился до вашего подтверждения; проверьте снова.
calls-project-s-roles-are = Роли проекта сохранены.
calls-choose-codex-claude-or = Выберите Codex, Claude или Gemini.
calls-step-no-longer-on = Этого шага больше нет на карте.
calls-choose-task-first = Сначала выберите задачу.
calls-task-or-round-has = Задача или раунд изменились; проверьте, прежде чем продолжать.
calls-enter-review-reason = Введите причину приёмки.
calls-what-will-be-merged = То, что будет слито, изменилось; проверьте снова.
calls-enter-message = Введите сообщение.
calls-confirm-external-map-s = Сначала подтвердите обновление внешней карты.

## Chat (service)
hchat-looking-up-client-s = Запрашиваем список моделей клиента…
hchat-model-list-connection-closed = Соединение со списком моделей закрыто
hchat-model-list = Список моделей { $provider }: { $e }
hchat-model-connection-closed = Соединение с моделью закрыто
hchat-plan-can-t-go =
    {""}
    {""}
    План нельзя передать на распределение: { $e }
hchat-file-must-be-inside = @файл должен быть внутри проекта.
hchat-file-can-t-be = Файл не найден или не читается.
hchat-project-folder-can-t = Папку проекта не удаётся прочитать.
hchat-file-isn-t-in = Файл не входит в проект.
hchat-no-permission-read = Нет прав на чтение.
hchat-attachment-s-size-can = Не удаётся узнать размер вложения.
hchat-attachment-bytes-over-64 = Вложение весит { $size } байт — больше предела в 64 КиБ.
hchat-attachment-must-be-utf = Вложение должно быть текстом в UTF-8 не больше 64 КиБ.
hchat-conversation-already-running = Разговор уже идёт.
hchat-open-map = Открыть карту
hchat-enter-question-actual-model = Введите вопрос и настоящий ID модели.
hchat-unknown-agent = Неизвестный агент
hchat-version-plan-doesn-t = Такой версии плана нет.
hchat-there-s-newer-version = Есть более новая версия плана; дайте отзыв на неё.
hchat-there-s-newer-version-2 = Есть более новая версия плана; используйте её.
hchat-version-has-no-business = В этой версии нет бизнес-плана.
hchat-plan-has-no-such = В плане нет такого пункта.
hchat-plan-s-record-has = Запись плана изменилась; удалите старый пункт из списка дел и добавьте его снова.
hchat-linked-existing-do-item = Связано с существующим пунктом списка дел · { $title }
hchat-already-in-do-list = «{ $title }» уже в списке дел.
hchat-added-do-list = Добавлено в список дел · { $step }
hchat-for-business-plan-add = Для бизнес-плана добавляйте каждый пункт в список дел из «Технической разбивки».
hchat-round-was-question-there = Этот раунд был вопросом; переносить в список дел нечего.
hchat-plan-isn-t-tied = План не привязан ни к одному шагу. Добавьте шаги в контекст и составьте его заново.
hchat-plan-in-do-list = План в списке дел.
hchat-plan-in-do-list-2 = План в списке дел; написанные вами заявки на изменение сохранены: { $join }
hchat-chosen-can-t-be = { $status }. Выбранную модель { $model } сейчас использовать нельзя; выберите другую
hchat-claude-s-official-list = В официальном списке Claude { $usable_count ->
    [one] { $usable_count } модель
    [few] { $usable_count } модели
    [many] { $usable_count } моделей
   *[other] { $usable_count } модели
} на выбор
hchat-these-can-t-confirm = . Они не могут подтвердить, какая модель ответила на самом деле, поэтому пока не предлагаются: { $join }
hchat-returned = { $provider } вернул { $live_count ->
    [one] { $live_count } модель
    [few] { $live_count } модели
    [many] { $live_count } моделей
   *[other] { $live_count } модели
}
hchat-read = Прочитано · { $display } · { $bytes }
hchat-read-2 = Прочитано · { $display }

## Service views
view-workspace-clean = Рабочая копия чистая
view-text = { $dirty ->
    [one] { $dirty } незафиксированное изменение
    [few] { $dirty } незафиксированных изменения
    [many] { $dirty } незафиксированных изменений
   *[other] { $dirty } незафиксированного изменения
}
view-nothing-committed-yet = Коммитов пока нет
view-not-on-branch = Не на ветке { $hint }
view-not-in-git = Не в Git
view-can-t-check-workspace = Не удаётся проверить рабочую копию
view-checking-workspace = Проверяем рабочую копию…
view-text-2 = { $text } ({ $detail })
view-text-3 = { $a }, { $b }
view-more = { $a }, { $b } и ещё { $titles_count }
view-task = эта задача
view-text-4 = «{ $title }»
view-can-be-checked-once = Проверить можно, когда все фазы пройдут приёмку
view-interrupted = Прервано
view-expired = Устарело
view-not-run-yet = Ещё не запускалось
view-no-command-set-yet = Команда ещё не задана
view-stopped-as-asked-didn = Остановлено по вашей просьбе, не завершено
view-over-time-limit-stopped = Превышено время, остановлено
view-round-command-or-files = После запуска изменились раунд, команда или файлы; запустите снова
view-merged-check-found-problem = Слито; проверка нашла проблему
view-external-map-applied-code = Внешняя карта применена; ветка кода не изменилась
view-merge-refused = Слияние отклонено
view-task-committed-not-merged = Коммит задачи создан; в целевую ветку ещё не слит
view-workspace-integrity = Целостность рабочей копии
view-role-scope = Роль / область
view-read-only-review = Приёмка только на чтение
view-code-locations = Места в коде
view-business-review = Бизнес-приёмка
view-not-verified = Не проверено
view-not-applicable = Неприменимо
view-took = Заняло { $took }

## Activity work
aw-task-folder-missing = Папки задачи нет
aw-task-doesn-t-belong = Задача не относится к worktree этого проекта.
aw-map-has-no-file = У карты нет имени файла
aw-task-map-isn-t = Карта задачи не в собственной папке этого проекта.
aw-task-s-git-worktree = Git worktree или ветка задачи изменились.
aw-changed-files = Изменённые файлы
aw-places-reached = Затронутые места
aw-functions-not-confirmed = Неподтверждённые функции
aw-place-not-on-map = Место, которого нет на карте
aw-code-location-needs-checking = Место в коде нужно проверить
aw-task-has-passed-review = Задача прошла приёмку; эта страница только для чтения.
aw-original-task-has-passed = Исходная задача прошла приёмку или слита; эта страница только для чтения.
aw-map-or-task-changed = Карта или задача изменились во время чтения; проверьте снова.
aw-map-changed-after-was = Карта изменилась после показа; проверьте снова.
aw-question-doesn-t-match = Вопрос не соответствует этой проверке
aw-answer-was-written-into = Ответ записан в показанную историю карты.
aw-proposal-doesn-t-match = Предложение не соответствует этой проверке
aw-proposal-approved-its-differences = Предложение одобрено, его различия записаны.
aw-proposal-rejected = Предложение отклонено.
aw-changed-functions-can-only = Изменённые функции можно размещать только внутри worktree задачи
aw-function-no-longer-waiting = Эта функция больше не ждёт размещения; проверьте снова.
aw-task-s-content-changed = Содержимое задачи изменилось; проверьте снова.
aw-placed-in-task-map = { $code } размещено на карте задачи
aw-refresh-isn-t-write = Обновление — это не запись
aw-older-task-s-content = Содержимое или состояние прежней задачи изменились; проверьте снова.
aw-check-current-content-first = Сначала проверьте текущее содержимое
aw-checking-please-wait = Идёт проверка; подождите.
aw-window-has-closed = Это окно закрыто.
aw-approved-proposal-can-t = Это одобренное предложение не найдено; проверьте снова.
aw-checking-thread-has-ended = Поток проверки завершился
aw-checking-current-state-failed = { $note } Не удалось проверить текущее состояние: { $e }
aw-map-change = Изменение карты

## Task actions
ha-implementing = Реализация
ha-independent-review-running = Идёт независимая приёмка
ha-submitting-your-review = Отправляем вашу приёмку
ha-checking-review-results = Проверяем результаты приёмки
ha-starting-new-round = Начинаем новый раунд
ha-preparing-merge-review = Готовим приёмку слияния
ha-merging = Сливаем
ha-preparing-revert-review = Готовим приёмку отката
ha-reverting-merge = Откатываем слияние
ha-reading-test-results = Читаем результаты тестов
ha-saving-test-command = Сохраняем команду тестов
ha-running-required-tests = Запускаем обязательные тесты
ha-handing-over-next-phase = Передаём следующей фазе
ha-exporting-summary = Экспортируем сводку
ha-updating-external-tracker = Обновляем внешний трекер
ha-wait-for-current-action = Дождитесь окончания текущего действия
ha-task-has-nothing-running = В этой задаче ничего не выполняется.
ha-task-doing-another-step = Задача выполняет другой шаг; попробуйте снова, когда он закончится.
ha-reference-material-over-64 = Справочный материал больше 64 КиБ
ha-external-reference-json-isn = Внешний справочный JSON недействителен: { $e }
ha-test = { $name }: тест { $known }
ha-stopped-as-asked = { $name } остановлено по вашей просьбе · { $e }
ha-step-was-interrupted-unexpectedly = Этот шаг неожиданно прервался; попробуйте снова.
ha-copied-s-summary-references = Сводка и ссылки { $name } скопированы
ha-added = { $name }: { $count ->
    [one] добавлена { $count } ссылка внешнего трекера
    [few] добавлены { $count } ссылки внешнего трекера
    [many] добавлено { $count } ссылок внешнего трекера
   *[other] добавлено { $count } ссылки внешнего трекера
}
ha-updated = { $name } обновлено
ha-reverted-s-merge = Слияние { $name } откачено
ha-committed-but-not-merged = { $name }: коммит создан, но ещё не слит в целевую ветку · { $reason }
ha-s-external-map-updated = Внешняя карта { $name } обновлена; { $if }. Оригинал сохранён в папке задачи
ha-code-merged-into-target = код слит в целевую ветку
ha-target-branch-didn-t = целевая ветка не изменилась
ha-merged-into-target-branch = { $name } слито в целевую ветку
ha-merged-into-target-branch-2 = { $name } слито в целевую ветку · { $reason }

## Task view
tv-task-s-worktree-moved = Worktree задачи переместился; обновите задачи, прежде чем открывать его.
tv-worktree-can-t-be = Этот worktree нельзя открыть в VS Code.
tv-worktree-path-can-t = { $id }: путь worktree не удаётся проверить
tv-git-baseline-isn-t = { $id }: базовая точка Git недействительна
tv-external-map-applied = Внешняя карта применена
tv-review-passed = Приёмка пройдена
tv-delivered-waiting-for-review = Сдано, ждёт приёмки
tv-run-didn-t-finish = Запуск не завершился; нужно проверить
tv-assigned = Распределено
tv-committed-waiting-merge = Коммит создан, ждёт слияния
tv-review-confirmed-waiting-merge = Приёмка подтверждена, ждёт слияния
tv-waiting-for-review-be = Ждёт подтверждения приёмки
tv-waiting-run = Ждёт запуска
tv-some-phases-delivered = Часть фаз сдана
tv-red-line-checking-thread = Поток проверки красных линий завершился
tv-phase-has-no-delivery = У этой фазы нет сдачи
tv-past-delivery-has-no = В этой прошлой сдаче нет записи изменений фазы
tv-changes-when-phase-delivered =
    Изменения на момент сдачи этой фазы
    { $body }
tv-every-change-since-dispatch =
    Все изменения с момента распределения
    { $from_utf8_lossy }
tv-candidate-changes-external-map =
    {""}
    Предлагаемые изменения внешней карты
    {""}
tv-worktree-changed-while-reading = Worktree изменился во время чтения; посмотрите изменения снова.

## Task actions
ha-code-merged = код слит в целевую ветку
ha-target-unchanged = целевая ветка не изменилась

## Chat (service)

## Assembly (service)
asm-new-project-s-map = Карту нового проекта не удаётся прочитать: { $e }
asm-new-project-s-map-2 = Карта нового проекта в неверном формате: { $e }
asm-map-has-be-in = Карта должна лежать в папке
asm-new-project-s-folder = Папку нового проекта не удаётся создать: { $e }
asm-folder-already-has-map = В этой папке уже есть карта. Чтобы добавить в неё модули, просто откройте её.
asm-new-project = Новый проект
asm-new-project-put-together = Новый проект, собранный из существующих модулей. У каждого шага указано, из какого он репозитория и как используется; когда его код перенесён, шаг на месте.
asm-has-no-map-yet = У { $source } ещё нет карты. Откройте его и сначала нарисуйте карту.
asm-s-map-has-no = На карте { $source } нет { $step }
asm-there-s-no-assembly = Нет изменений сборки, которые можно отменить или повторить.
asm-map-couldn-t-be = Карту не удалось записать обратно: { $e }
asm-step-other-steps-in = Этот шаг на { $iter }, а остальные шаги нового проекта на { $iter2 } — это разные языки. Выберите «Только для справки» или соедините их через интерфейс.
asm-new-project-s-map-3 = Карта нового проекта не в папке docs.
asm-repository-has-no-map = У этого репозитория ещё нет карты.
asm-code-reading-thread-ended = Поток чтения кода неожиданно завершился
asm-assembly-order-thread-ended = Поток порядка сборки неожиданно завершился
asm-new-project-s-map-4 = На карте нового проекта ещё нет шагов, добавленных из других репозиториев.
asm-source-isn-t-in = Источника { $name } нет в группе репозиториев; сначала добавьте его обратно.
asm-has-no-map = У { $name } нет карты

## Project maps
pmaps-interface-modules-couldn-t = Модули интерфейса не удалось прочитать из настроек проекта; агент добавит их, когда будет рисовать карту
pmaps-choose-repository-folder = Выберите папку репозитория
pmaps-repository-folder-has-no = У папки репозитория нет имени
pmaps-repository-already-has-map = У этого репозитория уже есть карта; откройте её напрямую
pmaps-can-t-check-whether = Не удаётся проверить, есть ли у репозитория карта
pmaps-can-t-find-archmap = Папка данных Coevon не найдена
pmaps-can-t-read-repository = Не удаётся прочитать имя папки репозитория
pmaps-there-s-already-file = Там уже есть файл; выберите другое место
pmaps-map-in-repository = Эта карта лежит в репозитории. Черновик по коду делается только для карт в собственной папке приложения; в репозиторий ничего не записывается.
pmaps-map-has-steps-now = На этой карте уже есть шаги, поэтому она не перезаписана.
pmaps-choose-where-map-file = Выберите, где будет файл карты
pmaps-can-t-find-map = Папка карты не найдена
pmaps-choose-place-in-archmap = Выберите место в папке данных Coevon, вне репозитория
pmaps-can-t-find-project = Настройки проекта не найдены
pmaps-place-keeps-project-preferences = Здесь хранятся настройки проекта; выберите другое место
pmaps-can-t-make-map = Не удаётся создать папку карты
pmaps-can-t-make-map-2 = Не удаётся создать черновик карты
pmaps-can-t-write-map = Не удаётся записать черновик карты
pmaps-can-t-save-map = Не удаётся сохранить черновик карты

## Repo group (service)
rgroup-repository-set-map-only = Для этого репозитория задано «только карта»: его код не читается, поэтому здесь его не увидеть. Снимите «Только карта» в группе репозиториев.
rgroup-system-stale = Во время создания карты системы изменилась группа или одна из карт. Создайте карту заново.
rgroup-empty-member = У каждого репозитория в группе должно быть имя.
rgroup-changed = Группа репозиториев изменена в другом месте. Откройте окно заново и повторите попытку.
rgroup-already-here = Репозиторий уже здесь или занят.
rgroup-repo-group-couldn-t = Группу репозиториев не удалось сохранить: { $e }
rgroup-repo-group-file-couldn = Файл группы репозиториев не удалось сохранить: { $e }
rgroup-repo-group-file-can = Этот файл группы репозиториев не читается: { $e }
rgroup-repository-isn-t-in = Этого репозитория нет в группе репозиториев
rgroup-repository-has-no-git = У этого репозитория не записан адрес Git; найдите его сами и добавьте папку.
rgroup-folder-already-has-folder = Там уже есть папка с таким именем; выберите другое место.
rgroup-doesn-t-look-like = Это не похоже на адрес Git.
rgroup-choose-two-four-steps = Выберите от двух до четырёх шагов для сравнения.
rgroup-repository-isn-t-in-2 = Этого репозитория нет в группе репозиториев.
rgroup-isn-t-on-computer = { $name } нет на этом компьютере; сначала клонируйте его.
rgroup-has-no-map-yet = У { $name } ещё нет карты.
rgroup-s-map-can-t = Карту { $name } не удаётся прочитать.
rgroup-system-map-needs-at = Для карты системы нужны хотя бы два репозитория с картами. Сначала добавьте репозитории в группу; откройте те, у которых нет карты, и нарисуйте её.
rgroup-system-map-thread-ended = Поток карты системы неожиданно завершился
rgroup-s-map-can-t-2 = Карту { $name } не удаётся прочитать: { $e }
rgroup-s-map-isn-t = Карта { $name } в неверном формате: { $e }
rgroup-system-map-couldn-t = Карту системы не удалось сохранить: { $e }

## Usage
usage-min-s = { $minutes } мин { $seconds } с
usage-s = { $seconds } с
usage-took = заняло { $time }
usage-text = { $actions ->
    [one] { $actions } действие
    [few] { $actions } действия
    [many] { $actions } действий
   *[other] { $actions } действия
}
usage-text-2 = { $calls ->
    [one] { $calls } вызов
    [few] { $calls } вызова
    [many] { $calls } вызовов
   *[other] { $calls } вызова
}
usage-tokens-in-from-cache = Токенов на входе: { $token_count } (из кеша: { $token_count2 })
usage-tokens-in = Токенов на входе: { $token_count }
usage-tokens-from-cache = Токенов из кеша: { $token_count }
usage-tokens-out = Токенов на выходе: { $token_count }
usage-min = { $minutes } мин
usage-h = { $hours } ч
usage-h-min = { $hours } ч { $minutes } мин
usage-about-tokens = около { $about } токенов

## Source links
srcl-source-file-can-t = Исходный файл { $file } не найден
srcl-line-number-too-large = Номер строки слишком большой
srcl-line-number-outside-current = Номер строки вне текущего файла.
srcl-setting-defined-in-several = Настройка задана в нескольких местах, поэтому её исходную строку не определить.
srcl-setting-can-t-be = Настройка не найдена в текущем файле.
srcl-file-outside-worktree = Файл вне worktree
srcl-symbol-matches-in-current = Символ { $symbol } совпадает с { $rows_count ->
    [one] { $rows_count } местом
    [few] { $rows_count } местами
    [many] { $rows_count } местами
   *[other] { $rows_count } места
} в текущем файле.
srcl-function-s-place-in = Место этой функции в коде не найдено.
srcl-code-changed-while-finding = Код изменился во время поиска; попробуйте снова.
srcl-vs-code-can-t = VS Code не найден. Установите VS Code и попробуйте снова.
srcl-finding-current-source = Ищем текущий исходник…
srcl-source-finding-thread-has = Поток поиска исходника закрылся
srcl-source-file-has-been = Исходный файл удалён
srcl-copied = Скопировано: { $location }
srcl-opened = Открыто: { $location }

## Pre checks
hchecks-agent = Этот агент
hchecks-can-t-change-code = { $name } пока не может менять код на этом компьютере: изоляция его файлов не проверена, поэтому проверка его остановит. Для реализации используйте Codex.
hchecks-claude-code-looks-only = Claude Code смотрит только на отчёт о сдаче, изменения и результаты тестов, которые ему отправлены, и не открывает папку кода. На этом компьютере нужно войти в Claude и запустить защитный прокси Claude (Claude Proxy Guard).
hchecks-claude-code-looks-only-unix = Claude Code смотрит только на отчёт о сдаче, изменения и результаты тестов, которые ему отправлены, и не открывает папку кода. На этом компьютере нужно войти в Claude.
hchecks-gemini-looks-only-at = Gemini смотрит только на отчёт о сдаче, изменения и результаты тестов, которые ему отправлены; он не может пользоваться инструментами и не открывает папку кода.
hchecks-checking-permissions-on-computer = Проверяем права на этом компьютере.
hchecks-check-permissions-on-computer = Сначала проверьте права на этом компьютере.
hchecks-treview-by-person = { $role }	приёмка · человеком
hchecks-t-no-agent-set = { $role }	{ $part } · агент не задан
hchecks-tsees-only-what-s = { $role }	видит только отправленное · { $actual } · отправляются только отчёт о сдаче, выбранные шаги, изменения этой роли и результаты обязательных тестов; инструментами пользоваться не может
hchecks-tthis-kind-review-can = { $role }	этот вид приёмки сейчас недоступен: { $e }
hchecks-version-unknown = версия неизвестна
hchecks-t-usable-t = { $role }	{ $part } · { $name } { $model } · доступна	{ $version } · { $detail }
hchecks-t-blocked-t = { $role }	{ $part } · { $name } { $model } · заблокирована: { $detail }	{ $version }
hchecks-preview-thread-was-interrupted = Поток предпросмотра прерван
hchecks-pre-check-thread-has = Поток предварительной проверки закрылся.

## Session
hsession-older-project-preferences-couldn = Старые настройки проекта не удалось прочитать: { $e }
hsession-project-preferences-couldn-t = Настройки проекта не удалось прочитать: { $e }
hsession-map-activity-waiting-for = Активность карты, ждущую приёмки, не удаётся прочитать: { $e }
hsession-recent-projects-couldn-t = Недавние проекты не удалось сохранить: { $e }
window-state-unsaved = На этой карте есть несохранённые изменения
window-state-conflict = В другом окне изменено то же задание или команда теста. Сохранённая версия осталась без изменений. Нажмите «Отмена», чтобы сначала скопировать свои правки.
window-state-unavailable = Не удалось сохранить настройки окна для этой карты. Проверьте доступ к файлу или нажмите «Отмена», чтобы скопировать правки.
window-state-discard = Отменить несохранённые изменения
hsession-orders-changed = Выбранные задачи изменились. Проверьте обновлённый список, прежде чем продолжить.
hsession-uncertain-target = Исходное расположение кода для { $id } изменилось. Сохраните заметки, удалите старую ссылку и выберите цель заново.
hsession-preferences-conflict = Другое окно изменило те же данные. Скопируйте нужные правки. Чтобы отменить несохранённые изменения, снова откройте текущую карту.
hsession-project-preferences-couldn-t-2 = Настройки проекта не удалось сохранить: { $e }
hsession-task-can-t-be = Эта задача не найдена; обновите список задач.
hsession-project-s-tasks-couldn = Задачи проекта не удалось прочитать; обновите и попробуйте снова
hsession-current-map-couldn-t = Текущую карту не удалось прочитать
hsession-map-has-changed-open = Карта изменилась; откройте её снова, прежде чем исправлять
hsession-map-do-item-couldn = Пункт списка дел карты не удалось сохранить; попробуйте снова
hsession-what-you-selected-no = Выбранного больше нет на карте; выберите снова.
hsession-frozen-waiting-for-you = { $task_name } зафиксирована и ждёт, когда вы её запустите.

## Workspace agents
hagents-what-agent-said-about = Что агент сказал о себе, не проверено
hagents-submitted-map-proposal = Отправил предложение по карте
hagents-reported-interface-evidence = Сообщил доказательства по интерфейсам
hagents-reported-test-results = Сообщил результаты тестов
hagents-earlier-record-not-checked = Прежняя запись, сейчас не проверена
hagents-round = Раунд { $round }

## Service: task_info
task-info-task-root-folder-can = Корневая папка задач не найдена
task-info-older-task-isn-t = Прежняя задача не в текущем проекте
task-info-task-reading-thread-has = Поток чтения задач завершился.
task-info-frozen-prompt-settings = { $stage_name } · зафиксированные промпт и параметры
task-info-task-s-round-has = Раунд задачи изменился; откройте её снова.
task-info-phase-can-t-be = Эта фаза не найдена; обновите задачи.

## Service: dispatch/review
dispatch-review-file-isn-t-among = Этого файла нет среди доступных для выбора.
dispatch-review-several-phases-picked-map = Эту карту выбрали несколько фаз; уберите её из других фаз или распределите их по отдельности
dispatch-review-project-has-uncommitted-changes = В проекте есть незафиксированные изменения. Сначала зафиксируйте или отмените их, затем распределяйте.
dispatch-review-choose-agent-implements = { $role }: выберите агента, который реализует.
dispatch-review-choose-how-s-reviewed = { $role }: выберите способ приёмки.
dispatch-review-enter-review-model-or = { $role }: введите модель для приёмки или переключите на ручную приёмку.
dispatch-review-review-implementation-use-same = { $role }: приёмка и реализация используют одну модель — это не независимая приёмка. Выберите другую модель для приёмки или примите вручную.
dispatch-review-tick-at-least-one = { $name }: отметьте хотя бы один файл, который можно менять.

## Service: next
next-round-has-already-passed = Этот раунд уже прошёл приёмку
next-phase-has-already-delivered = Эта фаза уже сдана
next-run-didn-t-end = Запуск завершился ненормально; сначала выберите «Проверить незавершённые запуски»
next-task-has-stopped-start = Задача остановлена; чтобы продолжить, начните новый раунд
next-finish-phase-depends-on = Сначала завершите фазу, от которой она зависит
next-can-be-reviewed-once = Принять можно, когда все фазы сданы

## Service: map_updates
map-updates-map-update-agent-handed = В обновлении карты, сданном агентом, есть то, что приложение не может прочитать. Попросите агента запустить проверку и исправлять ошибки, пока она не пройдёт, а затем сдать обновление.
map-updates-changed = Карта или предложенное обновление изменились. Проверьте их ещё раз.
map-updates-no-map-update-waiting = Обновлений карты, ждущих приёмки, нет
map-updates-after-accepting-map-check = После принятия проверка карты не проходит: { $first }
map-updates-map-update-agent-handed-2 = Обновление карты, сданное агентом, не является полным JSON; ошибка около строки { $line }. Попросите агента исправить её и затем сдать.
map-updates-what-agent-handed-in = То, что сдал агент, — не карта: в нём нет списка разделов. Попросите агента скопировать карту, как сказано в заявке, и затем изменить её.
map-updates-map-update-agent-handed-3 = Обновление карты, сданное агентом, не прошло проверку ({ $found_count ->
    [one] { $found_count } место
    [few] { $found_count } места
    [many] { $found_count } мест
   *[other] { $found_count } места
}), например: { $first }. Попросите агента запустить проверку и исправлять, пока она не пройдёт, а затем сдать.

## Service: dispatch/scope
dispatch-scope-file-scope-must-be = Область файлов должна состоять из файлов относительно репозитория, без родительских путей.
dispatch-scope-parent-folder-missing = Нет родительской папки
dispatch-scope-new-file-s-parent = Родительская папка нового файла должна существовать и проверяться
dispatch-scope-new-file-s-parent-2 = Родительская папка нового файла вне репозитория.
dispatch-scope-work-can-t-be = В эту папку нельзя распределять работу.
dispatch-scope-file-name-missing = Нет имени файла
dispatch-scope-code-scope-has-absolute = В области кода есть абсолютный или родительский путь.
dispatch-scope-code-location-outside-repository = Место в коде вне репозитория
dispatch-scope-code-location-can-t = Место в коде { $name } нельзя распределить

## Service: dispatch/freeze
dispatch-freeze-scope-map-covers-has = Область, которую охватывает карта, изменилась; проверьте снова.
dispatch-freeze-roles-have-changed-review = Роли изменились; проверьте снова.
dispatch-freeze-some-files-weren-t = Некоторые файлы не были показаны вам в листе проверки; проверьте снова.
dispatch-freeze-required-tests-set-by = Обязательные тесты, заданные картой, убрать нельзя. Чтобы изменить их, сначала измените карту.
dispatch-freeze-do-items-roles-branch = Пункты списка дел, роли, ветка или карта изменились; проверьте снова.
dispatch-freeze-review-sheet-doesn-t = Лист проверки не соответствует текущей ситуации; проверьте снова перед распределением.
dispatch-freeze-worktree-kept-at = { $e }. Worktree сохранён в { $folder }

## Service: decisions
decisions-phase = эта фаза
decisions-question-waiting-for-your = Вопрос ждёт вашего ответа
decisions-agent-asked-question-needs = Агент задал вопрос, и ему нужно больше сведений от вас.
decisions-map-differences-waiting-for = Различия карты ждут приёмки
decisions-check-proposal-s-changes = Проверьте изменения предложения и решите, одобрять ли его.
decisions-version-plan-has-work = В версии { $version } плана есть рабочие пункты в списке дел; они ждут вашей проверки и распределения
decisions-version-plan-isn-t = Версии { $version } плана ещё нет в списке дел

## Service: drill/layers
drill-layers-step-no-longer-on = Этого шага больше нет на карте. Вернитесь к карте и посмотрите.
drill-layers-stage-no-longer-on = Этого раздела больше нет на карте. Вернитесь к карте и посмотрите.
drill-layers-interface-no-longer-on = Этого интерфейса больше нет на карте. Вернитесь к карте и посмотрите.
drill-layers-not-on-map = Нет на карте
drill-layers-function-can-t-be = Эта функция больше не находится в коде; возможно, её переименовали или перенесли. Поднимитесь на уровень выше и посмотрите.
drill-layers-level-isn-t-recognized = Этот уровень не распознан. Вернитесь к карте и попробуйте снова.

## Service: code_facts
code-facts-code-reading-component-installed = Компонент чтения кода, установленный с Coevon, не найден. Переустановите и попробуйте снова.
code-facts-project-s-code-folder = Не удалось прочитать папку кода проекта. Проверьте доступ к выбранной папке и её репозиторию Git.
code-facts-code-folder-has-index = В папке кода есть индекс, оставленный другим инструментом; удалите его и попробуйте снова.
code-facts-reading-code-was-cancelled = Чтение кода отменено.
code-facts-reading-code-timed-out = Время чтения кода истекло. Так бывает с очень большими проектами; попробуйте позже.
code-facts-code-couldn-t-be = Код не удалось прочитать полностью; попробуйте позже.

## Service: chat/proposals
chat-proposals-version-plan-doesn-t = Такой версии плана нет
chat-proposals-there-s-newer-version = Есть более новая версия плана; проверьте её снова.
chat-proposals-business-plan-missing = Нет бизнес-плана
chat-proposals-add-steps-context-make = Добавьте шаги в контекст и составьте новый технический план, затем проверьте и распределите.
chat-proposals-question-doesn-t-lead = Вопрос не ведёт к распределению.

## Service: map_watch
map-watch-outside-change-can-t = Внешнее изменение не удаётся прочитать снова, поэтому показана карта, прочитанная в прошлый раз. { $e }
map-watch-outside-change-switched-map = Внешнее изменение переключило рабочую область карты; откройте проект снова, чтобы подтвердить.
map-watch-loaded-map-changed-outside = Загружена карта, изменённая извне.
map-watch-map-activity-waiting-for = {" "}Активность карты, ждущую приёмки, пока не удалось обновить.

## Service: project/legacy
project-legacy-older-map-difference = Прежнее различие карты { $d }
project-legacy-older-do-item = Прежний пункт списка дел

## Service: extensions
extensions-no-such-extension = Такого расширения нет
extensions-extension-settings-couldn-t = Настройки расширения не удалось сохранить: { $e }

## Service: task_view/compare
task-view-compare-step-comparison-was-interrupted = Сравнение шагов прервано.
task-view-compare-steps-actually-changed-can = Сейчас не удаётся проверить, какие шаги действительно изменились; обновите задачу и попробуйте снова.

## Service: roles
roles-project-has-no-role = В проекте нет роли { $id }.
roles-roles-were-updated-from = Роли обновлены из другого окна; отмените и откройте их снова.

## Service: dispatch/roles
dispatch-roles-no-team-roles = Нет ролей команды
dispatch-roles-role-has-no-id = У роли нет ID

## Service: repo_status
repo-status-git-status-thread-has = Поток состояния Git завершился

## Service: main
main-unrecognized-request = Нераспознанный запрос: { $e }

## Service: creating
creating-code-reading-thread-ended = Поток чтения кода неожиданно завершился.

## Service: first_map
first-map-summary = Черновик по коду: { $stages ->
    [one] { $stages } раздел
    [few] { $stages } раздела
    [many] { $stages } разделов
   *[other] { $stages } раздела
}, { $steps ->
    [one] { $steps } шаг
    [few] { $steps } шага
    [many] { $steps } шагов
   *[other] { $steps } шага
}. Пока никто его не проверял.
first-map-summary-reviewed = Карта по коду: { $stages ->
    [one] { $stages } раздел
    [few] { $stages } раздела
    [many] { $stages } разделов
   *[other] { $stages } раздела
}, { $steps ->
    [one] { $steps } шаг
    [few] { $steps } шага
    [many] { $steps } шагов
   *[other] { $steps } шага
}. Проверка завершена.
first-map-version = Черновик
first-map-stage-and-more = { $name } и другие
first-map-title-in = { $title } ({ $place })
first-map-list-sep = ,{" "}
first-map-lane-main = Основная программа
first-map-lane-isr = Прерывания
first-map-lane-task = Задачи и потоки
first-map-lane-timer = Таймеры
first-map-lane-frame = Цикл обработки кадров
first-map-lane-host = Точки расширения хоста
first-map-context-entry = точка входа
first-map-context-isr = прерывание
first-map-context-callback = обратный вызов прерывания
first-map-context-task = задача или поток
first-map-context-timer = таймер
first-map-context-frame = цикл обработки кадров
first-map-context-host = точка расширения хоста
first-map-more-files = { $file } и другие файлы ({ $count })
first-map-more-files-detail = Изучите эти файлы начиная с { $names }. Для каждого файла указана одна функция. Порядок не означает последовательность вызовов.
first-map-step-where = Файл { $file }, строка { $line }.{" "}
overview-choose-folder = Выберите папку, чтобы открыть её карту
overview-folder-only = Этот шаг охватывает файлы текущей папки. Откройте файл по ссылке на код.
overview-no-index = В обзоре папок нет индекса функций. Откройте карту подпапки для просмотра функций и изменений.
overview-summary = В дереве исходников { $files } файлов и { $dirs } подпапок. Связи показывают правила Kbuild. Откройте папку для просмотра.
overview-summary-folders = В папке { $files } файлов и { $dirs } подпапок. Откройте папку для просмотра.
overview-empty-folder = В этой папке нет файлов, которые можно нанести на карту.
overview-count = Файлов в группе · { $files }
overview-lane = Дерево исходников
overview-root = Файлы в корне
overview-core = Загрузка и ядро
overview-memory = Память и библиотеки
overview-storage = Файловые системы и ввод-вывод
overview-network = Сеть
overview-devices = Драйверы и звук
overview-arch = Архитектуры и виртуализация
overview-security = Безопасность и криптография
overview-interfaces = Интерфейсы и примеры
overview-tools = Средства разработки
overview-docs = Документация и лицензии
first-map-direct-call = Прямой вызов
first-map-step-callers-none = Вызовов этой функции не найдено
first-map-step-callers = В коде { $count ->
    [one] { $count } вызов
    [few] { $count } вызова
    [many] { $count } вызовов
   *[other] { $count } вызова
} этой функции
first-map-step-callers-outside = В коде { $count ->
    [one] { $count } вызов
    [few] { $count } вызова
    [many] { $count } вызовов
   *[other] { $count } вызова
} этой функции, в том числе { $outside ->
    [one] { $outside } вызов
    [few] { $outside } вызова
    [many] { $outside } вызовов
   *[other] { $outside } вызова
} в других разделах
first-map-step-calls-none = ; других функций проекта она не вызывает.{" "}
first-map-step-calls = ; вызывает { $names }.{" "}
first-map-step-calls-more = ; всего вызывает { $count ->
    [one] { $count } функцию
    [few] { $count } функции
    [many] { $count } функций
   *[other] { $count } функции
}, в том числе { $names }.{" "}
first-map-step-scanned = По данным сканирования: { $kinds }.
first-map-module-found = Сканирование обнаружило { $count ->
    [one] { $count } место использования
    [few] { $count } места использования
    [many] { $count } мест использования
   *[other] { $count } места использования
} в коде. Этот интерфейс ещё никто не проверял.
first-map-nothing-to-draw = В коде не нашлось функций для карты. Возможно, проект содержит только тесты, примеры или код на неподдерживаемом языке.
first-map-malformed = Неверный формат черновика: { $problem }
first-map-unchecked = Черновик не прошёл проверку карты: { $problems }
first-map-problems-sep = ;{" "}
first-map-none-passed = Ни одна функция не прошла проверку карты, поэтому создать черновик не удалось.
first-map-still-problems = После трёх проверок в черновике остались ошибки.

## Service: dispatch/prepare
dispatch-prepare-steps = шаги
dispatch-prepare-files = файлы
dispatch-prepare-another-task = другая задача
dispatch-prepare-task-still-holds-finish = Задача { $task } всё ещё занимает { $join }. Сначала завершите или остановите её либо уберите пересечение.
dispatch-prepare-and = {" "}и{" "}
dispatch-prepare-map-has-changed-open = Карта изменилась; откройте её снова перед проверкой.
dispatch-prepare-choose-at-least-one = Выберите хотя бы один пункт списка дел.
dispatch-prepare-plan-s-record-has = Запись плана изменилась; добавьте его в список дел снова.
dispatch-prepare-original-approval-record-missing = Нет исходной записи об одобрении
dispatch-prepare-difference-has-no-approval = У различия нет одобрения
dispatch-prepare-plan-s-history-doesn = Истории плана нет
dispatch-prepare-refers-older-plan-review = { $step } ссылается на более старый план; проверьте снова последнюю версию.
dispatch-prepare-drawing-map-fixing-map = Рисование карты и исправление карты меняют разное; распределите их по отдельности
dispatch-prepare-source-root-outside-worktree = Корень исходников вне worktree
dispatch-prepare-reviewed-business-plan-missing = Нет проверенного бизнес-плана
dispatch-prepare-roles-goal-or-map = Роли, цель или действие с картой изменились; проверьте бизнес-план снова.
dispatch-prepare-work-item-isn-t = Этому рабочему пункту нельзя менять карту.
dispatch-prepare-can-t-be-found = { $id } не найден на карте
dispatch-prepare-has-no-code-scope = У { $step } нет области кода для фиксации; сначала привяжите место в коде на карте.
dispatch-prepare-couldn-t-be-confirmed = Не удалось подтвердить, изменит ли это то же место, что и другая задача: { $join }. Попробуйте позже.
dispatch-prepare-chosen-steps-or-files = Выбранные шаги или файлы заняты другой задачей; дождитесь её окончания, прежде чем распределять

## Round limits
limits-reached-actions = Достигнут заданный вами предел: { $limit ->
    [one] { $limit } действие
    [few] { $limit } действия
    [many] { $limit } действий
   *[other] { $limit } действия
}
limits-reached-minutes = Достигнут заданный вами предел: { $limit ->
    [one] { $limit } минута
    [few] { $limit } минуты
    [many] { $limit } минут
   *[other] { $limit } минуты
}

## Runtime: run_host/redlines
redlines-checked-task-worktree-target = Проверены worktree задачи, целевая ветка и исходная карта
redlines-worktree-changed-during-read = Worktree изменился во время приёмки только на чтение
redlines-waiting-for-independent-review = Ждёт независимой приёмки
redlines-review-snapshot-doesn-t = Снимок приёмки не совпадает с текущим содержимым
redlines-worktree-snapshots-before-after = Снимки worktree до и после приёмки совпадают
redlines-waiting-for-business-verdict = Ждёт бизнес-вердикта
redlines-business-verdict-for-earlier = Бизнес-вердикт относится к более раннему снимку
redlines-independent-review-passed = Независимая приёмка пройдена
redlines-independent-review-sent-back = Независимая приёмка вернула работу
redlines-phase-has-no-frozen = У этой фазы нет зафиксированных обязательных тестов
redlines-checked-host-s-report = Проверены отчёт и код выхода фоновой службы
redlines-required-test-ended-with = Обязательный тест завершился с ненулевым кодом выхода
redlines-test-report-command-round = Изменились отчёт о тестах, команда, раунд или снимок worktree
redlines-test-running = Тест выполняется
redlines-test-was-interrupted-without = Тест прерван, полного результата нет
redlines-candidate-map-will-be = Предлагаемая карта будет проверена при приёмке
redlines-command-saved-waiting-run = Команда сохранена, ждёт запуска
redlines-checked-host-test-report = Проверен отчёт о тестах фоновой службы, привязанный к приёмке
redlines-snapshot-or-test-report = Снимок или отчёт о тестах, привязанный к приёмке, изменился
redlines-existing-test-evidence-has = Имеющиеся доказательства тестов устарели
redlines-host-test-evidence-missing = Нет доказательств тестов от фоновой службы
redlines-task-s-content-changed = Содержимое задачи изменилось во время проверки; обновите «Задачи».
redlines-review-verdict-for-earlier = Вердикт приёмки относится к более раннему снимку
redlines-phase-didn-t-pass = Фаза не прошла
redlines-waiting-for-phases-review = Ждёт вердиктов приёмки по фазам
redlines-waiting-for-sign-off = Ждёт причины подписания, введённой вручную
redlines-signed-off-with-reason = Подписано с причиной, введённой вручную
redlines-item = Пункт { $key }: { $text }. { $detail }
redlines-checked-frozen-role-scope = Проверены зафиксированная область роли и { $changes_count ->
    [one] { $changes_count } чистое изменение
    [few] { $changes_count } чистых изменения
    [many] { $changes_count } чистых изменений
   *[other] { $changes_count } чистого изменения
}
redlines-outside-frozen-scope = Вне зафиксированной области: { $into_iter }
redlines-problem-found-in-check = Проверка после слияния нашла проблему
redlines-checked-at-final-review = Проверено при итоговой приёмке и слиянии
redlines-checked-at-final-review-2 = Проверено при итоговой приёмке

## Runtime: run_host/mod
mod-frozen-phase-missing = Нет зафиксированной фазы
mod-scope-drawing-or-fixing = Область рисования или исправления карты изменилась; проверьте снова
mod-acceptance-conditions-numbers-or = Номера или содержание условий приёмки не совпадают; проверьте снова.
mod-task-root-folder-missing = Нет корневой папки задач
mod-task-worktree-s-record = Запись worktree задачи не совпадает с подтверждением распределения
mod-task-s-round-has = Раунд задачи изменился; проверьте его, прежде чем продолжать.
mod-not-valid-task-folder = Недействительная папка задачи
mod-task-was-reverted = Задача откачена
mod-external-map-was-applied = Внешняя карта применена, задача завершена
mod-task-merged = Задача слита { $as_str }
mod-original-map-changed-after = Исходная карта изменилась после подтверждения; проверьте снова: { $original }
mod-phase-isn-t-in = Фазы { $id } нет в зафиксированном плане
mod-task-has-passed-review = Задача прошла приёмку; принятое изменить нельзя.
mod-task-worktree-changed-since = Worktree задачи изменился после показа; проверьте снова.
mod-material-review-session = Сеанс приёмки по материалам { $session_id }
mod-round-has-already-passed = Этот раунд уже прошёл приёмку. Проверьте снова то, что будет слито; заново реализовывать не нужно
mod-task-has-stopped-current = Задача остановлена; текущий worktree сохранён
mod-worktree-changed-while-recording = Worktree изменился во время записи изменений фазы
mod-task-map-isn-t = Карта задачи недействительна: { $e }
mod-map-from-before-fix = Карту до исправления не удалось прочитать
mod-original-map-isn-t = Исходная карта недействительна
mod-candidate-map-isn-t = Предлагаемая карта недействительна
mod-not-every-approved-map = Не все одобренные различия карты выполнены: { $json }
mod-item-content-changed-review = Пункт { $key }: содержимое изменилось; проверьте его снова.
mod-frozen-phase-input-missing = Нет зафиксированных входных данных фазы
mod-content-differs-from-proof = Содержимое отличается от доказательства, которое проверил пользователь
mod-worktree-changed-during-review = Worktree изменился во время приёмки
mod-review-receipt-missing = Нет квитанции приёмки

## Runtime: run_host/revert
revert-revert-form-changed-prepare = Форма отката изменилась; подготовьте её снова
revert-revert-content-in-temporary = Содержимое отката во временном worktree не удаётся проверить
revert-target-branch-couldn-t = Целевую ветку не удалось перемотать вперёд; проверьте рабочую копию и подготовьте снова
revert-revert-content-in-target = Содержимое отката в целевой рабочей копии нужно проверить снова
revert-revert-commit-has-landed = Коммит отката попал в целевую ветку; откат ещё нужно проверить. { $reason }
revert-task-s-merge-record = Запись о слиянии задачи не удаётся прочитать
revert-task-s-commit-record = Запись о коммитах задачи не удаётся проверить
revert-merge-didn-t-land = Это слияние не попало в целевую ветку, поэтому откатывать его не нужно
revert-task-has-no-merge = У этой задачи ещё нет записи о слиянии
revert-merge-has-already-been = Это слияние уже откачено
revert-checkable-merge-commit-missing = Нет проверяемого коммита слияния
revert-merge-record-doesn-t = Запись о слиянии не совпадает с целью распределения
revert-external-map-s-merge = Запись подтверждения слияния внешней карты не удаётся прочитать
revert-map-check-record-applied = Нет записи о проверке карты, применённой в тот момент
revert-external-map-doesn-t = Внешняя карта не совпадает с записью подтверждения слияния
revert-map-backup-from-before = Нет резервной копии карты до слияния
revert-target-branch-s-current = В текущей истории целевой ветки нет этого коммита слияния
revert-earlier-revert-confirmation-can = Прежнее подтверждение отката не удаётся проверить
revert-task-has-another-action = У этой задачи идёт другое действие; подготовьте откат позже
revert-landed-revert-commit-s = Сообщение попавшего коммита отката не удаётся прочитать
revert-revert-commit-has-landed-2 = Коммит отката попал в целевую ветку; файлы в целевой рабочей копии нужно проверить снова
revert-task-has-another-action-2 = У этой задачи идёт другое действие; подтвердите откат позже
revert-revert-confirmation-couldn-t = Подтверждение отката не удалось записать в журнал задачи
revert-revert-has-landed-but = Откат выполнен, но результат не удалось записать в журнал задачи. Подготовьте его снова и проверьте
revert-reason-for-refusing-couldn = { $reason }. Причину отказа не удалось записать в журнал задачи

## Runtime: integration
integration-target-branch-or-head = Целевая ветка или HEAD изменились. Ожидалось { $target } @ { $expected }, найдено { $branch } @ { $head }
integration-target-workspace-has = В целевой рабочей области { $paths_count ->
    [one] { $paths_count } незафиксированный путь
    [few] { $paths_count } незафиксированных пути
    [many] { $paths_count } незафиксированных путей
   *[other] { $paths_count } незафиксированного пути
}. { $names }
integration-path-outside-scope = Путь вне области
integration-file-type-or-content = Тип или содержимое файла в worktree не удаётся проверить
integration-current-review-receipt-missing = Нет текущей квитанции приёмки
integration-task-target-branch-or = Задача, целевая ветка или раунд приёмки не совпадают
integration-review-receipt-has-expired = Квитанция приёмки устарела
integration-external-map-has-no = У внешней карты нет зафиксированного разрешения, или её оригинал изменился
integration-task-folder-missing = Нет папки задачи
integration-another-merge-under-way = Идёт другое слияние
integration-review-sheet-changed-or = Лист проверки изменился, или нет сообщения коммита
integration-task-branch-changed = Ветка задачи изменилась
integration-review-tick-confirm-external = Проверьте и отметьте, чтобы отдельно подтвердить различия внешней карты
integration-there-are-no-changes = Нечего сливать
integration-external-map-s-review = Приёмка внешней карты устарела
integration-task-branch-has-moved = Ветка задачи ушла от зафиксированной базовой точки
integration-worktree-changed-before-committing = Worktree изменился до коммита
integration-files-changed-after-staging = Файлы изменились после индексирования; проверьте снова
integration-commit-hook-changed-content = Содержимое или история коммита отличается от проверенной версии. Перед слиянием нужна повторная проверка.
integration-committed-but-task-worktree = Коммит создан, но в worktree задачи ещё есть изменения
integration-git-checkout-filter-would = Фильтр извлечения Git изменил бы проверенное содержимое { $file }; проверьте его снова в виде целевой рабочей копии
integration-target-workspace-s-file = Содержимое файлов целевой рабочей области нужно проверить снова. { $path }
integration-code-merged-external-map = Код слит; внешняя карта ещё не обновлена. { $reason }

## Runtime: run_host/revert/checkout
revert-checkout-commit-history-can-t = Историю коммитов не удаётся проверить
revert-checkout-commit-history-in-repository = Историю коммитов в репозитории не удаётся проверить
revert-checkout-current-checkout-isn-t = Текущая рабочая копия не на целевой ветке этого слияния
revert-checkout-target-workspace-can-t = Целевую рабочую область не удаётся проверить
revert-checkout-target-workspace-has = В целевой рабочей области { $dirty_count ->
    [one] { $dirty_count } незафиксированный файл
    [few] { $dirty_count } незафиксированных файла
    [many] { $dirty_count } незафиксированных файлов
   *[other] { $dirty_count } незафиксированного файла
}
revert-checkout-target-branch-s-current = Текущий коммит целевой ветки не удаётся проверить
revert-checkout-files-revert-touches-can = Файлы, которые затрагивает откат, не удаётся прочитать
revert-checkout-file-name-can-t = Имя файла не удаётся показать, поэтому откат нельзя подтвердить
revert-checkout-revert-s-temporary-folder = Временную папку отката не удаётся создать
revert-checkout-temporary-worktree-s-path = Путь временного worktree не удаётся прочитать
revert-checkout-revert-s-temporary-worktree = Временный worktree отката не удаётся создать
revert-checkout-merge-commit-doesn-t = Коммит слияния не совпадает с базовой точкой распределения
revert-checkout-external-map-s-merge = Базу слияния внешней карты не удаётся проверить
revert-checkout-merge-commit-can-t = Коммит слияния не удаётся проверить
revert-checkout-merge-s-range-can = Диапазон слияния не удаётся проверить
revert-checkout-merge-s-linear-commit = Линейный диапазон коммитов этого слияния не удаётся проверить
revert-checkout-revert-commit-couldn-t = Коммит отката не удалось создать; проверьте содержимое отката и настройки коммитов на этом компьютере
revert-checkout-files-revert-touches-can-2 = Файлы, которые затрагивает откат, не удаётся проверить
revert-checkout-revert-conflicts-with-later = Откат конфликтует с более поздними изменениями; проверьте конфликтующие файлы
revert-checkout-revert-commit-can-t = Коммит отката не удаётся проверить
revert-checkout-later-commits-conflicting-files = Более поздние коммиты конфликтующих файлов не удаётся проверить
revert-checkout-conflicting-files-commit-record = Запись о коммитах конфликтующих файлов неполная

## Runtime: lib
lib-task-baseline-or-implementing = Нет задачи, базовой точки или реализующей роли
lib-phase-or-role-settings = Нет настроек фазы или роли
lib-implementing-role-can-t = Реализующая роль не может независимо принимать саму себя
lib-dispatch-scope-must-use = В области распределения нужно указывать имена файлов относительно репозитория
lib-phase-dependencies-have-cycle = Зависимости фаз образуют цикл или ссылаются на неизвестную фазу
lib-unknown-phase = Неизвестная фаза
lib-task-isn-t-ready = Задача не готова, или у worktree уже есть пишущий
lib-dependency-hasn-t-delivered = Зависимость ещё не сдана
lib-no-matching-active-phase = Нет подходящей активной фазы или доказательства сдачи
lib-what-was-actually-written = Фактически записанное выходит за область этой фазы
lib-stop-current-writer-first = Сначала остановите текущего пишущего
lib-all-implementation-handovers-must = Сначала должны быть завершены вся реализация и все передачи
lib-review-identity-read-only = Личность приёмки, снимок только для чтения или доказательства не совпадают
lib-reviews-aren-t-all = Ещё не все приёмки получены
lib-net-changes-go-outside = Чистые изменения выходят за область
lib-review-didn-t-pass = Приёмка не пройдена, устарела или в ней нет обязательных тестов

## Runtime: run_host/map_work
map-work-there-s-already-map = Задание на рисование карты уже есть
map-work-there-s-already-map-2 = Задание на исправление карты уже есть
map-work-draw-architecture-map = Нарисовать архитектурную карту
map-work-update-map-match-code = Обновить карту: { $steps_count ->
    [one] { $steps_count } шаг не соответствует
    [few] { $steps_count } шага не соответствуют
    [many] { $steps_count } шагов не соответствуют
   *[other] { $steps_count } шага не соответствуют
} коду
map-work-delivery-includes-steps-outside = В сдаче есть шаги вне области этого исправления
map-work-map-has-no-stages = На карте нет разделов
map-work-step-has-no-id = У шага нет ID
map-work-fixing-map-must-keep = При исправлении карты ID шагов нужно сохранять; у удалённого шага должно быть указано, куда он ушёл
map-work-step-change-no-longer = Шага, который нужно изменить, больше нет на предлагаемой карте
map-work-map-s-retirement-record = Запись о выведенных шагах карты недействительна
map-work-deleted-step-must-move = Удалённый шаг нужно перенести в запись о выведенных и указать, куда он ушёл
map-work-map-fix-goes-beyond = Исправление карты выходит за перечисленные шаги

## Runtime: run_host/worktask
worktask-not-valid-checkpoint-number = Недействительный номер контрольной точки
worktask-task-round-has-no = В этом раунде задачи нет такой контрольной точки
worktask-checkpoint-file-missing = Нет файла контрольной точки
worktask-checkpoint-file-changed = Файл контрольной точки изменился
worktask-worktree-changed-while-taking = Worktree изменился во время создания контрольной точки
worktask-not-valid-checkpoint-file = Недействительный файл контрольной точки
worktask-checkpoint-numbers-are-used = Номера контрольных точек исчерпаны
worktask-unknown-watch-state = Неизвестное состояние наблюдения
worktask-read-path-outside-task = Читаемый путь вне worktree задачи
worktask-worktree-changed-while-watching = Worktree изменился во время наблюдения
worktask-worktree-changed-while-checking = Worktree изменился во время проверки приёмки

## Runtime: run_host/handoff
handoff-hand-over-needs-new = Для передачи нужны новая модель и записка о передаче
handoff-only-stopped-task-or = Передать можно только остановленную задачу или ту, чья фаза возвращена
handoff-unknown-implementation-phase = Неизвестная фаза реализации
handoff-model-effort-haven-t = Модель и глубина не изменились; лучше нажмите «Продолжить»
handoff-hand-over-runner-same = Исполнитель передачи совпадает с зафиксированной моделью независимой приёмки
handoff-no-delivery-yet = Сдачи ещё нет
handoff-frozen-task-missing = Нет зафиксированной задачи
handoff-hand-over-file-name = Имя файла передачи недействительно
handoff-hand-over-settings-path = Путь к настройкам передачи недействителен
handoff-hand-over-settings-don = Настройки передачи не совпадают с зафиксированной квитанцией

## Runtime: acceptance
acceptance-review-verdict-includes-items = Вердикт приёмки содержит пункты вне области этой фазы.
acceptance-item-verdict-given-twice = Пункт { $key }: вердикт дан дважды.
acceptance-item-enter-review-reason = Пункт { $key }: введите причину приёмки.
acceptance-item-review-verdict-missing = Пункт { $key }: нет вердикта приёмки.
acceptance-each-acceptance-condition-can = У каждого условия приёмки может быть только одна причина подписания.
acceptance-phase-judged-not-passed = Фаза сочла это не пройденным.
acceptance-phase-still-has-no = У фазы всё ещё нет вердикта приёмки.
acceptance-every-phase-judged-not = Все фазы сочли это неприменимым или не смогли проверить; введите причину подписания.
acceptance-passed-no-sign-off = Пройдено; причина подписания не нужна.
acceptance-signed-off-reason-recorded = Подписано; причина записана.
acceptance-item = Пункт { $key }: { $problem }
acceptance-sign-off-reasons-include = В причинах подписания есть пункты вне этой задачи.

## Runtime: run_host/external
external-external-map-mark-doesn = Эта метка внешней карты не относится к текущему проекту
external-external-map-over-material = Внешняя карта превышает предел для этого материала; разделите её или отредактируйте копию задачи вручную
external-external-map-delivery-over = Сдача внешней карты превышает предел размера
external-external-map-delivery-s = JSON сдачи внешней карты недействителен. { $e }
external-external-map-delivery-s-2 = Нет записки к сдаче внешней карты
external-external-map-delivery-missing = В сдаче внешней карты нет согласованного объекта патча
external-external-map-patch-can = Патч внешней карты не может менять рабочую область или версию формата
external-external-map-copy-changed = Копия внешней карты изменилась

## Runtime: run_host/exchange
exchange-external-system-s-name = Имя внешней системы недействительно
exchange-enter-external-task-number = Введите номер внешней задачи или веб-ссылку
exchange-external-link-isn-t = Внешняя ссылка в неверном формате
exchange-external-link-must-be = Внешняя ссылка должна быть адресом страницы задачи без учётных данных и параметров запроса
exchange-external-number-has-characters = Во внешнем номере есть недопустимые символы
exchange-external-reference-isn-t = Внешняя ссылка не привязана к задаче этого проекта, или их слишком много
exchange-each-task-keeps-at = Каждая задача хранит не больше 64 внешних ссылок

## Runtime: limits
limits-enter-whole-number-from = Введите для предела целое число от 1 до 4294967295; оставьте пустым, чтобы предела не было.
limits-enter-whole-number-above = Введите для предела целое число больше нуля; оставьте пустым, чтобы предела не было.

## Runtime: run_host/diff
diff-not-valid-phase-file = Недействительный файл фазы
diff-not-valid-phase-changes = Недействительный файл изменений фазы
diff-phase-s-changes-don = Изменения фазы не совпадают с квитанцией фоновой службы

## Runtime: run_host/review/required
review-required-map-check-run-by = Проверку карты запускает фоновая служба; задавать команду не нужно
review-required-result-required-test-has = Результат обязательного теста { $name } устарел: worktree изменился после запуска. Запустите тест снова, затем начните приёмку.
review-required-required-test-has-no = У обязательного теста { $name } ещё нет пригодного результата. Сначала запустите тест, затем начните приёмку.

## Runtime: run_host/review
review-phase-s-changes-for = Изменения этой фазы для приёмки по материалам больше 96 КиБ; разделите фазу или выберите приёмку, которая может смотреть сам worktree
review-external-map-s-differences = Различия внешней карты превышают предел материалов; примите вручную или разделите фазу
review-give-valid-verdict-reason = Дайте действительный вердикт и причину для каждого условия приёмки этой фазы.

## Runtime: run_host/integrate
integrate-writing-task-log-failed = { $err }; запись журнала задачи не удалась: { $store }
integrate-git-operation-done-but = { $reason }; операция Git выполнена, но запись журнала задачи не удалась: { $error }
integrate-external-map-updated-backup = Внешняя карта обновлена, резервная копия { $backup }; запись журнала не удалась: { $error }

## Runtime: integration/proof
integration-proof-file-path-isn-t = Путь к файлу не в UTF-8

## Map check
check-needs-list-text = { $k } требует списка текстов
check-needs-non-empty-text = { $k } требует непустого текста
check-outside-source-root = { $id }: вне корня исходников { $file }
check-file-not-found = { $id }: файл не найден { $file }
check-can-t-be-found = { $id }: { $join } не найдено в { $file } ({ $anchor })
check-criteria-accepts-only-io = criteria принимает только io, invariants, budget, red_lines
check-needs-file-symbol = нужно файл:символ · { $r }
check-function-both-belongs-flow = Функция одновременно входит в поток и отмечена как внешняя для него: { $r }
check-decision-needs-valid-step = Для решения нужен действительный ID шага
check-map-has-no-steps = На карте ещё нет шагов
check-role-agent-can-only = Роль { $id }: агентом может быть только codex, claude или gemini
check-role-hand-over-document = Роль { $id }: документа передачи { $brief } не существует
check-project-project-name-missing = Нет project (имени проекта)
check-code-root-doesn-t = Корня кода не существует: { $root }
check-module-id-can-use = ID модуля «{ $id }» может содержать только строчные буквы, цифры и дефисы
check-module-id-used-twice = ID модуля { $id } используется дважды
check-module-has-no-name = У модуля { $id } нет имени
check-stage-id-must-be = ID раздела «{ $sid }» должен состоять из одной или двух заглавных букв
check-stage-id-used-twice = ID раздела { $sid } используется дважды
check-stage-has-no-name = У раздела { $sid } нет имени
check-stage-s-isn-t = { $k } { $shown } раздела { $sid } нет в { $group }
check-step-id-must-start = ID шага «{ $id }» должен начинаться с буквы своего раздела { $sid }, за которой идёт число
check-step-id-used-twice = ID шага { $id } используется дважды
check-step-id-retired-can = ID шага { $id } выведен из употребления, повторно использовать его нельзя
check-has-no = У { $id } нет { $k }
check-has-no-code-location = У { $id } нет места в коде (code)
check-module-which-refers-isn = Модуля { $mid }, на который ссылается { $id }, нет в modules
check-in-isn-t-stage = { $end } «{ $id }» в { $k } — не ID раздела, шага или модуля
check-module-s-via-isn = via «{ $v }» модуля { $id } — не ID модуля
check-history-entry-needs-object = Записи истории нужны объект и список ID
check-in-change-record-isn = { $id } из записи об изменении { $txt } нет на карте
check-module = Модуль { $id }
check-settings-source-outside-source = settings_source вне корня исходников: { $file }
check-file-in-settings-source = Файла из settings_source не существует: { $file }
check-setting-can-t-be = { $id }: настройка { $k } не найдена в { $files }
check-incomplete = Проверка карты не завершена
check-source-changed = Во время проверки файлы изменились. Сохраните изменения и повторите проверку.
check-structure-check-passed-older =
    Проверка структуры пройдена. Старые места в коде проверяются совместимым способом; непроверенные якоря смотрите командой anchors status.
    {""}
check-map-code-don-t =
    Карта и код не совпадают:
    {""}

## Map updates (service)
update-text = { $label }: { $shown }
update-cleared = { $label }: (очищено)
update-name = Имя
update-where = Где
update-handoff = Передача
update-handoff-note = Заметка о передаче
update-tag = Метка
update-what-does-now = Что делает сейчас
update-subheading = Подзаголовок
update-what-does = Что делает
update-group = Группа
update-project-name = Название проекта
update-one-line-summary = Краткое описание
update-text-2 = { $text } { $text2 }: { $steps ->
    [one] { $steps } шаг
    [few] { $steps } шага
    [many] { $steps } шагов
   *[other] { $steps } шага
}{ $as_bool }
update-main-path = {" "}(основной путь)
update-text-3 = { $count ->
    [one] { $count } связь
    [few] { $count } связи
    [many] { $count } связей
   *[other] { $count } связи
}, { $count2 ->
    [one] { $count2 } цикл
    [few] { $count2 } цикла
    [many] { $count2 } циклов
   *[other] { $count2 } цикла
}, { $count3 ->
    [one] { $count3 } выход
    [few] { $count3 } выхода
    [many] { $count3 } выходов
   *[other] { $count3 } выхода
}; { $modules ->
    [one] { $modules } интерфейс
    [few] { $modules } интерфейса
    [many] { $modules } интерфейсов
   *[other] { $modules } интерфейса
}
update-new-stage = Новый раздел { $text } «{ $text2 }»
update-stage-renumbered-as = Раздел { $text } «{ $text2 }» перенумерован в { $text3 }
update-order-steps-in-stage = Изменился порядок шагов в разделе { $text } «{ $text2 }»
update-stage-changed = Раздел { $text } «{ $text2 }»: изменилось { $k }
update-stage-removed = Раздел { $text } «{ $text2 }» удалён
update-new-step-in-stage = Новый шаг «{ $text }» в разделе { $sid }, код { $key }
update-step-moved-from-stage = Шаг «{ $text }» перенесён из раздела { $was_sid } «{ $stage_name }» в раздел { $sid } «{ $stage_name2 }»
update-step-code-locations-changed = Шаг «{ $text }»: изменились места в коде
update-step-interfaces-used-changed = Шаг «{ $text }»: изменились используемые интерфейсы
update-step-removed-was-in = Шаг «{ $text }» удалён (был в разделе { $sid })
update-new-interface = Новый интерфейс «{ $text }»
update-interface-how-s-recognized = Интерфейс «{ $text }»: изменилось, как он распознаётся или через что проходит
update-interface-removed = Интерфейс «{ $text }» удалён
update-links = Связи
update-loops = Циклы
update-exits = Выходы
update-lanes = Дорожки
update-systems = Системы
update-start = Начало
update-changed = Изменилось: { $label }
update-text-4 = { $more ->
    [one] ещё { $more }
    [few] ещё { $more }
    [many] ещё { $more }
   *[other] ещё { $more }
}
update-how-stages-steps-are = Как расположены разделы и шаги
update-map-s-name-summary = Название и описание карты
update-stage-name-description = Раздел { $text } «{ $text2 }»: название и описание
update-step-name-description = Шаг { $text } «{ $text2 }»: название и описание
update-interface-name-description = Интерфейс «{ $text }»: название и описание
update-map-update-isn-t = Обновление карты — не карта
update-stage-no-longer-on = Этого раздела больше нет на карте
update-stage-no-longer-in = Этого раздела больше нет в обновлении карты
update-step-no-longer-in = Этого шага больше нет в обновлении карты
update-step-no-longer-on = Этого шага больше нет на карте
update-interface-no-longer-in = Этого интерфейса больше нет в обновлении карты
update-interface-no-longer-on = Этого интерфейса больше нет на карте
update-map-update-entry-isn = Эта запись обновления карты не распознана

## Library: proposal
proposal-each-difference-needs-object = Каждому различию нужен объект
proposal-difference-key-has-spaces = В ключе различия есть пробелы в начале или в конце
proposal-map-change-has-operation = В изменении карты { $key } есть нераспознанная операция или содержимое
proposal-id-has-spaces-at = В ID есть пробелы в начале или в конце
proposal-in-use-or-retired = { $id } занят или выведен из употребления
proposal-isn-t-valid-stage = { $id } — недействительный ID раздела или шага
proposal-new-step-needs-code = Новому шагу нужно место в коде
proposal-not-valid-module-id = Недействительный ID модуля
proposal-code-location-must-be = Место в коде должно быть внутри корня исходников
proposal-step-can-t-be = Шаг { $id } нельзя вывести из употребления
proposal-handoff-refers-stage-doesn = handoff ссылается на несуществующий раздел
proposal-remove-needs-true-or = remove требует true или false
proposal-unknown-kind-flow = Неизвестный вид потока
proposal-several-differences-change-same = Несколько различий меняют один и тот же поток { $slot }
proposal-difference-refers-doesn-t = Различия, на которое оно ссылается, не существует
proposal-retirement-destination-doesn-t = Место, куда выводится шаг, не существует или выведено из употребления
proposal-interface-module-refers-doesn = Модуля интерфейса, на который оно ссылается, не существует
proposal-flow-refers-something-doesn = Поток ссылается на то, что не существует или выведено из употребления
proposal-flow-remove-doesn-t = Удаляемого потока не существует
proposal-proposal-key-missing = Нет ключа предложения
proposal-workspace-path-must-be = Путь рабочей области должен быть в UTF-8
proposal-needs-approve-or-reject = Требуется approve или reject
proposal-map-changed-after-review = Карта изменилась после проверки; проверьте снова
proposal-proposal-s-version-changed = Версия предложения изменилась, или оно уже обработано
proposal-proposal-doesn-t-belong = Предложение не относится к проверенным проекту и рабочей области

## Library: module_edit
module-edit-file-not-found = Файл { $file } не найден
module-edit-outside-source-folder = Вне папки исходников
module-edit-enter-full-symbol-name = Введите полное имя символа: { $raw }
module-edit-outside-worktree = Вне worktree
module-edit-repo-only-for-checking = --repo только для проверки и просмотра. Чтобы добавить модуль, выберите карту для записи через --map.
module-edit-module-added = Модуль { $trim } добавлен
module-edit-module-id-must-start = ID модуля должен начинаться со строчной буквы или цифры и содержать только строчные буквы, цифры и дефисы.
module-edit-map-already-has-id = На карте уже есть ID { $id }; выберите другой ID модуля.
module-edit-module-id-retired-use = ID модуля { $id } выведен из употребления; используйте новый ID.
module-edit-related-step-can-t = Связанный шаг { $step } не найден; обновите карту и выберите снова.
module-edit-modules-needs-list = modules требует списка
module-edit-stages-missing = Нет stages
module-edit-nodes-missing = Нет nodes
module-edit-step-not-found = Шаг не найден
module-edit-code-needs-non-empty = code требует непустого текста
module-edit-file-not-found-2 = Файл { $f } не найден
module-edit-choose-function = Выберите функцию
module-edit-outside-source-root = Вне корня исходников
module-edit-function-already-on-map = Функция уже на карте
module-edit-code-reference-missing = Нет ссылки на код
module-edit-function-can-t-be = Функция: { $join } не найдено в { $file } ({ $projection })
module-edit-anchors-needs-list = anchors требует списка
module-edit-new-style-symbol-anchor = Якорю символа нового вида нужна проверка исходника
module-edit-code-needs-list = code требует списка
module-edit-excluded-functions-needs-list = excluded_functions требует списка

## Library: worktree/external
worktree-external-map-was-changed-again = Карту снова изменили после слияния
worktree-external-map-backup-from-before = Резервную копию карты до слияния не удаётся проверить
worktree-external-map-backup-from-before-2 = Резервную копию карты до слияния не удаётся прочитать
worktree-external-original-map-s-binding = Привязку исходной карты не удаётся проверить
worktree-external-map-backup-from-before-3 = Резервная копия карты до слияния не совпадает с записью распределения
worktree-external-external-map-can-t = Внешнюю карту не удаётся заблокировать
worktree-external-map-from-before-revert = Карту до отката не удаётся отложить
worktree-external-restoring-map-backup-can = Восстановление резервной копии карты не удаётся подготовить
worktree-external-map-backup-can-t = Резервную копию карты не удаётся восстановить
worktree-external-restored-map-can-t = Восстановленную карту не удаётся проверить
worktree-external-restored-map-s-content = Содержимое восстановленной карты нужно проверить снова
worktree-external-map-folder-missing = Нет папки карты
worktree-external-external-map-changed-during = Внешняя карта изменилась во время сравнения
worktree-external-map-difference-output-missing = Нет вывода различий карты
worktree-external-external-map-comparison-failed = Сравнение внешней карты не удалось, или её содержимое изменилось
worktree-external-map-name-missing = Нет имени карты
worktree-external-external-map-s-binding = Привязка внешней карты изменилась
worktree-external-external-map-s-review = Лист проверки внешней карты устарел; проверьте снова
worktree-external-external-map-s-content = Содержимое внешней карты не совпадает с подтверждением
worktree-external-original-map-changed-before = Исходная карта изменилась до сохранения

## Library: board
board-archmap-task-root-must = ARCHMAP_TASK_ROOT должен быть абсолютным путём
board-task-folder-can-t = Папку задачи нельзя использовать
board-task-folder-must-be = Папка задачи должна быть вне исходной рабочей области
board-dispatch-lock-path-out = Путь блокировки распределения выходит за границы
board-another-dispatch-review-being = Подтверждается другая проверка распределения; попробуйте снова: { $e }
board-waiting-for-phase-start = Ждёт начала фазы
board-run-state-recorded-current = Состояние запуска записано; текущий процесс его не проверял
board-self-reported-activity-current = Активность со слов агента; текущий процесс её не проверял
board-task-map-missing = Нет карты задачи
board-task-workspace-missing = Нет рабочей области задачи
board-task-folder-can-t-2 = Папку задачи не удаётся прочитать: { $e }
board-task-folder-can-t-3 = К папке задачи нет доступа: { $e }
board-task-entry-can-t = Запись задачи не удаётся прочитать: { $e }
board-text = { $id }: { $e }
board-task-folder-s-link = Ссылка папки задачи выходит за границы
board-task-metadata-out-bounds = Метаданные задачи выходят за границы
board-task-map-isn-t = Карта задачи не в записанном worktree
board-task-round-file-out = Файл раунда задачи выходит за границы

## Library: context
context-bytes = { $label } { $bytes } байт
context-what-would-be-sent = Отправка заняла бы { $total } байт — больше предела в { $LIMIT } байт ({ $breakdown }). Выберите меньше шагов или файлов и попробуйте снова.
context-attachment-looks-like-holds = Похоже, во вложении «{ $join }» есть секрет; подтвердите перед отправкой.
context-text = », «
context-untitled = Без названия
context-selected-map-steps-are = Выбранные шаги карты больше недействительны
context-text-2 = { $direction } от { $from } · { $id } { $title }
context-attachment = { $label } (вложение { $index })
context-attachment-can-t-be = Вложение «{ $label }» не удаётся прочитать: { $error }

## Library: map_edit
map-edit-path-can-t-be = Путь нельзя записать в UTF-8
map-edit-user-data-folder-can = Папка пользовательских данных не найдена
map-edit-workspace-mismatch-task-bound = WORKSPACE_MISMATCH: задача привязана только к своему worktree
map-edit-workspace-mismatch-edit-commands = WORKSPACE_MISMATCH: команды правки привязаны только к карте текущей задачи
map-edit-workspace-mismatch-only-task = WORKSPACE_MISMATCH: записывать можно только карту задачи
map-edit-needs-non-empty-text = { $label } требует непустого текста
map-edit-needs-list-text = { $label } требует списка текстов
map-edit-map-needs-object = Карте нужен объект
map-edit-history-needs-list = history требует списка
map-edit-question-already-has-another = У вопроса уже есть другой ответ
map-edit-map-was-switched-or = Карту переключили или изменили; откройте её снова
map-edit-map-path-has-no = У пути карты нет родительской папки
map-edit-map-changed-while-editing = Карта изменилась во время правки

## Library: proposal/approval
proposal-approval-task-map-missing = Нет карты задачи
proposal-approval-task-worktree-missing = Нет worktree задачи
proposal-approval-approval-record-from-current = Запись об одобрении из текущей рабочей области не найдена
proposal-approval-proposal-has-newer-version = У предложения есть более новая версия, или его отозвали; проверьте его снова
proposal-approval-do-difference-doesn-t = Различие пункта списка дел не совпадает с исходным одобренным пунктом
proposal-approval-do-target-doesn-t = Цель пункта списка дел не совпадает с одобренной областью
proposal-approval-map-has-no-stages = На карте нет разделов
proposal-approval-object-or-its-stage = Объект или его раздел не совпадает
proposal-approval-differs-from-what-was = { $field } отличается от одобренного
proposal-approval-approved-relation-missing = Нет одобренной связи { $field } { $text }
proposal-approval-step-still-in-use = Шаг ещё используется, или место, куда он выводится, не совпадает
proposal-approval-stage-handoff-doesn-t = Передача раздела не совпадает
proposal-approval-flow-differs-from-what = Поток отличается от одобренного
proposal-approval-unknown-approval-operation = Неизвестная операция одобрения
proposal-approval-checked = Проверено

## Library: anchors
anchors-source-check-didn-t = Проверка исходника не нашла файл
anchors-settings-format-has-no = Для формата настроек нет адаптера
anchors-setting-repeated-or-doesn = Настройка повторяется или не существует
anchors-checked-file-location-or = Проверены место файла или ключ настройки
anchors-not-enough-coverage-confirm = Недостаточно покрытия, чтобы подтвердить определение
anchors-several-definitions-match = Подходят несколько определений
anchors-candidate-has-no-separate = У кандидата нет отдельного доказательства переноса или переименования
anchors-original-signature-gone-overload = Исходной сигнатуры больше нет; нужно подтвердить, какая это перегрузка
anchors-language-or-fingerprint-version = Язык или версия отпечатка не совпадают
anchors-fingerprint-baseline-used-missing = Нет отпечатка, который использовала базовая точка
anchors-only-definition-was-found = Найдено только определение; совпадение реализации не подтверждено
anchors-checked-against-definition-available = Проверено по определению и доступным отпечаткам
anchors-older-code-location-not = { $c } · старое место в коде, ещё не перенесено
anchors-anchors-must-be-array = anchors должен быть массивом
anchors-repeated-anchor-or-code = Повторяющийся якорь, или code противоречит проекции якорей

## Library: evidence
evidence-workspace-file-can-t = Файл рабочей области не найден
evidence-needs-non-empty-text = { $key } требует непустого текста
evidence-junit-xml-isn-t = JUnit XML составлен неверно: { $e }
evidence-needs-junit-testsuite-testsuites = Нужен JUnit testsuite/testsuites
evidence-testcase-name-needs-non = testcase.name требует непустого текста
evidence-evidence-file-doesn-t = Файла доказательства не существует
evidence-interface-module-doesn-t = Модуля интерфейса не существует
evidence-not-valid-kind-evidence = Недействительный вид доказательства
evidence-source-changed-while-reading = Исходник изменился во время чтения доказательства
evidence-map-changed-check-module = Карта изменилась; проверьте модуль снова.
evidence-question-isn-t-in = Вопроса нет в этой рабочей области
evidence-decision-record-can-t = Запись о решении не найдена

## Library: worktree
worktree-dispatch-needs-clean-git = Для распределения нужна чистая рабочая область Git; сначала зафиксируйте изменения или уберите их в stash.
worktree-git-operation-in-progress = Операция Git ещё не завершена ({ $state }). Проверьте состояние с помощью git status.
worktree-needs-root-folder-git = Нужна корневая папка рабочей области Git
worktree-external-name-collision = Имя изменённого файла @external-map в репозитории совпадает с меткой внешней карты. Оставьте этот файл без изменений в этой задаче.
worktree-map-isn-t-committed = Карта не зафиксирована в Git
worktree-task-folder-must-be = Папка задачи должна быть вне рабочей области
worktree-git-path-too-long = Git для Windows не может открыть рабочее дерево по этому пути. Выберите более короткий путь к папке данных задач.
worktree-map-path-has-no = У пути карты нет имени файла
worktree-original-branch-changed-during = Исходная ветка изменилась во время распределения; worktree сохранён в { $folder }
worktree-git-snapshot-failed = Снимок Git не удался: { $from_utf8_lossy }
worktree-task-folder-path-isn = Путь папки задачи не в UTF-8
worktree-not-valid-git-object = Недействительный ID объекта Git

## Library: preview
preview-proposal-s-target-stage = Целевого раздела предложения не существует
preview-nodes-needs-list = nodes требует списка
preview-flow-needs-list = Потоку нужен список
preview-unknown-proposal-operation = Неизвестная операция предложения
preview-task-map-path-missing = Нет пути карты задачи
preview-approved-proposal-version-can = Одобренная версия предложения не найдена
preview-file-has-no-function = В этом файле нет определения функции, которое можно проверить
preview-static-call-graph-covers = Статический граф вызовов охватывает не всё; диспетчеризации во время выполнения и внешних определений может не быть
preview-preview-includes-unknown-id = В предпросмотре есть неизвестный ID

## Library: repo_group/git
repo-group-git-already-exists-choose-another = { $into } уже существует; выберите другую папку.
repo-group-git-branch-name-isn-t = Имя ветки неверное.
repo-group-git-git-can-t-be = Git не найден: { $e }
repo-group-git-cloning-didn-t-succeed = Клонирование не удалось: { $from_utf8_lossy }
repo-group-git-checking-for-updates-didn = Проверка обновлений не удалась: { $from_utf8_lossy }
repo-group-git-git-s-answer-can = Ответ Git не удаётся прочитать: { $counts }
repo-group-git-you-have-uncommitted-changes = У вас есть незафиксированные изменения; зафиксируйте их перед получением.
repo-group-git-branch-has-no-remote = У этой ветки нет удалённой ветки, поэтому получать неоткуда.
repo-group-git-both-sides-have-new = С обеих сторон новые коммиты; слейте их в Git. Автоматическое слияние не выполняется.

## Library: board/native
board-native-task-record-out-bounds = Запись задачи выходит за границы
board-native-original-map-path-missing = Нет пути исходной карты
board-native-worktree-path-missing = Нет пути worktree
board-native-task-worktree-or-map = Worktree или карта задачи выходят за границы
board-native-not-valid-task-number = Недействительный номер задачи
board-native-dispatch-number-or-role = Номер распределения или запись роли недействительны

## Library: overlay
overlay-outside-agent = Внешний агент
overlay-works-in-workspace-as = Работает в этой рабочей области (со слов агента)
overlay-active-in-workspace = Активен в этой рабочей области
overlay-has-open-question-waiting = Есть открытый вопрос, ждёт подтверждения

## Library: repo_group/system
repo-group-system-maybe = Возможно: { $kind } { $key }
repo-group-system-system-map = Карта системы
repo-group-system-system-map-links-between = Карта системы из { $parts_count ->
    [one] { $parts_count } репозитория
    [few] { $parts_count } репозиториев
    [many] { $parts_count } репозиториев
   *[other] { $parts_count } репозитория
}: { $join }. Связи между репозиториями выведены из кода; отмеченные «Возможно» не точны.

## Library: agents/catalog
agents-catalog-model-list-too-large = Список моделей слишком большой
agents-catalog-looking-up-model-list = Не удалось получить список моделей { $status }
agents-catalog-claude-didn-t-answer = Claude не ответил на запрос управления моделью
agents-catalog-model-list-isn-t = Список моделей в неверном формате
agents-catalog-client-returned-no-models = Клиент не вернул ни одной модели для выбора

## Library: app_state
app-state-older-version-s-data = Папка данных старой версии должна быть абсолютным путём
app-state-older-version-s-local = Локальная папка данных старой версии не найдена
app-state-older-project-preferences-need = Старым настройкам проекта нужен объект JSON
app-state-older-recent-projects-list = Старый список недавних проектов недействителен

## Library: lib
lib-workspace-mismatch-source-folder = WORKSPACE_MISMATCH: папка исходников вне привязанного worktree

## Library: agents/mod
agents-confinement-not-contained = Изоляция Codex не прошла проверку на этом компьютере, поэтому ничего не было запущено ({ $mode }: { $seen }). Обновите Codex и повторите попытку. В Linux также убедитесь, что система разрешает Codex использовать изоляцию bubblewrap.
agents-confinement-not-stopped = Coevon не удалось подтвердить на этом компьютере, что остановка завершает и программы, оставшиеся в фоне, поэтому ничего не было запущено. Обновите Codex и повторите попытку.
agents-mod-role-uses-read-only = Эта роль использует доступ к worktree только для чтения
agents-mod-external-task-map-must = Внешняя карта задачи должна быть копией фоновой службы в собственной папке задачи

## Library: change_diff/batch
change-diff-batch-git-path-incomplete = Путь Git неполный
change-diff-batch-new-path-rename-missing = Нет нового пути переименования

## Library: anchors/confirm
anchors-confirm-chosen-anchor-couldn-t = Выбранный якорь не удалось проверить

## Library: anchors/bind
anchors-bind-enter-full-symbol-name = Введите полное имя символа

## Library: redact
redact-credentials-hidden = [учётные данные скрыты]

## Library: repo_group/file
repo-group-file-repository = Репозиторий

## Library: repo_group/compare
repo-group-compare-step-no-longer-on = Этого шага больше нет на карте.

## Library: change_diff
change-diff-parsing-was-cancelled = Разбор отменён

## Library: assembly/take
assembly-take-isn-t-on-map = { $id } нет на карте

## Library: assembly/plan
assembly-plan-new-project-s-map = Карта нового проекта в неверном формате
assembly-plan-there-s-no-such = Такого раздела нет
assembly-plan-only-ways-use-are = Использовать можно только так: как есть, с переработкой или только для справки
assembly-plan-new-project-s-map-2 = На карте нового проекта нет { $step }
assembly-plan-wasn-t-added-from = { $step } не был добавлен из другого репозитория

# Team collaboration
menu-team = Командная работа
nav-team = Команда
nav-team-tip = Настройка команды и запуски
collab-config = Настройка команды
collab-runs = Запуски
collab-template = Шаблон
collab-template-plan = Планирование + реализация + проверка
collab-template-lead = Руководитель + два исполнителя
collab-template-cross = Реализация + перекрёстная проверка
collab-template-solo = Один участник
collab-apply = Применить шаблон
collab-replace = Заменить команду?
collab-replace-said = Это заменит команду и несохранённые изменения.
collab-import = Импорт команды
collab-export = Экспорт команды
collab-save = Сохранить команду
collab-validate = Проверить настройки
collab-add-member = Добавить участника
collab-add-edge = Добавить связь
collab-member = Участник
collab-name = Имя
collab-role = Описание роли
collab-role-plan = Планирование и итоги
collab-role-implement = Реализация
collab-role-review = Проверка
collab-role-second = Вторая задача
collab-client = Агент
collab-model = Модель
collab-effort = Уровень рассуждения
collab-default = По умолчанию
collab-permission = Доступ
collab-ro = Только чтение
collab-ws = Может изменять
collab-read-only-reason = Claude и Antigravity работают только на чтение и видят лишь предоставленные им материалы; только Codex может изменять файлы в изолированной копии.
collab-allow = Разрешённые пути (по одному на строку)
collab-deny = Запрещённые пути (по одному на строку)
collab-maxseconds = Лимит времени (секунды)
collab-maxtokens = Лимит токенов (необязательно)
collab-maxactions = Лимит действий (необязательно)
collab-entry = Вход
collab-set-entry = Сделать входом
collab-delete-member = Удалить участника
collab-map-scope = Использовать выбор на карте
collab-relation = Тип связи
collab-from = От
collab-to = К
collab-assign = Назначение
collab-handoff = Передача
collab-review = Проверка
collab-rework = Доработка
collab-reverse = Развернуть
collab-delete-edge = Удалить связь
team-send = Передать команде

# Team validation and runs
collab-issue-empty = Поле не может быть пустым.
collab-issue-scope = Участнику с записью нужен хотя бы один незапрещённый путь.
collab-issue-positive = Лимит должен быть положительным.
collab-issue-path = Используйте относительные пути или шаблоны.
collab-issue-unreachable = Участник недостижим от входа; добавьте связь.
collab-issue-member = Выберите существующего участника.
collab-issue-writer = От входа должен быть достижим участник с записью.
collab-issue-edge = Связь не может вести к себе или дублироваться.
collab-issue-review = Участнику необходима связь проверки.
collab-issue-invalid = Проверьте отмеченные поля команды.
collab-file-error = Не удалось прочитать или записать файл команды.
collab-no-runs = Запусков пока нет
collab-ready = Подготовка
collab-running = Выполняется
collab-awaitingconfirmation = Ожидает подтверждения
collab-merging = Слияние
collab-merged = Слито
collab-blocked = Заблокировано
collab-failed = Ошибка
collab-stopped = Остановлено
collab-stop = Остановить
collab-merge = Слить…
collab-merge-confirm = Подтвердить слияние?
collab-merge-said = Предлагаемые изменения попадут в вашу ветку только после подтверждения.
collab-accepted = Принятые изменения
collab-rejected = Изменения вне области отклонены
collab-directory-changed = Рабочая копия изменилась во время запуска
collab-pair-limit = Лимит возвратов достигнут; задача возвращена
collab-usage = Расход
collab-input-tokens = Входные токены
collab-output-tokens = Выходные токены
collab-unknown = Неизвестно
collab-hidden = (скрыто)
collab-summary = Изменения кандидата
collab-map-steps = Затронутые шаги карты

# Team error messages
collab-team-client-unavailable = Этот агент недоступен: он не установлен, не выполнен вход или не пройдены проверки.
collab-team-config-invalid = Неверные настройки команды
collab-team-disabled = Командная работа отключена
collab-team-busy = Команда занята другой операцией
collab-team-brief-empty = Выберите задачи или введите задание
collab-team-project-required = Сначала откройте проект
collab-team-candidate-moved = Кандидат изменился; проверьте снова
collab-team-checkout-dirty = Есть незавершённые изменения; слияние отклонено
collab-team-confirmation-mismatch = Подтверждение устарело; подтвердите снова
collab-team-target-moved = Целевая ветка изменилась; слияние отклонено
collab-team-not-awaiting-confirmation = Запуск не ожидает подтверждения
collab-team-action-limit = Достигнут лимит действий
collab-team-token-limit = Достигнут лимит токенов
collab-team-member-timeout = Достигнут лимит времени участника
collab-team-deadline = Достигнут лимит времени команды
collab-team-handoff-limit = Достигнут лимит передач
collab-team-pair-limit = Достигнут лимит возвратов
collab-team-stopped = Запуск остановлен
collab-team-agent-blocked = Участник заблокирован
collab-team-agent-error = Ошибка выполнения участника
collab-team-agent-failed = Участник не выполнил задачу
collab-team-handoff-invalid = Неверная передача
collab-team-route-invalid = Передача не соответствует связям команды
collab-team-review-required = Изменения требуют проверки
collab-team-interrupted = Запуск прерван
collab-team-git-error = Ошибка операции с репозиторием
collab-team-io-error = Не удалось прочитать или записать данные
collab-team-store-error = Ошибка хранения данных команды
collab-team-isolation-unverified = Не удалось подтвердить изоляцию рабочей копии; работа не началась.
collab-team-round-changed = Рабочая копия раунда неожиданно изменилась
collab-team-session-mismatch = Участник не смог продолжить предыдущую работу.
collab-team-state-invalid = Состояние запуска не допускает действие
collab-team-redacted = Содержимое скрыто
collab-team-server = Служба команды не выполнила действие

# Team editing feedback
collab-run-label = Запуск
collab-require-review = Обязательная проверка после работы
collab-saved = Команда сохранена

# Team timeline
collab-selected-run = Выбранный запуск
collab-seconds = Секунды
collab-actions = Действия

# Team rounds
collab-round = Раунд

# Team file export
collab-save-before-export = Сохраните команду перед экспортом.

# Template member names
collab-name-lead = Планировщик
collab-name-implement = Исполнитель
collab-name-review = Проверяющий
collab-name-second = Второй исполнитель

# Team returned work
collab-returned = Работа возвращена участнику

collab-merge-accept = Подтвердить слияние

collab-project-storage = Команды сохраняются отдельно для каждого проекта в данных приложения, а не в репозитории.

collab-issue-member-id = Участник повторяется или не распознан; добавьте его снова.

collab-issue-version = Эта настройка команды создана в неподдерживаемой версии.

collab-issue-worktree = Работать нужно в изолированной копии.

collab-issue-confirmation = Перед слиянием требуется подтверждение пользователя.

collab-issue-file = Не удалось прочитать файл настройки команды.

collab-issue-field = Содержимое или формат поля неверны.

collab-send-title = Передать команде?

collab-send-confirm = Подтвердить и начать

collab-send-members = Участники команды для этого запуска

collab-send-brief = Предпросмотр задания

collab-send-branch = Команда работает в отдельной ветке. Ваша ветка изменится только после подтверждения слияния.

collab-send-cost = Этот запуск расходует ваш лимит агентов.

collab-send-changed = Проект или команда изменились. Проверьте и подтвердите снова.

collab-round-task = Задача раунда

collab-round-handoff = Кому и зачем передана работа

collab-round-result = Результат раунда

collab-round-title = Раунд { $number } · { $name } ({ $agent })
collab-team-config-changed = Команда изменилась. Проверьте и подтвердите снова.
collab-round-return-task = Подвести итоги работы и вернуть результат
collab-discarded = Отброшен
collab-discard = Отбросить…
collab-discard-confirm = Отбросить этот запуск?
collab-discard-details = Ветка задачи и рабочие копии этого запуска будут удалены вместе с их незафиксированными изменениями. Запись о запуске, события и патчи для изменений за пределами разрешённой области сохранятся.
collab-discard-accept = Отбросить запуск
collab-discard-dirty = При удалении в рабочей копии были незафиксированные изменения.

# 收尾一：审图修正（界面）
flow-module-link = { $how } { $module }
flow-verb-receive = принимает
flow-verb-read = читает
flow-verb-write = пишет
flow-verb-configure = настраивает
flow-verb-use = использует
flow-verb-interrupt = по прерыванию от
section-summary = { $name }: { $summary }
section-collapse = свернуть
section-expand = развернуть
section-tip = { $summary } ({ $action })
section-tip-shortcut = { $summary } ({ $action }, Alt+{ $number })
decision-review-phase = Принять эту фазу
review-method-manual = Принять вручную
legend-loop = Цикл
search-short = Поиск
selection-ask-button = Спросить
unit-byte = Б
unit-kb = КБ
unit-mb = МБ
neighbour-none = Нет
neighbour-no-previous = Нет предыдущего шага
neighbour-no-next = Нет следующего шага
model-effort-phrase = глубина { $name }
delivery-note-delivered = Сдано
delivery-note-pending = Ещё не сдано
review-evidence-passed = Пройдено
review-evidence-returned = Возвращено
tests-none = Нет
acceptance-none = Нет
redline-passed = Пройдено
redline-expired = Устарело
test-expired = Устарело
phase-delivered-awaiting-review = Сдано, ждёт приёмки
redlines-all-passed = { $total ->
    [1] Пройдена
    [one] Все { $total } пройдены
    [few] Все { $total } пройдены
    [many] Все { $total } пройдены
   *[other] Все { $total } пройдены
}
redlines-count-passed = Пройдено { $passed } из { $total }
changed-files-outside = { $files }, есть выход за пределы
role-name-frontend = Фронтенд
role-name-design = Дизайн
pin-breakdown = Закрепить технический разбор, чтобы он не сворачивался при открытии других вкладок
pane-toggle-name = Правая панель: свойства и чат
pane-toggle-tip = Правая панель: свойства и чат (Ctrl+I)
redline-failed = Не пройдено
redline-unverified = Не проверено
decision-start-phase = Можно запустить эту фазу

first-map-context-startup = инициализация
first-map-step-startup = Вызывается при запуске через { $macro }
first-map-step-registered = Регистрируется через { $member } для вызова извне
first-map-step-assigned = Присваивается полю { $field } в функции { $owner }
first-map-step-armed = Настраивается через { $macro } в функции { $owner }
first-map-step-armed-top = Настраивается через { $macro } на уровне файла
first-map-step-armed-by = Настраивается через { $macro }
first-map-step-armed-unnamed = Регистрируется как функция обратного вызова

first-map-step-handed-via = Получает управление от { $owner } через { $via }
first-map-step-handed-argument = Передаётся как аргумент в { $via } внутри { $owner }
first-map-step-handed-value = Передаётся как указатель на функцию в { $owner }
drill-hands-to = Передаёт управление функциям
drill-handed-from = Получает управление от
first-map-step-exported = Экспортируется через { $macro }. В проекте вызовы не найдены

drill-no-direct-caller = Прямые вызовы этой функции не найдены
drill-no-direct-callee = Нет прямых вызовов из этой функции
drill-handoff-via = через { $via }
drill-handoff-guess = Возможная цель по типу
drill-handoff-lines = Пунктир обозначает передачу управления
drill-handoff-counts = Источники передачи { $from ->
    [one] { $from } функция
    [few] { $from } функции
    [many] { $from } функций
   *[other] { $from } функции
} · цели передачи { $to ->
    [one] { $to } функция
    [few] { $to } функции
    [many] { $to } функций
   *[other] { $to } функции
}
drill-handoff-pointer = Указатель на функцию
drill-direct-lines = Сплошные линии обозначают вызовы
drill-by-type = По типу
drill-type-lines = Точечные линии обозначают возможную передачу управления по типу
drill-unreviewed-links = Связи выведены из кода и пока не проверены
drill-brief-function = Функция

signals-title = Диагностика
signals-input = Стек, URL, надпись, ошибка или ключ состояния
signals-help = Пустой запрос покажет риски. Вместо 7 дней можно задать число коммитов. Анализ локальный. Удалите личные данные.
signals-week = 7 дней
signals-window = От 1 до 500 коммитов без слияний
signals-find = Найти пути
signals-focus = Проверить выбор
signals-clear = Скрыть слой
signals-pin = На карту
signals-noise = Внешние кадры
signals-count = Файлы { $files } · Места { $nodes } · Внешние кадры { $noise }
signals-legend = Красный — стек, зелёный — изменения файла, жёлтый — возможный пропуск, фиолетовый — риск. Пунктир означает гипотезу.
signals-nogit = История Git недоступна.
signals-history = Коммитов { $count }. Исключено массовых правок { $bulk }.
signals-limited = Неполные данные. Проверьте код.
signals-missing = Возможный пропуск · Изменено → Проверить
signals-empty = Совпадений нет. Укажите путь и строку или сократите текст.
signals-state = Общее состояние · Запись и чтение
signals-read = Чтение
signals-write = Запись
signals-recent = Коммиты файла
signals-emptycatch = Пустой обработчик исключения
signals-resource = Захватов больше, чем освобождений. Проверьте владельца.
signals-earlyexit = Ранний выход может пропустить освобождение ресурсов
signals-untested = Тестов не видно · Вызывающие функции
signals-candidate = Совпадение имени
signals-frame = Следующий кадр
signals-shared = Общее состояние
signals-emit = Отправка события
signals-on = Приём события
signals-publish = Публикация
signals-subscribe = Подписка
signals-api = Маршрут API
signals-request = Запрос
signals-page = Страница
signals-event = Событие
signals-topic = Тема
signals-env = Переменная окружения
signals-message = Межпроцессное сообщение
signals-probe = Изолированная проверка · Выберите функции ниже
signals-watch = Записать вход и выход
signals-program = Полный путь к Python или Node.js
signals-entry = Сценарий относительно репозитория
signals-consent = Только доверенный код в чистом репозитории. До 30 с в изоляции. Значения могут содержать личные данные. Копия удаляется автоматически.
signals-required = Выберите 1–16 функций и укажите оба пути.
signals-run = Подтвердить и запустить в изоляции
signals-success = Успешно, копия удалена · Наблюдения
signals-failed = Ошибка, копия удалена · Наблюдения
signals-missed = Нет данных о возврате или исключении

boundary-title = Граничные тесты
boundary-select = Удерживайте Shift и выделите мышью функции для проверки
boundary-help = Выберите от 1 до 16 функций. Проверяются отрицательные числа, ноль, допустимые null и границы типов без сценария воспроизведения.
boundary-summary = Всего · Успешно { $passed } · Сбоев { $failed } · Проверить { $review } · Не запущено { $blocked }
boundary-cleaned = Временные копии удалены
boundary-generator-local = Создано локально
boundary-generator-empty = Агент не добавил тестов. Использованы локальные правила.
boundary-generator-fallback = Агент недоступен или ответ некорректен. Использованы локальные правила.
boundary-generator-agent = Тесты или ожидаемые результаты от агента
boundary-input = Вход
boundary-expected = Ожидалось
boundary-actual = Получено
boundary-failed = Сбой
boundary-passed = Успешно
boundary-review = Проверить
boundary-blocked = Не запущено
boundary-negative = Отрицательное число
boundary-zero = Ноль
boundary-null = Null
boundary-minimum = Минимум
boundary-maximum = Максимум
boundary-cases = Другие тесты
boundary-unsupported = Доступны функции модулей Python и Node.js, простые целочисленные функции C/C++ и Rust и преобразования IIO rescale. Несовместимые сигнатуры, перегрузки и чувствительные имена пропускаются.
boundary-git = Сначала проанализируйте проект Git хотя бы с одним коммитом.
boundary-skipped = Нет подходящих функций
boundary-compare = Сравнить поведение с родительским коммитом
boundary-agent = Запросить у агента тесты и ожидаемые результаты
boundary-provider = Код проекта будет передан выбранной модели. Могут расходоваться кредиты. Снимите флажок для локальной генерации.
boundary-local = Модель чата не выбрана. Используются локальные правила.
boundary-runtime = Интерпретаторы и компиляторы · автоопределение или выбор
boundary-consent = Используйте доверенный репозиторий без изменений. Лимит на каждую сборку или запуск — 30 с. Результаты могут содержать личные данные.
boundary-count = Выберите от 1 до 16 функций.
boundary-running = Создание и запуск тестов с последующей автоматической очисткой…
boundary-run = Создать и запустить тесты
boundary-basis-previous = Родительский коммит
boundary-basis-agent = Ожидание агента, требуется проверка
boundary-basis-type = Объявленный тип результата
boundary-basis-test = Проверка в существующем тесте
boundary-basis-unknown = Нет независимого критерия. Записан только фактический результат.
boundary-error-runtime = Интерпретатор не найден. Выберите его вручную.
boundary-error-load = Не удалось загрузить функцию или модуль. Проверьте зависимости.
boundary-error-timeout = Превышено время вызова
boundary-error-output = Результат отсутствует или некорректен
boundary-extra = Тест агента
boundary-skip-count = Пропущено функций { $count }
boundary-native = Для C/C++ нужен Clang, для Rust — rustc. Проверяются знаки, переполнение и деление на ноль. Преобразования IIO запускаются без доступа к устройствам.
boundary-tools = Выберите python, node, clang, clang++ или rustc.
boundary-basis-checked = Граничная проверка. Уточните допустимые входные данные.
boundary-basis-iio = Правила преобразования IIO · независимый целочисленный расчёт
boundary-guarded = Обработать данные без необработанных исключений и арифметических ошибок
boundary-positive = Положительное число
boundary-minneg = Минимум и −1
boundary-product = Максимум и 2
boundary-fixed = Масштаб с фиксированной точкой
boundary-sign = Смена знака
boundary-divzero = Деление на ноль
boundary-overflow = Целочисленное переполнение
boundary-conversion = Циклическое переполнение или преобразование, нужна проверка
boundary-shift = Недопустимый сдвиг
boundary-nullaccess = Разыменование нулевого указателя
boundary-panic = Необработанное исключение
boundary-error-clang = Clang не найден. Выберите clang.
boundary-error-rustc = Компилятор Rust не найден. Выберите rustc.
boundary-error-compile = Ошибка сборки. Проверьте зависимости, заголовки и версию компилятора.
boundary-error-link = Ошибка компоновки. Проверьте Windows SDK, среду C и компоновщик.
boundary-error-process = Процесс тестирования неожиданно завершился
boundary-signs = Комбинации знаков
boundary-guard-count = Ошибок при проверке защиты — { $count }. Проверьте допустимый диапазон входных данных.

## Command line on macOS and Linux
paths-not-absolute = В { $name } нужен абсолютный путь (начинающийся с /).
paths-no-home = Не найдена домашняя папка. Задайте HOME или укажите в COEVON_HOME папку, где Coevon будет хранить свои файлы.
paths-cannot-create = Не удалось создать папку { $path }: { $error }
cbm-no-build = Для этой платформы ({ $platform }) у Coevon нет средства чтения кода, поэтому здесь код не читается. Поддерживаются macOS (arm64, x86_64), Linux (x86_64, arm64) и Windows (x64).
cbm-missing = Средство чтения кода (CBM { $platform } 0.9.0) не найдено; оно должно находиться здесь: { $path }. Укажите путь к нему в COEVON_CBM или запустите установку снова: { $install }
cbm-not-executable = Средство чтения кода { $path } (CBM { $platform } 0.9.0) не запускается: у файла нет права на выполнение. Выдайте его командой chmod +x или запустите установку снова: { $install }
cbm-unverified = { $path } — не то средство чтения кода, которое закреплено в Coevon (CBM { $platform } 0.9.0), поэтому из соображений безопасности оно не запускалось. Если задана переменная COEVON_CBM или ARCHMAP_CBM, удалите её или укажите в ней закреплённое средство чтения; иначе запустите установку снова: { $install }
open-no-browser = Не удалось открыть браузер. Откройте страницу карты в браузере: { $path }

## Shared page (the offline map build --html writes)
viewer-app-name = Карта архитектуры
viewer-title = { $project } — карта архитектуры
viewer-search-placeholder = Поиск шагов, интерфейсов, файлов и функций
viewer-search-source-placeholder = Поиск по именам файлов и путям папок
viewer-search = Поиск
viewer-keys = Сочетания клавиш
viewer-pane-toggle = Показать или скрыть панель свойств
viewer-pane = Панель свойств
viewer-views = Представления
viewer-commands = Команды
viewer-source = Папки исходного кода
viewer-functions = Функции
viewer-close = Закрыть
viewer-splitter = Изменить ширину панели свойств
viewer-properties = Свойства
viewer-pane-close = Закрыть панель свойств
viewer-zoom-out = Уменьшить
viewer-zoom = Масштаб
viewer-zoom-in = Увеличить
viewer-canvas-label = Холст карты: перетаскивайте для прокрутки, Ctrl+колесо — масштаб
viewer-copy-blocked = Браузер не разрешил копирование. Полный текст есть в предпросмотре справа — скопируйте его оттуда.
viewer-nav-toggle = Развернуть или свернуть навигацию
viewer-flow-sub = { $counts } в порядке выполнения
viewer-graph-sub = Все связи между разделами, шагами и интерфейсами
viewer-no-modules-yet = Интерфейсы ещё не импортированы
viewer-changes-sub-list = В списке изменений { $count ->
    [one] { $count } пункт
    [few] { $count } пункта
    [many] { $count } пунктов
   *[other] { $count } пункта
}
viewer-changes-sub-history = { $count ->
    [one] { $count } недавнее изменение
    [few] { $count } недавних изменения
    [many] { $count } недавних изменений
   *[other] { $count } недавнего изменения
}
viewer-n-stages = { $count ->
    [one] { $count } раздел
    [few] { $count } раздела
    [many] { $count } разделов
   *[other] { $count } раздела
}
viewer-n-steps = { $count ->
    [one] { $count } шаг
    [few] { $count } шага
    [many] { $count } шагов
   *[other] { $count } шага
}
viewer-n-modules = { $count ->
    [one] { $count } интерфейс
    [few] { $count } интерфейса
    [many] { $count } интерфейсов
   *[other] { $count } интерфейса
}
viewer-n-mods = { $count ->
    [one] { $count } модуль
    [few] { $count } модуля
    [many] { $count } модулей
   *[other] { $count } модуля
}
viewer-n-interfaces = { $count ->
    [one] { $count } интерфейс
    [few] { $count } интерфейса
    [many] { $count } интерфейсов
   *[other] { $count } интерфейса
}
viewer-n-interfaces-short = { $count ->
    [one] { $count } интерфейс
    [few] { $count } интерфейса
    [many] { $count } интерфейсов
   *[other] { $count } интерфейса
}
viewer-n-files = { $count ->
    [one] { $count } файл
    [few] { $count } файла
    [many] { $count } файлов
   *[other] { $count } файла
}
viewer-n-dirs = { $count ->
    [one] { $count } папка
    [few] { $count } папки
    [many] { $count } папок
   *[other] { $count } папки
}
viewer-n-items = { $count ->
    [one] { $count } элемент
    [few] { $count } элемента
    [many] { $count } элементов
   *[other] { $count } элемента
}
viewer-n-functions = { $count ->
    [one] { $count } функция
    [few] { $count } функции
    [many] { $count } функций
   *[other] { $count } функции
}
viewer-functions-found = { $count ->
    [one] { $count } функция
    [few] { $count } функции
    [many] { $count } функций
   *[other] { $count } функции
}
viewer-n-hops = { $count ->
    [one] { $count } переход
    [few] { $count } перехода
    [many] { $count } переходов
   *[other] { $count } перехода
}
viewer-n-pins = { $count ->
    [one] { $count } вывод
    [few] { $count } вывода
    [many] { $count } выводов
   *[other] { $count } вывода
}
viewer-n-selected = Выбрано: { $count ->
    [one] { $count } элемент
    [few] { $count } элемента
    [many] { $count } элементов
   *[other] { $count } элемента
}
viewer-selected = Выбрано: { $label } ({ $count ->
    [one] { $count } элемент
    [few] { $count } элемента
    [many] { $count } элементов
   *[other] { $count } элемента
})
viewer-nothing-selected = Ничего не выбрано
viewer-not-tracing = Трассировка выключена
viewer-downstream-n = Вниз по потоку: { $count ->
    [one] { $count } место
    [few] { $count } места
    [many] { $count } мест
   *[other] { $count } места
}
viewer-upstream-n = Вверх по потоку: { $count ->
    [one] { $count } место
    [few] { $count } места
    [many] { $count } мест
   *[other] { $count } места
}
viewer-code-version = Код { $version }
viewer-back-to-overview = Назад к обзору исходного кода
viewer-source-root = Корень исходного кода
viewer-open-flow = Открыть поток
viewer-downstream = Вниз по потоку
viewer-downstream-tip = Трассировать вниз: на что повлияет изменение здесь
viewer-upstream = Вверх по потоку
viewer-upstream-tip = Трассировать вверх: откуда берутся его данные и условия
viewer-clear = Сбросить
viewer-clear-tip = Сбросить выбор, трассировку и поиск
viewer-hide-overview = Скрыть обзор
viewer-show-overview = Показать обзор
viewer-fit = Вписать в окно
viewer-collapse-stages = Свернуть по разделам
viewer-interface-modules = Интерфейсы
viewer-all-edges = Все связи
viewer-all-edges-tip = Обычно связи между шагами и интерфейсами бледные
viewer-copy-all = Скопировать всё ({ $count })
viewer-copy-all-tip = Скопировать весь список изменений для агента
viewer-clear-list = Очистить список
viewer-add-to-list = Добавить в список
viewer-add-to-list-tip = Поместить выбранное и описанное изменение в список изменений
viewer-copy-order = Скопировать заявку на изменение
viewer-main-path = Основной путь: { $path }
viewer-hands-over = , передаёт { $what }
viewer-semi = ;{" "}
viewer-colon = :{" "}
viewer-paren = ({ $text })
viewer-jump-to = Перейти к { $name }
viewer-main-path-overview = Обзор основного пути
viewer-main-path-legend = Каждая полоса — линия выполнения; на стрелках — то, что передаётся; красный пунктир — циклы
viewer-select-stage = Весь раздел
viewer-select-stage-tip = Выбрать все шаги этого раздела
viewer-open-stage-functions = Показать функции этого раздела
viewer-uses-modules = Использует интерфейсы: { $names }
viewer-exit = Выход: { $exit }
viewer-side-and-base = Побочные пути и основа
viewer-group-other = Прочее
viewer-no-steps = На карте ещё нет шагов.
viewer-graph-label = Карта: { $counts }
viewer-stage-steps = { $steps }: { $titles }
viewer-name-kind = { $name } ({ $kind })
viewer-no-modules-title = Интерфейсов пока нет
viewer-no-modules-how = Попросите агента выполнить { $command }, чтобы импортировать их из CubeMX, манифеста расширения или плагина, package.json и т. п., или впишите их вручную по результатам { $scan }.
viewer-import-target = папка проекта или файл конфигурации
viewer-irq = IRQ { $priorities }
viewer-used-in-steps = Используется в { $count ->
    [one] { $count } шаге
    [few] { $count } шагах
    [many] { $count } шагах
   *[other] { $count } шага
}
viewer-not-linked = Не связан с шагами
viewer-pin-table = Все выводы
viewer-col-pin = Вывод
viewer-col-signal = Сигнал
viewer-col-label = Метка
viewer-col-module = Модуль
viewer-col-mode = Режим
viewer-sort-hint = нажмите на заголовок столбца, чтобы отсортировать
viewer-change-list = Список изменений
viewer-list-empty = Список пуст
viewer-list-empty-how = Выберите место в «Потоке», на «Карте» или в «Интерфейсах», опишите изменение и нажмите «Добавить в список».
viewer-list-empty-how-2 = Когда наберётся несколько, скопируйте их здесь все сразу для агента.
viewer-item-note = Пояснение к пункту { $n }
viewer-goals = Цели: { $goals }
viewer-move-up = Вверх
viewer-move-down = Вниз
viewer-remove = Убрать
viewer-remove-tip = Убрать этот пункт
viewer-copy-whole-list = Скопировать весь список ({ $count ->
    [one] { $count } пункт
    [few] { $count } пункта
    [many] { $count } пунктов
   *[other] { $count } пункта
})
viewer-recent-changes = Недавние изменения
viewer-history-empty = Изменив код, агент запускает coevon record; запись появится здесь, а затронутые шаги на карте будут помечены «изменён».
viewer-recent-mark = изменён
viewer-folder-path = Путь к текущей папке
viewer-prev-page = Предыдущая страница
viewer-next-page = Следующая страница
viewer-source-no-match = Подходящих файлов и папок нет.
viewer-search-results = Результаты поиска
viewer-root-files = Файлы в корне
viewer-browse-by-map = Обзор по группам карты
viewer-file-distribution = Распределение файлов
viewer-treemap-hint = Площадь — число файлов с учётом вложенных папок · нажмите на блок, чтобы открыть папку
viewer-files-here = Файлы здесь
viewer-treemap-label = Древовидная карта файлов по папкам
viewer-open-submap = Открыть карту подсистемы
viewer-file-path = Путь к файлу
viewer-relative-path = Относительный путь
viewer-copy-relative-path = Скопировать относительный путь
viewer-copied-relative-path = Относительный путь скопирован
viewer-copy-path-blocked = Браузер не разрешил копирование; выделите путь к файлу и скопируйте его вручную.
viewer-back-to-folder = Назад к папке
viewer-up-one-level = На уровень выше
viewer-top-folders = Папки верхнего уровня
viewer-subfolders = Вложенные папки
viewer-files = Файлы
viewer-pick-something = Выберите шаг или интерфейс
viewer-pick-how = Shift выделяет шаги подряд, Ctrl добавляет их по одному.
viewer-pick-how-2 = Правый щелчок — трассировка, копирование и добавление в список.
viewer-interface-module = Интерфейс
viewer-remove-id = Убрать { $id }
viewer-remove-from-selection = Убрать из выбора
viewer-prop-code = Код
viewer-prop-state = Состояние
viewer-prop-timing = Тайминг
viewer-prop-settings = Настройки
viewer-prop-records = Записи
viewer-auto-found = Найдено автоматически: { $at }
viewer-written-in-map = Указано в карте
viewer-prop-config = Конфигурация
viewer-prop-irq = Прерывания
viewer-irq-priority = вытеснение { $priority }
viewer-irq-sub = подприоритет { $sub }
viewer-prop-via = Через
viewer-prop-used-by = Используется в
viewer-prop-match = Имена, по которым его узнают
viewer-prev-step = Предыдущий шаг
viewer-before-this = Перед этой частью
viewer-next-step = Следующий шаг
viewer-after-this = После этой части
viewer-reach = Охват
viewer-reach-sub = по потокам данных и управления
viewer-how-to-change = Как изменить
viewer-goals-label = Цели
viewer-note-placeholder = Что сейчас не так и каким это должно стать (можно оставить пустым и дописать после копирования)
viewer-change-order = Заявка на изменение
viewer-goals-pick = Цели (можно несколько)
viewer-note = Пояснение
viewer-copy-order-tip = Скопировать для агента
viewer-add-to-list-later = Собрать несколько и передать вместе
viewer-preview = Предпросмотр
viewer-copied-order = Заявка на изменение скопирована; вставьте её агенту.
viewer-added-to-list = Добавлено в список изменений ({ $count ->
    [one] { $count } пункт
    [few] { $count } пункта
    [many] { $count } пунктов
   *[other] { $count } пункта
}). Скопируйте всё сразу в «Изменениях».
viewer-copied-list = Весь список изменений скопирован ({ $count ->
    [one] { $count } пункт
    [few] { $count } пункта
    [many] { $count } пунктов
   *[other] { $count } пункта
}).
viewer-open-functions = Показать функции
viewer-trace-down = Трассировать вниз по потоку
viewer-trace-up = Трассировать вверх по потоку
viewer-add-to-change-list = Добавить в список изменений
viewer-copy-ids = Скопировать номера
viewer-copied = Скопировано: { $text }
viewer-copy-code-locations = Скопировать места в коде
viewer-copied-code-locations = Места в коде скопированы
viewer-copy-code-location = Скопировать место в коде
viewer-copy-x = Скопировать { $text }
viewer-show-in-flow = Показать в «Потоке»
viewer-show-in-modules = Показать в «Интерфейсах»
viewer-show-in-graph = Показать на «Карте»
viewer-select-whole-stage = Выбрать весь раздел
viewer-key-esc = Сбросить поиск, трассировку и выбор; закрыть меню
viewer-key-move = Переход между шагами
viewer-key-range-keys = Shift+стрелки / Shift+щелчок
viewer-key-range = Выбрать шаги подряд
viewer-key-add-keys = Ctrl+щелчок / Ctrl+пробел
viewer-key-add = Добавлять по одному
viewer-key-trace = Трассировать вниз / вверх
viewer-copy-whole-change-list = Скопировать весь список изменений
viewer-key-f6 = Переход между навигацией, содержимым и панелью свойств
viewer-key-menu-keys = Shift+F10 / клавиша меню
viewer-key-menu = Контекстное меню
viewer-key-pan-keys = Карта: перетаскивание / колесо
viewer-key-pan = Прокрутка
viewer-key-zoom-keys = Карта: Ctrl+колесо, + / -, 0
viewer-key-zoom = Масштаб, вписать в окно
viewer-key-drill-in-keys = Двойной щелчок по шагу
viewer-key-drill-in = Показать функции шага
viewer-key-drill-up = На уровень выше в представлении функций
viewer-drill-inferred = выведено из кода
viewer-drill-near = функций много: на этой странице только функции с карты и их ближайшие вызывающие и вызываемые
viewer-drill-path = Положение в представлении функций
viewer-crumb-map = Карта
viewer-back = На уровень выше
viewer-copy-location = Скопировать место
viewer-called-from-n = Вызывается из { $count ->
    [one] { $count } места
    [few] { $count } мест
    [many] { $count } мест
   *[other] { $count } места
}
viewer-calls-n = вызывает { $count ->
    [one] { $count } функцию
    [few] { $count } функции
    [many] { $count } функций
   *[other] { $count } функции
}
viewer-shared-helpers = { $count ->
    [one] { $count } общая вспомогательная функция
    [few] { $count } общие вспомогательные функции
    [many] { $count } общих вспомогательных функций
   *[other] { $count } общей вспомогательной функции
}: вызываются из многих мест, поэтому свёрнуты
viewer-show-more = Показать ещё { $count }
viewer-not-in-page = Ещё { $count } нет на этой странице
viewer-more-not-drawn = Ещё { $count } не нарисовано.
viewer-stage-more = В этом разделе ещё { $count ->
    [one] { $count } функция не нарисована
    [few] { $count } функции не нарисованы
    [many] { $count } функций не нарисовано
   *[other] { $count } функции не нарисованы
}; войдите в один из его шагов, чтобы увидеть все его функции.
viewer-step-no-functions = У этого шага нет места в коде с точностью до функции.
viewer-whole-file = Весь файл
viewer-whole-file-n = Весь файл · { $count ->
    [one] { $count } функция
    [few] { $count } функции
    [many] { $count } функций
   *[other] { $count } функции
}
viewer-file-more = В этом файле ещё { $count ->
    [one] { $count } функция не нарисована
    [few] { $count } функции не нарисованы
    [many] { $count } функций не нарисовано
   *[other] { $count } функции не нарисованы
}; до них можно дойти через вызывающие их функции.
viewer-function-gone = На этой странице такого места нет; возможно, код изменился.
viewer-belongs-to = Её шаги
viewer-copy-fn-order-tip = Скопировать заявку на изменение этой функции, чтобы вставить агенту
viewer-lines-note = Линии — это вызовы, выведенные из кода; их никто не проверял.
viewer-open-step-functions = Показать функции этого шага
viewer-first-n = показаны первые { $count }
viewer-drill-landing = Выберите раздел или шаг, чтобы увидеть его функции
viewer-drill-landing-hint = Можно также дважды щёлкнуть по шагу в «Потоке» или ввести имя функции в поиске.

## Command line: MCP in any project, connecting agents
mcp-open-a-project = Coevon не видит проекта: { $folder } — это ваша домашняя папка или корень диска, их Coevon не рисует. Откройте агента в папке проекта или добавьте к coevon mcp в его настройках MCP параметр --repo с папкой проекта.
mcp-folder-missing = Папка проекта не найдена: { $folder }
mcp-task-elsewhere = Этот агент выполняет задачу и может смотреть только worktree этой задачи, но --repo указывает на { $folder }.
mcp-draft-note = Эта карта только что нарисована по коду. Она не сохранена, и в этом сеансе её можно только просматривать. Запустите coevon map в проекте, чтобы сохранить её и открыть в браузере.
mcp-draft-tools = (У этого проекта ещё нет карты: первый вызов нарисует её по коду, на это уходит от нескольких секунд до минуты; в этом сеансе её можно только просматривать.)
mcp-draft-read-only = У этого проекта нет сохранённой карты, поэтому в этом сеансе её можно только просматривать: без записей, вопросов и предложений. Запустите coevon map в проекте, чтобы сохранить карту, и подключите Coevon заново.
mcp-draft-no-place = Негде хранить карту, нарисованную по коду: { $problem }
mcp-config-scope-unsupported = Пока поддерживается только --scope user (ваши собственные пользовательские настройки), а не { $scope }.
mcp-config-no-program = Coevon не может определить, где находится его собственная программа, поэтому не может записать её в настройки.
mcp-config-not-utf8 = В пути к программе coevon, { $path }, есть символы, которые нельзя записать в файлы настроек.
mcp-config-plan-set = Coevon будет подключён к этим агентам:
mcp-config-plan-remove = Coevon будет удалён из этих агентов:
mcp-config-missing = Не найден на этом компьютере; пропущен
mcp-config-same = Уже подключён; менять нечего
mcp-config-nothing-to-remove = Записи coevon нет; удалять нечего
mcp-config-file = Файл: { $path }
mcp-config-runs = Команда: { $command }
mcp-config-manual = Coevon не может выполнить эти команды за вас. Выполните их в терминале:
mcp-config-now = Сейчас: { $entry }
mcp-config-now-none = Сейчас: записи coevon нет
mcp-config-now-unknown = Сейчас: его настройки не удаётся прочитать
mcp-config-becomes = Станет: { $entry }
mcp-config-becomes-none = Станет: записи coevon нет
mcp-config-codex-no-folder = Папки настроек Codex { $path } ещё нет. Запустите Codex один раз, затем снова запустите coevon mcp-config.
mcp-config-not-json = { $path } — не строгий JSON (возможно, в нём есть комментарии), поэтому Coevon его не меняет. Добавьте запись coevon в mcpServers сами.
mcp-config-not-object = { $path } не похож на настройки Cursor (верхний уровень и mcpServers должны быть объектами JSON), поэтому Coevon его не меняет.
mcp-config-not-toml = { $path } — не тот TOML, который Coevon может прочитать (или его mcp_servers — не таблица), поэтому Coevon его не меняет. Сначала исправьте его или добавьте раздел coevon сами.
mcp-config-cannot-read = Не удаётся прочитать { $path }: { $problem }
mcp-config-cannot-write = Не удалось записать { $path }: { $problem }
mcp-config-not-text = это не текстовый файл
mcp-config-broken-link = { $path } — ссылка на файл, которого нет, поэтому Coevon его не меняет.
mcp-config-ask = Внести эти изменения? [Y/n]
mcp-config-nothing-changed = Ничего не изменено.
mcp-config-not-terminal = Здесь нет терминала для подтверждения, поэтому ничего не изменено. Чтобы внести изменения, запустите команду снова с --yes или добавьте настройки выше сами.
mcp-config-done = { $client }: подключено.
mcp-config-done-same = { $client }: уже подключено; ничего не изменено.
mcp-config-removed = { $client }: coevon удалён.
mcp-config-removed-none = { $client }: записи coevon нет; удалять нечего.
mcp-config-skipped = { $client }: не найден на этом компьютере; пропущен.
mcp-config-do-yourself = { $client }: Coevon не может выполнить эти команды за вас. Выполните их в терминале:
mcp-config-left = { $client }: { $why }
mcp-config-claude-failed = Claude Code не принял настройку: { $problem }
mcp-config-backup = Прежний файл сохранён в { $path }
mcp-config-restart = Перезапустите этих агентов (или начните новый сеанс), чтобы пользоваться Coevon в любом проекте.
mcp-config-none-found = На этом компьютере не найдены ни Claude Code, ни Codex, ни Cursor. Запустите coevon mcp-config --print и добавьте выведенное сами.
mcp-config-some-failed = Настройки некоторых агентов изменить не удалось; подробности выше.
mcp-config-legacy-hint = Выше — конфигурация MCP для карты этого проекта. Чтобы подключить Claude Code, Codex и Cursor к Coevon, выполните: coevon mcp-config --client all

## Command line: pages that go down to functions
build-drill-unavailable = Не удалось прочитать функции и вызовы, поэтому эта страница не идёт глубже шагов. { $problem }
build-drill-included = На странице { $count ->
    [one] { $count } функция
    [few] { $count } функции
    [many] { $count } функций
   *[other] { $count } функции
} и вызовы между ними: от шага можно дойти до любой функции.

## Командная строка: от папки к её карте одной командой (coevon map)
oneshot-unknown-language = Языка интерфейса «{ $lang }» нет. Выберите один из: zh-CN, en, fr, es, ru, ar.
oneshot-not-a-folder = Папки { $path } нет. Чтобы построить карту папки, укажите её: coevon map путь/к/проекту. Остальные команды — в coevon --help.
oneshot-too-broad = { $path } — это ваша домашняя папка, папка над ней или корень диска: в ней гораздо больше одного проекта. Постройте карту папки проекта, например: coevon map путь/к/проекту. Чтобы всё же построить карту этой папки, добавьте --full.
oneshot-out-not-folder = { $path } — это файл; для --out нужна папка.
oneshot-no-place = Coevon не знает, где хранить карту. { $problem }Укажите папку через --out <папка>.
oneshot-place-in-repo = Папка для карты { $path } пересекается с этим репозиторием, а Coevon никогда не пишет в репозиторий. Укажите в COEVON_MAPS папку вне его или задайте папку через --out <папка>.
oneshot-out-in-repo = { $path } находится внутри этого репозитория, а Coevon никогда не пишет в репозиторий. Укажите через --out папку вне его или уберите --out, чтобы использовать папку, где Coevon хранит карты.
oneshot-kept-unreadable = Карту, сохранённую для этой папки ({ $path }), не удаётся прочитать. Добавьте --refresh, чтобы построить новую; старый файл останется рядом.
oneshot-map-unreadable = Не удаётся прочитать карту { $path }: { $problem }
oneshot-map-code-elsewhere = По карте её код находится в { $root }, но этого места нет в { $folder }, поэтому страница показывает карту как есть, не читая и не проверяя код.
oneshot-using-repo-map = Используется собственная карта репозитория, docs/arch-map.json
oneshot-repo-map-not-redrawn = Собственная карта репозитория никогда не перестраивается, поэтому --refresh к ней не применяется; она использована как есть.
oneshot-using-kept-map = Используется карта, сохранённая для этой папки: в ней могут быть изменения человека или агента. Чтобы построить её заново по коду, добавьте --refresh (текущая карта останется рядом).
oneshot-kept-backup = Прежняя карта сохранена как { $path }.
oneshot-large = Репозиторий слишком велик, чтобы прочитать весь его код сразу, поэтому карта — обзор папок. Чтобы увидеть часть подробно, постройте карту подпапки, например: coevon map { $example }. Чтобы прочитать всё, добавьте --full.
oneshot-large-no-drill = Репозиторий слишком велик, чтобы прочитать все его функции сразу, поэтому страница не идёт глубже шагов. Добавьте --full, чтобы включить их.
oneshot-no-reader = Средство чтения кода недоступно, поэтому карта — обзор папок без функций. { $problem }
oneshot-no-code = Здесь не нашлось кода, который можно нанести на карту как функции (возможно, это только тесты, примеры или язык, незнакомый средству чтения кода), поэтому карта — обзор папок.
oneshot-problems = Карта и код расходятся { $count ->
    [one] в { $count } месте
    [few] в { $count } местах
    [many] в { $count } местах
   *[other] в { $count } места
}; страница показывает карту как есть:
oneshot-problems-more = …и ещё { $count }
oneshot-stage-counting = Подсчёт файлов
oneshot-stage-page = Создание страницы
oneshot-done = { $project }: { $stages ->
    [one] { $stages } раздел
    [few] { $stages } раздела
    [many] { $stages } разделов
   *[other] { $stages } раздела
}, { $steps ->
    [one] { $steps } шаг
    [few] { $steps } шага
    [many] { $steps } шагов
   *[other] { $steps } шага
}, { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
}, { $seconds } с. Страница: { $path }
oneshot-done-overview = Обзор папок { $project }: { $stages ->
    [one] { $stages } раздел
    [few] { $stages } раздела
    [many] { $stages } разделов
   *[other] { $stages } раздела
}, { $steps ->
    [one] { $steps } шаг
    [few] { $steps } шага
    [many] { $steps } шагов
   *[other] { $steps } шага
}, { $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
}, { $seconds } с. Страница: { $path }
oneshot-page-drawing = Строится карта { $project }…
oneshot-page-drawing-note = Как только карта будет готова, эта страница превратится в неё.
oneshot-page-stopped = Построение карты { $project } остановлено
oneshot-page-stopped-note = Запустите coevon map ещё раз, чтобы построить её.
oneshot-page-failed = Не удалось построить карту { $project }

## coevon trace, coevon report
trace-need = Укажите в кавычках, что пошло не так: coevon trace "сообщение об ошибке или URL". Стек или журнал передайте через стандартный ввод, например: coevon trace - < error.log
trace-brief-title = Проблема в { $project }:
trace-brief-ask = Сначала прочитайте эти места, а не ищите по всему проекту. Они получены статическим анализом, поэтому подтвердите причину в коде, прежде чем что-то менять. Затем внесите минимальное исправление и скажите, что изменено и как это проверить.
viewer-found = Поиск причины
viewer-found-sub = От проблемы к её коду
viewer-found-start = Сначала посмотрите здесь
viewer-found-next = Связанный код
viewer-found-links = Как это связано
viewer-found-none = В коде нет совпадений.
viewer-found-none-how = Попробуйте точный текст ошибки, путь URL или строки стека с именами ваших файлов.
viewer-found-mount = Найдено без { $prefix }: похоже, это общий префикс приложения.
viewer-found-template = Совпало с сообщением, изменяемые части которого подставляются при выполнении.
viewer-found-limited = Проверены не все файлы и связи. Возможно, есть и другие.
viewer-found-static = Найдено чтением кода. Ничего не запускалось, поэтому подтвердите причину, прежде чем что-то менять.
viewer-found-step = На карте: { $step }
viewer-found-near = В одном файле с { $step }
viewer-found-recent = { $count ->
    [one] { $count } недавний коммит
    [few] { $count } недавних коммита
    [many] { $count } недавних коммитов
   *[other] { $count } недавнего коммита
}
viewer-found-uncommitted = Изменено, не закоммичено
viewer-found-together = { $changed } изменён. Обычно вместе с ним меняется { $missing }, но не в этот раз.
viewer-found-calls = Вызывает
viewer-found-copy = Скопировать для ИИ
viewer-found-copied = Скопировано. Вставьте в свой ИИ-инструмент.
viewer-found-show = Показать на карте
report-title = Отчёт об изменениях { $project } относительно { $base }
report-nothing = С { $base } ничего не изменилось. Чтобы увидеть уже сделанные коммиты, укажите более ранний, например: coevon report --since HEAD~1
report-no-git = Для отчёта нужен репозиторий Git: по нему Coevon узнаёт, что изменилось.
report-no-first-commit = В проекте ещё нет ни одного коммита, сравнивать не с чем. Сделайте первый коммит, и следующие изменения попадут в отчёт.
report-no-commit = Здесь нет коммита { $commit }.
report-allow-outside = { $path } находится вне проекта. Укажите для --allow путь от папки проекта.
report-testing = Запускается ваш тест: { $command }
report-test-not-started = Не удалось запустить тест. { $problem }
viewer-report = Отчёт
viewer-report-sub = Что изменено, на что это влияет и что проверено
viewer-report-ok = Изменены только разрешённые файлы, и ваш тест пройден.
viewer-report-look = Проверьте, прежде чем принимать. Ниже есть открытые вопросы.
viewer-report-stop = Пока не принимайте. Смотрите отмеченное ниже.
viewer-report-what = Что изменено
viewer-report-file-changed = Изменён
viewer-report-file-new = Новый
viewer-report-file-deleted = Удалён
viewer-report-affects = На что это может повлиять
viewer-report-uses = использует { $name }
viewer-report-affects-none = Других функций, вызывающих изменённый код, не найдено. Вызовы, определяемые при выполнении, могут быть пропущены.
viewer-report-unread = Функции не удалось прочитать, поэтому влияние неизвестно.
viewer-report-scope = Изменены только разрешённые файлы?
viewer-report-scope-in = { $count ->
    [one] Да. Изменён { $count } файл, он разрешён.
    [few] Да. Изменены { $count } файла, все разрешены.
    [many] Да. Изменены { $count } файлов, все разрешены.
   *[other] Да. Изменено { $count } файла, все разрешены.
}
viewer-report-scope-out = { $count ->
    [one] Нет. Изменён { $count } файл вне разрешённых:
    [few] Нет. Изменены { $count } файла вне разрешённых:
    [many] Нет. Изменены { $count } файлов вне разрешённых:
   *[other] Нет. Изменено { $count } файла вне разрешённых:
}
viewer-report-scope-none = Ограничение не задано, поэтому судить нельзя. Добавьте --allow с файлом или папкой.
viewer-report-scope-stale = Сохранённое ограничение больше не соответствует карте, поэтому судить нельзя. Выберите разрешённые функции заново.
viewer-report-split-index = Версии этих файлов в индексе и рабочей папке различаются. Тесты проверяют рабочую копию. Перед коммитом проверьте изменения в индексе.
viewer-report-test = Тест пройден?
viewer-report-test-none = Тест не запускался, поэтому ничто не доказывает, что всё работает. Добавьте --test "команда теста".
viewer-report-test-ok = Пройден: { $command } ({ $seconds } с)
viewer-report-test-bad = Не пройден: { $command } (код выхода { $code })
viewer-report-try = Проверьте сами
viewer-report-try-routes = Эти адреса выполняют изменённый код. Откройте страницу, где они используются, и повторите действие:
viewer-report-try-none = Откройте приложение и один раз повторите то, о чём просили. Затем обновите страницу и убедитесь, что результат сохранился.
viewer-report-static = Составлено по Git и коду, без модели ИИ. Отчёт не судит, делает ли изменение то, что вы хотели.
viewer-report-copy = Скопировать отчёт
viewer-report-copied = Отчёт скопирован.
viewer-report-scope-setup = Настройка Coevon добавляет инструкции, хуки и карту. Если вы только что её выполнили, закоммитьте эти файлы, и они больше не появятся в списке.
guard-blocked = Заблокировано. Эта правка не разрешена.
guard-locked = Файл закрыт: { $file }
guard-allowed = Разрешено только: { $scope }
guard-protected = Файлы правил и карту открыть нельзя
guard-unreadable = Не удалось прочитать список разрешённых файлов
guard-changed = Карта или проект изменились. Выберите заново, что можно менять.
guard-patch = Не удалось проверить все пути в патче
guard-only-edit = Можно менять только выбранные файлы. Создавать, удалять и перемещать файлы нельзя.
guard-event = Не удалось проверить инструмент и файл
guard-outside = Путь находится вне этой рабочей папки
guard-none = Ещё не выбрано, что можно менять
commit-blocked = { $count ->
    [one] Коммит остановлен. { $count } файл вне разрешённых:
    [few] Коммит остановлен. { $count } файла вне разрешённых:
   *[other] Коммит остановлен. { $count } файлов вне разрешённых:
}
commit-how = Попросите ИИ вернуть эти файлы или сами выберите заново, что можно менять: coevon init --agents --allow
commit-no-map = Карты Coevon больше нет, поэтому коммит не проверялся.
finish-title = Отчёт Coevon: { $verdict }
finish-files = { $count ->
    [one] Изменён { $count } файл.
    [few] Изменены { $count } файла.
   *[other] Изменено { $count } файлов.
}
finish-test = Ваш тест: { $result }
finish-no-test = Тест не запускался.
finish-during-test = Эти файлы изменились во время теста. Оставшиеся изменения будут проверены при следующей остановке.
finish-page = Полный отчёт: { $path }
finish-failed = Coevon не смог составить отчёт: { $problem }
finish-too-long = для этого проекта это заняло слишком много времени. Запустите coevon report сами.
guide-agent-commit-taken = В проекте уже есть своя проверка коммитов ({ $path }). Coevon её не менял. Чтобы добавить и эту, впишите туда строку ниже и повторите команду без --commits:
    { $line }
finish-in = Все они разрешены.
finish-out = { $count ->
    [one] { $count } файл вне разрешённых:
    [few] { $count } файла вне разрешённых:
   *[other] { $count } файлов вне разрешённых:
}
viewer-blocked-connected = Заблокировано, но связано с разрешёнными файлами: возможно, рамки слишком узкие
viewer-blocked-other = Заблокировано, прямой связи с разрешёнными файлами нет: возможно, инструмент отклонился от задачи
viewer-blocked-edit = Правка
viewer-blocked-create = Создание
viewer-blocked-delete = Удаление
viewer-blocked-move = Перемещение
viewer-blocked-times = Попыток: { $count }
viewer-blocked-via = Связь через { $name }
viewer-blocked-note = Защита записывает, какой файл инструмент хотел изменить. Причину инструмент не сообщает. Связи взяты из кода и карты, поэтому проверьте файл, прежде чем разрешать.
viewer-report-no-change = Ни один файл не изменён.
blocked-title = Заблокированные правки
blocked-files = Файлов: { $count }. Связаны с разрешёнными: { $connected }
blocked-allow = Разрешить этот файл
blocked-allow-tip = Добавляет только этот файл, начиная со следующей правки инструмента. Он разрешён, пока вы не выберете функции для правки заново.
blocked-allowed = Теперь можно менять { $file }.
viewer-widened-title = Явно разрешённые файлы
blocked-reason-placeholder = Причина разрешения (необязательно, видна в отчётах)
blocked-reason-invalid = Укажите причину одной строкой до 240 символов или пропустите её.
blocked-source-cli = Командная строка
blocked-source-desktop = Приложение для компьютера
blocked-actor = Локальная учётная запись { $name }
blocked-prior-edits = Заблокировано правок до разрешения: { $count } ({ $tools })
blocked-reason = Причина: { $reason }
finish-widened = Явно разрешено файлов: { $count }
blocked-audit-damaged = Часть записей о разрешениях отсутствует или повреждена. Новые разрешения приостановлены. Сохраните копию widened.jsonl и заново выберите функции для правки.
blocked-audit-missing = Файлов в текущих рамках без соответствующей записи о разрешении: { $count }.
blocked-audit-legacy = Старая запись, возможно, из предыдущего набора разрешений
blocked-offer-changed = Изменились рамки, файл или заблокированные правки. Проверьте список и повторите попытку.
blocked-read-failed = Не удалось прочитать локальные записи. Проверьте сохранённые рамки и снова откройте страницу изменений.
guide-commit-in-use = Хук коммита изменён или принадлежит другому рабочему дереву или карте. Coevon оставил его без изменений. Проверьте { $path } перед включением проверки.
finish-state-unreadable = Состояние отчёта не читается или слишком велико. Автотест пропущен. Проверьте finish-state.json или заново настройте отчёты.
finish-config-unreadable = Не удалось прочитать finish.json. Автоматические тесты не запускались. Проверьте настройки отчёта и повторите попытку.
viewer-blocked-unavailable = Правка недоступна. Проверьте, существует ли файл, нет ли ссылки или ошибки в пути.
blocked-log-damaged = Часть записей о блокировках повреждена. Новые разрешения приостановлены. Сохраните копию blocked.jsonl, очистите список блокировок и повторите правку.
map-project-docs-unsafe = Не удалось создать карту. Убедитесь, что docs — обычная папка и путь назначения не перенаправлен.
blocked-clear = Очистить записи
blocked-clear-tip = Удаляет эти записи о блокировках. Рамки не меняются.
blocked-not-offered = Этот файл нельзя разрешить отдельно: { $file }. Выберите функции для правки заново.
finish-blocked = Файлов с заблокированными правками: { $count }. Связаны с разрешёнными: { $connected }

## 各系统自己的说法 · What each system calls things

menu-reveal-files = Показать в папке
menu-reveal-finder = Показать в Finder
tasks-open-in-files = Открыть в файловом менеджере
tasks-open-in-finder = Открыть в Finder
tasks-tests-can-only-run-unix = Тесты запускают одну программу напрямую, без командной оболочки. Команду с конвейерами или && поместите в файл скрипта и укажите его здесь.
engine-installation-incomplete-unix = Установка неполная: нет программы coevon. Переустановите.
host-installation-incomplete-unix = Установка неполная: нет программы coevon-host. Переустановите.
mac-menu-file = Файл
mac-menu-edit = Правка
mac-menu-view = Вид
mac-menu-project = Проект
mac-menu-window = Окно
mac-menu-help = Справка
mac-menu-about = О программе Coevon
mac-menu-services = Службы
mac-menu-hide = Скрыть Coevon
mac-menu-others = Скрыть остальные
mac-menu-all = Показать все
mac-menu-quit = Завершить Coevon
mac-menu-close = Закрыть окно
mac-menu-undo = Отменить
mac-menu-redo = Повторить
mac-menu-cut = Вырезать
mac-menu-copy = Скопировать
mac-menu-paste = Вставить
mac-menu-delete = Удалить
mac-menu-select = Выбрать все
mac-menu-minimize = Свернуть
mac-menu-zoom = Изменить масштаб
mac-language-again = Откройте Coevon снова, чтобы отразить и расположение окна
mac-menu-front = Все окна — на передний план
mac-menu-sidebar = Показать или скрыть боковую панель
mac-menu-decisions = Что ждёт вашего решения
first-map-drafted = Черновик карты готов. Этапы: { $stages }, шаги: { $steps }, исходные файлы: { $files }, доступны из шагов: { $covered }, без функций: { $without }. { $seconds } с
first-map-overviewed = Обзор папок готов. Этапы: { $stages }, шаги: { $steps }, папки: { $folders }, файлы: { $files }. { $seconds } с
setup-name-the-map = Сначала укажите карту проекта: --map <файл>
setup-not-in-a-task = Подключение к инструментам нельзя менять изнутри задачи
setup-path-unsafe = В пути есть символы, небезопасные для команды, поэтому защиту правок установить нельзя
setup-windsurf-apart = Windsurf хранит настройки отдельно для каждого пользователя. Выполните отдельно: coevon connect --client windsurf --apply
