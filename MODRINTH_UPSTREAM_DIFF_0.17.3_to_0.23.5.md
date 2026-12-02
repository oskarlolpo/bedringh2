# Сравнение Modrinth App: базовая версия `v0.17.3` (Bedringh) → актуальная `v0.23.5` (`modrinth/code`)

- **Базовая версия Modrinth App в форке Bedringh:** `0.17.3` (`2026-07-29`, тег `v0.17.3`)
- **Актуальная версия на GitHub (`modrinth/code`):** `0.23.5` (`2026-11-24`, тег `v0.23.5`)
- **Количество обновлений Modrinth App между ними:** `39` версий в `packages/blog/changelog.ts` (`0.17.4` – `0.23.5`) + GitHub-релиз `v0.23.3` (`2026-11-12`, пустой `body` без отдельной записи `app`).
- **Итоговый git diff (`v0.17.3..v0.23.5`) по всему монорепозиторию `modrinth/code`:** **4392** изменённых файлов, **+566550** добавленных строк, **-154445** удалённых строк (чистый прирост **+412105** строк).

---

## 0. Конкретно словами: что добавили, изменили, починили и убрали

### Что добавили (новые функции и модули)

1. **Новая главная страница `Play` и обновление библиотеки (`0.18.0`, `0.18.1`, `0.23.0`):**
   - Страница `Play` заменила старые вкладки `Home` и `Library`.
   - Появился стартовый чек-лист настройки (`Getting started`), кнопка пропуска (`Skip`) на экране создания первой сборки и ручка перетаскивания для изменения размера блока `Jump in` (причём с `0.19.0` она видна постоянно, а в `0.19.0` добавлено и контекстное меню ПКМ для элементов `Jump in`).
   - В библиотеке появились компактный режим отображения (`compact mode`), возвращена сортировка по загрузчику и версии игры, добавлены фильтры по статусу установки (`Install status`) и владельцу (`Owner`), метки `Shared by` на карточках общих сборок, отображение непринятых/неустановленных общих сборок в списке и пакетные действия `Leave` / `Unpublish` при выделении нескольких сборок.
   - Появилась функция **«Скрыть из библиотеки» (`Hide from library`)** — скрытые сборки убираются из `Library` и быстрого переключателя сборок, а вернуть их можно в `Settings > Behavior`.
   - В коде новая библиотека собрана на модулях `apps/app-frontend/src/components/ui/library/use-library.ts` (`+1316`), `library/index.vue` (`+399`), `library/instance-group/index.vue` (`+738`).
2. **Конструктор иконок сборок (`0.18.0`, `0.18.1`, `packages/ui/src/components/base/icon-editor-modal/index.vue` `+494`, `editor-catalog.ts` `+519`):**
   - Встроенный генератор/редактор иконок для инстансов, если нет своей картинки, включая символы загрузчиков и действия редактирования иконки из контекстного меню сборки.
3. **Глобальная галерея скриншотов и встроенный редактор изображений (`0.19.0`, `0.20.0`, `screenshots-page/index.vue` `+1712`, `image-viewer-editor/use-image-editor.ts` `+1700`, `editor.vue` `+581`, `api/instance/screenshots/operations.rs` `+647`):**
   - В боковой панели появилась единая страница всех скриншотов со всех сборок. При желании сборку можно исключить из общей галереи и включить ей локальную вкладку `Screenshots`.
   - Встроен редактор скриншотов (рисование и аннотации, палитра цветов в стиле Modrinth).
4. **Менеджер загрузок (`0.21.0`, `0.21.6`, `0.22.0`, `download-manager/`):**
   - Появилась панель загрузок (`use-download-manager.ts` `+619`, `use-install-job-display.ts` `+434`, `download-manager-bar.vue` `+420`) с прогрессом, скоростью, оставшимся временем, группировкой (активные / завершённые / ошибки) и кнопками **паузы, возобновления и отмены**.
   - В менеджер загрузок также переведены массовые обновления модов (`Update all`) и выгрузка обновлений общих сборок (`Shared instances`) с отображением скорости аплоада.
5. **Дедупликация контента и управление кэшем (`0.21.0`, `packages/app-lib/.../content_store/`):**
   - Раздел **Content storage** в `Resource management`: показывает, сколько места занимают уникальные, общие и неиспользуемые файлы; моды, ресурспаки, шейдеры и датапаки дедуплицируются между сборками.
   - Кнопки и автоочистка неиспользуемых загрузок при превышении лимита (моды, паки, файлы Minecraft, установки Java) и инструмент **«Verify and repair»** для проверки и починки повреждённых/недостающих файлов в `Content storage`.
6. **Новое массовое обновление модов `Update all` (`0.21.6`, `update-all-modal/index.vue` `+741`):**
   - Единое модальное окно в `Content`, где сразу видны все проекты с обновлениями, можно выбрать нужную версию для каждого и прочитать их ченджлоги перед установкой.
7. **Масштабная система синхронизации между сборками (`0.19.0`, `0.19.2`, `0.20.0`, `0.20.1`, `features/settings/syncing/`, `synced_options/`, `synced_packs/`, `synced_servers/`):**
   - Синхронизация **`options.txt`** (игровые настройки сохраняются и применяются согласованно между разными версиями Minecraft, с редактором прямо в лаунчере), **ресурспаков** (общие паки, включённость, порядок загрузки, действия `Sync` / `Desync` и предупреждения об изменениях в других сборках), **истории команд**, **списка серверов** и **креативных хотбаров**.
   - В `Game settings` под распознанными биндами клавиш отображается мод-источник со ссылкой на проект/файл и работает поиск по названию мода или имени файла.
8. **Вкладка настроек `Features` и перенастройка вкладок сборки (`0.19.2`, `0.20.0`):**
   - Отдельная вкладка `Features` в настройках приложения: включение/скрытие вкладок `Files`, `Worlds` и `Screenshots` сразу для всех сборок, переключатель глобальных скриншотов в сайдбаре, лимит `Quick instances` и синхронизация этих настроек между устройствами.
9. **Несколько аккаунтов, друзья и приватность (`0.18.1`, `0.19.0`):**
   - Переключение между несколькими авторизованными аккаунтами Modrinth и возможность пользоваться лаунчером без входа даже при добавленных аккаунтах.
   - Пункт «Add a friend» в меню аккаунта и настройки `Social settings` (ограничение того, кто может слать заявки в друзья, инвайты в общие сборки и инвайты в `Modrinth Hosting`).
   - Синхронизация темы и настроек поведения между устройствами.
10. **Расширение общих сборок (`Shared instances`, `0.22.0`, `0.23.0`, `0.23.2`, `0.23.4`):**
    - Теперь в общие сборки можно включать **любые файлы** (кроме исполняемых), а не только конфиги; лимиты увеличены до **16 384 файлов и 2 ГБ** на версию.
    - В окне `Push update` добавлен индикатор лимита места (`storage allowance meter`), в настройках установки появилась кнопка перепривязки (`relink`) к общей сборке после отключения.
11. **Диагностика, отладка и скины (`0.18.1`, `0.21.7`, `0.21.10`, `0.23.2`, `0.23.4`, `0.23.5`):**
    - Кнопки **«Export debug info»** / debug zip и **«Report ad»** в `Troubleshooting`.
    - В настройках сборки (`Java and memory`, `Window`, `Launch hooks`) добавлены кнопки сброса к значению по умолчанию у каждого параметра, панель **Save / Discard** при несохранённых изменениях и подсказка **рекомендуемой версии Java** под конкретную версию Minecraft.
    - В `0.21.7` на страницу скинов добавлены наборы скинов *Dungeons Hero*, *Dungeons II Hero* и скин *Big Foot* (*Wilderness Bound*); с `0.23.4` превью скинов рендерятся через новый Rust-модуль `packages/modrinth-skin-rendering` (`+4374`) за ~20–30 мс.
    - Добавлены фильтры поиска `Depends on` и `Modpack included content`, клик по многоточию пагинации для перехода на страницу, покрытие переводов на странице языка, а также карточка номинации Create Aeronautic (`0.23.5`) и новые `content disclosures` (`0.17.6`).

### Что изменили и переработали

- **Перенос папки приложения (`0.21.0`, `0.23.2`, `move_app_directory.rs` `+1096`):** переработан UX выбора директории (копирование пути по клику, запрет вложенных путей и корня диска, требование закрыть игры, параллельное копирование файлов с верификацией каждого файла, индикация на сплеш-скрине `Moving your app directory...` и восстановление при прерванном переносе).
- **Переработка выбора Java и логики дефолтной Java (`0.23.2`):** убрано слово `Custom` из подписей полей; копирование пути по клику; отображение валидности найденной Java; пункты `Browse` и `Edit path` убраны в меню рядом с `Detect`; кнопка `Install Java` теперь явно указывает устанавливаемую версию; сборки на Java по умолчанию автоматически берут установленную версию Java, рекомендованную для своей версии Minecraft.
- **Переработка настроек приложения и сборок (`apps/app-frontend/src/features/settings/`, `pages/instance/layout.vue` `+1037`):** старые экраны настроек и страница инстанса заменены новой архитектурой с ленивым/быстрым открытием, единой нижней разделительной линией сайдбара и автопрокруткой сайдбара к нужной вкладке.
- **Управляемые файлы и обновления (`0.18.0`, `0.21.0`, `0.23.0`):** `Managed content` переименовано в `Provided content`; управляемые моды/паки во вкладке `Files` стали **только для чтения** (добавление кастомного контента — через кнопку `Upload` во вкладке `Content`); переключение модов во вкладке `Content` применяется мгновенно без блокировки списка.
- **Общие сборки, инвайты и профили (`0.23.0`, `0.23.4`):** автопроверка обновлений общих сборок каждую минуту и при возврате фокуса; переработано окно `Push update` (раздельные вкладки `Changes` и `Files`, блокировка `.exe`/исполняемых файлов); инвайты в общие сборки принимаются только после нажатия `Install` в окне предпросмотра; в настройках профиля вместо поля смены ника добавлена кнопка `Change username` (открывает сайт) и `Refresh profile`.
- **Инфраструктура, UI и логи (`0.19.0`, `0.19.2`, `0.20.5`, `0.21.11`, `0.23.4`):** логи и ошибки приложения теперь выгружаются на **`paste.modrinth.com`**; переработаны тултипы (задержка, плавные переходы), слайдеры памяти (от `0MB` до `GB`), выпадающий выбор языка игры с поиском, мгновенное переключение темы и адаптация сплеш-скрина под тему; промо-блок бесплатного сервера Medal в сайдбаре заменён на промо `Modrinth Hosting` (`0.21.11`); введена настройка фокуса на лаунчер после закрытия Minecraft (`0.21.5`, выключена по умолчанию).

### Безопасность и ключевые исправления

- **Безопасность (`0.18.2`, `0.21.3`, `0.23.4`, `0.23.5`):**
  - Валидация и **принудительная замена библиотек Minecraft при запуске**, если они не совпадают с данными сервиса метаданных (`0.21.3` / `0.23.5`).
  - Отключены base64 intrinsics для защиты от уязвимости **`java4shell`** (`0.23.4`).
  - Автоматическая **цензура IP-адресов, имён пользователей ПК в путях и другой чувствительной информации** в логах инстансов и в `Export debug info` (`0.23.4`, модуль `util/redactions.rs` `+454`).
  - Исправлен баг экспорта `.mrpack`, при котором файл мог подменяться по хэшу (`0.18.2`).
- **Крупные исправления стабильности и производительности:**
  - Исправлено зависание кнопки `Play` после долгой работы лаунчера (`0.21.11`), утечки и скачки памяти в библиотеке/скинах/скриншотах/установках (`0.19.2`–`0.20.x`), блокировки БД (`database is locked`) при установке общих сборок и ошибки rate-limit (ожидание до 30 с, `0.23.0`), высокий CPU на Linux из-за БД (`0.21.10`).
  - Автоочистка логов старше 14 дней и просроченного кэша БД старше недели (`0.21.11`).
  - Исправлена установка модпаков с запрещёнными в Windows именами файлов вроде `CON.txt` и перезапись `options.txt` при включённой синхронизации (`0.23.4`), а также фильтрация папок `.quilt`, `.cache`, `.bobby`, `.voxy`, `.git` при экспорте `.mrpack` (`0.23.0`).

### Что убрали / удалили

**Удалённые функции и элементы интерфейса (по changelog):**
- **`0.19.2`:** убран инструмент **размытия/цензуры (`blur censor`)** из редактора скриншотов, так как он работал некорректно и не выполнял свою задачу.
- **`0.19.2`–`0.20.0`:** синхронизация истории команд, серверов и хотбаров больше **не включена по умолчанию** без выбора источника; индивидуальные переключатели видимости вкладок `Files` / `Worlds` / `Screenshots` убраны из настроек каждой сборки (перенесены в глобальные `Features`).
- **`0.21.11`:** убрано завершившееся промо бесплатного сервера **Medal** в боковой панели (заменено на `Modrinth Hosting`).
- **`0.22.1`:** убрано действие **«Verify and restore»** со вкладки `Resources` в настройках приложения.
- **`0.23.0`:** убраны дублирующиеся кнопки **«Unpublish shared instance»** со вкладки `Installation` в настройках сборки (оставлены только во вкладке `Sharing`), а также убран бессмысленный тултип `Edit icon` при редактировании иконки сборки.
- **`0.23.2`:** убраны **переключатели `override`** на вкладках `Java and memory`, `Window` и `Launch hooks` в настройках сборки (теперь параметры сразу показывают значение по умолчанию и применяются кнопкой `Save`).
- **`0.23.4`:** убрано поле прямого редактирования никнейма в настройках профиля (заменено кнопкой перехода на сайт `Change username`).

**Удалённые модули и устаревший код (по `git diff v0.17.3..v0.23.5`):**
- Полностью удалён пакет **`packages/daedalus`** (`8` файлов, `-1011` строк — генерация метаданных переведена на `packages/minecraft-meta-manifest`, `packages/minecraft-meta-model` и `apps/meta-generator`).
- Удалён старый клиентский рендерер скинов на JS (`batch-skin-renderer.ts` `-498`, `head-storage.ts` `-229`, `skin-preview-storage.ts` `-216`) — заменён на Rust-библиотеку `packages/modrinth-skin-rendering`.
- Удалена старая страница инстанса `pages/instance/Index.vue` (`-1060`), старая система уведомлений об установках `install-job-notifications.ts` (`-646`), старые модалки/экраны настроек и библиотеки (`AppSettingsModal.vue` `-330`, `DefaultInstanceSettings.vue` `-333`, `RowDisplay.vue` `-371`, `GridDisplay.vue` `-360`, `JavaSettings.vue` `-322`, `BehaviorSettings.vue` `-302`, `JavaSelector.vue` `-301`, `ResourceManagementSettings.vue` `-292`, `SharingSettings.vue` `-244`), а также legacy UI-примитивы (`TeleportOverflowMenu.vue` `-522`, `ModpackContentModal.vue` `-671`, `ButtonStyled.vue` `-397`, `StyledInput.vue` `-216`, `ContextMenu.vue` `-181`).

---

## 1. Сводка изменений по пакетам лаунчера (код vs локализации)

| Пакет | Файлов (код/ресурсы) | +Добавлено (код) | -Удалено (код) | Файлов (локализации) | +Добавлено (локализации) | -Удалено (локализации) | Всего +строк | Всего -строк |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `apps/app` | 38 | +3073 | -632 | 0 | +0 | -0 | **+3073** | -632 |
| `apps/app-frontend` | 429 | +41263 | -14807 | 33 | +80110 | -7147 | **+121373** | -21954 |
| `packages/app-lib` | 479 | +56575 | -9109 | 5 | +1230 | -0 | **+57805** | -9109 |
| `packages/ui` | 680 | +55901 | -21911 | 38 | +54917 | -8876 | **+110818** | -30787 |
| `packages/api-client` | 66 | +4496 | -649 | 0 | +0 | -0 | **+4496** | -649 |
| `packages/modrinth-skin-rendering` | 17 | +4374 | -0 | 0 | +0 | -0 | **+4374** | -0 |
| `packages/modrinth-content-management` | 12 | +1478 | -58 | 0 | +0 | -0 | **+1478** | -58 |
| `packages/assets` | 130 | +1585 | -127 | 0 | +0 | -0 | **+1585** | -127 |
| `packages/blog` | 44 | +1702 | -8 | 0 | +0 | -0 | **+1702** | -8 |
| `packages/utils` | 5 | +221 | -220 | 0 | +0 | -0 | **+221** | -220 |
| `packages/daedalus` | 8 | +0 | -1011 | 0 | +0 | -0 | **+0** | -1011 |
| `packages/tooling-config` | 1 | +1 | -0 | 0 | +0 | -0 | **+1** | -0 |

## 2. Сводка по всем директориям/группам репозитория `modrinth/code`

| Директория / файл | Изменено файлов | +Добавлено строк | -Удалено строк | Δ (чистый прирост) |
|---|---:|---:|---:|---:|
| `apps/app-frontend` | 462 | +121373 | -21954 | +99419 |
| `packages/ui` | 718 | +110818 | -30787 | +80031 |
| `apps/frontend` | 688 | +99712 | -30759 | +68953 |
| `apps/labrinth` | 973 | +67943 | -38182 | +29761 |
| `packages/app-lib` | 484 | +57805 | -9109 | +48696 |
| `packages/toasty` | 241 | +46790 | -0 | +46790 |
| `packages/moderation` | 245 | +14818 | -7632 | +7186 |
| `apps/meta-generator` | 47 | +9986 | -0 | +9986 |
| `Cargo.lock` | 1 | +6626 | -3124 | +3502 |
| `packages/api-client` | 66 | +4496 | -649 | +3847 |
| `pnpm-lock.yaml` | 1 | +4421 | -4167 | +254 |
| `packages/modrinth-skin-rendering` | 17 | +4374 | -0 | +4374 |
| `apps/app` | 38 | +3073 | -632 | +2441 |
| `standards` | 18 | +1737 | -583 | +1154 |
| `packages/blog` | 44 | +1702 | -8 | +1694 |
| `packages/assets` | 130 | +1585 | -127 | +1458 |
| `packages/modrinth-content-management` | 12 | +1478 | -58 | +1420 |
| `packages/minecraft-meta-manifest` | 13 | +1308 | -0 | +1308 |
| `.github` | 42 | +1008 | -822 | +186 |
| `packages/minecraft-meta-model` | 22 | +985 | -0 | +985 |
| `apps/docs` | 7 | +570 | -314 | +256 |
| `packages/serde-binhum` | 3 | +565 | -0 | +565 |
| `scripts` | 7 | +547 | -40 | +507 |
| `packages/xredis` | 10 | +491 | -301 | +190 |
| `flake.lock` | 1 | +336 | -0 | +336 |
| `packages/component-derive` | 3 | +280 | -1 | +279 |
| `packages/sqlx-tracing` | 11 | +233 | -106 | +127 |
| `packages/utils` | 5 | +221 | -220 | +1 |
| `.agents` | 12 | +217 | -0 | +217 |
| `Cargo.toml` | 1 | +215 | -140 | +75 |
| `patches` | 2 | +139 | -0 | +139 |
| `AGENTS.md` | 1 | +132 | -1 | +131 |
| `turbo.jsonc` | 1 | +117 | -24 | +93 |
| `docker-compose.yml` | 1 | +80 | -114 | -34 |
| `package.json` | 1 | +52 | -74 | -22 |
| `flake.nix` | 1 | +51 | -0 | +51 |
| `packages/modrinth-util` | 3 | +46 | -71 | -25 |
| `pnpm-workspace.yaml` | 1 | +35 | -0 | +35 |
| `.mergify.yml` | 1 | +23 | -0 | +23 |
| `README.md` | 1 | +21 | -6 | +15 |
| `_typos.toml` | 1 | +21 | -5 | +16 |
| `packages/muralpay` | 1 | +20 | -9 | +11 |
| `.gitignore` | 1 | +16 | -2 | +14 |
| `.idea` | 1 | +15 | -2 | +13 |
| `packages/async-minecraft-ping` | 2 | +15 | -9 | +6 |
| `.prettierignore` | 1 | +14 | -0 | +14 |
| `packages/neverbounce` | 1 | +13 | -8 | +5 |
| `packages/modrinth-log` | 2 | +6 | -6 | +0 |
| `.gitattributes` | 1 | +5 | -0 | +5 |
| `packages/ariadne` | 1 | +5 | -5 | +0 |
| `.cargo` | 1 | +3 | -0 | +3 |
| `COPYING.md` | 1 | +3 | -6 | -3 |
| `apps/app-playground` | 3 | +2 | -13 | -11 |
| `.editorconfig` | 1 | +1 | -1 | +0 |
| `packages/tooling-config` | 1 | +1 | -0 | +1 |
| `web-types.json` | 1 | +1 | -13 | -12 |
| `.claude` | 6 | +0 | -153 | -153 |
| `.npmrc` | 1 | +0 | -11 | -11 |
| `CLAUDE.md` | 1 | +0 | -110 | -110 |
| `apps/daedalus_client` | 15 | +0 | -2679 | -2679 |
| `clippy.toml` | 1 | +0 | -1 | -1 |
| `packages/daedalus` | 8 | +0 | -1011 | -1011 |
| `packages/labrinth-derive` | 1 | +0 | -161 | -161 |
| `packages/modrinth-maxmind` | 4 | +0 | -235 | -235 |

---

## 3. Хронология всех релизов Modrinth App (`0.17.4` – `0.23.5`)

> Примечание: тег `v0.23.3` (`2026-11-12`) присутствует в GitHub Releases как пустой релиз без отдельной записи `product: 'app'` в `packages/blog/changelog.ts`.

### `v0.23.5 (2026-11-24)`

#### Security
- Modrinth App will now swap out Minecraft libraries on instance launch that don't match what is recorded by the metadata service.

#### Added
- Added a section on the sidebar of Create Aeronautic's page for the Game Awards nomination.

#### Changed
- When searching for filter options, a "No results" message will now show when there are no filters available for the query.

### `v0.23.4 (2026-11-18)`

#### Changed
- Skin previews on the Skins page now load faster, at about 20-30 ms per skin.
- Replaced the username field in Profile settings with a Change username button that opens the website, and added a Refresh profile button.
- Raised the shared instance limits to 16,384 files and 2 GB per version.
- Use paste.modrinth.com for app logs and errors to make support easier.

#### Fixed
- Fixed modpacks failing to install when an override file has a name that Windows does not allow, such as \`CON.txt\`.
- Fixed shared instances failing to install a file after you chose to continue past the external files warning.
- Fixed instance icons larger than 8192 pixels failing to load.
- Fixed instance creation failing when the instance icon can't be downloaded.
- Fixed Java 16 and 18 failing to install on macOS and Linux.
- Fixed local NeoForge mods showing their banner instead of their icon in the instance content list.
- Fixed game settings changed while Modrinth App was closed being overwritten on the next launch when Sync game settings is on.
- Fixes some issues with importing instances from CurseForge, Prism and MultiMC.

#### Security
- Disabled base64 intrinsics to prevent java4shell.
- Fixed "Export debug info" in Troubleshooting settings including sensitive information.
- IP addresses, computer usernames in file paths, and other sensitive information is now censored in instance logs and debug info exports.

### `v0.23.2 (2026-11-11)`

#### Added
- Reset to default button next to each setting on the Java and memory, Window, and Launch hooks tabs of instance settings.
- Save and discard bar in instance settings, which asks before you switch tabs or close with unsaved changes.
- Recommended Java version for the instance's Minecraft version on the Java and memory tab of instance settings.
- Added an advanced settings for installation settings which allows you to relink an instance to a shared instance if you unexpectedly leave or get unlinked.

#### Changed
- "Copy ad details" in Troubleshooting settings is disabled if there isn't an ad or you have Modrinth+ or don't see ads for another reason.
- Redesigned the App directory setting in Resource management settings.
	- Selecting the current app directory path copies it to the clipboard.
	- Change directory opens a modal that shows the current and new folders, with options to move and restart now or move on next launch.
	- A pending move shows a warning with options to cancel the move or move and restart now.
	- The Change directory modal blocks a folder inside the current app directory, or one that contains it, and asks you to close running instances first.
	- The Change directory modal recommends a folder over the top level of a drive.
- Moving the app directory copies files in parallel and checks every copied file before Modrinth App switches to the new folder.
- The splash screen shows the progress of an app directory move with the message "Moving your app directory...".
- Removed the override toggles from the Java and memory, Window, and Launch hooks tabs of instance settings.
	- Settings show the default value until you change it.
	- Changed settings save only when you select Save.
- Redesigned the Java installation picker in instance settings and app settings.
	- The selected path copies to the clipboard when selected.
	- A label shows whether the selected Java installation is valid.
	- Browse and Edit path moved into the menu next to the Detect button.
	- Install Java now names the version that it installs.
- Instances that use the default Java installation now use the installed Java version that the instance's Minecraft version recommends.
- Renamed "Custom memory allocation", "Custom Java arguments", "Custom environment variables", and "Custom Java installation" in instance settings to remove "Custom".
- Width and height in instance window settings each have their own reset button.
- Replaced the fade at the bottom of the settings sidebar with a divider line.
- Improved stability of detecting when you've been kicked or removed from a shared instance.
- Changes to shared instance reporting & moderation flows.

#### Fixed
- Fixed extra space at the bottom of the app settings sidebar when no update is downloading.
- Fixed issue where sometimes the app would not open due to a file system issue.
- Fixed quick instance switcher resize action not persisting across app launches.
- Fixed issue where doing a bulk update could break if a mod being updated now depended on a project which was already installed as an external file.
- Fixed issue where the server icon would not show up in the cloud "Shared by" tooltip on the library page.
- Fixed issue when using the browse page from an instance where going to a project's version page would have invalid filters applied.
- Fixed issue when using the browse page from an instance where going to a project's version page would have an invalid page number applied.

### `v0.23.1 (2026-11-05)`

#### Fixed
- Fixed issue with "Install to instance" not working via the browse page.

### `v0.23.0 (2026-11-03)`

#### Added
- Shared instances you've joined but haven't installed on your device now appear on the Library page.
- Install status and Owner filters on the Library page.
- "Shared by" labels on shared instance cards in the Library page, showing who owns each one.
- A "Hide from library" option in the instance menu and on the instance page.
	- Hidden instances don't appear on the Library page or in the quick instance switcher.
	- Hidden instances are listed under Settings > Behavior, where you can show them again.
- Leave and Unpublish options for shared instances that aren't installed, including for several instances selected at once on the Library page.
- A "Skip" option on the welcome screen's "Create an instance" button.

#### Changed
- The instance page now checks for shared instance updates every minute and when the app regains focus.
- Shared instance invite notifications now have a single "Review" button that opens the install preview. The invite is only accepted when you press Install.
- A shared instance that can no longer be found now shows "Shared instance unavailable" and keeps your installed content linked.
- Toggling content in the instance Content tab now applies immediately instead of locking the list.
- Renamed "Show installation tasks" to "Show tasks" in the download manager.
- Renamed the "Servers" breadcrumb to "Hosting".
- Updated translations. Want to help translate Modrinth App? [Click here.](https://translate.modrinth.com/)
- Improved load times for various project, shared instances and author icons across the app.
- Reinstalling a shared instance you own now downloads the last version you pushed and shows a notice that changes you hadn't pushed aren't included.
- The instance page now shows an "Update available" notice when you pushed changes to a shared instance from another Modrinth App installation.
- Pushing an update to a shared instance is now blocked until you download a newer version that was pushed from another installation.

#### Removed
- Removed the duplicate "Unpublish shared instance" controls from the Installation tab of instance settings. They remain in the Sharing tab.
- Removed "Edit icon" tooltip from the Instance icon edit interaction as it made no sense.

#### Fixed
- Fixed installing content ignoring the instance's update channel, so a release-only instance could receive a beta or alpha version.
- Fixed \`.mrpack\` exports including \`.quilt\`, \`.cache\`, \`.bobby\`, \`.voxy\`, and \`.git\` folders.
- Fixed freshly installed shared instances missing config files from the owner's first push.
- Fixed "database is locked" errors while installing shared instances.
- Fixed installs failing immediately with a rate limit error. They now wait up to 30 seconds for the limit to clear.
- Fixed data not refreshing after switching back to the app window.
- Fixed older project links losing their game version and loader filters when opened.
- Fixed dropped skin files showing a generic error instead of the reason.
- Fixed issue where installing some modpacks would cause a "Please verify and repair your instance" error.
- Fixed issue with the "Export debug zip" action in Troubleshooting not working.
- Fix "Unsupported content destination error" when installing some modpacks.

### `v0.22.1 (2026-10-29)`

#### Changed
- File drop areas, such as in the Skin selector, now highlight while dragging and show a spinner while files process.
- Updated translations. Want to help translate Modrinth App? [Click here](https://translate.modrinth.com/)
- Depends on filter styling for app.

#### Removed
- Removed "Verify and restore" action from the Resources tab of app settings.

#### Fixed
- Fixed Minecraft 1.8.9 failing to launch on Apple Silicon Macs.
- Fixed Modrinth App slowing down or stalling while installing or updating large amounts of content.
- Fixed files dragged into Modrinth App dropping onto the wrong area on macOS and Linux with display scaling.
- Improved loading speed of the Versions page for projects that support many game versions.
- Fixed searchable dropdowns flickering while typing. Selecting the arrow icon now opens and closes the dropdown.
- Fixed instance name sort to also be alphanumerical instead of only alphabetical.
- Fixed issue where you cannot open an instance with track pad.
- Fixed drag to resize slider is to handle multiple jump back in columns.
- Padded bottom of search filters in sidebar since last item can be covered by "Upgrade to Modrinth+" link.

### `v0.22.0 (2026-10-21)`

#### Added
- Shared instances can now include any file in the instance, not just config files.
- A storage allowance meter in the Push update modal, which shows how far over the limit an update is.
- The download manager now shows shared instance updates as they upload, with progress and upload speed.

#### Changed
- Redesigned the Push update modal with separate Changes and Files tabs.
- Players joining or updating a shared instance no longer download files they already have.
- Executables can't be pushed to shared instances, and the Files tab in the Push update modal marks them as "File type not allowed".

#### Fixed
- Fixed \`.DS_Store\` files showing up in the Files tab of an instance.
- Fixed folders in the shared instance file picker not expanding to show all of their contents.

### `v0.21.11 (2026-10-19)`

#### Changed
- Replaced the ended Medal free server promotion in the sidebar with the current Modrinth Hosting promotion.

#### Fixed
- Fixed the Play button not launching the game, or taking several minutes, after Modrinth App had been open for a while.
- Fixed launcher logs taking up disk space indefinitely. Logs older than 14 days are now deleted when Modrinth App starts.
- Fixed the app database growing over time by removing cached project and version data that expired more than a week ago.

### `v0.21.10 (2026-10-16)`

#### Added
- Added a new "Report ad" action in the troubleshooting tab of the app settings modal.

#### Changed
- Updated translations. Want to help translate Modrinth App? [Click here](https://translate.modrinth.com)
- Mods can now be installed, enabled, disabled, or removed while the instance is running.
- Reorganized the Settings modal into Display, Account, Instance defaults, and System sections.
	- Default Java and memory, Window, and Launch hooks settings now each have their own tab under Instance defaults.
	- Moved Java installations into the Java and memory tab.
	- Renamed the Synced settings tab to Syncing.
	- Split the Resource management tab into Resources and Troubleshooting tabs.
	- Renamed \`Purge cache\` to \`Clear cache\` on the Troubleshooting tab.
- Reorganized the instance settings modal into Instance and Game sections.
	- Java and memory, Window, Launch hooks, and Syncing are now separate tabs that replace the Sync overrides tab.
	- Each Game tab has a \`Manage default settings\` button that opens the matching tab in the Settings modal.
- Refreshed the sidebar, backgrounds, and scrollbars in the Settings, instance settings, and server settings modals.
- Settings modals that open on a specific tab now scroll the sidebar to show that tab.

#### Fixed
- Fixed a blank modal when joining a server whose modpack is unavailable or under review.
- Fixed sometimes constant high CPU usage on Linux due to database issue.
- Fixed command history syncing to new instances when command history syncing is turned off.
- Fixed instance shortcuts dropping the part of the name after a dot.
- Fixed the update modal on the Content tab closing when another project finishes updating.
- Fixed the Content tab and Discover page losing their scroll position after returning from a project page.
- Fixed the Content tab search clearing after returning from a project page.
- Fixed beta and alpha version badges using different colors in the update and switch version modals.
- Fixed mods showing as installed after the install failed.
- Fixed an issue where sometimes you were unable to launch the app after updating from a super old app version.
- Fixes webview errors when exporting debug information from app settings.
- Fixed "CancelledError" error notifications appearing when switching pages.
- Fixed some issues with bad performance when the app makes a backup of your instance before doing any content related operations.

### `v0.21.9 (2026-10-07)`

#### Fixed
- Improved Modrinth sign-in to support deeplinking, improve security, and fix random sign-outs due to shared tokens with the website.
- Fixed \`missing field synced_options\` error.

### `v0.21.8 (2026-10-06)`

#### Fixed
- Fixed an issue when opening the app relating to \`synced_options\`

### `v0.21.7 (2026-10-06)`

#### Added
- Added a "Export debug info" button to the Resource management page in app settings which support can use to help identify any problems you are currently having.
- Added the Christina skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Dani skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Fishy skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Hal skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Hedwig skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Hex skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Jellyfish Girl skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Loge skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Paw Prints skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Penguin Onesie skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Pig Onesie skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Tim skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Valorie skin from the Dungeons Hero skin pack to the Skin selector page.
- Added the Darian skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Edson skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Eshe skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Esperanza skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Flores skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Gaston skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Greta skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Gubbis skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Javier skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Kellen skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Mats skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Nuru skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Pim skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Qamar skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Raven skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Ren skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Riggs skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Stella skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Tula skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Valorie skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Violet skin from the Dungeons II Hero skin pack to the Skin selector page.
- Added the Big Foot skin from the Wilderness Bound skin pack to the Skin selector page.

#### Changed
- If you use the "Update all" button and there's only one project, it will use the normal "Update project" modal/flow.

#### Fixed
- Fixed some issues with the download manager where tasks would be stuck "Pending..." or on another specific stage.
- Fixes issues with some update all actions failing.
- Fixed project compatibility panel showing only one supported environment when a project might actually support more.
- Fixes some issues with failed install jobs for an instance that was deleted causing the app to sometimes freeze on launch.
- Fixed issue where you could only pick a specific version of Java in the "Custom Java installation" override in instance settings.
- Fixed an issue with Update all where if you already had two files of the same project installed it would fail.
- Fixed issue with linked modpack instances where the bundled sponsored servers of some modpacks would be automatically synced across all your instances.
- Fixed issue where disabling content in the content tab would reset it's "Date added" so the sort broke.
- Fixed "modpack data invalid" when using the Update all flow in the content tab.
- Fixes issue when pushing an update for a shared instance where if you have two content items installed from the same project but different versions it would error out and break. Now it is handled correctly.
- Fixes bug when installing a non-modpack when it tries to install the content before the instance has actually been set up yet.
- Fixed window growing bug on Windows.

### `v0.21.6 (2026-09-27)`

#### Added
- Added a new modal for Update all in the Content tab of your instance. You can now select each version for each project that needs an update, and view the changelogs, all in one place.

#### Changed
- Bulk update operations now go through the download manager, rather than preventing you from leaving the content tab while it installs the updates.

#### Fixed
- Fixed relying on external metadata for already-installed loader verisons.
- Fixed close button icon in the window controls not turning red on hover.
- Fixed text overlapping into \`<details>\` in markdown descriptions.

### `v0.21.5 (2026-09-23)`

#### Changed
- Changed how some app settings are stored.
- Added a setting to refocus Modrinth App when Minecraft closes - this is disabled by default.

#### Fixed
- Fixed some issues where "Database is locked" errors would occur.
- Fixed an issue where renaming an externally uploaded file in File Explorer or Finder would prevent an instance's linked modpack from being updated.
- Fixed "Instance not found" issue with super old pre-0.9.0 instances with folder naming that isn't allowed now.
- Fixed performance issues loading instance pages.
- Fixed navigation crash issue.
- Fixed download manager always showing "Needs attention" tooltip when no attention is needed.
- Fixed issue where if you had any screenshots which were symlinked it would break the app's screenshot pages.
- Fixed issue with keybind inputs treating Alt Gr as Left Ctrl on Windows.
- Fixed issue where syncing command history would break instance duplication action.

### `v0.21.4 (2026-09-16)`

#### Fixed
- Fixes issue for some users not being able to launch the game
- Fixed some styling and snapping issues with slider inputs.

### `v0.21.3 (2026-09-15)`

#### Added
- Added validation of Minecraft libraries on launch.

#### Changed
- Reverted usage of links instead of duplicated content due to issues with a couple mods.

### `v0.21.2 (2026-09-14)`

#### Fixed
- Fixed logo on macOS appearing below traffic light buttons.

### `v0.21.1 (2026-09-14)`

#### Changed
- Changed resource management icon to microchip.

#### Fixed
- Fixed the alignment of the Modrinth logo on windows and linux
- Fixed issue with Resource management tab not loading when calculating storage usage.
- Fixed issue with Sync overrides toggles not showing true state until clicked on.

### `v0.21.0 (2026-09-14)`

#### Added
- Added a download manager showing installation progress, download speeds, estimated time remaining, and groups for active, completed, and failed tasks.
- Added controls to pause, resume, and cancel ongoing installations in the download manager.
- Added a Content storage section in Resource management showing disk usage for unique, shared, and unused content.
- Added controls to limit or clear unused downloads in Resource management, including mods, packs, Minecraft files, and Java installations.
- Added automatic cleanup of unused downloads when the cache exceeds its configured limit.
- Added "Verify and repair" in Content storage to check for missing or damaged files, repair recoverable files, and report remaining problems.

#### Changed
- Consolidated identical mods, resource packs, shader packs, and data packs across new and existing instances to reduce disk usage.
- Improved repeat modpack installations by reusing cached mrpack downloads.
- Updated the Files tab to make managed mods and packs read-only, with changes handled through the Content tab. If you are adding custom content you must do it through the Upload button on the Content tab.
- Improved recovery from interrupted app directory moves to preserve instances and shared content.
- The "Managed content" card will not be shown for server project linked instances which do not have any content, e.g they are a vanilla server.

#### Fixed
- Fixed issue with shared instances where an installed project which has been deleted from Modrinth would block you from pushing an update. It will now be treated as an external file.
- Fixed issue with resource pack syncing where resource packs with missing \`pack.mcmeta\` files would completely block syncing from happening for all packs.
- Fixed issue in the content tab for uploaded resource packs having mc color codes in their names. Now they are removed.
- Fixed "Minimise on launch" setting not working as intended.
- Fixed Alt + Tab causing Modrinth App to crash on windows for some users.
- Fixed spacing on language group headers
- Fixed failed or interrupted modpack updates leaving instance files partially replaced by restoring the previous content.
- Fixed duplicated instances losing content update locks.
- Fixed formatting codes showing in world names.
- Fixed file size limit for profile pictures not being correctly notified about in the profile settings page.
- Fixed non-USD currencies appearing broken in pricing for Modrinth Hosting.
- Fixed issue with Allocated memory setting not saving correctly.
- Fixed issue on Share modal for shared instances where the friends list would overflow out of the modal container.

### `v0.20.5 (2026-09-14)`

#### Changed
- Tooltips now appear only after a delay, no longer re-open when quickly moving to another nearby tooltip, smoothly animate between positions, and have a slight delay before closing to bring them closer to typical tooltip guidelines. Tooltip animations have also been improved to be smoother.

#### Fixed
- Fixed focus trapping of modal menus.
- Fixed the action bar in the modpack content modal displaying below the modal.

### `v0.20.4 (2026-09-11)`

#### Fixed
- Fixed server projects not showing in Jump In properly.

### `v0.20.3 (2026-09-11)`

#### Fixed
- Fixed issues with resource pack syncing causing delays when launching instances or the app.
- Fixed issue with the "Sync your settings" notification appearing even though it's been dismissed already.

### `v0.20.2 (2026-09-10)`

#### Changed
- Fixed slow loading issues when opening the app settings modal.
- Fixed slow loading of the app on launch.
- Fixed issue where the "New update" notification would keep showing up even if you've already seen it and dismissed it.
- Updated design of slider elements

### `v0.20.1 (2026-09-09)`

#### Added
- Added source mod details beneath recognized keybindings in Game settings, with links to their Modrinth project or highlighted file in the Content tab.
- Added searching by source mod name or filename in Game settings.

#### Changed
- Updated mod keybindings in Game settings to display translated names from mod jars when available, using the Modrinth App's selected language.
- Updated the Language option in Game settings to use a searchable dropdown with language names and regions.
- Updated sync indicators with blue badges for resource packs in the Content tab and multiplayer servers in the Worlds tab.
- Updated memory allocation sliders to show the minimum as 0MB and maximum in GB.
- Added moddex.gg to the image proxy bypass to support their badges.

#### Fixed
- Fixed resource pack sync setup failing when one pack contained malformed metadata, allowing the remaining packs to sync.
- Fixed saved and synced Field of view values applying incorrectly in Minecraft 1.19 and newer.
- Fixed Mouse sensitivity in Game settings displaying and saving percentages that did not match Minecraft's 0% to 200% range.
- Fixed some mod keybindings appearing as text fields and being excluded from keybinding conflict warnings in Game settings.
- Fixed settings slider number fields failing to update after a value was rounded or limited to the allowed range.
- Fixed large memory allocation values being cut off in global and instance settings.
- Fixed Quick instances overflowing the sidebar and pushing navigation buttons off-screen in smaller windows.
- Fixed clipped bottom borders on compact instance cards in the Library.
- Fixed sync source pickers showing loading or error screens when an instance list was already available.
- Fixed the Screenshots page breadcrumb icon not matching its sidebar icon.

### `v0.20.0 (2026-09-07)`

#### Added
- Added \`options.txt\` syncing and editing in the Modrinth App, keeping game settings consistent across Minecraft versions.
- Added optional resource pack syncing, disabled by default, which shares packs, enabled states, and load order across participating instances.
- Added Sync and Desync actions, status indicators, and cross-instance change warnings for resource packs in the Content tab.
- Added per-instance sync overrides for game settings and resource packs.
- Added an update notice explaining the expanded syncing features and letting existing users choose whether to start syncing and select a source instance.
- Added a Features settings tab for controlling optional parts of the Modrinth App interface.
- Added Features controls for showing the Skin selector in the sidebar, limiting Quick instances, and syncing feature settings across devices.

#### Changed
- Moved the Files, Worlds, and Screenshots tab controls from individual instance settings to Features settings, where they apply to every instance.
- Moved "Show all screenshots in sidebar" and "Show Jump in section" from Behavior settings to Features settings.
- Improved modpack installs and updates to preserve unsynced \`options.txt\` values while reapplying synced game settings.
- Improved resource pack syncing to skip incompatible instances and show packs whose changes are waiting to be applied.
- Replaced the native color picker in the screenshots editor with a modrinth-styled one.

#### Fixed
- Reduced excessive memory usage during startup and while idle. **If you are still encountering suspiciously high memory usage (around 500+mb) please make a GitHub issue making note of what you were doing in the app for it to get that high.**
- Fixed high memory usage when browsing large libraries, skins, screenshots, and instance icons.
- Fixed memory leaks after leaving the Library page, while preserving search, filters, and scroll position.
- Fixed excessive memory usage during Minecraft installation, modpack installation, and project updates.
- Fixed unnecessary memory usage when loading cached project and version details.
- Fixed memory spikes when saving edited screenshots or sharing instance config files.
- Fixed instance cards animating from incorrect positions when opening the Library page.
- Fixed unintentional card animations when scrolling or resizing the Library page.
- Fixed broken buttons on the "Microsoft sign-in failed" modal.

### `v0.19.2 (2026-09-01)`

#### Added
- Added options to hide Files, Worlds, and Screenshots tabs in instance settings.
- Added a sync source picker when enabling command history, multiplayer servers, or creative hotbars sync.

#### Changed
- Moved the global Screenshots page toggle from Synced settings into Features settings as "Show all screenshots in sidebar".
- Screenshots tab on instances is now independent of sync settings.
- Redesigned the slider control used for settings such as memory allocation.
- Removed the blur censor tool in the screenshot editor. It did not work properly and was not functional as a censor.
- Command history, multiplayer servers, and creative hotbars are now disabled by default until you choose a sync source.

#### Fixed
- Fixed issues with java, window, and hooks overrides in instance settings.
- Fixed remaining lag when scrolling large screenshot libraries.
- Fixed GIF and WebP images not displaying correctly in the screenshot viewer.
- Fixed screenshot cards flashing or failing to fade in while the gallery loads.
- Fixed log spam on event updates.

### `v0.19.1 (2026-08-27)`

#### Changed
- Updated style of spoilers in descriptions.
- Updated style of code formatting and snippets in descriptions.
- Fourth-level headings in descriptions now have more contrast compared to regular body text.

#### Fixed
- Fixed lag on Screenshots page/tab when you have a lot of screenshots

### `v0.19.0 (2026-08-27)`

#### Added
- Added option to switch between multiple signed-in Modrinth accounts.
- Added the ability to view the app signed out as well even when accounts are added.
- Added right-click context menu actions for Jump in items.
- Added "Add a friend" to account menu.
- Added a new global screenshots page accessible via the sidebar, which shows all screenshots you've taken from all of your instances.
- Added an option to instances which allows you to opt-out an instance from the global screenshots page, which will enable an instance-local screenshot tab showing screenshots only for that instance.
- Added a new screenshot editor, allowing you to annotate, doodle and blur out areas of your screenshots.
- Added syncing between instances for command history, the in-game server list and creative hotbars. You will need to enable this for any existing instances in the Sync override tab of your instance settings.

#### Changed
- Improved the consistency of filter dropdowns on the Versions page.
- Improved the consistency of context menus, now they look the same as overflow menus.
- Changed profile button to say "View profile" in account menu.
- Added "Open backups folder" button from the state initialization error screen.
- Appearance settings now remember your preferred dark theme when using "Sync with system".
- Theme changes now happen instantly, disabling any funky transitions while it happens.
- Splash screen is now responsive to color theme.
- Made resize handle on "Jump in" section always visible.

#### Fixed
- Non-instance icons with transparent corners are no longer padded, fixing many icons flashing in after a second.
- Fixed window controls being covered by the splash screen.
- Fixed "Official Modrinth account" badge on official profiles appearing gray instead of green
- Fixed newer snapshots since 26.1 not being grouped properly.
- Fixed settings menu headers being cut off when the window is small.
- Fixed creating a new group when only one group exists does not show the group.
- Fixed inconsistencies with text inputs.

### `v0.18.2 (2026-08-20)`

#### Security
- Fixed .mrpack exports replacing the original file with the primary file of a version previously detected on hash lookup.

### `v0.18.1 (2026-08-20)`

#### Added
- Added ability to click on the ellipses in pagination controls to go to a specific page.
- Added compact mode for instances in library.
- Added drag handle to resize the amount of items in the "Jump in" section.
- Added icon editing actions for instance context menu.
- Added back sort by loader and game version.
- Added new loader symbols for icon editor.
- Depends on search filter, which filters all projects that depends on the project you've selected.
- Modpack included content filter, which filters projects that includes a set of projects you've selected.
- Enabled friend request controls in Social settings - you can now limit who can send you friend requests on Modrinth.
- Enabled shared instance invite controls in Social settings, letting you limit who can send you shared instance invites.
- Enabled Modrinth Hosting access invite controls in Social settings - you can now limit who can invite you to manage a Modrinth Hosting server.
- Added a new option to sync your behaviour & appearance settings across Modrinth App sessions on multiple devices.
- Added language coverage to the Language settings page.

#### Changed
- Expanded quick instance area now that there is more vertical height in the navbar.
- Tab bars now display with smaller text and without icons on mobile.

#### Fixed
- Fixed issue where projects not installed display as installed.
- Fixed tab bars displaying weirdly on mobile.
- Fixed tab bar shadows being cut off.
- Fixed tab bars showing the highlight as the wrong size or position sometimes.
- Fixed missing signal icon and players online in "Jump in" cards.
- Stopped applying conditional icon padding for user avatars.
- Fixed memory leak on Discover page

### `v0.18.0 (2026-08-18)`

#### Added
- Added new Play page, replacing the old Home and Library pages.
- Added an icon creator so you can create icons for your instances if you don't have your own art for it.
- Added a "Getting started" checklist to help you finish setting up the app.

#### Changed
- Improved the create instance menu to make the options clearer and let you search for projects right from the menu.
- Improved the empty states to help guide you to creating an instance.
- Improved the sign-in pop-up for when your Minecraft account is required.
- Skin selector can now be previewed before signing in with your Minecraft account.
- Reintroduced the modpack icon in the content tab's managed content card.
- Renamed "Managed content" -> "Provided content"

#### Fixed
- Fixed hooks and environment variables not saving.
- Fixed hover state on the "Reload to update" button
- Fixed header alignment issue in the browse content page
- Fixed instance icon being deleted after a installing a server project's shared content.
- Fixed flickering on the content tab at specific app window widths.
- Fixed issue where some instances when unlinking a modpack or shared instance, the newly unlinked content would not have updates checked
- Fixed broken gallery image viewer on project pages.
- Attempted to fix bug on macOS that prevented LAN play in some cases.

### `v0.17.10 (2026-08-14)`

#### Changed
- The server panel will no longer be locked while individual content is being installed when using the Browse content button.
- Better stability when content is being installed

#### Fixed
- Fixed issue when trying to upgrade a medal server from the manage servers page.

### `v0.17.9 (2026-08-14)`

#### Fixed
- Reverted server panel change that wasn't meant to go out yet.

### `v0.17.8 (2026-08-14)`

#### Fixed
- Fixed some issues rendering Ears skins
- Fixed mrpack exports setting the wrong environment inclusion values.
- Fixed issue where if your instance was linked to a modpack version that has been deleted from Modrinth the Managed content card on the content tab would not show up

### `v0.17.7 (2026-08-13)`

#### Added
- Added a notification to indicate when modpack export is done.

#### Changed
- Improved how disclosures are displayed and added support for basic Markdown functionality.

#### Fixed
- Fixed modpack export appears to work but fails when imported as an instance.
- Fixed modpack export progress bar.

### `v0.17.6 (2026-08-13)`

#### Added
- Added new content disclosures for projects.

#### Changed
- "Advanced" search filter group is now called "Advanced exclusions" and now contains content disclosure filters
- Project archiving has been changed from a visibility status to a content disclosure, making it compatible with Unlisted and Private projects.

### `v0.17.5 (2026-08-10)`

#### Changed
- Common config file formats and RPO files are now hidden from the external modpack file warning modal.
- Updated text in unknown file warning.
- When viewing an instance's content in the app, content updates will now be checked immediately, rather than waiting for cache to be invalidated. It may take up to 10 minutes for updates to be shown in the content tab.
- Updated translations. Want to help translate Modrinth App? [Click here](https://translate.modrinth.com)

#### Fixed
- Fixed issue with animated GIFs sometimes not working in project page descriptions.
- Fixed issue on Windows and Linux where the window close button was incorrectly coloured.
- Fixed an issue when clicking content in the content tab of an instance it show a "Instance not found" notification
- Fixed issue with the file information (name + file size) on the download button on project version pages not showing up.
- Fixed broken buttons on the "Minecraft account required" modal on Windows.
- Fixed the right sidebar closing when collapsing friend list sections when using the "Hide right sidebar" option.

### `v0.17.4 (2026-08-07)`

#### Changed
- Added loading states for project members and server details, to make it feel smoother.
- Improved popout menu animations.
- Updated NeoForge icon to be closer to the actual logo and look more like a fox.
- Updated design of buttons.

#### Fixed
- Fixed "Licensed Unknown" showing up under details on server projects.
- Fixed project types sometimes appearing in random orders on some pages.

### `v0.17.3 (2026-07-29)` *(базовая версия Bedringh)*

#### Added
- Added button to create a new instance on the Library page.

#### Changed
- Added a toggle to hide modpacks that are already installed.
- Added tooltip to installation settings button in installed modpack card.

#### Fixed
- Improved error when shared instances reach a config file limit.
- When pushing updates to shared instances, will now scroll to the top when entering a sub-page.
- Fixed instance installations getting stuck when the instance is deleted.
- Fixed error when failing to fetch a shared instance icon.
- Installing content from Discover content will now install the latest that matches the game version and loader filters, not the absolute latest.

### `v0.17.2 (2026-07-28)`

#### Fixed
- Fixed broken shared instances invite management table.

---

## 4. Пофайловая статистика строк по пакетам лаунчера и общих библиотек (`v0.17.3` → `v0.23.5`)

Для каждого пакета сначала идут файлы кода/ресурсов (сортировка по убыванию `+добавлено`), затем (если есть) файлы локализаций.

### `apps/app` (38 файлов, +3073 / -632)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `apps/app/src/api/instance.rs` | +783 | -41 | +742 |
| `apps/app/src/api/files.rs` | +535 | -102 | +433 |
| `apps/app/src/api/oauth_utils/auth_code_reply.rs` | +206 | -44 | +162 |
| `apps/app/src/api/ads.rs` | +164 | -151 | +13 |
| `apps/app/src/api/ads-consent/debug-state.js` | +162 | -0 | +162 |
| `apps/app/src/api/oauth_utils/auth_seal.rs` | +146 | -0 | +146 |
| `apps/app/src/main.rs` | +133 | -27 | +106 |
| `apps/app/build.rs` | +122 | -2 | +120 |
| `apps/app/src/api/thumbnails.rs` | +122 | -0 | +122 |
| `apps/app/src/api/utils.rs` | +117 | -27 | +90 |
| `apps/app/src/macos/menu.rs` | +88 | -0 | +88 |
| `apps/app/src/api/install.rs` | +78 | -2 | +76 |
| `apps/app/src/api/mr_auth.rs` | +67 | -34 | +33 |
| `apps/app/turbo.jsonc` | +49 | -1 | +48 |
| `apps/app/src/api/webview-logs.js` | +48 | -0 | +48 |
| `apps/app/src/api/minecraft_skins.rs` | +41 | -1 | +40 |
| `apps/app/src/api/logs.rs` | +26 | -0 | +26 |
| `apps/app/src/api/mod.rs` | +25 | -107 | -82 |
| `apps/app/src/api/settings.rs` | +25 | -1 | +24 |
| `apps/app/src/api/worlds.rs` | +23 | -0 | +23 |
| `apps/app/src/api/onboarding_checklist.rs` | +22 | -0 | +22 |
| `apps/app/Cargo.toml` | +16 | -4 | +12 |
| `apps/app/src/api/users.rs` | +15 | -0 | +15 |
| `apps/app/capabilities/plugins.json` | +11 | -10 | +1 |
| `apps/app/tauri.conf.json` | +9 | -25 | -16 |
| `apps/app/src/api/auth.rs` | +9 | -8 | +1 |
| `apps/app/package.json` | +6 | -8 | -2 |
| `apps/app/src/api/shortcuts/mod.rs` | +6 | -2 | +4 |
| `apps/app/README.md` | +4 | -1 | +3 |
| `apps/app/src/api/metadata.rs` | +3 | -4 | -1 |
| `apps/app/src/api/ads-consent/index.js` | +3 | -0 | +3 |
| `apps/app/src/updater_impl_noop.rs` | +2 | -6 | -4 |
| `apps/app/src/api/shortcuts/windows.rs` | +2 | -5 | -3 |
| `apps/app/Info.plist` | +2 | -0 | +2 |
| `apps/app/src/api/oauth_utils/auth_code_reply/page.html` | +1 | -1 | +0 |
| `apps/app/src/api/oauth_utils/mod.rs` | +1 | -0 | +1 |
| `apps/app/src/macos/mod.rs` | +1 | -0 | +1 |
| `apps/app/src/error.rs` | +0 | -18 | -18 |

### `apps/app-frontend` (462 файлов, +121373 / -21954)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `apps/app-frontend/src/components/ui/screenshots-page/index.vue` | +1712 | -0 | +1712 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/messages.ts` | +1428 | -0 | +1428 |
| `apps/app-frontend/src/components/ui/library/use-library.ts` | +1316 | -0 | +1316 |
| `apps/app-frontend/src/pages/instance/layout.vue` | +1037 | -0 | +1037 |
| `apps/app-frontend/src/App.vue` | +979 | -603 | +376 |
| `apps/app-frontend/src/generated/app-events/postcard/index.js` | +950 | -0 | +950 |
| `apps/app-frontend/src/components/ui/library/instance-group/index.vue` | +738 | -0 | +738 |
| `apps/app-frontend/src/pages/instance/{Mods.vue => content/index.vue}` | +690 | -406 | +284 |
| `apps/app-frontend/src/features/instances/settings-modal/synced-options-settings.vue` | +677 | -0 | +677 |
| `apps/app-frontend/src/features/settings/syncing/syncing-settings.vue` | +636 | -0 | +636 |
| `apps/app-frontend/src/components/ui/download-manager/use-download-manager.ts` | +619 | -0 | +619 |
| `apps/app-frontend/src/components/ui/world/RecentWorldsList.vue` | +490 | -214 | +276 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/index.vue` | +486 | -0 | +486 |
| `apps/app-frontend/src/features/settings/syncing/servers-modal.vue` | +478 | -0 | +478 |
| `apps/app-frontend/src/components/ui/world/WorldItem.vue` | +434 | -342 | +92 |
| `apps/app-frontend/src/components/ui/download-manager/use-install-job-display.ts` | +434 | -0 | +434 |
| `apps/app-frontend/src/{pages/Browse.vue => platform/adapters/browse/browse-page.vue}` | +431 | -229 | +202 |
| `apps/app-frontend/src/pages/instance/components/page-header/index.vue` | +431 | -0 | +431 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/keybinds.ts` | +426 | -0 | +426 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/use-editor.ts` | +426 | -0 | +426 |
| `apps/app-frontend/src/components/ui/download-manager/download-manager-bar.vue` | +420 | -0 | +420 |
| `apps/app-frontend/src/features/hosting/use-server-play.ts` | +410 | -0 | +410 |
| `apps/app-frontend/src/components/ui/library/index.vue` | +399 | -0 | +399 |
| `apps/app-frontend/src/features/settings/app-settings-modal/index.vue` | +398 | -0 | +398 |
| `apps/app-frontend/src/features/settings/display/features-settings.vue` | +397 | -0 | +397 |
| `apps/app-frontend/src/features/settings/display/behavior-settings.vue` | +387 | -0 | +387 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/row.vue` | +385 | -0 | +385 |
| `apps/app-frontend/src/helpers/instance.ts` | +365 | -32 | +333 |
| `apps/app-frontend/src/features/settings/system/troubleshooting-settings.vue` | +337 | -0 | +337 |
| `apps/app-frontend/src/features/java/java-selector/index.vue` | +315 | -0 | +315 |
| `apps/app-frontend/src/components/ui/library/instance-group/instance-card.vue` | +309 | -0 | +309 |
| `apps/app-frontend/src/features/settings/system/resource-management-settings/content-storage.vue` | +307 | -0 | +307 |
| `apps/app-frontend/src/components/ui/instance/SyncedContentModal.vue` | +300 | -0 | +300 |
| `apps/app-frontend/src/components/ui/QuickInstanceSwitcher.vue` | +285 | -99 | +186 |
| `apps/app-frontend/src/components/ui/screenshots-page/card.vue` | +285 | -0 | +285 |
| `apps/app-frontend/src/components/ui/download-manager/download-manager-job.vue` | +273 | -0 | +273 |
| `apps/app-frontend/src/pages/project/Index.vue` | +270 | -181 | +89 |
| `apps/app-frontend/src/features/instances/settings-modal/relink-shared-instance/relink-shared-instance-modal.vue` | +262 | -0 | +262 |
| `apps/app-frontend/src/{providers/setup => platform/adapters/browse}/server-install-content.ts` | +257 | -220 | +37 |
| `apps/app-frontend/src/features/instances/use-instance-menu.ts` | +257 | -0 | +257 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/keybind-input.vue` | +253 | -0 | +253 |
| `apps/app-frontend/src/components/ui/library/LibrarySelectionActionBar.vue` | +249 | -0 | +249 |
| `apps/app-frontend/src/helpers/game-options.ts` | +248 | -0 | +248 |
| `apps/app-frontend/src/features/library/shared-instances/shared-instance-lock-notice.vue` | +245 | -0 | +245 |
| `apps/app-frontend/src/pages/User.vue` | +244 | -17 | +227 |
| `apps/app-frontend/src/components/ui/screenshots-page/group.vue` | +243 | -0 | +243 |
| `apps/app-frontend/src/components/ui/library/instance-group/instance-group-dnd.vue` | +236 | -0 | +236 |
| `apps/app-frontend/src/providers/setup/app-event-codec.ts` | +236 | -0 | +236 |
| `apps/app-frontend/src/features/settings/system/resource-management-settings/app-directory/change-directory-modal.vue` | +228 | -0 | +228 |
| `apps/app-frontend/src/pages/instance/{Worlds.vue => worlds/index.vue}` | +218 | -177 | +41 |
| `apps/app-frontend/src/pages/instance/shared-instance-context.ts` | +218 | -0 | +218 |
| `apps/app-frontend/src/components/ui/world/InstanceItem.vue` | +212 | -126 | +86 |
| `apps/app-frontend/src/features/instances/settings-modal/hooks-settings.vue` | +212 | -0 | +212 |
| `apps/app-frontend/src/features/instances/settings-modal/java-settings.vue` | +211 | -0 | +211 |
| `apps/app-frontend/src/features/settings/system/resource-management-settings/app-directory/index.vue` | +198 | -0 | +198 |
| `apps/app-frontend/src/pages/instance/query-options.ts` | +191 | -0 | +191 |
| `apps/app-frontend/src/components/ui/download-manager/download-manager-panel.vue` | +190 | -0 | +190 |
| `apps/app-frontend/src/features/instances/settings-modal/window-settings.vue` | +181 | -0 | +181 |
| `apps/app-frontend/src/composables/instances/use-synced-pack-actions.ts` | +179 | -0 | +179 |
| `apps/app-frontend/src/features/settings/syncing/sync-source-modal.vue` | +179 | -0 | +179 |
| `apps/app-frontend/src/app/shell/sidebar/index.vue` | +177 | -0 | +177 |
| `apps/app-frontend/src/components/ui/WelcomeScreen.vue` | +177 | -0 | +177 |
| `apps/app-frontend/src/components/ui/library/library-toolbar/new-group-modal.vue` | +170 | -0 | +170 |
| `apps/app-frontend/src/components/ui/screenshots-page/section.vue` | +169 | -0 | +169 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/editors.ts` | +163 | -0 | +163 |
| `apps/app-frontend/src/components/ui/library/group-instances-modal.vue` | +162 | -0 | +162 |
| `apps/app-frontend/src/features/settings/display/appearance-settings.vue` | +162 | -0 | +162 |
| `apps/app-frontend/src/components/ui/library/instance-group/uninstalled-shared-instance-card.vue` | +156 | -0 | +156 |
| `apps/app-frontend/src/features/settings/instance-defaults/launch-hooks-settings.vue` | +156 | -0 | +156 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/languages.ts` | +152 | -0 | +152 |
| `apps/app-frontend/src/platform/adapters/file-download.ts` | +150 | -0 | +150 |
| `apps/app-frontend/src/features/settings/syncing/synced-packs-modal.vue` | +149 | -0 | +149 |
| `apps/app-frontend/src/features/updates/new-update-modal/use-notification.ts` | +149 | -0 | +149 |
| `apps/app-frontend/src/pages/Skins.vue` | +148 | -140 | +8 |
| `apps/app-frontend/src/features/java/java-selector/detection-modal.vue` | +147 | -0 | +147 |
| `apps/app-frontend/src/features/instances/settings-modal/behavior-settings.vue` | +145 | -0 | +145 |
| `apps/app-frontend/src/features/library/shared-instances/queries.ts` | +145 | -0 | +145 |
| `apps/app-frontend/src/composables/use-theme.ts` | +143 | -0 | +143 |
| `apps/app-frontend/src/features/library/shared-instances/remove-shared-instances-modal.vue` | +143 | -0 | +143 |
| `apps/app-frontend/src/features/instances/linked-server/use-linked-server.ts` | +139 | -0 | +139 |
| `apps/app-frontend/src/features/library/shared-instances/shared-instance-modals.vue` | +138 | -0 | +138 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/use-labels.ts` | +138 | -0 | +138 |
| `apps/app-frontend/src/app/runtime/use-route-loading.ts` | +134 | -0 | +134 |
| `apps/app-frontend/src/features/instances/use-instance-actions.ts` | +134 | -0 | +134 |
| `apps/app-frontend/src/features/settings/display/hidden-instances-settings/row.vue` | +133 | -0 | +133 |
| `apps/app-frontend/src/features/settings/instance-defaults/java-and-memory-settings/index.vue` | +132 | -0 | +132 |
| `apps/app-frontend/src/components/ui/download-manager/index.vue` | +131 | -0 | +131 |
| `apps/app-frontend/src/components/ui/library/instance-group/use-instance-drag-gather.ts` | +130 | -0 | +130 |
| `apps/app-frontend/src/components/ui/screenshots-page/use-screenshot-drag-gather.ts` | +130 | -0 | +130 |
| `apps/app-frontend/src/features/onboarding/checklist.vue` | +130 | -0 | +130 |
| `apps/app-frontend/src/components/ui/library/library-toolbar/filter-menu.vue` | +127 | -0 | +127 |
| `apps/app-frontend/src/{components/ui/instance_settings/GeneralSettings.vue => features/instances/settings-modal/general-settings.vue}` | +126 | -123 | +3 |
| `apps/app-frontend/src/components/ui/modal/ConfirmDeleteInstanceModal.vue` | +126 | -18 | +108 |
| `apps/app-frontend/src/features/settings/instance-defaults/window-settings.vue` | +125 | -0 | +125 |
| `apps/app-frontend/src/features/settings/syncing/command-history-modal.vue` | +125 | -0 | +125 |
| `apps/app-frontend/src/components/ui/HostingUpdateRequired.vue` | +124 | -0 | +124 |
| `apps/app-frontend/src/providers/content-install.ts` | +119 | -35 | +84 |
| `apps/app-frontend/src/app/shell/title-bar/window-controls.vue` | +119 | -0 | +119 |
| `apps/app-frontend/src/pages/instance/{Files.vue => files/index.vue}` | +117 | -125 | -8 |
| `apps/app-frontend/src/features/instances/settings-modal/shared-instance-installation-settings-controls.vue` | +117 | -0 | +117 |
| `apps/app-frontend/src/pages/instance/share/index.vue` | +113 | -95 | +18 |
| `apps/app-frontend/src/features/library/hidden-instances/use-hidden-instances.ts` | +112 | -0 | +112 |
| `apps/app-frontend/src/app/runtime/use-viewport-scroll-restore.ts` | +111 | -0 | +111 |
| `apps/app-frontend/src/{components/ui/modal/InstanceSettingsModal.vue => features/instances/settings-modal/index.vue}` | +108 | -43 | +65 |
| `apps/app-frontend/src/components/ui/Instance.vue` | +107 | -74 | +33 |
| `apps/app-frontend/src/components/ui/library/instance-group/group-action-buttons.vue` | +106 | -0 | +106 |
| `apps/app-frontend/src/pages/Index.vue` | +105 | -101 | +4 |
| `apps/app-frontend/src/{components/ui/friends/FriendsList.vue => features/friends/friends-list/index.vue}` | +105 | -60 | +45 |
| `apps/app-frontend/src/app/runtime/use-app-loading-state.ts` | +104 | -0 | +104 |
| `apps/app-frontend/src/components/ui/download-manager/external-file-downloads.ts` | +103 | -0 | +103 |
| `apps/app-frontend/src/assets/external/google.svg` | +102 | -20 | +82 |
| `apps/app-frontend/src/components/ui/library/instance-group/instance-card-view.vue` | +101 | -0 | +101 |
| `apps/app-frontend/src/features/library/shared-instances/use-uninstalled-shared-instances.ts` | +101 | -0 | +101 |
| `apps/app-frontend/src/components/ui/library/instance-group/drag-gather.vue` | +99 | -0 | +99 |
| `apps/app-frontend/src/components/ui/download-manager/debug-info-export.ts` | +98 | -0 | +98 |
| `apps/app-frontend/src/features/instances/settings-modal/sharing-settings/use-sharing-settings.ts` | +98 | -0 | +98 |
| `apps/app-frontend/src/components/ui/download-manager/install-job-progress.ts` | +97 | -0 | +97 |
| `apps/app-frontend/src/components/ui/screenshots-page/drag-gather.vue` | +96 | -0 | +96 |
| `apps/app-frontend/src/pages/project/Version.vue` | +93 | -65 | +28 |
| `apps/app-frontend/src/features/settings/system/resource-management-settings/index.vue` | +92 | -0 | +92 |
| `apps/app-frontend/src/app/shell/title-bar/index.vue` | +91 | -0 | +91 |
| `apps/app-frontend/src/components/ui/library/library-toolbar/sort-menu.vue` | +91 | -0 | +91 |
| `apps/app-frontend/src/helpers/install.ts` | +90 | -141 | -51 |
| `apps/app-frontend/src/{components/ui/AppActionBar.vue => app/shell/title-bar/action-bar.vue}` | +90 | -75 | +15 |
| `apps/app-frontend/src/components/ui/ExportModal.vue` | +89 | -141 | -52 |
| `apps/app-frontend/src/helpers/shared-instance-errors.ts` | +89 | -11 | +78 |
| `apps/app-frontend/src/app/shell/sidebar/promotion.vue` | +88 | -0 | +88 |
| `apps/app-frontend/src/components/ui/download-manager/use-download-bar-state.ts` | +88 | -0 | +88 |
| `apps/app-frontend/src/components/ui/instance_settings/InstanceIconEditorModal.vue` | +88 | -0 | +88 |
| `apps/app-frontend/src/components/ui/screenshots-page/toolbar.vue` | +87 | -0 | +87 |
| `apps/app-frontend/src/composables/use-instance-metadata-refresh.ts` | +87 | -0 | +87 |
| `apps/app-frontend/src/pages/project/Versions.vue` | +85 | -73 | +12 |
| `apps/app-frontend/src/components/ui/modal/InstallToPlayModal.vue` | +84 | -62 | +22 |
| `apps/app-frontend/src/components/ui/world/modal/ConfirmRemoveWorldModal.vue` | +84 | -26 | +58 |
| `apps/app-frontend/src/helpers/synced-packs.ts` | +83 | -0 | +83 |
| `apps/app-frontend/src/components/ui/download-manager/shared-instance-publishes.ts` | +81 | -0 | +81 |
| `apps/app-frontend/src/features/settings/display/feature-flag-settings.vue` | +81 | -0 | +81 |
| `apps/app-frontend/src/features/settings/system/resource-management-settings/app-directory/use-app-directory.ts` | +81 | -0 | +81 |
| `apps/app-frontend/src/pages/instance/components/page-header/instance-page-header-server-metadata.vue` | +81 | -0 | +81 |
| `apps/app-frontend/src/{components/ui/friends/FriendsSection.vue => features/friends/friends-list/section.vue}` | +80 | -84 | -4 |
| `apps/app-frontend/src/pages/instance/components/admonitions/shared-instance-unavailable.vue` | +80 | -0 | +80 |
| `apps/app-frontend/src/platform/app-lib/files/commands.ts` | +80 | -0 | +80 |
| `apps/app-frontend/src/platform/app-lib/shared-instances/commands.ts` | +78 | -0 | +78 |
| `apps/app-frontend/src/generated/app-events/postcard/index.d.ts` | +77 | -0 | +77 |
| `apps/app-frontend/src/components/ui/shared-instances/shared-instance-install-modal/index.vue` | +76 | -72 | +4 |
| `apps/app-frontend/src/components/ui/world/modal/DesyncServerModal.vue` | +74 | -0 | +74 |
| `apps/app-frontend/src/features/instances/settings-modal/advanced-installation-settings.vue` | +74 | -0 | +74 |
| `apps/app-frontend/src/components/ui/ErrorModal.vue` | +71 | -34 | +37 |
| `apps/app-frontend/src/components/ui/screenshots-page/drag-preview.vue` | +71 | -0 | +71 |
| `apps/app-frontend/src/components/ui/skin/VirtualSkinSectionList.vue` | +68 | -68 | +0 |
| `apps/app-frontend/src/components/ui/download-manager/download-transfer.ts` | +68 | -0 | +68 |
| `apps/app-frontend/src/features/settings/instance-defaults/java-and-memory-settings/java-installations.vue` | +68 | -0 | +68 |
| `apps/app-frontend/src/composables/use-app-settings.ts` | +67 | -0 | +67 |
| `apps/app-frontend/src/providers/setup/creation-modal.ts` | +66 | -36 | +30 |
| `apps/app-frontend/src/helpers/error-reporting.ts` | +66 | -0 | +66 |
| `apps/app-frontend/src/helpers/synced-options.ts` | +66 | -0 | +66 |
| `apps/app-frontend/src/providers/setup/app-events.ts` | +65 | -0 | +65 |
| `apps/app-frontend/src/i18n.config.ts` | +64 | -4 | +60 |
| `apps/app-frontend/src/components/ui/library/instance-group/drag-preview.vue` | +64 | -0 | +64 |
| `apps/app-frontend/src/features/instances/settings-modal/use-instance-settings-draft.ts` | +64 | -0 | +64 |
| `apps/app-frontend/src/features/settings/instance-defaults/use-default-instance-settings.ts` | +64 | -0 | +64 |
| `apps/app-frontend/src/features/library/shared-instances/use-shared-instance-library-sync.ts` | +63 | -0 | +63 |
| `apps/app-frontend/src/components/ui/shared-instances/shared-instance-invite-handler/use-shared-instance-invite-handler.ts` | +62 | -42 | +20 |
| `apps/app-frontend/src/{components/ui/instance/instance-admonitions => pages/instance/components/admonitions}/index.vue` | +62 | -17 | +45 |
| `apps/app-frontend/src/features/library/shared-instances/use-shared-instance-owners.ts` | +61 | -0 | +61 |
| `apps/app-frontend/src/helpers/worlds.ts` | +60 | -60 | +0 |
| `apps/app-frontend/src/features/hosting/play-handler.vue` | +60 | -0 | +60 |
| `apps/app-frontend/src/components/ui/library/instance-group/instance-shared-badge.vue` | +59 | -0 | +59 |
| `apps/app-frontend/src/features/hosting/prefetch.ts` | +59 | -0 | +59 |
| `apps/app-frontend/src/helpers/settings.ts` | +58 | -3 | +55 |
| `apps/app-frontend/src/shared/breadcrumbs/context.ts` | +58 | -0 | +58 |
| `apps/app-frontend/src/components/ui/skin/BakedSkinButton.vue` | +57 | -0 | +57 |
| `apps/app-frontend/src/providers/onboarding-checklist.ts` | +57 | -0 | +57 |
| `apps/app-frontend/src/routes.js` | +56 | -78 | -22 |
| `apps/app-frontend/src/components/ui/SplashScreen.vue` | +56 | -18 | +38 |
| `apps/app-frontend/src/components/ui/library/library-toolbar/index.vue` | +56 | -0 | +56 |
| `apps/app-frontend/src/features/java/memory-slider.vue` | +56 | -0 | +56 |
| `apps/app-frontend/src/features/instances/instance-actions/instance-action-modals.vue` | +54 | -0 | +54 |
| `apps/app-frontend/src/features/settings/display/hidden-instances-settings/index.vue` | +54 | -0 | +54 |
| `apps/app-frontend/src/features/java/queries.ts` | +52 | -0 | +52 |
| `apps/app-frontend/src/pages/instance/{Logs.vue => logs/index.vue}` | +51 | -63 | -12 |
| `apps/app-frontend/src/{components/ui/AccountsCard.vue => features/minecraft-accounts/accounts-card.vue}` | +51 | -48 | +3 |
| `apps/app-frontend/src/components/ui/library/instance-group/instance-selection-button.vue` | +51 | -0 | +51 |
| `apps/app-frontend/src/features/instances/settings-modal/settings-options-transition.vue` | +51 | -0 | +51 |
| `apps/app-frontend/src/features/news/news-sidebar.vue` | +51 | -0 | +51 |
| `apps/app-frontend/src/platform/adapters/icon-cache.ts` | +49 | -0 | +49 |
| `apps/app-frontend/src/{pages/hosting/manage/Index.vue => platform/adapters/hosting/manage/layout.vue}` | +48 | -23 | +25 |
| `apps/app-frontend/src/helpers/types.d.ts` | +48 | -12 | +36 |
| `apps/app-frontend/src/{composables => platform/adapters}/browse/use-app-server-browse.ts` | +47 | -44 | +3 |
| `apps/app-frontend/src/shared/breadcrumbs/use-breadcrumb.ts` | +47 | -0 | +47 |
| `apps/app-frontend/src/components/ui/minecraft-auth-error-modal/MinecraftAuthErrorModal.vue` | +44 | -40 | +4 |
| `apps/app-frontend/src/helpers/native-drag-drop.ts` | +44 | -0 | +44 |
| `apps/app-frontend/src/components/ui/modal/ModrinthAccountRequiredModal.vue` | +43 | -40 | +3 |
| `apps/app-frontend/src/components/ui/shared-instances/SharedInstancePublishModal.vue` | +42 | -100 | -58 |
| `apps/app-frontend/src/components/ui/NavButton.vue` | +42 | -17 | +25 |
| `apps/app-frontend/src/features/instances/launch-state.ts` | +42 | -0 | +42 |
| `apps/app-frontend/src/features/instances/linked-server/queries.ts` | +42 | -0 | +42 |
| `apps/app-frontend/src/features/instances/settings-modal/default-settings-intro.vue` | +42 | -0 | +42 |
| `apps/app-frontend/src/features/library/messages.ts` | +42 | -0 | +42 |
| `apps/app-frontend/src/features/library/shared-instances/use-shared-instance-menu.ts` | +42 | -0 | +42 |
| `apps/app-frontend/src/features/instances/settings-modal/reset-to-default-button.vue` | +41 | -0 | +41 |
| `apps/app-frontend/src/helpers/startup-debug.ts` | +41 | -0 | +41 |
| `apps/app-frontend/src/features/settings/account/social-settings.vue` | +40 | -0 | +40 |
| `apps/app-frontend/src/helpers/instance-groups.ts` | +40 | -0 | +40 |
| `apps/app-frontend/src/platform/modrinth-client.ts` | +40 | -0 | +40 |
| `apps/app-frontend/src/components/ui/install_flow/AddServerToInstanceModal.vue` | +39 | -20 | +19 |
| `apps/app-frontend/src/composables/use-image-thumbnail.ts` | +38 | -0 | +38 |
| `apps/app-frontend/src/features/settings/system/resource-management-settings/app-directory/use-copy-path.ts` | +38 | -0 | +38 |
| `apps/app-frontend/src/pages/project/Gallery.vue` | +37 | -270 | -233 |
| `apps/app-frontend/AGENTS.md` | +37 | -0 | +37 |
| `apps/app-frontend/src/shared/unsaved-changes/use-unsaved-changes-host.ts` | +37 | -0 | +37 |
| `apps/app-frontend/src/components/ui/world/queries.ts` | +36 | -0 | +36 |
| `apps/app-frontend/src/composables/use-error.js` | +36 | -0 | +36 |
| `apps/app-frontend/src/features/settings/display/language-settings.vue` | +35 | -0 | +35 |
| `apps/app-frontend/src/{components/ui/instance/instance-admonitions/instance-admonitions-shared-instance-stale.vue => pages/instance/components/admonitions/shared-instance-stale.vue}` | +34 | -21 | +13 |
| `apps/app-frontend/src/features/settings/display/hidden-instances-settings/shared-row.vue` | +34 | -0 | +34 |
| `apps/app-frontend/src/pages/instance/instance-context.ts` | +34 | -0 | +34 |
| `apps/app-frontend/src/features/library/shared-instances/actions-context.ts` | +33 | -0 | +33 |
| `apps/app-frontend/src/features/settings/display/hidden-instances-settings/installed-row.vue` | +33 | -0 | +33 |
| `apps/app-frontend/src/components/ui/skin/EditSkinModal.vue` | +32 | -22 | +10 |
| `apps/app-frontend/src/components/ui/SurveyPopup.vue` | +32 | -20 | +12 |
| `apps/app-frontend/src/composables/use-quick-instance-limit.ts` | +32 | -0 | +32 |
| `apps/app-frontend/src/features/library/library-instance.ts` | +32 | -0 | +32 |
| `apps/app-frontend/src/features/updates/new-update-modal/index.vue` | +32 | -0 | +32 |
| `apps/app-frontend/src/platform/adapters/hosting/manage/play-page.vue` | +32 | -0 | +32 |
| `apps/app-frontend/src/components/ui/shared-instances/SharedInstanceUpdateModal.vue` | +31 | -6 | +25 |
| `apps/app-frontend/src/features/instances/settings-modal/sharing-settings/index.vue` | +31 | -0 | +31 |
| `apps/app-frontend/src/platform/adapters/local-file-upload.ts` | +30 | -0 | +30 |
| `apps/app-frontend/src/components/ui/minecraft-auth-error-modal/minecraft-auth-errors.ts` | +29 | -82 | -53 |
| `apps/app-frontend/src/main.js` | +29 | -38 | -9 |
| `apps/app-frontend/src/features/settings/syncing/game-settings-modal/boolean-control.vue` | +29 | -0 | +29 |
| `apps/app-frontend/src/helpers/account-appearance.ts` | +29 | -0 | +29 |
| `apps/app-frontend/src/pages/Screenshots.vue` | +29 | -0 | +29 |
| `apps/app-frontend/src/components/ui/minecraft-required-modal/MinecraftRequiredModal.vue` | +28 | -39 | -11 |
| `apps/app-frontend/src/pages/instance/components/admonitions/shared-instance-owner-update.vue` | +28 | -0 | +28 |
| `apps/app-frontend/src/features/news/queries.ts` | +27 | -0 | +27 |
| `apps/app-frontend/src/platform/app-lib/jre/commands.ts` | +27 | -0 | +27 |
| `apps/app-frontend/src/{components/ui/instance_settings/InstallationSettings.vue => features/instances/settings-modal/installation-settings.vue}` | +26 | -13 | +13 |
| `apps/app-frontend/src/features/library/shared-instances/use-owned-shared-instance-limit.ts` | +26 | -0 | +26 |
| `apps/app-frontend/src/platform/app-lib/install/commands.ts` | +26 | -0 | +26 |
| `apps/app-frontend/src/helpers/ads.js` | +25 | -7 | +18 |
| `apps/app-frontend/src/features/library/hidden-instances/use-hidden-library-instances.ts` | +25 | -0 | +25 |
| `apps/app-frontend/src/pages/instance/share/shared-instance-members-table.vue` | +24 | -307 | -283 |
| `apps/app-frontend/src/features/instances/instance-actions/context.ts` | +23 | -0 | +23 |
| `apps/app-frontend/src/features/library/shared-instances/removal.ts` | +23 | -0 | +23 |
| `apps/app-frontend/src/components/ui/shared-instances/ConfirmRevokeSharedInstanceInviteModal.vue => packages/ui/src/layouts/shared/sharing-settings/components/revoke-invite-modal.vue` | +22 | -38 | -16 |
| `apps/app-frontend/src/components/ui/AddContentButton.vue` | +22 | -23 | -1 |
| `apps/app-frontend/src/components/ui/app-update-button/index.vue` | +22 | -23 | -1 |
| `apps/app-frontend/src/{components/ui/instance/instance-admonitions/instance-admonitions-messages.ts => pages/instance/components/admonitions/messages.ts}` | +22 | -13 | +9 |
| `apps/app-frontend/src/helpers/friends.ts` | +22 | -6 | +16 |
| `apps/app-frontend/src/{composables/instances/use-server-status-query.ts => features/servers/queries.ts}` | +22 | -1 | +21 |
| `apps/app-frontend/src/pages/instance/components/admonitions/shared-instance-restored.vue` | +22 | -0 | +22 |
| `apps/app-frontend/src/features/settings/system/resource-management-settings/app-directory/paths.ts` | +21 | -0 | +21 |
| `apps/app-frontend/src/features/updates/new-update-modal/show-notification.ts` | +21 | -0 | +21 |
| `apps/app-frontend/src/providers/setup.ts` | +20 | -2 | +18 |
| `apps/app-frontend/src/providers/setup/image-viewer-editor.ts` | +20 | -0 | +20 |
| `apps/app-frontend/src/providers/setup/file-drop.ts` | +19 | -19 | +0 |
| `apps/app-frontend/src/features/settings/settings-actions.ts` | +19 | -0 | +19 |
| `apps/app-frontend/src/helpers/user-preferences.ts` | +19 | -0 | +19 |
| `apps/app-frontend/src/pages/instance/share/shared-instance-management-context.ts` | +19 | -0 | +19 |
| `apps/app-frontend/src/platform/app-lib/skins/commands.ts` | +19 | -0 | +19 |
| `apps/app-frontend/src/providers/app-events.ts` | +19 | -0 | +19 |
| `apps/app-frontend/src/providers/setup/user-preferences.ts` | +19 | -0 | +19 |
| `apps/app-frontend/src/composables/use-app-event.ts` | +18 | -0 | +18 |
| `apps/app-frontend/src/helpers/mr_auth.ts` | +17 | -2 | +15 |
| `apps/app-frontend/src/app/runtime/use-shared-instance-lock-sync.ts` | +17 | -0 | +17 |
| `apps/app-frontend/src/shared/composables/use-copy-as-paste.ts` | +17 | -0 | +17 |
| `apps/app-frontend/src/providers/setup/tags.ts` | +16 | -12 | +4 |
| `apps/app-frontend/src/components/ui/InstanceIndicator.vue` | +16 | -6 | +10 |
| `apps/app-frontend/src/features/library/shared-instances/types.ts` | +16 | -0 | +16 |
| `apps/app-frontend/src/features/minecraft-accounts/context.ts` | +16 | -0 | +16 |
| `apps/app-frontend/src/providers/setup/user-country.ts` | +16 | -0 | +16 |
| `apps/app-frontend/src/components/ui/world/modal/EditSingleplayerWorldModal.vue` | +15 | -21 | -6 |
| `apps/app-frontend/src/{composables => features/friends}/use-friends.ts` | +15 | -8 | +7 |
| `apps/app-frontend/src/providers/server-install.ts` | +14 | -11 | +3 |
| `apps/app-frontend/src/{components/ui/settings/account/ProfileSettings.vue => features/settings/account/profile-settings.vue}` | +14 | -7 | +7 |
| `apps/app-frontend/src/components/ui/modal/ModpackAlreadyInstalledModal.vue` | +13 | -19 | -6 |
| `apps/app-frontend/src/components/ui/shared-instances/SharedInstanceAlreadyInstalledModal.vue` | +13 | -19 | -6 |
| `apps/app-frontend/src/components/ui/world/modal/AddServerModal.vue` | +13 | -19 | -6 |
| `apps/app-frontend/src/{components/ui/PrideFundraiserBanner.vue => features/campaigns/pride-fundraiser-banner.vue}` | +13 | -10 | +3 |
| `apps/app-frontend/src/features/library/hidden-instances/queries.ts` | +13 | -0 | +13 |
| `apps/app-frontend/src/generated/app-events/AppEvent.ts` | +13 | -0 | +13 |
| `apps/app-frontend/src/shared/breadcrumbs/index.ts` | +12 | -0 | +12 |
| `apps/app-frontend/eslint.config.mjs` | +11 | -1 | +10 |
| `apps/app-frontend/src/features/settings/app-settings-modal/context.ts` | +11 | -0 | +11 |
| `apps/app-frontend/src/generated/app-events/InstallJobSnapshot.ts` | +11 | -0 | +11 |
| `apps/app-frontend/src/pages/instance/screenshots/index.vue` | +11 | -0 | +11 |
| `apps/app-frontend/src/platform/app-lib/icons/commands.ts` | +11 | -0 | +11 |
| `apps/app-frontend/src/helpers/instance-content.ts` | +10 | -46 | -36 |
| `apps/app-frontend/src/providers/download-progress.ts` | +10 | -17 | -7 |
| `apps/app-frontend/src/components/ui/ModpackVersionModal.vue` | +10 | -12 | -2 |
| `apps/app-frontend/src/features/skins/legacy-preview-storage.ts` | +10 | -0 | +10 |
| `apps/app-frontend/src/platform/dialogs.ts` | +10 | -0 | +10 |
| `apps/app-frontend/src/helpers/analytics.ts` | +9 | -33 | -24 |
| `apps/app-frontend/src/components/ui/world/modal/EditServerModal.vue` | +9 | -13 | -4 |
| `apps/app-frontend/src/pages/instance/share/shared-instance-remove-member-modal.vue` | +9 | -13 | -4 |
| `apps/app-frontend/src/helpers/onboarding-checklist.ts` | +9 | -0 | +9 |
| `apps/app-frontend/src/pages/instance/index.ts` | +9 | -0 | +9 |
| `apps/app-frontend/src/platform/app-lib/hidden-instances/commands.ts` | +9 | -0 | +9 |
| `apps/app-frontend/src/shared/composables/use-cached-server-icon.ts` | +9 | -0 | +9 |
| `apps/app-frontend/package.json` | +8 | -6 | +2 |
| `apps/app-frontend/src/assets/stylesheets/global.scss` | +8 | -4 | +4 |
| `apps/app-frontend/src/generated/app-events/postcard/package.json` | +8 | -0 | +8 |
| `apps/app-frontend/src/generated/app-events/README.md` | +8 | -0 | +8 |
| `apps/app-frontend/src/shared/unsaved-changes/types.ts` | +8 | -0 | +8 |
| `apps/app-frontend/src/{providers/breadcrumbs.ts => shared/breadcrumbs/create-breadcrumb-manager.ts}` | +7 | -93 | -86 |
| `apps/app-frontend/src/components/ui/shared-instances/shared-instance-install-modal/shared-instance-install-summary.vue` | +7 | -7 | +0 |
| `apps/app-frontend/src/pages/instance/share/shared-instance-share-types.ts` | +6 | -20 | -14 |
| `apps/app-frontend/src/helpers/state.ts` | +6 | -16 | -10 |
| `apps/app-frontend/src/{components/ui/settings/account/PrivacySettings.vue => features/settings/account/privacy-settings.vue}` | +6 | -8 | -2 |
| `apps/app-frontend/src/generated/app-events/InstallErrorView.ts` | +6 | -0 | +6 |
| `apps/app-frontend/src/generated/app-events/InstallPhaseDetails.ts` | +6 | -0 | +6 |
| `apps/app-frontend/src/platform/app-lib/jre/types.ts` | +6 | -0 | +6 |
| `apps/app-frontend/src/{components/ui/Breadcrumbs.vue => app/shell/title-bar/breadcrumbs.vue}` | +5 | -12 | -7 |
| `apps/app-frontend/src/components/ui/install_flow/UnknownPackWarningModal.vue` | +5 | -7 | -2 |
| `apps/app-frontend/src/plugins/i18n-debug.ts` | +5 | -5 | +0 |
| `apps/app-frontend/src/platform/app-lib/instances/commands.ts` | +5 | -0 | +5 |
| `apps/app-frontend/src/platform/app-lib/onboarding-checklist/commands.ts` | +5 | -0 | +5 |
| `apps/app-frontend/src/platform/app-lib/settings/commands.ts` | +5 | -0 | +5 |
| `apps/app-frontend/src/platform/external-links.ts` | +5 | -0 | +5 |
| `apps/app-frontend/src/{pages/hosting/manage/Backups.vue => platform/adapters/hosting/manage/backups-page.vue}` | +4 | -5 | -1 |
| `apps/app-frontend/.prettierignore` | +4 | -0 | +4 |
| `apps/app-frontend/src/components/ui/library/view-state.ts` | +4 | -0 | +4 |
| `apps/app-frontend/src/generated/app-events/FriendPayload.ts` | +4 | -0 | +4 |
| `apps/app-frontend/src/generated/app-events/InstallProgress.ts` | +4 | -0 | +4 |
| `apps/app-frontend/src/generated/app-events/LoadingPayload.ts` | +4 | -0 | +4 |
| `apps/app-frontend/src/generated/app-events/LogPayload.ts` | +4 | -0 | +4 |
| `apps/app-frontend/src/generated/app-events/ProcessPayload.ts` | +4 | -0 | +4 |
| `apps/app-frontend/src/components/ui/world/modal/ServerModalBody.vue` | +3 | -9 | -6 |
| `apps/app-frontend/src/{pages/Servers.vue => platform/adapters/hosting/servers-page.vue}` | +3 | -4 | -1 |
| `apps/app-frontend/src/composables/instances/use-managed-content-policy.ts` | +3 | -3 | +0 |
| `apps/app-frontend/src/pages/instance/share/use-shared-instance-members.ts` | +3 | -2 | +1 |
| `apps/app-frontend/src/{providers/instance-settings.ts => features/instances/settings-modal/instance-settings-context.ts}` | +3 | -1 | +2 |
| `apps/app-frontend/src/components/ui/modal/UpdateToPlayModal.vue` | +3 | -1 | +2 |
| `apps/app-frontend/src/assets/icons/instance-file.svg` | +3 | -0 | +3 |
| `apps/app-frontend/src/components/ui/shared-instances/shared-instance-invite-handler/shared-instance-invite-types.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/CommandPayload.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/FriendStatusPayload.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/ImportLauncherType.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstallApiErrorDetails.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstallErrorContext.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstallJavaStep.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstallJobDisplay.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstallJobKind.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstallJobStatus.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstallPhaseId.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstallProgressSecondary.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstallTarget.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstanceGroupsChangedPayload.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/InstancePayload.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/LoadingBarType.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/Log4jEvent.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/ModLoader.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/OnboardingChecklist.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/ProcessPayloadType.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/generated/app-events/WarningPayload.ts` | +3 | -0 | +3 |
| `apps/app-frontend/src/components/ui/shared-instances/shared-instance-install-modal/use-shared-instance-preview-content.ts` | +2 | -53 | -51 |
| `apps/app-frontend/src/components/ui/modal/InstanceModalTitlePrefix.vue` | +2 | -6 | -4 |
| `apps/app-frontend/src/components/ui/URLConfirmModal.vue` | +2 | -4 | -2 |
| `apps/app-frontend/src/plugins/i18n.ts` | +2 | -4 | -2 |
| `apps/app-frontend/src/helpers/metadata.js` | +2 | -2 | +0 |
| `apps/app-frontend/src/helpers/users.ts` | +2 | -2 | +0 |
| `apps/app-frontend/src/{components/ui/instance/instance-admonitions => pages/instance/components/admonitions}/types.ts` | +2 | -1 | +1 |
| `apps/app-frontend/tailwind.config.ts` | +2 | -0 | +2 |
| `apps/app-frontend/src/providers/setup/instance-import.ts` | +1 | -2 | -1 |
| `apps/app-frontend/src/{components/ui/instance/instance-admonitions/instance-admonitions-shared-instance-wrong-account.vue => pages/instance/components/admonitions/shared-instance-wrong-account.vue}` | +1 | -1 | +0 |
| `apps/app-frontend/src/{pages/hosting/manage/Overview.vue => platform/adapters/hosting/manage/overview-page.vue}` | +1 | -1 | +0 |
| `apps/app-frontend/src/helpers/skins.ts` | +1 | -1 | +0 |
| `apps/app-frontend/src/pages/instance/share/use-shared-instance-invite-candidates.ts` | +1 | -1 | +0 |
| `apps/app-frontend/src/components/ui/shared-instances/shared-instance-invite-handler/shared-instance-invite-parser.ts` | +1 | -0 | +1 |
| `apps/app-frontend/src/composables/users/use-user-query.ts` | +1 | -0 | +1 |
| `apps/app-frontend/src/providers/instance-backup.ts` | +1 | -0 | +1 |
| `apps/app-frontend/src/providers/setup/auth.ts` | +1 | -0 | +1 |
| `apps/app-frontend/src/pages/instance/Index.vue` | +0 | -1060 | -1060 |
| `apps/app-frontend/src/composables/browse/install-job-notifications.ts` | +0 | -646 | -646 |
| `apps/app-frontend/src/helpers/rendering/batch-skin-renderer.ts` | +0 | -498 | -498 |
| `apps/app-frontend/src/components/ui/instance-page-header/index.vue` | +0 | -409 | -409 |
| `apps/app-frontend/src/components/RowDisplay.vue` | +0 | -371 | -371 |
| `apps/app-frontend/src/components/GridDisplay.vue` | +0 | -360 | -360 |
| `apps/app-frontend/src/components/ui/settings/instances/DefaultInstanceSettings.vue` | +0 | -333 | -333 |
| `apps/app-frontend/src/components/ui/modal/AppSettingsModal.vue` | +0 | -330 | -330 |
| `apps/app-frontend/src/components/ui/instance_settings/JavaSettings.vue` | +0 | -322 | -322 |
| `apps/app-frontend/src/components/ui/settings/display/BehaviorSettings.vue` | +0 | -302 | -302 |
| `apps/app-frontend/src/components/ui/JavaSelector.vue` | +0 | -301 | -301 |
| `apps/app-frontend/src/components/ui/settings/instances/ResourceManagementSettings.vue` | +0 | -292 | -292 |
| `apps/app-frontend/src/components/ui/instance_settings/SharingSettings.vue` | +0 | -244 | -244 |
| `apps/app-frontend/src/helpers/storage/head-storage.ts` | +0 | -229 | -229 |
| `apps/app-frontend/src/pages/instance/use-shared-instance-state.ts` | +0 | -228 | -228 |
| `apps/app-frontend/src/helpers/storage/skin-preview-storage.ts` | +0 | -216 | -216 |
| `apps/app-frontend/src/components/ui/shared-instances/SharedInstanceInstallationSettingsControls.vue` | +0 | -195 | -195 |
| `apps/app-frontend/src/components/ui/ContextMenu.vue` | +0 | -181 | -181 |
| `apps/app-frontend/src/components/ui/instance_settings/WindowSettings.vue` | +0 | -161 | -161 |
| `apps/app-frontend/src/components/ui/instance_settings/HooksSettings.vue` | +0 | -157 | -157 |
| `apps/app-frontend/src/components/ui/JavaDetectionModal.vue` | +0 | -141 | -141 |
| `apps/app-frontend/src/helpers/events.js` | +0 | -137 | -137 |
| `apps/app-frontend/src/components/ui/settings/display/AppearanceSettings.vue` | +0 | -108 | -108 |
| `apps/app-frontend/src/pages/library/Index.vue` | +0 | -102 | -102 |
| `apps/app-frontend/src/components/ui/WindowControls.vue` | +0 | -93 | -93 |
| `apps/app-frontend/src/store/theme.ts` | +0 | -86 | -86 |
| `apps/app-frontend/src/components/ui/settings/display/LanguageSettings.vue` | +0 | -74 | -74 |
| `apps/app-frontend/src/components/ui/PromotionWrapper.vue` | +0 | -65 | -65 |
| `apps/app-frontend/src/components/ui/instance-page-header/instance-page-header-server-metadata.vue` | +0 | -63 | -63 |
| `apps/app-frontend/src/components/ui/settings/display/FeatureFlagSettings.vue` | +0 | -52 | -52 |
| `apps/app-frontend/src/composables/useJavaTest.ts` | +0 | -52 | -52 |
| `apps/app-frontend/src/components/ui/instance/instance-admonitions/instance-admonitions-shared-instance-unavailable.vue` | +0 | -51 | -51 |
| `apps/app-frontend/src/helpers/jre.js` | +0 | -51 | -51 |
| `apps/app-frontend/src/components/ui/settings/instances/JavaSettings.vue` | +0 | -49 | -49 |
| `apps/app-frontend/src/store/error.js` | +0 | -49 | -49 |
| `apps/app-frontend/src/pages/library/Modpacks.vue` | +0 | -47 | -47 |
| `apps/app-frontend/src/pages/library/Servers.vue` | +0 | -47 | -47 |
| `apps/app-frontend/src/components/ui/instance/instance-admonitions/instance-admonitions-shared-instance-update-available.vue` | +0 | -34 | -34 |
| `apps/app-frontend/src/composables/useMemorySlider.js` | +0 | -21 | -21 |
| `apps/app-frontend/src/providers/app-settings-modal.ts` | +0 | -21 | -21 |
| `apps/app-frontend/src/components/ui/settings/account/SocialSettings.vue` | +0 | -20 | -20 |
| `apps/app-frontend/src/pages/library/Custom.vue` | +0 | -17 | -17 |
| `apps/app-frontend/src/pages/library/Downloaded.vue` | +0 | -17 | -17 |
| `apps/app-frontend/src/providers/setup/loading-state.ts` | +0 | -17 | -17 |
| `apps/app-frontend/src/pages/instance/Overview.vue` | +0 | -13 | -13 |
| `apps/app-frontend/src/pages/library/Overview.vue` | +0 | -13 | -13 |
| `apps/app-frontend/src/pages/instance/index.js` | +0 | -9 | -9 |
| `apps/app-frontend/src/pages/hosting/manage/index.js` | +0 | -8 | -8 |
| `apps/app-frontend/src/pages/library/index.js` | +0 | -8 | -8 |
| `apps/app-frontend/src/pages/index.js` | +0 | -7 | -7 |
| `apps/app-frontend/src/store/state.js` | +0 | -3 | -3 |
| `apps/app-frontend/src/{pages/hosting/manage/Access.vue => platform/adapters/hosting/manage/access-page.vue}` | +0 | -0 | +0 |
| `apps/app-frontend/src/{pages/hosting/manage/Content.vue => platform/adapters/hosting/manage/content-page.vue}` | +0 | -0 | +0 |
| `apps/app-frontend/src/{pages/hosting/manage/Files.vue => platform/adapters/hosting/manage/files-page.vue}` | +0 | -0 | +0 |
| `apps/app-frontend/src/assets/loading/cube-light.webp` | binary | binary | — |
| `apps/app-frontend/src/assets/welcome/modrinth-social-icon.png` | binary | binary | — |

<details><summary>Локализации `apps/app-frontend` (33 файлов, +80110 / -7147)</summary>

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `apps/app-frontend/src/locales/es-ES/index.json` | +3734 | -170 | +3564 |
| `apps/app-frontend/src/locales/ko-KR/index.json` | +3565 | -247 | +3318 |
| `apps/app-frontend/src/locales/uk-UA/index.json` | +3561 | -312 | +3249 |
| `apps/app-frontend/src/locales/es-419/index.json` | +3529 | -163 | +3366 |
| `apps/app-frontend/src/locales/ja-JP/index.json` | +3484 | -244 | +3240 |
| `apps/app-frontend/src/locales/it-IT/index.json` | +3444 | -324 | +3120 |
| `apps/app-frontend/src/locales/ru-RU/index.json` | +3423 | -231 | +3192 |
| `apps/app-frontend/src/locales/vi-VN/index.json` | +3412 | -349 | +3063 |
| `apps/app-frontend/src/locales/pl-PL/index.json` | +3405 | -222 | +3183 |
| `apps/app-frontend/src/locales/pt-BR/index.json` | +3388 | -268 | +3120 |
| `apps/app-frontend/src/locales/de-DE/index.json` | +3381 | -261 | +3120 |
| `apps/app-frontend/src/locales/de-CH/index.json` | +3379 | -259 | +3120 |
| `apps/app-frontend/src/locales/ar-SA/index.json` | +3283 | -217 | +3066 |
| `apps/app-frontend/src/locales/zh-CN/index.json` | +3275 | -281 | +2994 |
| `apps/app-frontend/src/locales/zh-TW/index.json` | +3275 | -260 | +3015 |
| `apps/app-frontend/src/locales/fr-FR/index.json` | +3187 | -271 | +2916 |
| `apps/app-frontend/src/locales/hu-HU/index.json` | +3174 | -291 | +2883 |
| `apps/app-frontend/src/locales/en-US/index.json` | +3108 | -342 | +2766 |
| `apps/app-frontend/src/locales/nl-NL/index.json` | +3102 | -276 | +2826 |
| `apps/app-frontend/src/locales/cs-CZ/index.json` | +2991 | -294 | +2697 |
| `apps/app-frontend/src/locales/sv-SE/index.json` | +2985 | -237 | +2748 |
| `apps/app-frontend/src/locales/tr-TR/index.json` | +2910 | -279 | +2631 |
| `apps/app-frontend/src/locales/he-IL/index.json` | +1657 | -148 | +1509 |
| `apps/app-frontend/src/locales/ms-MY/index.json` | +1261 | -139 | +1122 |
| `apps/app-frontend/src/locales/pt-PT/index.json` | +975 | -141 | +834 |
| `apps/app-frontend/src/locales/ro-RO/index.json` | +759 | -60 | +699 |
| `apps/app-frontend/src/locales/fi-FI/index.json` | +677 | -158 | +519 |
| `apps/app-frontend/src/locales/th-TH/index.json` | +523 | -109 | +414 |
| `apps/app-frontend/src/locales/no-NO/index.json` | +350 | -83 | +267 |
| `apps/app-frontend/src/locales/id-ID/index.json` | +301 | -121 | +180 |
| `apps/app-frontend/src/locales/da-DK/index.json` | +243 | -150 | +93 |
| `apps/app-frontend/src/locales/sr-CS/index.json` | +216 | -144 | +72 |
| `apps/app-frontend/src/locales/fil-PH/index.json` | +153 | -96 | +57 |

</details>

### `packages/app-lib` (484 файлов, +57805 / -9109)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/app-lib/src/install/runner.rs` | +1608 | -656 | +952 |
| `packages/app-lib/src/api/instance/synced_options/orchestration.rs` | +1467 | -0 | +1467 |
| `packages/app-lib/src/api/instance/synced_packs/reconciliation.rs` | +1258 | -0 | +1258 |
| `packages/app-lib/src/state/dirs/move_app_directory.rs` | +1096 | -0 | +1096 |
| `packages/app-lib/src/install/shared_instance.rs` | +1072 | -314 | +758 |
| `packages/app-lib/src/api/instance/synced_servers/operations.rs` | +1019 | -0 | +1019 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/version_changes.rs` | +977 | -0 | +977 |
| `packages/app-lib/src/api/instance/shared/publish.rs` | +904 | -446 | +458 |
| `packages/app-lib/src/api/pack/install_mrpack.rs` | +774 | -335 | +439 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/README.md` | +758 | -0 | +758 |
| `packages/app-lib/src/state/instances/commands/content_mutation.rs` | +720 | -0 | +720 |
| `packages/app-lib/src/api/instance/synced_packs/operations.rs` | +683 | -0 | +683 |
| `packages/app-lib/src/api/instance/screenshots/operations.rs` | +647 | -0 | +647 |
| `packages/app-lib/.sqlx/query-73280fdb7c56d365237cbda6eafe9b137ebf2cb7af6dcaa7f62ab53f9e359ba1.json` | +635 | -0 | +635 |
| `packages/app-lib/src/state/instances/commands/embedded_content_metadata.rs` | +635 | -0 | +635 |
| `packages/app-lib/.sqlx/query-0f485627f6034aab753518d587a90a13ea88d9f536f57dd38030e83fcf287ee5.json` | +606 | -0 | +606 |
| `packages/app-lib/.sqlx/query-9fb4bf0fc6222c2afbba12fe8523615d948a7b1685690731f0f38886def82c6d.json` | +606 | -0 | +606 |
| `packages/app-lib/.sqlx/query-dcd47a2ca922a0d42f0096eb7d90ecb5cce2a56e715f264d20d10f8d0bd57f9e.json` | +606 | -0 | +606 |
| `packages/app-lib/src/api/instance/synced_options/hotbars.rs` | +604 | -0 | +604 |
| `packages/app-lib/src/state/instances/adapters/sqlite/instance_rows.rs` | +579 | -77 | +502 |
| `packages/app-lib/src/api/instance/export_mrpack.rs` | +578 | -164 | +414 |
| `packages/app-lib/src/api/instance/synced_packs/selection.rs` | +549 | -0 | +549 |
| `packages/app-lib/src/api/instance/shared/content.rs` | +542 | -0 | +542 |
| `packages/app-lib/src/util/fetch.rs` | +537 | -148 | +389 |
| `packages/app-lib/src/state/instances/commands/sync_content_files.rs` | +535 | -77 | +458 |
| `packages/app-lib/src/api/instance/synced_options/game_options/settings_editor.rs` | +531 | -0 | +531 |
| `packages/app-lib/src/api/instance/synced_options/game_options/instance_support.rs` | +498 | -0 | +498 |
| `packages/app-lib/src/api/instance/synced_packs/storage.rs` | +493 | -0 | +493 |
| `packages/app-lib/src/launcher/mod.rs` | +482 | -191 | +291 |
| `packages/app-lib/src/api/instance/shared/client.rs` | +479 | -186 | +293 |
| `packages/app-lib/src/api/jre.rs` | +476 | -55 | +421 |
| `packages/app-lib/src/api/instance/files.rs` | +472 | -0 | +472 |
| `packages/app-lib/src/api/instance/synced_options/game_options/write_shared_settings.rs` | +465 | -0 | +465 |
| `packages/app-lib/src/api/instance/shared/install.rs` | +459 | -89 | +370 |
| `packages/app-lib/src/install/recovery.rs` | +456 | -62 | +394 |
| `packages/app-lib/src/util/redactions.rs` | +454 | -0 | +454 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/mod.rs` | +452 | -0 | +452 |
| `packages/app-lib/src/api/instance/synced_options/game_options/read_instance_changes.rs` | +451 | -0 | +451 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/video.rs` | +450 | -0 | +450 |
| `packages/app-lib/src/api/instance/icon.rs` | +446 | -66 | +380 |
| `packages/app-lib/src/api/instance/synced_options/game_options/source_selection.rs` | +431 | -0 | +431 |
| `packages/app-lib/src/state/instances/commands/apply_content_update.rs` | +425 | -198 | +227 |
| `packages/app-lib/src/api/minecraft_skins/assets/default/default_skins.rs` | +423 | -0 | +423 |
| `packages/app-lib/src/api/instance/synced_options/game_options/local_settings_editor.rs` | +417 | -0 | +417 |
| `packages/app-lib/src/state/content_store/adapters/filesystem.rs` | +415 | -0 | +415 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/controls.rs` | +413 | -0 | +413 |
| `packages/app-lib/src/install/store.rs` | +409 | -110 | +299 |
| `packages/app-lib/src/state/instances/commands/list_content.rs` | +408 | -187 | +221 |
| `packages/app-lib/src/api/instance/synced_options/game_options/pack_updates.rs` | +407 | -0 | +407 |
| `packages/app-lib/src/state/runtime_cache.rs` | +382 | -0 | +382 |
| `packages/app-lib/src/state/content_store/commands/file_changes.rs` | +381 | -0 | +381 |
| `packages/app-lib/src/api/instance/synced_servers/storage.rs` | +379 | -0 | +379 |
| `packages/app-lib/src/api/debug_info.rs` | +377 | -0 | +377 |
| `packages/app-lib/src/state/content_store/commands/migration.rs` | +373 | -0 | +373 |
| `packages/app-lib/src/api/instance/synced_options/game_options/options_file.rs` | +371 | -0 | +371 |
| `packages/app-lib/src/api/instance/shared/diff.rs` | +370 | -247 | +123 |
| `packages/app-lib/src/api/minecraft_skins/rendering.rs` | +368 | -0 | +368 |
| `packages/app-lib/src/api/instance/synced_packs/worker.rs` | +347 | -0 | +347 |
| `packages/app-lib/src/api/instance/screenshot_groups.rs` | +341 | -0 | +341 |
| `packages/app-lib/src/api/instance/synced_options/files.rs` | +334 | -0 | +334 |
| `packages/app-lib/src/api/instance/groups.rs` | +330 | -0 | +330 |
| `packages/app-lib/src/state/instances/watcher.rs` | +328 | -50 | +278 |
| `packages/app-lib/src/event/mod.rs` | +318 | -101 | +217 |
| `packages/app-lib/src/state/process.rs` | +314 | -126 | +188 |
| `packages/app-lib/src/api/instance/screenshots/reconciliation.rs` | +310 | -0 | +310 |
| `packages/app-lib/src/api/instance/synced_packs/selection_compatibility.rs` | +285 | -0 | +285 |
| `packages/app-lib/src/api/pack/import/mod.rs` | +279 | -79 | +200 |
| `packages/app-lib/src/state/instances/commands/apply_content_install.rs` | +277 | -453 | -176 |
| `packages/app-lib/src/state/cache.rs` | +275 | -84 | +191 |
| `packages/app-lib/src/api/instance/synced_servers/modpack.rs` | +275 | -0 | +275 |
| `packages/app-lib/src/api/worlds.rs` | +271 | -211 | +60 |
| `packages/app-lib/src/api/instance/shared/relink.rs` | +267 | -0 | +267 |
| `packages/app-lib/src/state/content_store/commands/read_content.rs` | +266 | -0 | +266 |
| `packages/app-lib/src/state/content_store/commands/cache.rs` | +260 | -0 | +260 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/known_vanilla_keys.rs` | +255 | -0 | +255 |
| `packages/app-lib/src/state/content_store/commands/recovery.rs` | +252 | -0 | +252 |
| `packages/app-lib/src/error.rs` | +248 | -112 | +136 |
| `packages/app-lib/src/api/instance/shared/report.rs` | +244 | -0 | +244 |
| `packages/app-lib/src/state/content_store/adapters/verified_files.rs` | +239 | -0 | +239 |
| `packages/app-lib/src/state/instances/adapters/sqlite/screenshot_rows.rs` | +236 | -0 | +236 |
| `packages/app-lib/src/launcher/download.rs` | +235 | -114 | +121 |
| `packages/app-lib/src/state/content_store/commands/instance_files.rs` | +228 | -0 | +228 |
| `packages/app-lib/src/install/model.rs` | +220 | -35 | +185 |
| `packages/app-lib/src/api/minecraft_skins/render_cache.rs` | +214 | -0 | +214 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/accessibility.rs` | +207 | -0 | +207 |
| `packages/app-lib/src/api/instance/synced_options/game_options/api_types.rs` | +203 | -0 | +203 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/chat.rs` | +194 | -0 | +194 |
| `packages/app-lib/src/install/control.rs` | +188 | -0 | +188 |
| `packages/app-lib/src/state/content_store/commands/acquire_content.rs` | +187 | -0 | +187 |
| `packages/app-lib/src/api/instance/synced_options/command_history.rs` | +185 | -0 | +185 |
| `packages/app-lib/src/state/mod.rs` | +184 | -78 | +106 |
| `packages/app-lib/src/api/pack/install_from.rs` | +180 | -104 | +76 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/sound.rs` | +177 | -0 | +177 |
| `packages/app-lib/src/launcher/hooks.rs` | +165 | -0 | +165 |
| `packages/app-lib/src/state/content_store/commands/verify_content.rs` | +159 | -0 | +159 |
| `packages/app-lib/src/state/settings.rs` | +156 | -45 | +111 |
| `packages/app-lib/src/api/instance/shared/mod.rs` | +150 | -43 | +107 |
| `packages/app-lib/src/state/dirs/move_app_directory/managed_content.rs` | +150 | -0 | +150 |
| `packages/app-lib/src/state/content_store/store.rs` | +147 | -0 | +147 |
| `packages/app-lib/src/launcher/profile.rs` | +143 | -0 | +143 |
| `packages/app-lib/src/api/instance/run.rs` | +140 | -74 | +66 |
| `packages/app-lib/src/api/instance/synced_packs/mod.rs` | +139 | -0 | +139 |
| `packages/app-lib/src/state/instances/commands/game_options.rs` | +136 | -0 | +136 |
| `packages/app-lib/src/state/minecraft_auth.rs` | +132 | -30 | +102 |
| `packages/app-lib/src/api/instance/synced_servers/types.rs` | +131 | -0 | +131 |
| `packages/app-lib/src/state/content_store/adapters/stored_objects.rs` | +130 | -0 | +130 |
| `packages/app-lib/src/api/instance.rs` | +128 | -22 | +106 |
| `packages/app-lib/src/api/instance/projects.rs` | +127 | -88 | +39 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/data_versions.rs` | +127 | -0 | +127 |
| `packages/app-lib/src/api/instance/synced_options/game_options/fullscreen.rs` | +127 | -0 | +127 |
| `packages/app-lib/migrations/20260819120000_instance-synced-options.sql` | +123 | -0 | +123 |
| `packages/app-lib/src/state/dirs.rs` | +122 | -334 | -212 |
| `packages/app-lib/src/api/instance/shared/icons.rs` | +119 | -0 | +119 |
| `packages/app-lib/.sqlx/query-15779eadd05e60411e51367c91c9ef6222b0c25bbaa0289cf9a205ea401c8457.json` | +117 | -0 | +117 |
| `packages/app-lib/.sqlx/query-3426d4a94c809e3a121323994d8346e628a46dba8462c602c86cd326fb7d2ecf.json` | +117 | -0 | +117 |
| `packages/app-lib/.sqlx/query-67109d9f8d123bc89c5c07d46cbba1a15e90793fff78d6a0413e58d5cba6a528.json` | +117 | -0 | +117 |
| `packages/app-lib/src/event/emit.rs` | +114 | -91 | +23 |
| `packages/app-lib/.sqlx/query-6db40d30b3beca48327edfa92dfba2c8b9074904d1012079660de316a20e7dfa.json` | +114 | -17 | +97 |
| `packages/app-lib/src/api/instance/synced_options/game_options/resource_pack_options.rs` | +114 | -0 | +114 |
| `packages/app-lib/src/api/instance/synced_servers/codec.rs` | +113 | -0 | +113 |
| `packages/app-lib/src/api/instance/synced_options/game_options/catalog/legacy_key_bindings.rs` | +112 | -0 | +112 |
| `packages/app-lib/src/state/content_store/adapters/sqlite/stored_file_rows.rs` | +111 | -0 | +111 |
| `packages/app-lib/src/state/instances/adapters/sqlite/content_rows.rs` | +110 | -14 | +96 |
| `packages/app-lib/.sqlx/query-6f17b1880668e6efb235eaa3808bd64a1c6bb5fc5f3c0082500afdcfa7340efa.json` | +110 | -0 | +110 |
| `packages/app-lib/.sqlx/query-a83e168791306f30ee6f03a274398455c6db66d485824f27ab198c3f00de1770.json` | +110 | -0 | +110 |
| `packages/app-lib/src/state/content_store/domain/paths.rs` | +110 | -0 | +110 |
| `packages/app-lib/src/state/onboarding_checklist.rs` | +106 | -0 | +106 |
| `packages/app-lib/.sqlx/query-c4a7ef44cae3241d2afb444ea7819b83e3a6663fbd52b0198a0f2a5cd97c3961.json` | +98 | -0 | +98 |
| `packages/app-lib/src/api/instance/synced_options/pending.rs` | +97 | -0 | +97 |
| `packages/app-lib/src/api/upload.rs` | +95 | -0 | +95 |
| `packages/app-lib/src/state/instances/commands/check_content_updates.rs` | +93 | -25 | +68 |
| `packages/app-lib/src/api/instance/lifecycle.rs` | +93 | -19 | +74 |
| `packages/app-lib/.sqlx/query-571538bbe8cd8cd1567465e2c7ead0b8ba244cb5f798f2127b3eb75778fc5128.json` | +93 | -0 | +93 |
| `packages/app-lib/src/state/hidden_instances.rs` | +92 | -0 | +92 |
| `packages/app-lib/.sqlx/query-1f0fe2b4a4c39b3083cd34f4816d2d2c7babd876d979d275ad62cf70cde678fe.json` | +91 | -13 | +78 |
| `packages/app-lib/.sqlx/query-24f680696234c38dc297af9bff2c0b4c77337cfe53e39de37cc0201e2d973533.json` | +91 | -13 | +78 |
| `packages/app-lib/.sqlx/query-399142056f8a1325d885c37ca8f2e593c961d09a3933066aaed01e27ef5bd283.json` | +91 | -13 | +78 |
| `packages/app-lib/.sqlx/query-3a37cede69531f9efc2bbfc4adc92700c486467dd187f16bf22b34289fccff98.json` | +91 | -13 | +78 |
| `packages/app-lib/.sqlx/query-6a4dd5b455a6aa19bb866faa915b8bfd4b7aca017e919d6240d7e1e2fc412e5c.json` | +91 | -13 | +78 |
| `packages/app-lib/.sqlx/query-8daa2109fa7affe35b94d1fe3823ffe7601c0bca00db4ea0c8dc709bcf5642eb.json` | +91 | -13 | +78 |
| `packages/app-lib/.sqlx/query-a1681a1932f01490c3282aa45a3dccdc7bb14128f797b2e3b64c43c86ee4cba8.json` | +91 | -13 | +78 |
| `packages/app-lib/.sqlx/query-eff7928f6ef38c2fa7d59897814a157bbe19a6f443e34c1452119f2bb6a3e1e1.json` | +91 | -13 | +78 |
| `packages/app-lib/.sqlx/query-fbdf27acfedbf52fe79ef2db7cf29b5cd8b86308ef1202b3f06570bbb6e1419e.json` | +91 | -13 | +78 |
| `packages/app-lib/src/api/instance/synced_options/game_options/mod.rs` | +90 | -0 | +90 |
| `packages/app-lib/.sqlx/query-083e4766729cc70fd43bcc2b920165d10b9a34a68eb4e85b7380eee167db92b0.json` | +86 | -0 | +86 |
| `packages/app-lib/.sqlx/query-2e2ed9e9ad4f976aeec0beb20dbe5d2ba93a2f7ab22645c855d26c0f516c2abd.json` | +86 | -0 | +86 |
| `packages/app-lib/.sqlx/query-4941c7e12d6fa340497437faf2d14778e4ce85ac9ea1a7dbe40e51e7a88c4861.json` | +86 | -0 | +86 |
| `packages/app-lib/.sqlx/query-a7ac24089aba07d1294d01f288c8a9abecb8355823421ea4441650f32fd7b16b.json` | +86 | -0 | +86 |
| `packages/app-lib/src/api/mr_auth.rs` | +84 | -15 | +69 |
| `packages/app-lib/src/launcher/library.rs` | +83 | -0 | +83 |
| `packages/app-lib/src/util/platform.rs` | +82 | -7 | +75 |
| `packages/app-lib/src/api/pack/import/curseforge.rs` | +79 | -31 | +48 |
| `packages/app-lib/.sqlx/query-322be8068c58f2d22a3f3513f4fc1eb59ef1f4ea6f15de754a22cfbc3e316bce.json` | +77 | -11 | +66 |
| `packages/app-lib/.sqlx/query-9a37a9970c1857440830a20a6a6c1136beee1d9bcafaa10e512c8c0ab77952a2.json` | +77 | -11 | +66 |
| `packages/app-lib/.sqlx/query-a61fb2065d009f6a70e8eba96666fe45c7b986988ed5f6536b694108166b3803.json` | +77 | -11 | +66 |
| `packages/app-lib/src/util/content_hash.rs` | +77 | -0 | +77 |
| `packages/app-lib/migrations/20260918120000_promote-behavior-settings.sql` | +75 | -0 | +75 |
| `packages/app-lib/src/api/instance/synced_options/game_options/launch_overrides.rs` | +75 | -0 | +75 |
| `packages/app-lib/.sqlx/query-d8f74c9d677ac6cc41503f1c88d3b360940b0419833a5679133fff5faaa81201.json` | +74 | -0 | +74 |
| `packages/app-lib/.sqlx/query-215fd59e6532ee2994dc78ef187c33a60a17a64e75b3ae0e27ef8a7b441af710.json` | +70 | -10 | +60 |
| `packages/app-lib/.sqlx/query-3a6a810f35329133faf35bec48d55230904ec66d400171e94e9d36af24c458f3.json` | +70 | -10 | +60 |
| `packages/app-lib/.sqlx/query-59a314ee065e24af6d7138fcf11eed0eafc29732a15f25d051964660941c8d33.json` | +70 | -10 | +60 |
| `packages/app-lib/.sqlx/query-6d76a6f26705044500983aaae9796a39ac667278b0c805da2320384a37c3baa1.json` | +70 | -10 | +60 |
| `packages/app-lib/src/api/minecraft_skins.rs` | +69 | -62 | +7 |
| `packages/app-lib/src/launcher/args.rs` | +68 | -82 | -14 |
| `packages/app-lib/src/api/settings.rs` | +68 | -1 | +67 |
| `packages/app-lib/src/state/content_store/adapters/sqlite/instance_storage_rows.rs` | +68 | -0 | +68 |
| `packages/app-lib/src/state/instances/commands/create_instance.rs` | +67 | -47 | +20 |
| `packages/app-lib/migrations/20260724120000_instance-group-definitions.sql` | +65 | -0 | +65 |
| `packages/app-lib/migrations/20260827120000_game-options-sync.sql` | +65 | -0 | +65 |
| `packages/app-lib/src/state/instances/model/instance.rs` | +64 | -6 | +58 |
| `packages/app-lib/src/state/instance_locks.rs` | +64 | -0 | +64 |
| `packages/app-lib/src/api/instance/shared/types.rs` | +62 | -1 | +61 |
| `packages/app-lib/.sqlx/query-58c94159c024a407b7291a16ac5cd6b28eddf7e6366de078850788d2b3128d0b.json` | +62 | -0 | +62 |
| `packages/app-lib/.sqlx/query-a1313b9534a5eec443721ad6ac904f808cff64f5341e2b82bc6b934fb99078b3.json` | +62 | -0 | +62 |
| `packages/app-lib/.sqlx/query-baa15329484896237f57ee6b585c4c7b4a5c56ddb12b7fbe2d8d63936853312e.json` | +62 | -0 | +62 |
| `packages/app-lib/.sqlx/query-c7ade4d5f2b4b910b8d3a100d7285ac08744fc65c686cc185c1af97ea7f0738a.json` | +62 | -0 | +62 |
| `packages/app-lib/src/state/instances/model/game_options.rs` | +61 | -0 | +61 |
| `packages/app-lib/src/install/diagnostics.rs` | +59 | -114 | -55 |
| `packages/app-lib/src/state/instances/commands/shared_instance.rs` | +59 | -41 | +18 |
| `packages/app-lib/src/api/server_address.rs` | +57 | -29 | +28 |
| `packages/app-lib/src/state/content_store/adapters/downloads.rs` | +57 | -0 | +57 |
| `packages/app-lib/src/state/instances/commands/edit_instance.rs` | +56 | -23 | +33 |
| `packages/app-lib/.sqlx/query-7143099dcf9257477a4bc399cf33d250db42b88bdc02129733a3741893b1a501.json` | +55 | -7 | +48 |
| `packages/app-lib/src/state/db_backup.rs` | +54 | -7 | +47 |
| `packages/app-lib/.sqlx/query-6e3fa492c085ebb8e7280dd4d55cdcf73da199ea6ac05ee3ee798ece80d877cf.json` | +51 | -8 | +43 |
| `packages/app-lib/src/util/server_ping.rs` | +50 | -35 | +15 |
| `packages/app-lib/.sqlx/query-27958cce6c5ed137310edc76fd113d164438273c75ad4f22a4b81003e737da67.json` | +50 | -0 | +50 |
| `packages/app-lib/.sqlx/query-5efbbb5907179d7f41c85c2f2d20ac10aaa31ba3c0b7526377c67d296622b82a.json` | +50 | -0 | +50 |
| `packages/app-lib/.sqlx/query-6e8707551a6154d73d58ac54d35dc78ed283e6ce57c9a2332645df74b359b5f7.json` | +50 | -0 | +50 |
| `packages/app-lib/.sqlx/query-6f823e660edd0fe5c03b0c53a7b3b8f01d2cb6f559ed391efbb55b1eafca3a52.json` | +50 | -0 | +50 |
| `packages/app-lib/.sqlx/query-82437489976c0820a454402ae19566b5617050abb5be7003b48a0dd90a1927e9.json` | +50 | -0 | +50 |
| `packages/app-lib/.sqlx/query-9dbcad56f76eca4497e928a6367f9d3a54720cbdcdf957b985ec7bef43dbe978.json` | +50 | -0 | +50 |
| `packages/app-lib/src/state/mr_auth.rs` | +48 | -35 | +13 |
| `packages/app-lib/src/api/users.rs` | +47 | -2 | +45 |
| `packages/app-lib/src/install/events.rs` | +44 | -42 | +2 |
| `packages/app-lib/src/logger.rs` | +43 | -3 | +40 |
| `packages/app-lib/.sqlx/query-727e3e1bc8625bbcb833920059bb8cea926ac6c65d613904eff1d740df30acda.json` | +42 | -6 | +36 |
| `packages/app-lib/.sqlx/query-bf7d47350092d87c478009adaab131168e87bb37aa65c2156ad2cb6198426d8c.json` | +42 | -6 | +36 |
| `packages/app-lib/migrations/20260819130000_screenshot-groups.sql` | +41 | -0 | +41 |
| `packages/app-lib/src/util/io.rs` | +40 | -21 | +19 |
| `packages/app-lib/src/state/db.rs` | +40 | -5 | +35 |
| `packages/app-lib/src/api/pack/import/mmc.rs` | +39 | -25 | +14 |
| `packages/app-lib/src/state/content_store/adapters/sqlite/retention_rows.rs` | +39 | -0 | +39 |
| `packages/app-lib/src/state/content_store/mod.rs` | +39 | -0 | +39 |
| `packages/app-lib/src/state/legacy_converter.rs` | +38 | -8 | +30 |
| `packages/app-lib/.sqlx/query-10a2857ec0152359f562650711ec7a2b421a4350290ce3dd27075567e67c7ad2.json` | +38 | -0 | +38 |
| `packages/app-lib/.sqlx/query-1499ce88ed936711e88354f6123f719165ad8b7fe31ec84b8a6b31a45a00e634.json` | +38 | -0 | +38 |
| `packages/app-lib/.sqlx/query-18050b91c80f2cc7d218aa334e6bdab9e29c3e8f8401225d8351348e51cbe314.json` | +38 | -0 | +38 |
| `packages/app-lib/.sqlx/query-4e75c5ee789d5a781967fc0845f12e9c53683afbe05ab5f441c5f5fb1bce0472.json` | +38 | -0 | +38 |
| `packages/app-lib/.sqlx/query-51adcaf25852937edaf46a304e85dcf59f91565296e9ae97d210249cdcc29cfc.json` | +38 | -0 | +38 |
| `packages/app-lib/.sqlx/query-62f5275f1213e3cf1c3cb636cd8d25e2fdf082bd0a189a5395ec61376dba8f86.json` | +38 | -0 | +38 |
| `packages/app-lib/.sqlx/query-6787d19c235ae92fc05f08782173a59d340a3ba4a0543539fd37ead0f9813a37.json` | +38 | -0 | +38 |
| `packages/app-lib/.sqlx/query-7760e09e0b6d13ebfe20209d5fcf2ac50dbec2b878fc63932d624c65720a519e.json` | +38 | -0 | +38 |
| `packages/app-lib/.sqlx/query-8540ff309e2e5eaef1a3f76bdf877504cc79e5b200d5c260d86bb33e093112d9.json` | +38 | -0 | +38 |
| `packages/app-lib/migrations/20260910120000_shared-content-store.sql` | +37 | -0 | +37 |
| `packages/app-lib/src/api/instance/shared/library.rs` | +37 | -0 | +37 |
| `packages/app-lib/src/state/content_store/adapters/sqlite/file_change_rows.rs` | +37 | -0 | +37 |
| `packages/app-lib/src/api/handler.rs` | +36 | -21 | +15 |
| `packages/app-lib/AGENTS.md` | +36 | -0 | +36 |
| `packages/app-lib/src/api/onboarding_checklist.rs` | +36 | -0 | +36 |
| `packages/app-lib/src/api/instance/install.rs` | +35 | -11 | +24 |
| `packages/app-lib/.sqlx/query-bc1aeb495ae53607e0e74e000af911bd93f57ba4a57d847d585c6189779409c7.json` | +35 | -5 | +30 |
| `packages/app-lib/Cargo.toml` | +34 | -20 | +14 |
| `packages/app-lib/src/state/instances/content.rs` | +34 | -2 | +32 |
| `packages/app-lib/src/api/instance/shared/invites.rs` | +33 | -17 | +16 |
| `packages/app-lib/.sqlx/query-20f9695b5f76d5ad39784b1b702c0209e6544cc81d39ded9e485e9f31b318645.json` | +33 | -0 | +33 |
| `packages/app-lib/src/api/instance/hidden.rs` | +33 | -0 | +33 |
| `packages/app-lib/src/api/instance/synced_options/mod.rs` | +31 | -0 | +31 |
| `packages/app-lib/.sqlx/query-28b3e3132d75e551c1fa14b8d3be36adca581f8ad1b90f85d3ec3d92ec61e65e.json` | +30 | -5 | +25 |
| `packages/app-lib/migrations/20260715165608_onboarding-checklist.sql` | +30 | -0 | +30 |
| `packages/app-lib/src/state/content_store/model/storage.rs` | +30 | -0 | +30 |
| `packages/app-lib/src/util/jre.rs` | +29 | -34 | -5 |
| `packages/app-lib/src/state/content_store/model/file_change.rs` | +29 | -0 | +29 |
| `packages/app-lib/THIRD_PARTY.md` | +29 | -0 | +29 |
| `packages/app-lib/.sqlx/query-18881c0c2ec1b0cc73fa13b4c242dfc577061b92479ce96ffb30a457939b5ffe.json` | +28 | -4 | +24 |
| `packages/app-lib/.sqlx/query-265f9c9ad992da0aeaf69c3f0077b54a186b98796ec549c9d891089ea33cf3fc.json` | +28 | -4 | +24 |
| `packages/app-lib/.sqlx/query-57df2984dd65b408473ed1ae86b0215f46946f9b9043d4b037e3a4d5b27e0373.json` | +28 | -4 | +24 |
| `packages/app-lib/.sqlx/query-70f0b9c833e36fecb9c13496149cad79c4cab21a58fbd0614cce668f96b391ef.json` | +28 | -4 | +24 |
| `packages/app-lib/.sqlx/query-a1217622558d50ee18e7ba0d85e991032037aaccfeca64dc076f0dcc826c108a.json` | +28 | -4 | +24 |
| `packages/app-lib/src/api/instance/synced_servers/mod.rs` | +27 | -0 | +27 |
| `packages/app-lib/.sqlx/query-0365707ab9d9b9eb4f189fa9f888fa2c60ebd20a6c10d62fbae546780863d7f7.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-08c0ca116e5f5d3f291636a30b7e282e5fb0c13fa91f5ab29caf4f18293d00f9.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-0f66133eae064cc4b6bc079302d5b56c11ddfa4e1512cbda761e10cba5d78e68.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-131714a506621d4c23ad67ab2e514e8b8504dafed3f7c000b19f70de5e6c1f92.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-4edd038365d501087843f34c79268fc14339ee18b118d6b1da9c685a67729704.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-6c4e4329e4cdc336ae03b968e3bf29ad24326915cecc3a2d427914c1083fdfb2.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-73a5b7a4b61a75705f6ed3ea370ec66677b42cdd09b8ae87cee0ef89d3875681.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-743f351ba5f612262b98b0a12dc2a75e1c92cece3b2715f9a3392c058e9347a8.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-7910c1ad01f960e2cc87769d332eb13fe8d6beaa5b78a308397bcb82a51d3b0f.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-9182f6a8ea76fef826b442ff07ae8f44f71a1e3131d56e06aae05b26d4bbdebd.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-98fbd284e94d1c509ded25c1c17004b3283447e78920e762bcac2765fca6f3eb.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-a27af45c646b3bea98974f0b2f63c6f3e5719319ce8469e0304fd2d93e046006.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-c264c05f91394756ef724b6cbb0c4ab5534a7f105cf386b53ac44c5527d2e2e7.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-d0e912b402ce9b503e09de7b1eb3c24d491181c451089305ef101792aa61880a.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-ec00a599037bcf5fb080eb0f7cab1beaaca1254a4abcf2955c7af3bc5086f9cc.json` | +26 | -0 | +26 |
| `packages/app-lib/.sqlx/query-ecaa2289de752ca47fe4048b984fe7060917c55e4d36cff4ef7e2cc9da0f067d.json` | +26 | -0 | +26 |
| `packages/app-lib/migrations/20260902130000_promote-instance-navigation-settings.sql` | +25 | -0 | +25 |
| `packages/app-lib/src/state/content_store/model/instance_file.rs` | +25 | -0 | +25 |
| `packages/app-lib/migrations/20260908120000_game-option-locales.sql` | +24 | -0 | +24 |
| `packages/app-lib/src/state/content_store/adapters/sqlite/settings_rows.rs` | +24 | -0 | +24 |
| `packages/app-lib/src/state/content_store/domain/file_changes.rs` | +24 | -0 | +24 |
| `packages/app-lib/src/state/instances/model/launch.rs` | +24 | -0 | +24 |
| `packages/app-lib/src/state/instances/commands/remove_instance.rs` | +23 | -5 | +18 |
| `packages/app-lib/src/state/instances/commands/get_instance.rs` | +23 | -4 | +19 |
| `packages/app-lib/migrations/20260911120000_linked-server-project-source.sql` | +23 | -0 | +23 |
| `packages/app-lib/src/state/installs.rs` | +22 | -0 | +22 |
| `packages/app-lib/.sqlx/query-04f5865f385587a5549968435989a86ebcae5a03e52e90d9b0f08f1c4263b4c8.json` | +21 | -3 | +18 |
| `packages/app-lib/.sqlx/query-1397c1825096fb402cdd3b5dae8cd3910b1719f433a0c34d40415dd7681ab272.json` | +21 | -3 | +18 |
| `packages/app-lib/.sqlx/query-4fcbab7d62067af3837c3028f947810ee5086d4dcd194d32d2636d9970461d86.json` | +21 | -3 | +18 |
| `packages/app-lib/.sqlx/query-90c4007e0beb32aeae2eec5ffdc88c39385d404b09ceedc015db58fe60032893.json` | +21 | -3 | +18 |
| `packages/app-lib/.sqlx/query-166c4f42eab67dfe1b83d6c29374ae6a27161b7bdd38ba8b4bbbb900d43fc3c8.json` | +21 | -0 | +21 |
| `packages/app-lib/.sqlx/query-207f7dd38b90a8f4e816eb589edfdbaf0bb8d1e05c816defe9b5f9ab50f64e16.json` | +21 | -0 | +21 |
| `packages/app-lib/.sqlx/query-247aa979f6f6fd116b832cc5a513bd43f0aaa4b554c2a3cac6fb1079e539bf27.json` | +21 | -0 | +21 |
| `packages/app-lib/.sqlx/query-7062aaed9cde80d865cf4c845cb40fb48d24b62a5ddddfc6de2f14b80d2bfc7c.json` | +21 | -0 | +21 |
| `packages/app-lib/.sqlx/query-7b17b6dc7e42a064a0f6e501d8b45eeeca9734a94f958f43a1605a38235b5fe0.json` | +21 | -0 | +21 |
| `packages/app-lib/.sqlx/query-b012838123b5acd053412951b0044857cc3145d7936b79ab4cf6adcbeeec3095.json` | +21 | -0 | +21 |
| `packages/app-lib/.sqlx/query-e6a85166a48a4350d3876e3902ad04834e26b15af36df178c16da30b5fdda090.json` | +21 | -0 | +21 |
| `packages/app-lib/.sqlx/query-f0b9a997d247d3b53604e96c075b5ef93185aab1e2722fd13bbdae287d988c2f.json` | +21 | -0 | +21 |
| `packages/app-lib/.sqlx/query-fc91a68aaf7e6762d3bddbd4fe4e461b77671619a65fb809bd9b8ed9ab71baaa.json` | +21 | -0 | +21 |
| `packages/app-lib/.sqlx/query-fd2eb3ed33e2a0eaca507bbe156640acd542e91c99fa491b282542ec4c58032c.json` | +21 | -0 | +21 |
| `packages/app-lib/migrations/20261022120000_install-job-requests.sql` | +21 | -0 | +21 |
| `packages/app-lib/src/state/instance_types.rs` | +20 | -0 | +20 |
| `packages/app-lib/src/install/mod.rs` | +19 | -10 | +9 |
| `packages/app-lib/src/state/instances/commands/mod.rs` | +19 | -4 | +15 |
| `packages/app-lib/migrations/20260805120000_instance-icon-editor.sql` | +19 | -0 | +19 |
| `packages/app-lib/src/api/mod.rs` | +17 | -11 | +6 |
| `packages/app-lib/src/api/minecraft_auth.rs` | +17 | -8 | +9 |
| `packages/app-lib/src/state/instances/mod.rs` | +17 | -3 | +14 |
| `packages/app-lib/src/state/synced_options.rs` | +17 | -0 | +17 |
| `packages/app-lib/src/state/java_globals.rs` | +16 | -6 | +10 |
| `packages/app-lib/src/state/instances/adapters/filesystem.rs` | +16 | -1 | +15 |
| `packages/app-lib/src/state/presence.rs` | +16 | -0 | +16 |
| `packages/app-lib/src/api/instance/content.rs` | +15 | -1 | +14 |
| `packages/app-lib/migrations/20260828120000_reset-synced-option-defaults.sql` | +15 | -0 | +15 |
| `packages/app-lib/src/state/content_store/model/mod.rs` | +15 | -0 | +15 |
| `packages/app-lib/.sqlx/query-4f77cf56fe22238aab41807ff8bce90b723db3f93d7f94c257275407294f25cc.json` | +14 | -2 | +12 |
| `packages/app-lib/.sqlx/query-6a50d8ad0da3a935f81b1d82a20b92871f6c9ad14b05460eaaf028221773d147.json` | +14 | -2 | +12 |
| `packages/app-lib/src/state/friends.rs` | +13 | -14 | -1 |
| `packages/app-lib/src/state/content_store/model/reports.rs` | +13 | -0 | +13 |
| `packages/app-lib/src/util/rpc.rs` | +12 | -18 | -6 |
| `packages/app-lib/src/lib.rs` | +12 | -2 | +10 |
| `packages/app-lib/src/state/instances/model/link.rs` | +12 | -1 | +11 |
| `packages/app-lib/.sqlx/query-006f7c73e672da9d9d607e58ce0926ef4cd958146c16797d589f347626dbab7e.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-02296a1c78be0fc554d45f649f66cd93cbda64f940a3dcd2e6fbbebc8c722104.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-04b62cdfd635acb3d700211a104706fce514b070987a4ff2047afa18ee60d237.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-06e155e02c8d097e32f18b161b3fbd69200515a3e90400d7d002acd86cf03a8c.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-07677fcb343d4c44851481304355dcebba094dfcdfdc036b59f66c9cb1e62f6f.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-07e6734fde2a3a830147d7e5c67814010a07e230a635e56a5455cc606f40415f.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-0a4540e8c33c71222a68ff5ecc1a167b406de9961ac3cc69649c6152a6d7a9b7.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-0a9977b44045c6d0e974770deabc5cb51b41bf5fa94b8bd4b9676f360bf2de7e.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-0c2570758978e370bc2b3240874001e6e09eaf922553d5bbfefd6d12c01eb98f.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-0ce78dda544dec24966f08687256104a11bf1c0901a232a0e84f86f27c21ddd6.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-114344e830e9e53412f75d9ca52c2c3b8e400ffaddb7331ac154b52336830e91.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-117563d32f10e1e0f678d606aa5edac01d302922e9f44c4375046cc7ab5c367b.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-14cb855184725b3e891d2365563f262f9d961d1a0bf170c890ce61bb1dea1dc5.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-153c530212970f625cdf0e1a28639bbb3d82051c9bcfc10bc5fa66e44c356215.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-16ff7e3f6efa13aeee64468c0d089ea4f165a4a2405a069dd95326cc1c1bda8e.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-1a1d2e6b837d5f2b43069f4de9f5f60241f1526302015b8098ec8fd68c9743d3.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-1d66f3fb56c2e74146f8bc3b2985ed33f902980977f795d38f062bf7438c8334.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-209158894a8658b61fda164cb35bd807403238b5fd6891803a00464dbfa663fc.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-21e3381cbb8b3dc23fc05bcac5ae2d054c9c0587b84b7f7e19af5f9ef50422fe.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-253ab2ee7d3504fbc1b098739d06c0c2b1a888ea6c6c0542f4713b03bbafea7b.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-29d7a7578c6bf4a446eff7f68d1ebe2080733c323ec58f86969d9d1fdb4ba076.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-2ede94b5eab73255500fbd4b6f7eb85abf6c98d4bdfcd93a9a6054e9d5235099.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-30c81477e111c10c0f14a934a715cb0f2aa00efd488cf89f6aa9be94078c847d.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-39459b06ceb9ca531c476c6a77e40087e771dfafc968144db5978c570e68a884.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-3ad4711be00a29f9c84b1529f7cd8329d4bd301d4cfae600ff08564075e45989.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-3b97f2c92fe42ade6a2981cc89750386782589c77c0517026489d8928149941b.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-465bc85ac3abc47c9179cf2f09e55a1a303360c04d865980ce37248b05ea3994.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-48c53bc771b0c2af2ccef50cd121ab4de4ed309b54239bacb54b0d173c4e5acb.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-4b8b302590a9ab956823789dfe9b09b1fe8be840b4a14ad2636d7bb558cc62a1.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-5026df81edab9891eb69be610f2d5c5b3ed5c0d5e515a956e1ed4a722408748b.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-5616069c5dd7233ef7cf867ac8367fdc4ff254e929cafce9fd3ff38449e88b89.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-58d7b3809798f5476eaa56f23a37668cfd117f83baab840228dbd5f6c6e9fe89.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-58dbcc46287aa386bb87bebc0a94bbbe293834ffd7b86b260a7bccb6c8028d92.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-594d467502949a7c157cdcc55fd025a839f7843f912e0ba4a4142884b23b6bfe.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-5b33d55c05ca5157e50e43ca611f3472d6e2f5349dabef91a203d8a4d938e4aa.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-5d509c2cce1728990fbf9ee4921eae357c1043ac65bc021fe093da5e72b2684a.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-5f1ccf4e3b7730d72d57e54e4a0c18b4ddc82fc54a6773f45fab2ea9c6c068e8.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-607eac5be3e2a29bb81cce3d0ff14690b61e08f5cb3316c4349c78dc0e4d81f7.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-6b6645cbfb273b6c37f4c472d5df2dcb14f952cc7bcbb4661ff8abd4e168ee1c.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-6c58c5daf14ed5198c14799f4a2dd02ebf24d7d61bb74b22abdf46e53b4efdfa.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-6c6aff291dec03280e3de1f2aa1f7c97ce8b6fc24c7266acf1a321465bb75964.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-71952a8ac14cf790a5b93eb722efa810ad8ca5f246c4d81ad4bcd5866ee10f2c.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-7244a9637459c9c8f49e2cf37de447e149cd2f1f537e469d4b7f6d872c62050e.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-72a01b4b9932d95b81a67db574daf20e5659fdecca64ae53facb7fa1f45c8303.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-738203b62c0c38211bb535a3595f046e42ee66e31d99b8ff28917f58b4a937f6.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-7567783dcac147378086ed2bd7eab5a059f3d1b868a5c45dbb9de86dcd177085.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-778ef883e1e68bb549dd1b82761f674df6125b03954683a70431257cc8c923e9.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-781feeaa43114c4ebefa5d3200db329a3bdaa66917e8c798e4e6d1830d3e5320.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-7874719d05692b28b1c2cdbd6f208acd794a400abeca0027cc6b21f5bd466e79.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-7a91c72a32d0d8cf712ddcbe9746d3d8c7b10211f275e0db81fa1eda5196c2e5.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-7ea54f8960b92b275b5f9d4190c44bedb489b84d81eba304af25523c8d38dcd2.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-838b438f2dfa21885848b2eaf013a4767d4e9a28626c754bb4e8e7030b73ead7.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-85ae4979fb862c60859e2a6694d8288cd69f7defc9f9990b8c18ecf2d4f76ef3.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-8626c2c113b8640df55881d6d63b619f2ec0a19c71d09242914949bfd70cfa66.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-8aa89bfd90dba93d7ae2274f0b1e591e1a305966ffaa84fbc2e15cccc98854aa.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-8aae262e7a2e6375164af3b296465d017d21a6c6476d0f2ae09c076d75f0dda3.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-8bf8354c825539f5e2ed5cc4d4d75f72bda2f1d71a626b43c791c37fbe051ca8.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-8bff2deeaa56090262af4ce54c7f53b73af4d0715d7c15732416d7ecf6204019.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-8cde9f140077c5b11ff4c5b174d75c1883beaecc71a81d50e6a67d0565782ba0.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-8e5cb4f707e7adae2d7fce146402335be017bc4398a15149753bf31b2acac938.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-91c09c88e89aadbf34fd823f119ca83c2626f097de53ec537f59b76fdb21eccb.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-92fb9a65a4d741ffc64c62c65f94172cb6567c6c055399632d960548672ce343.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-9a3b5f5c749607d832e9003b95be72ad643acec7e51aa0f8acdd9695a73468cc.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-a0705b02be354c37f7a1294eca7eba891c23cd79886a97d91bddb7019baab3ce.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-a769aa343da5019b0ea6c13754879a4a99d220e475906fa92b4021324df688fa.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-a8dee31ead799ef55e45aebbbf537dc2520f33ddec5bba5d844e7de2c8ee020e.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-aa559fee97f261ad99bd2f55c15dc801693e73f8c7361a4e9634d5d3c7c6dee0.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-aaaf087deec439148bc1aa7365913a985f60f680c77885917f560760b5818b71.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-aabd92c612d1c2b66c50385cb7a513dca33a6931b29489f59afddfc325d6258a.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-b6322a2cf8233d62f670aed9acecb52ab8ede236b3630491b6f0ecf822429404.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-b6583d5f711af94f3f21c0fbd6d1f2783cbdd25a4c65031de3c0b2ed78acc0a2.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-b98a0f5ff9975d32f98230fcd40126b7638872f0a95a94c5845f24e7de3cd18f.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-c3448ac48772d99b4cfd296996a93230488492804bb4f1d5ccec4a90454438f7.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-c4c56a28a27c15ef48df89f5145b977c166ea70f3ec8f5a2aa8f067fa2f44733.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-c640d4a60e6eb04fb484e3c99bfed581944cc9d9c335d1bc1c070863f93b276f.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-c695093aadc64edd159fce723d1e053f5fb7e204e01e54892168c6c36873d60f.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-c6eb6fd3bd76b37eacf442bdc1a0ce434011c2e6bf3b76e0f8dd7d162ebb95ae.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-c715a78bfe15b58f7a14c9eaf3bb59c6d9d83486ccadae7351b1516d3387834f.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-cd9918f43f0f30b863ee48a7626782521100fac266da99102379ba01a89e9076.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-ce0a8e4adf23e64a8d478516369b08abb61f683ad056b9f10eed635b4ef88bf6.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-d125cb88ef6a465b49ae207f5abf5fe9c28436566c4d7b74bbcb9a82cb553959.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-d2c0630471ca3ecabcd9482cec25edb59da2487c0cc099bd965e16424f47d827.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-d3cf6211a6ad1948b89fb1a8dc367f843a53a15db6dabcb354ff44fa2b784651.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-d3eb2565e0481fecb0f8bc1dd4b5ac8216f8eed85d775bb89707362c709a15bd.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-d4879ae44bd13fb97606876e9c67e0ae6202cd391ce25a26642fcfffff05c688.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-d642bafe7282bde2908f9add0ad8ee2852552b5b06a38deb6311a3bf2098cee8.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-d808d8eded7c18861d5e865bda7d55605696d030a31be35669d8d0ee129c3f49.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-dac8f70cc64388fe0b1c1bb93db8fbcf52e7095bf5503b3df3fae92ca3380434.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-db467f33a061ee2b39c3729596a49a24fd1debeeef6495fd49cc1da50e8f56b5.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-df901b84d082e28c63b41db4a0de9c86aa6b24f126c30a02b50473d4a0b78086.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-e88b676dd35a16a2cb457b167fa9047d44f2745a5d7cba7e5406b5ecf1ca72d3.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-e9ab62553f47a98c02b45655f589df2d66a0bb9f2aa766f2fe979cd82c0536a6.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-ea6de6d2969a82372bceee3c886e521fa08921e146ae79ea4bd0990fa1cc11ba.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-edaca667a0fcd5b429b1788e2b4693a973084f3c3ffe8d521daf8d553957f5ae.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-efd07185aa3047caee3b3323aeb5414f0ab43a9c28c4ea2327cd0022876b925f.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-fa1954f9c9c998fe4c66cbc82bab087901087b5580012e68f96c6836b5a146ca.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-fc51a02b2fa872f4b105b0eb25f9103b04b9e94bbd663ec205002e3ab2ff6756.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-fd02c7fe5b0fbf20a35177500040da32cf608e10628b7491450eff31c6c39eba.json` | +12 | -0 | +12 |
| `packages/app-lib/.sqlx/query-ffc9e28c260ab9f2f5f57b88fc6cda439b83265cc885d720104f61d8defcba66.json` | +12 | -0 | +12 |
| `packages/app-lib/src/api/logs.rs` | +11 | -45 | -34 |
| `packages/app-lib/src/state/discord.rs` | +11 | -8 | +3 |
| `packages/app-lib/migrations/20260903120000_synced-packs.sql` | +11 | -0 | +11 |
| `packages/app-lib/src/state/content_store/adapters/sqlite/mod.rs` | +11 | -0 | +11 |
| `packages/app-lib/src/state/content_store/commands/mod.rs` | +11 | -0 | +11 |
| `packages/app-lib/src/api/minecraft_skins/png_util.rs` | +10 | -152 | -142 |
| `packages/app-lib/src/api/metadata.rs` | +10 | -11 | -1 |
| `packages/app-lib/src/api/instance/screenshots/mod.rs` | +10 | -0 | +10 |
| `packages/app-lib/src/api/pack/import/atlauncher.rs` | +9 | -15 | -6 |
| `packages/app-lib/.sqlx/query-93d1d3abcac942e8232c198d1c2243c660b9e13a334300f54eeb5b2ef27a9cef.json` | +9 | -2 | +7 |
| `packages/app-lib/migrations/20260902120000_enable-synced-options-for-fresh-installs.sql` | +9 | -0 | +9 |
| `packages/app-lib/.sqlx/query-18f04a0f6c262995b5f1eee10c2c5a396443ead9a9e295f6eea0986e40d65449.json` | +7 | -1 | +6 |
| `packages/app-lib/.sqlx/query-3f3d3c2d77c1bcaf4044b612c3822546583aa19ea7088682d718c64ed5d5f1c5.json` | +7 | -1 | +6 |
| `packages/app-lib/.sqlx/query-564af6c2d3b0cb03700982c3940564cf07b1172d338cb974bcb73f23cb2a084c.json` | +7 | -1 | +6 |
| `packages/app-lib/.sqlx/query-69c5a93676809ab6480fc41a2e6e34b16057db8b0eab08a9d8b8dce961c6f81c.json` | +7 | -1 | +6 |
| `packages/app-lib/.sqlx/query-7a08aa0638cd0f7f5293a943a3e5e5bc10910e66d3cf80caa80aa435214a3349.json` | +7 | -1 | +6 |
| `packages/app-lib/.sqlx/query-96f3122c81934c811e6be5941d201cd51654a2e2a87925b62767762792fa82f0.json` | +7 | -1 | +6 |
| `packages/app-lib/.sqlx/query-a8a13794b27397460b37b03a3d86f7f8d869e21537a24f9c62b0fce892b0aac3.json` | +7 | -1 | +6 |
| `packages/app-lib/.sqlx/query-b4885df7ebd5300533179c0ed98cbca8ca982489597f413638c6af8ccbbe2bfa.json` | +7 | -1 | +6 |
| `packages/app-lib/migrations/20261027140000_hidden-instances.sql` | +7 | -0 | +7 |
| `packages/app-lib/src/api/tags.rs` | +6 | -15 | -9 |
| `packages/app-lib/src/api/process.rs` | +6 | -5 | +1 |
| `packages/app-lib/migrations/20260811120000_instance-content-locks.sql` | +6 | -0 | +6 |
| `packages/app-lib/src/bin/export_app_events.rs` | +6 | -0 | +6 |
| `packages/app-lib/src/state/minecraft_skins/mod.rs` | +5 | -4 | +1 |
| `packages/app-lib/src/state/instances/model/mod.rs` | +5 | -1 | +4 |
| `packages/app-lib/migrations/20260818120000_sync-preferences-settings.sql` | +5 | -0 | +5 |
| `packages/app-lib/migrations/20260902140000_sync-features-setting.sql` | +5 | -0 | +5 |
| `packages/app-lib/src/state/content_store/adapters/mod.rs` | +5 | -0 | +5 |
| `packages/app-lib/src/state/content_store/domain/mod.rs` | +5 | -0 | +5 |
| `packages/app-lib/src/api/pack/import/gdlauncher.rs` | +3 | -2 | +1 |
| `packages/app-lib/java/.gitignore` | +3 | -0 | +3 |
| `packages/app-lib/src/util/network.rs` | +2 | -7 | -5 |
| `packages/app-lib/src/state/minecraft_skins/mojang_api.rs` | +2 | -5 | -3 |
| `packages/app-lib/src/state/instances/commands/refresh_instances.rs` | +2 | -3 | -1 |
| `packages/app-lib/.sqlx/query-01d62695f1845e5258d7e39fd80a61cff39b759f832b89e6491d29dc51c18714.json` | +2 | -1 | +1 |
| `packages/app-lib/.sqlx/query-78fd8df6a933492c0f25392882138044e60e674e46fa0a39e3802aab8c10d699.json` | +2 | -1 | +1 |
| `packages/app-lib/.sqlx/query-9433a97666449f9b61ebf67ebb6be43dea27ba9dfad89edf843a7de257b025bf.json` | +2 | -1 | +1 |
| `packages/app-lib/.sqlx/query-bab7f687a8397975747cfe194a0e2cbc2e701584d8b3394a1aa686e3ff4d47f5.json` | +2 | -1 | +1 |
| `packages/app-lib/src/state/instances/model/install_candidate.rs` | +2 | -1 | +1 |
| `packages/app-lib/migrations/20261026120000_shared-instance-restored-from-remote.sql` | +2 | -0 | +2 |
| `packages/app-lib/migrations/20261102120000_shared-instance-backtrack-version.sql` | +2 | -0 | +2 |
| `packages/app-lib/src/util/mod.rs` | +2 | -0 | +2 |
| `packages/app-lib/src/api/instance/paths.rs` | +1 | -3 | -2 |
| `packages/app-lib/.env.prod-with-staging-archon` | +1 | -1 | +0 |
| `packages/app-lib/src/api/friends.rs` | +1 | -1 | +0 |
| `packages/app-lib/src/launcher/quick_play_version.rs` | +1 | -1 | +0 |
| `packages/app-lib/migrations/20260715120000_remove-onboarded-setting.sql` | +1 | -0 | +1 |
| `packages/app-lib/migrations/20260824120000_screenshot-editor-state.sql` | +1 | -0 | +1 |
| `packages/app-lib/migrations/20261019120000_cache-expires-index.sql` | +1 | -0 | +1 |
| `packages/app-lib/migrations/20261118120000_install-job-support-paste-url.sql` | +1 | -0 | +1 |
| `packages/app-lib/prettier.config.cjs` | +1 | -0 | +1 |
| `packages/app-lib/src/state/instances/adapters/sqlite/mod.rs` | +1 | -0 | +1 |
| `packages/app-lib/src/state/instances/model/content_set_sync_state.rs` | +1 | -0 | +1 |
| `packages/app-lib/.sqlx/query-0a708a6410e4d7d4cbdb07fa6ea32383be454526177686a0685a988af747db0f.json` | +0 | -296 | -296 |
| `packages/app-lib/.sqlx/query-88a0520cb21aaea25bf12a5ad07e7f0614e912494f850e77dfc502b1afe7c42a.json` | +0 | -296 | -296 |
| `packages/app-lib/.sqlx/query-aaf6e6a3de2dd9cb1c9db5dd9de2a6590b89c4f72449fdd34a7f140e2a11bf04.json` | +0 | -296 | -296 |
| `packages/app-lib/.sqlx/query-8e62fba05f331f91822ec204695ecb40567541c547181a4ef847318845cf3110.json` | +0 | -212 | -212 |
| `packages/app-lib/src/api/instance/content_set_diff.rs` | +0 | -152 | -152 |
| `packages/app-lib/.sqlx/query-1dd81b3ad9385bee89722711f41056178bd088841064a4b3086cdcf2458632ad.json` | +0 | -68 | -68 |
| `packages/app-lib/.sqlx/query-292785598cdf815a69bed6f31d2159d689861c0fa57571e727ac9602c4e05a6d.json` | +0 | -68 | -68 |
| `packages/app-lib/.sqlx/query-8ed032e3cddd751ae19257c08a549774ad7aefdfb98d9e5cacad1d9d5be4cb78.json` | +0 | -68 | -68 |
| `packages/app-lib/.sqlx/query-c280b9abf116b5a66f143930fac11009b7f280931fead45a761f89f7b3fdea8b.json` | +0 | -68 | -68 |
| `packages/app-lib/.sqlx/query-c19f53f6791bb289c870ba2607e012d20fc3b1eae65da64f22eb4aa7ac722d8a.json` | +0 | -50 | -50 |
| `packages/app-lib/.sqlx/query-6d7ebc0f233dc730fa8c99c750421065f5e35f321954a9d5ae9cde907d5ce823.json` | +0 | -38 | -38 |
| `packages/app-lib/.sqlx/query-0812e019f53d81d527ea15cbf7a6416ad15182131cfb6de3f2dab153c74a553c.json` | +0 | -20 | -20 |
| `packages/app-lib/.sqlx/query-073e4c6fbf434f94c8015076b50c099d57f217b4c1f4a63761b5e07129eb1f84.json` | +0 | -12 | -12 |
| `packages/app-lib/.sqlx/query-175067f04e775f5469146f3cb77c422c3ab7203409083fd3c9c968b00b46918f.json` | +0 | -12 | -12 |
| `packages/app-lib/.sqlx/query-555d8a24feefe6c53c26a7f72a2920654cf998c84bfdf2ae9e10fb82c4acbc03.json` | +0 | -12 | -12 |
| `packages/app-lib/.sqlx/query-6231cfa8f3b21c0fd502e16f823881fd9c44bccaedb9b06585ff8f76146c6e57.json` | +0 | -12 | -12 |
| `packages/app-lib/.sqlx/query-7790039c6bfeba24c9a0f515b12d06e8ca910f05a73f2b31fe80eef9033873d7.json` | +0 | -12 | -12 |
| `packages/app-lib/.sqlx/query-7e9c462de7ec39041c16b03f77f4b05fc3fcedb07edac8b3e888c062cf1d3184.json` | +0 | -12 | -12 |
| `packages/app-lib/.sqlx/query-91cc73d90f102ee5492f564a1318dd0897d60eee5f2ff6135b264d5dc01acec9.json` | +0 | -12 | -12 |
| `packages/app-lib/.sqlx/query-b9ce6ff27e3b4d62ff0ae2bed0d00cae0b4b758c0674ac81659ee9d86667f19c.json` | +0 | -12 | -12 |
| `packages/app-lib/.sqlx/query-e26d2ce1fdaaef4ef4648b57faf0ea2940ba9ada7b39f3c2fa973a36ee4cba2a.json` | +0 | -12 | -12 |
| `packages/app-lib/package.json` | +0 | -12 | -12 |
| `packages/app-lib/.prettierignore` | +0 | -8 | -8 |

<details><summary>Локализации `packages/app-lib` (5 файлов, +1230 / -0)</summary>

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/app-lib/src/api/instance/synced_options/game_options/locales/mod.rs` | +511 | -0 | +511 |
| `packages/app-lib/src/api/instance/synced_options/game_options/locales/archive.rs` | +292 | -0 | +292 |
| `packages/app-lib/src/api/instance/synced_options/game_options/locales/sources.rs` | +184 | -0 | +184 |
| `packages/app-lib/src/api/instance/synced_options/game_options/locales/origins.rs` | +145 | -0 | +145 |
| `packages/app-lib/src/api/instance/synced_options/game_options/locales/storage.rs` | +98 | -0 | +98 |

</details>

### `packages/ui` (718 файлов, +110818 / -30787)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/ui/src/components/image-viewer-editor/use-image-editor.ts` | +1700 | -0 | +1700 |
| `packages/ui/src/components/base/MarkdownEditorImpl.vue` | +1309 | -0 | +1309 |
| `packages/ui/src/layouts/shared/content-tab/components/managed-content-modal/index.vue` | +747 | -0 | +747 |
| `packages/ui/src/components/modal/update-all-modal/index.vue` | +741 | -0 | +741 |
| `packages/ui/src/layouts/shared/content-tab/layout.vue` | +701 | -439 | +262 |
| `packages/ui/src/layouts/wrapped/hosting/manage/content.vue` | +644 | -680 | -36 |
| `packages/ui/src/components/modal/TabbedModal.vue` | +600 | -56 | +544 |
| `packages/ui/src/components/image-viewer-editor/editor.vue` | +581 | -0 | +581 |
| `packages/ui/src/components/modal/NewModal.vue` | +579 | -114 | +465 |
| `packages/ui/src/layouts/wrapped/hosting/manage/backups/index.vue` | +537 | -0 | +537 |
| `packages/ui/src/layouts/shared/server-settings/pages/support.vue` | +525 | -0 | +525 |
| `packages/ui/src/components/base/icon-editor-modal/editor-catalog.ts` | +519 | -0 | +519 |
| `packages/ui/src/layouts/shared/server-settings/components/backup-repository-reparation.vue` | +507 | -0 | +507 |
| `packages/ui/src/components/base/icon-editor-modal/index.vue` | +494 | -0 | +494 |
| `packages/ui/src/layouts/wrapped/hosting/manage/backups/deleted-backups.vue` | +489 | -0 | +489 |
| `packages/ui/src/components/base/DropdownFilterBar.vue` | +466 | -339 | +127 |
| `packages/ui/src/components/sharing/server-sharing-update/ServerSharingUpdateModal.vue` | +431 | -0 | +431 |
| `packages/ui/src/composables/server-context-runtime.ts` | +415 | -0 | +415 |
| `packages/ui/src/utils/profanity-check.ts` | +414 | -0 | +414 |
| `packages/ui/src/layouts/wrapped/hosting/manage/root.vue` | +407 | -499 | -92 |
| `packages/ui/src/stories/instances/UpdateAllModal.stories.ts` | +405 | -0 | +405 |
| `packages/ui/src/layouts/shared/content-tab/composables/use-content-metadata-filters.ts` | +404 | -0 | +404 |
| `packages/ui/src/components/search/SearchDependsOnFilter.vue` | +400 | -0 | +400 |
| `packages/ui/src/layouts/wrapped/hosting/manage/backups/history-table.vue` | +400 | -0 | +400 |
| `packages/ui/src/providers/tooltip.ts` | +396 | -0 | +396 |
| `packages/ui/src/components/flows/creation-flow-modal/components/curseforge-stage/modpack-picker.vue` | +392 | -0 | +392 |
| `packages/ui/src/layouts/wrapped/hosting/manage/[id]/play/play.vue` | +387 | -0 | +387 |
| `packages/ui/src/layouts/shared/user-profile/layout.vue` | +386 | -313 | +73 |
| `packages/ui/src/layouts/shared/user-profile/components/restrict-user-modal.vue` | +385 | -0 | +385 |
| `packages/ui/src/utils/search.ts` | +378 | -49 | +329 |
| `packages/ui/src/components/flows/creation-flow-modal/curseforge.ts` | +378 | -0 | +378 |
| `packages/ui/src/components/skin/SkinPreviewRendererImpl.vue` | +376 | -0 | +376 |
| `packages/ui/src/components/sharing/invited-players-table/index.vue` | +375 | -0 | +375 |
| `packages/ui/src/components/sharing/invite-players-modal/invite-players-content.vue` | +366 | -0 | +366 |
| `packages/ui/src/components/base/inputs/ColorPicker.vue` | +362 | -0 | +362 |
| `packages/ui/src/composables/server-panel-sync.ts` | +360 | -22 | +338 |
| `packages/ui/src/composables/server-installation-tracker.ts` | +349 | -0 | +349 |
| `packages/ui/src/components/sharing/SharedFilesPublishModal.vue` | +348 | -0 | +348 |
| `packages/ui/src/components/billing/ResubscribeModal.vue` | +333 | -137 | +196 |
| `packages/ui/src/components/flows/creation-flow-modal/creation-flow-context.ts` | +325 | -47 | +278 |
| `packages/ui/src/components/image-viewer-editor/controls.vue` | +324 | -0 | +324 |
| `packages/ui/src/layouts/shared/server-settings/pages/installation.vue` | +316 | -259 | +57 |
| `packages/ui/src/layouts/shared/user-profile/components/edit-user-modal.vue` | +315 | -0 | +315 |
| `packages/ui/src/layouts/shared/content-tab/components/ContentCardItem.vue` | +314 | -126 | +188 |
| `packages/ui/src/components/version/VersionFilterControl.vue` | +313 | -205 | +108 |
| `packages/ui/src/components/base/Combobox.vue` | +308 | -111 | +197 |
| `packages/ui/src/layouts/shared/installation-settings/components/ContentDiffList.vue` | +308 | -0 | +308 |
| `packages/ui/src/components/image-viewer-editor/index.vue` | +307 | -0 | +307 |
| `packages/ui/src/components/floating/Tooltip.vue` | +301 | -0 | +301 |
| `packages/ui/src/components/project/ProjectSidebarDetails.vue` | +297 | -6 | +291 |
| `packages/ui/src/components/servers/LiftSuspensionModal.vue` | +297 | -0 | +297 |
| `packages/ui/src/components/floating/FloatingMenu.vue` | +290 | -0 | +290 |
| `packages/ui/src/components/search/SearchSidebarFilter.vue` | +280 | -112 | +168 |
| `packages/ui/src/layouts/shared/server-settings/pages/general.vue` | +278 | -77 | +201 |
| `packages/ui/src/components/servers/CurseForgeFilesReviewModal.vue` | +267 | -0 | +267 |
| `packages/ui/src/components/flows/creation-flow-modal/components/SetupTypeStage.vue` | +254 | -20 | +234 |
| `packages/ui/src/layouts/shared/server-settings/pages/backups.vue` | +251 | -0 | +251 |
| `packages/ui/src/components/base/InlineEditableText.vue` | +248 | -0 | +248 |
| `packages/ui/src/components/servers/server-list-empty/ServerListEmptyPreview.vue` | +245 | -0 | +245 |
| `packages/ui/src/components/base/buttons/TeleportOverflowMenu.vue` | +241 | -0 | +241 |
| `packages/ui/src/components/base/buttons/button-menu/button-menu.ts` | +239 | -0 | +239 |
| `packages/ui/src/utils/use-anchored-teleport.ts` | +239 | -0 | +239 |
| `packages/ui/src/components/notifications/NotificationToast.vue` | +234 | -89 | +145 |
| `packages/ui/src/layouts/shared/appearance-settings/providers/appearance-settings.ts` | +232 | -0 | +232 |
| `packages/ui/src/composables/skin-rendering/use-skin-preview-fit.ts` | +228 | -25 | +203 |
| `packages/ui/src/layouts/shared/content-tab/components/ContentCardTable.vue` | +227 | -36 | +191 |
| `packages/ui/src/layouts/wrapped/hosting/manage/composables/use-server-play-migration.ts` | +223 | -0 | +223 |
| `packages/ui/src/components/base/Slider.vue` | +222 | -100 | +122 |
| `packages/ui/src/components/servers/admonitions/ServerPanelAdmonitions.vue` | +219 | -63 | +156 |
| `packages/ui/src/components/base/Avatar.vue` | +215 | -14 | +201 |
| `packages/ui/src/composables/region-pings.ts` | +215 | -0 | +215 |
| `packages/ui/src/stories/buttons/Button.stories.ts` | +213 | -0 | +213 |
| `packages/ui/src/components/base/NavTabs.vue` | +212 | -103 | +109 |
| `packages/ui/src/components/base/FileTreeSelect.vue` | +208 | -96 | +112 |
| `packages/ui/src/composables/server-sharing/use-server-share-review.ts` | +204 | -0 | +204 |
| `packages/ui/src/stories/instances/ManagedContentCard.stories.ts` | +204 | -0 | +204 |
| `packages/ui/src/layouts/shared/content-tab/components/managed-content-card/managed-content-card-footer.vue` | +198 | -0 | +198 |
| `packages/ui/src/providers/popup-notifications.ts` | +189 | -28 | +161 |
| `packages/ui/src/components/base/inputs/Input.vue` | +189 | -0 | +189 |
| `packages/ui/src/layouts/shared/sharing-settings/components/active-invites.vue` | +189 | -0 | +189 |
| `packages/ui/src/layouts/shared/server-settings/pages/advanced.vue` | +188 | -100 | +88 |
| `packages/ui/src/components/base/buttons/button-menu/ButtonMenuSubmenu.vue` | +188 | -0 | +188 |
| `packages/ui/src/components/servers/onboarding/index.vue` | +188 | -0 | +188 |
| `packages/ui/src/layouts/wrapped/{ => settings}/AccountSocialSettings.vue` | +186 | -63 | +123 |
| `packages/ui/src/components/base/buttons/button-menu/ButtonMenuItem.vue` | +184 | -0 | +184 |
| `packages/ui/src/components/user/UserPageHeader.vue` | +183 | -80 | +103 |
| `packages/ui/src/layouts/shared/appearance-settings/layout.vue` | +183 | -0 | +183 |
| `packages/ui/src/components/project/GameAwardsNomineeCard.vue` | +182 | -0 | +182 |
| `packages/ui/src/utils/user-restrictions.ts` | +182 | -0 | +182 |
| `packages/ui/src/components/servers/SuspendServerModal.vue` | +181 | -0 | +181 |
| `packages/ui/src/layouts/wrapped/hosting/manage/[id]/play/use-server-players.ts` | +178 | -0 | +178 |
| `packages/ui/src/layouts/wrapped/hosting/manage/files.vue` | +177 | -18 | +159 |
| `packages/ui/src/components/flows/creation-flow-modal/server-content.ts` | +175 | -0 | +175 |
| `packages/ui/src/stories/billing/ResubscribeModal.stories.ts` | +174 | -0 | +174 |
| `packages/ui/src/components/base/buttons/ButtonFrame.vue` | +173 | -0 | +173 |
| `packages/ui/src/components/base/MultiSelect.vue` | +169 | -74 | +95 |
| `packages/ui/src/stories/servers/InstallingBanner.stories.ts` | +166 | -85 | +81 |
| `packages/ui/src/composables/server-content-toggle-state.ts` | +165 | -0 | +165 |
| `packages/ui/src/components/base/buttons/button-menu/ButtonMenuPanel.vue` | +164 | -0 | +164 |
| `packages/ui/src/layouts/wrapped/{ => settings}/AccountProfileSettings.vue` | +162 | -64 | +98 |
| `packages/ui/src/layouts/shared/user-profile/components/force-password-reset-modal.vue` | +162 | -0 | +162 |
| `packages/ui/src/composables/skin-rendering/use-skin-preview-scene.ts` | +161 | -56 | +105 |
| `packages/ui/src/components/servers/play-migration/ServerPlayMigrationContent.vue` | +161 | -0 | +161 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmEnvironmentModal.vue` | +161 | -0 | +161 |
| `packages/ui/src/layouts/shared/server-settings/pages/network.vue` | +160 | -66 | +94 |
| `packages/ui/src/components/servers/LockServerModal.vue` | +160 | -0 | +160 |
| `packages/ui/src/layouts/shared/files-tab/components/modals/FileCreateZipModal.vue` | +160 | -0 | +160 |
| `packages/ui/src/components/servers/server-header/PanelServerActionButton.vue` | +158 | -50 | +108 |
| `packages/ui/src/components/skin/use-skin-preview-renderer.ts` | +158 | -0 | +158 |
| `packages/ui/src/layouts/shared/installation-settings/layout.vue` | +157 | -127 | +30 |
| `packages/ui/src/components/base/SegmentedControl.vue` | +154 | -0 | +154 |
| `packages/ui/src/components/base/buttons/ContextMenu.vue` | +153 | -0 | +153 |
| `packages/ui/src/layouts/wrapped/hosting/manage/composables/use-addon-toggles.ts` | +153 | -0 | +153 |
| `packages/ui/src/stories/buttons/TeleportOverflowMenu.stories.ts` | +152 | -0 | +152 |
| `packages/ui/src/components/external_files/ExternalProjectPermissionsCard.vue` | +149 | -122 | +27 |
| `packages/ui/src/components/servers/InstallingBanner.vue` | +147 | -182 | -35 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ContentInstallModal.vue` | +146 | -77 | +69 |
| `packages/ui/src/components/search/SearchFilterControl.vue` | +143 | -7 | +136 |
| `packages/ui/src/components/sharing/server-invite-link/ServerInviteLinkContent.vue` | +143 | -0 | +143 |
| `packages/ui/src/layouts/shared/browse-tab/composables/install-logic.ts` | +142 | -17 | +125 |
| `packages/ui/src/components/base/inputs/DateInput.vue` | +142 | -0 | +142 |
| `packages/ui/src/layouts/shared/browse-tab/layout.vue` | +139 | -41 | +98 |
| `packages/ui/src/components/servers/access/AccessTable.vue` | +138 | -201 | -63 |
| `packages/ui/src/components/flows/creation-flow-modal/components/CustomSetupStage.vue` | +138 | -23 | +115 |
| `packages/ui/src/layouts/shared/content-tab/components/ContentEnabledFor.vue` | +138 | -0 | +138 |
| `packages/ui/src/layouts/shared/sharing-settings/layout.vue` | +135 | -0 | +135 |
| `packages/ui/src/components/base/buttons/types.ts` | +134 | -0 | +134 |
| `packages/ui/src/layouts/shared/user-profile/components/reset-2fa-modal.vue` | +134 | -0 | +134 |
| `packages/ui/src/components/base/buttons/TeleportPopoutMenu.vue` | +133 | -0 | +133 |
| `packages/ui/src/layouts/shared/content-tab/components/managed-content-card/index.vue` | +133 | -0 | +133 |
| `packages/ui/src/components/nav/PopupNotificationPanel.vue` | +131 | -58 | +73 |
| `packages/ui/src/layouts/shared/user-profile/components/revoke-sessions-modal.vue` | +129 | -0 | +129 |
| `packages/ui/src/components/base/MultiStageModal.vue` | +127 | -52 | +75 |
| `packages/ui/src/components/servers/edit-server-icon/EditServerIcon.vue` | +126 | -122 | +4 |
| `packages/ui/src/layouts/wrapped/hosting/manage/[id]/play/ServerPlayCard.vue` | +125 | -0 | +125 |
| `packages/ui/src/layouts/shared/files-tab/components/FileNavbar.vue` | +123 | -128 | -5 |
| `packages/ui/src/components/base/Pagination.vue` | +123 | -36 | +87 |
| `packages/ui/src/layouts/wrapped/settings/language-settings/index.vue` | +121 | -0 | +121 |
| `packages/ui/src/composables/server-download.ts` | +120 | -0 | +120 |
| `packages/ui/src/layouts/shared/browse-tab/sidebar.vue` | +118 | -27 | +91 |
| `packages/ui/src/{components/settings/LanguageSelector.vue => layouts/wrapped/settings/language-settings/language-settings-selector.vue}` | +117 | -66 | +51 |
| `packages/ui/src/components/servers/ConfigPushPromptModal.vue` | +117 | -0 | +117 |
| `packages/ui/src/composables/server-sharing/use-server-sharing.ts` | +117 | -0 | +117 |
| `packages/ui/src/layouts/shared/user-profile/components/lock-user-modal.vue` | +117 | -0 | +117 |
| `packages/ui/src/stories/modal/TabbedModal.stories.ts` | +116 | -34 | +82 |
| `packages/ui/src/providers/user-preferences.ts` | +116 | -0 | +116 |
| `packages/ui/src/utils/common-messages.ts` | +115 | -13 | +102 |
| `packages/ui/src/components/billing/ModrinthServersPurchaseModal.vue` | +111 | -130 | -19 |
| `packages/ui/src/components/base/inputs/Textarea.vue` | +111 | -0 | +111 |
| `packages/ui/src/components/servers/admonitions/BackupAdmonition.vue` | +110 | -27 | +83 |
| `packages/ui/src/layouts/shared/appearance-settings/messages.ts` | +108 | -0 | +108 |
| `packages/ui/src/components/project/ProjectList.vue` | +107 | -0 | +107 |
| `packages/ui/src/layouts/shared/content-tab/components/managed-content-card/managed-content-card-summary.vue` | +107 | -0 | +107 |
| `packages/ui/src/layouts/shared/files-tab/layout.vue` | +106 | -114 | -8 |
| `packages/ui/src/components/base/buttons/FileButton.vue` | +106 | -0 | +106 |
| `packages/ui/src/styles/tailwind-utilities.css` | +105 | -0 | +105 |
| `packages/ui/src/utils/ace-mode-mcfunction.ts` | +105 | -0 | +105 |
| `packages/ui/src/components/modal/PhotosensitivityWarningModal.vue` | +104 | -0 | +104 |
| `packages/ui/src/stories/buttons/ContextMenu.stories.ts` | +104 | -0 | +104 |
| `packages/ui/src/components/servers/server-list-empty/ServerListEmpty.vue` | +103 | -216 | -113 |
| `packages/ui/src/components/modal/update-all-modal/update-all-modal-messages.ts` | +103 | -0 | +103 |
| `packages/ui/src/composables/server-manage-core-runtime.ts` | +101 | -41 | +60 |
| `packages/ui/src/components/user/UserAvatar.vue` | +101 | -0 | +101 |
| `packages/ui/src/composables/use-server-icon.ts` | +101 | -0 | +101 |
| `packages/ui/src/components/modal/update-all-modal/update-all-modal-version-select.vue` | +100 | -0 | +100 |
| `packages/ui/src/composables/server-backups-queue.ts` | +98 | -9 | +89 |
| `packages/ui/src/utils/v3-projects.ts` | +98 | -0 | +98 |
| `packages/ui/src/components/project/ProjectPageVersions.vue` | +97 | -61 | +36 |
| `packages/ui/src/components/sharing/server-sharing-update/use-video-player.ts` | +95 | -0 | +95 |
| `packages/ui/src/layouts/shared/browse-tab/composables/use-browse-search.ts` | +95 | -0 | +95 |
| `packages/ui/src/stories/base/InlineEditableText.stories.ts` | +95 | -0 | +95 |
| `packages/ui/src/components/billing/ServersPurchase1Region.vue` | +94 | -126 | -32 |
| `packages/ui/src/components/servers/play-migration/ServerPlayMigrationMrpackStage.vue` | +94 | -0 | +94 |
| `packages/ui/src/components/external_files/AttributionEditor.vue` | +93 | -61 | +32 |
| `packages/ui/src/components/image-viewer-editor/toolbar.vue` | +92 | -0 | +92 |
| `packages/ui/src/components/servers/sharing/ServerSharePushModal.vue` | +91 | -0 | +91 |
| `packages/ui/src/layouts/shared/content-tab/components/ContentCardItemIcon.vue` | +91 | -0 | +91 |
| `packages/ui/src/components/servers/backups/BackupRotationModal.vue` | +89 | -0 | +89 |
| `packages/ui/src/components/base/buttons/SplitButton.vue` | +88 | -0 | +88 |
| `packages/ui/src/components/base/ToggleCard.vue` | +87 | -0 | +87 |
| `packages/ui/src/components/servers/ServerModpackUploadModal.vue` | +87 | -0 | +87 |
| `packages/ui/src/components/sharing/server-sharing-update/handoff.ts` | +87 | -0 | +87 |
| `packages/ui/src/stories/base/ImageViewerEditor.stories.ts` | +87 | -0 | +87 |
| `packages/ui/src/stories/servers/ServerPlayMigrationModal.stories.ts` | +87 | -0 | +87 |
| `packages/ui/src/components/modal/update-all-modal/use-update-all-selection.ts` | +86 | -0 | +86 |
| `packages/ui/src/layouts/shared/content-tab/components/ContentSortMenu.vue` | +86 | -0 | +86 |
| `packages/ui/src/layouts/wrapped/hosting/manage/composables/use-server-play-migration-flow.ts` | +86 | -0 | +86 |
| `packages/ui/src/layouts/shared/files-tab/components/FileTableRow.vue` | +85 | -67 | +18 |
| `packages/ui/src/layouts/shared/content-tab/types.ts` | +85 | -11 | +74 |
| `packages/ui/src/components/base/buttons/ButtonGroup.vue` | +85 | -0 | +85 |
| `packages/ui/src/components/sharing/SharedFilesStorageMeter.vue` | +85 | -0 | +85 |
| `packages/ui/src/components/servers/play-migration/ServerPlayMigrationCurseForgeStage.vue` | +84 | -0 | +84 |
| `packages/ui/src/components/servers/SaveBanner.vue` | +83 | -19 | +64 |
| `packages/ui/src/layouts/shared/console/layout.vue` | +82 | -58 | +24 |
| `packages/ui/src/layouts/shared/browse-tab/composables/use-server-environment-filter.ts` | +82 | -0 | +82 |
| `packages/ui/src/stories/buttons/ButtonGroup.stories.ts` | +82 | -0 | +82 |
| `packages/ui/src/components/modal/ShareModal.vue` | +81 | -99 | -18 |
| `packages/ui/src/stories/inputs/ColorPicker.stories.ts` | +79 | -0 | +79 |
| `packages/ui/src/layouts/wrapped/hosting/manage/composables/use-curseforge-modpack-files.ts` | +78 | -0 | +78 |
| `packages/ui/src/components/servers/play-migration/ServerPlayMigrationFlow.vue` | +77 | -0 | +77 |
| `packages/ui/src/components/sharing/server-sharing-update/target.ts` | +77 | -0 | +77 |
| `packages/ui/src/layouts/shared/appearance-settings/components/ProjectLayoutSelector.vue` | +76 | -0 | +76 |
| `packages/ui/src/stories/modal/UpdateToPlayModal.stories.ts` | +75 | -5 | +70 |
| `packages/ui/src/components/flows/creation-flow-modal/server-install.ts` | +75 | -0 | +75 |
| `packages/ui/src/components/servers/access/events/SuspensionEvent.vue` | +75 | -0 | +75 |
| `packages/ui/src/components/sharing/server-invite-link/ServerInviteLinkModal.vue` | +75 | -0 | +75 |
| `packages/ui/src/utils/advanced-filter-preferences.ts` | +75 | -0 | +75 |
| `packages/ui/src/components/base/FullImage.vue` | +74 | -0 | +74 |
| `packages/ui/src/utils/disclosures.ts` | +74 | -0 | +74 |
| `packages/ui/src/stories/base/PageHeader.stories.ts` | +73 | -95 | -22 |
| `packages/ui/src/components/base/DropzoneFileInput.vue` | +73 | -28 | +45 |
| `packages/ui/src/components/sharing/invited-players-table/use-invited-players-table.ts` | +73 | -0 | +73 |
| `packages/ui/src/stories/modal/NewModal.stories.ts` | +72 | -60 | +12 |
| `packages/ui/src/composables/server-sharing/share-diff.ts` | +72 | -0 | +72 |
| `packages/ui/src/composables/server-sharing/use-server-invite-link.ts` | +72 | -0 | +72 |
| `packages/ui/src/stories/base/Table.stories.ts` | +71 | -79 | -8 |
| `packages/ui/src/components/project/settings/environment/ProjectEnvironmentModal.vue` | +71 | -25 | +46 |
| `packages/ui/src/layouts/shared/server-settings/pages/properties.vue` | +71 | -17 | +54 |
| `packages/ui/src/components/base/buttons/ButtonLink.vue` | +71 | -0 | +71 |
| `packages/ui/src/components/content/Rule6Widget.vue` | +71 | -0 | +71 |
| `packages/ui/src/components/servers/onboarding/context.ts` | +71 | -0 | +71 |
| `packages/ui/src/layouts/shared/content-tab/composables/content-sort.ts` | +71 | -0 | +71 |
| `packages/ui/src/composables/skin-rendering/use-ears-mod-features.ts` | +69 | -1855 | -1786 |
| `packages/ui/src/composables/server-sharing/invite-link.ts` | +68 | -0 | +68 |
| `packages/ui/src/layouts/shared/sharing-settings/components/unpublish-modal.vue` | +67 | -0 | +67 |
| `packages/ui/src/components/servers/ServerListing.vue` | +66 | -133 | -67 |
| `packages/ui/src/layouts/shared/installation-settings/components/ContentDiffModal.vue` | +65 | -276 | -211 |
| `packages/ui/src/layouts/wrapped/hosting/manage/index.vue` | +65 | -138 | -73 |
| `packages/ui/src/components/base/inputs/InputFrame.vue` | +64 | -0 | +64 |
| `packages/ui/src/stories/base/MarkdownEditor.stories.ts` | +64 | -0 | +64 |
| `packages/ui/src/stories/base/SegmentedControl.stories.ts` | +64 | -0 | +64 |
| `packages/ui/src/stories/servers/CreationFlowModal.stories.ts` | +63 | -16 | +47 |
| `packages/ui/src/components/base/CopyLinkButton.vue` | +63 | -0 | +63 |
| `packages/ui/src/layouts/shared/content-tab/utils/addon-environment.ts` | +63 | -0 | +63 |
| `packages/ui/src/stories/skin/SkinPreviewRenderer.stories.ts` | +63 | -0 | +63 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/content-updater-modal/index.vue` | +62 | -65 | -3 |
| `packages/ui/src/layouts/shared/console/components/ConsoleActionButtons.vue` | +61 | -39 | +22 |
| `packages/ui/src/layouts/wrapped/hosting/manage/backups/slot-card.vue` | +61 | -0 | +61 |
| `packages/ui/src/stories/buttons/FileButton.stories.ts` | +61 | -0 | +61 |
| `packages/ui/src/stories/inputs/Textarea.stories.ts` | +61 | -0 | +61 |
| `packages/ui/src/components/servers/play-migration/ServerPlayMigrationModal.vue` | +60 | -0 | +60 |
| `packages/ui/src/layouts/shared/files-tab/components/editor/EditorFindReplace.vue` | +59 | -68 | -9 |
| `packages/ui/src/components/base/OverlayScrollArea.vue` | +59 | -0 | +59 |
| `packages/ui/src/components/flows/creation-flow-modal/components/curseforge-stage/archive-input.vue` | +59 | -0 | +59 |
| `packages/ui/src/composables/server-sharing/shared-instance.ts` | +59 | -0 | +59 |
| `packages/ui/src/components/servers/ServerSetupModal.vue` | +58 | -25 | +33 |
| `packages/ui/src/components/base/buttons/IconButton.vue` | +58 | -0 | +58 |
| `packages/ui/src/components/servers/admonitions/ShareUpdateAdmonition.vue` | +58 | -0 | +58 |
| `packages/ui/src/components/servers/backups/BackupPreviewList.vue` | +58 | -0 | +58 |
| `packages/ui/src/stories/servers/SuspendServerModal.stories.ts` | +58 | -0 | +58 |
| `packages/ui/src/components/project/settings/environment/EnvironmentMigration.vue` | +57 | -15 | +42 |
| `packages/ui/src/components/base/SettingsFormGroup.vue` | +56 | -0 | +56 |
| `packages/ui/src/components/servers/ServerSettingsModal.vue` | +55 | -27 | +28 |
| `packages/ui/src/composables/modal-stack.ts` | +55 | -11 | +44 |
| `packages/ui/src/components/external_files/AttributionDisplay.vue` | +55 | -9 | +46 |
| `packages/ui/src/components/base/buttons/CheckCircleButton.vue` | +55 | -0 | +55 |
| `packages/ui/src/components/servers/admonitions/CurseForgeFilesAdmonition.vue` | +55 | -0 | +55 |
| `packages/ui/src/components/servers/ServerStatCard.vue` | +55 | -0 | +55 |
| `packages/ui/src/composables/use-ensure-server-running.ts` | +55 | -0 | +55 |
| `packages/ui/src/components/base/UnsavedChangesPopup.vue` | +54 | -13 | +41 |
| `packages/ui/src/components/user/AccountChoiceList.vue` | +54 | -0 | +54 |
| `packages/ui/src/composables/use-cached-icon.ts` | +54 | -0 | +54 |
| `packages/ui/src/layouts/shared/content-tab/components/ContentSelectionBar.vue` | +53 | -47 | +6 |
| `packages/ui/src/components/base/index.ts` | +53 | -15 | +38 |
| `packages/ui/src/components/billing/ServersRegionPing.vue` | +53 | -0 | +53 |
| `packages/ui/src/components/image-viewer-editor/image-viewer-editor-messages.ts` | +53 | -0 | +53 |
| `packages/ui/src/composables/hosting/backup-interval.ts` | +53 | -0 | +53 |
| `packages/ui/src/layouts/shared/content-tab/utils/managed-content.ts` | +53 | -0 | +53 |
| `packages/ui/src/layouts/shared/files-tab/components/FileTableHeader.vue` | +52 | -58 | -6 |
| `packages/ui/src/composables/file-drop.ts` | +52 | -12 | +40 |
| `packages/ui/src/components/servers/access/events/parser.ts` | +52 | -0 | +52 |
| `packages/ui/src/components/project/ProjectSidebarCreators.vue` | +51 | -32 | +19 |
| `packages/ui/src/components/flows/creation-flow-modal/components/ModpackUploadProgress.vue` | +51 | -0 | +51 |
| `packages/ui/src/stories/{base/StyledInput.stories.ts => inputs/Input.stories.ts}` | +50 | -156 | -106 |
| `packages/ui/src/components/billing/ServersPurchase0Plan.vue` | +50 | -53 | -3 |
| `packages/ui/src/components/flows/creation-flow-modal/components/UploadingStage.vue` | +50 | -0 | +50 |
| `packages/ui/src/composables/server-queries.ts` | +50 | -0 | +50 |
| `packages/ui/src/stories/buttons/TeleportPopoutMenu.stories.ts` | +50 | -0 | +50 |
| `packages/ui/src/components/image-viewer-editor/image-viewer-editor-types.ts` | +49 | -0 | +49 |
| `packages/ui/src/components/user/AccountSwitchOverlay.vue` | +49 | -0 | +49 |
| `packages/ui/src/layouts/wrapped/hosting/manage/backups/use-focused-backup.ts` | +49 | -0 | +49 |
| `packages/ui/src/layouts/wrapped/hosting/manage/[id]/onboarding.vue` | +48 | -260 | -212 |
| `packages/ui/src/components/servers/admonitions/FileOperationAdmonition.vue` | +48 | -16 | +32 |
| `packages/ui/src/components/base/BasicMarkdownText.vue` | +47 | -0 | +47 |
| `packages/ui/src/layouts/wrapped/hosting/manage/providers/server-play-migration.ts` | +47 | -0 | +47 |
| `packages/ui/src/stories/servers/ServerStatCard.stories.ts` | +47 | -0 | +47 |
| `packages/ui/src/stories/user/UserAvatar.stories.ts` | +47 | -0 | +47 |
| `packages/ui/src/components/skin/SkinButton.vue` | +46 | -31 | +15 |
| `packages/ui/src/components/nav/NotificationPanel.vue` | +46 | -24 | +22 |
| `packages/ui/src/composables/server-sharing/query-options.ts` | +46 | -0 | +46 |
| `packages/ui/src/composables/skin-rendering/types.ts` | +46 | -0 | +46 |
| `packages/ui/src/components/external_files/AddToExistingExternalProjectModal.vue` | +45 | -36 | +9 |
| `packages/ui/src/components/base/CollapsibleAdmonition.vue` | +44 | -31 | +13 |
| `packages/ui/src/composables/i18n-debug.ts` | +44 | -13 | +31 |
| `packages/ui/src/layouts/shared/server-settings/pages/sharing.vue` | +44 | -0 | +44 |
| `packages/ui/src/stories/base/Combobox.stories.ts` | +44 | -0 | +44 |
| `packages/ui/src/utils/modified-selection.ts` | +44 | -0 | +44 |
| `packages/ui/src/stories/instances/{ModpackContentModal.stories.ts => ManagedContentModal.stories.ts}` | +43 | -95 | -52 |
| `packages/ui/src/components/base/IntlFormatted.vue` | +43 | -26 | +17 |
| `packages/ui/src/components/servers/marketing/MedalServerListing.vue` | +43 | -22 | +21 |
| `packages/ui/src/composables/use-generated-icon-src.ts` | +43 | -0 | +43 |
| `packages/ui/src/stories/base/OverlayScrollArea.stories.ts` | +43 | -0 | +43 |
| `packages/ui/src/components/base/InlineValidationMessage.vue` | +42 | -0 | +42 |
| `packages/ui/src/components/flows/creation-flow-modal/stages/curseforge-stage.ts` | +42 | -0 | +42 |
| `packages/ui/src/utils/markdown-code.ts` | +42 | -0 | +42 |
| `packages/ui/src/components/flows/creation-flow-modal/stages/invite-friends-stage.ts` | +41 | -0 | +41 |
| `packages/ui/src/components/project/ArchivedProjectBanner.vue` | +41 | -0 | +41 |
| `packages/ui/src/stories/buttons/CheckCircleButton.stories.ts` | +41 | -0 | +41 |
| `packages/ui/src/stories/inputs/DateInput.stories.ts` | +41 | -0 | +41 |
| `packages/ui/src/layouts/shared/installation-settings/components/IncompatibleContentModal.vue` | +40 | -40 | +0 |
| `packages/ui/src/composables/server-sharing/cache.ts` | +40 | -0 | +40 |
| `packages/ui/src/layouts/wrapped/hosting/manage/[id]/access/messages.ts` | +40 | -0 | +40 |
| `packages/ui/src/components/base/SettingsToggleCard.vue` | +39 | -0 | +39 |
| `packages/ui/src/components/flows/creation-flow-modal/stages/uploading-stage.ts` | +39 | -0 | +39 |
| `packages/ui/src/components/servers/onboarding/use-dismiss-server-intro.ts` | +39 | -0 | +39 |
| `packages/ui/src/layouts/shared/content-tab/composables/content-filtering.ts` | +38 | -11 | +27 |
| `packages/ui/src/components/user/UserRoleIcon.vue` | +38 | -0 | +38 |
| `packages/ui/src/composables/server-sharing/config-files.ts` | +38 | -0 | +38 |
| `packages/ui/src/layouts/shared/files-tab/components/modals/FileUploadZipUrlModal.vue` | +37 | -158 | -121 |
| `packages/ui/src/utils/server-search.ts` | +37 | -4 | +33 |
| `packages/ui/src/layouts/shared/appearance-settings/components/AppearanceSettingRow.vue` | +37 | -0 | +37 |
| `packages/ui/src/stories/base/IconEditorModal.stories.ts` | +37 | -0 | +37 |
| `packages/ui/src/components/base/I18nDebugPanel.vue` | +36 | -31 | +5 |
| `packages/ui/src/{components/settings/ThemeSelector.vue => layouts/shared/appearance-settings/components/appearance-settings-theme-selector.vue}` | +36 | -26 | +10 |
| `packages/ui/README.md` | +36 | -0 | +36 |
| `packages/ui/src/layouts/shared/appearance-settings/types.ts` | +36 | -0 | +36 |
| `packages/ui/src/components/servers/backups/BackupItem.vue` | +35 | -297 | -262 |
| `packages/ui/src/components/base/Tabs.vue` | +35 | -8 | +27 |
| `packages/ui/src/components/base/buttons/Button.vue` | +35 | -0 | +35 |
| `packages/ui/src/components/base/{ => inputs}/DatePicker.vue` | +34 | -26 | +8 |
| `packages/ui/src/stories/servers/AuditLogTable.stories.ts` | +34 | -0 | +34 |
| `packages/ui/src/components/servers/ServerManageStats.vue` | +33 | -51 | -18 |
| `packages/ui/src/components/base/Admonition.vue` | +33 | -13 | +20 |
| `packages/ui/src/composables/hosting-intercom.ts` | +33 | -3 | +30 |
| `packages/ui/AGENTS.md` | +33 | -1 | +32 |
| `packages/ui/src/components/base/icon-editor-modal/render-icon.ts` | +33 | -0 | +33 |
| `packages/ui/src/components/flows/creation-flow-modal/index.vue` | +32 | -6 | +26 |
| `packages/ui/src/components/search/SearchFilterOption.vue` | +32 | -2 | +30 |
| `packages/ui/src/components/base/SettingsOptionCard.vue` | +32 | -0 | +32 |
| `packages/ui/src/layouts/shared/appearance-settings/components/appearance-settings-theme-selector.stories.ts` | +32 | -0 | +32 |
| `packages/ui/src/components/flows/creation-flow-modal/components/ModpackStage.vue` | +31 | -34 | -3 |
| `packages/ui/src/layouts/shared/content-tab/providers/content-manager.ts` | +31 | -28 | +3 |
| `packages/ui/src/components/base/FilterPills.vue` | +31 | -21 | +10 |
| `packages/ui/src/components/project/settings/environment/environments.ts` | +31 | -0 | +31 |
| `packages/ui/src/layouts/shared/installation-settings/utils.ts` | +31 | -0 | +31 |
| `packages/ui/src/stories/notifications/NotificationToasts.stories.ts` | +31 | -0 | +31 |
| `packages/ui/src/utils/project-types.ts` | +31 | -0 | +31 |
| `packages/ui/src/components/project/ProjectCombobox.vue` | +30 | -4 | +26 |
| `packages/ui/src/components/base/inputs/InputClearButton.vue` | +30 | -0 | +30 |
| `packages/ui/src/components/image-viewer-editor/types.ts` | +30 | -0 | +30 |
| `packages/ui/src/components/servers/access/events/AddonEvent.vue` | +30 | -0 | +30 |
| `packages/ui/src/components/base/StackedAdmonitions.vue` | +29 | -26 | +3 |
| `packages/ui/src/stories/base/FileTreeSelect.stories.ts` | +29 | -17 | +12 |
| `packages/ui/src/components/base/TimeFramePicker.vue` | +29 | -12 | +17 |
| `packages/ui/src/components/base/icon-editor-modal/GeneratedIcon.vue` | +29 | -0 | +29 |
| `packages/ui/src/components/base/buttons/index.ts` | +28 | -0 | +28 |
| `packages/ui/src/components/project/ProjectStatusLink.vue` | +28 | -0 | +28 |
| `packages/ui/src/layouts/shared/server-settings/tabs.ts` | +28 | -0 | +28 |
| `packages/ui/src/providers/user-country.ts` | +28 | -0 | +28 |
| `packages/ui/src/stories/base/MultiSelect.stories.ts` | +28 | -0 | +28 |
| `packages/ui/src/components/sharing/invite-players-modal/invite-players-modal-invite-link-editor.vue` | +27 | -35 | -8 |
| `packages/ui/src/components/servers/access/AuditLogTable.vue` | +27 | -32 | -5 |
| `packages/ui/src/components/external_files/AddToGlobalPermissionsDatabaseModal.vue` | +27 | -31 | -4 |
| `packages/ui/src/components/base/CollapsibleRegion.vue` | +27 | -24 | +3 |
| `packages/ui/src/composables/format-money.ts` | +27 | -22 | +5 |
| `packages/ui/src/layouts/wrapped/hosting/manage/[id]/access/audit-log-utils.ts` | +27 | -1 | +26 |
| `packages/ui/src/components/modal/ConfirmModal.vue` | +26 | -22 | +4 |
| `packages/ui/src/components/base/FloatingActionBar.vue` | +26 | -10 | +16 |
| `packages/ui/src/stories/servers/ServerListEmpty.stories.ts` | +26 | -1 | +25 |
| `packages/ui/src/stories/base/BackToParentLink.stories.ts` | +26 | -0 | +26 |
| `packages/ui/src/stories/base/CopyLinkButton.stories.ts` | +25 | -0 | +25 |
| `packages/ui/src/components/servers/backups/BackupRenameModal.vue` | +24 | -25 | -1 |
| `packages/ui/src/components/servers/backups/BackupDeleteModal.vue` | +23 | -71 | -48 |
| `packages/ui/src/stories/nav/PopupNotificationPanel.stories.ts` | +23 | -35 | -12 |
| `packages/ui/src/components/base/ManySelect.vue` | +23 | -28 | -5 |
| `packages/ui/src/layouts/shared/browse-tab/header.vue` | +23 | -20 | +3 |
| `packages/ui/src/components/project/game-awards.ts` | +23 | -0 | +23 |
| `packages/ui/src/providers/file-download.ts` | +23 | -0 | +23 |
| `packages/ui/src/components/version/VersionSummary.vue` | +22 | -22 | +0 |
| `packages/ui/src/components/project/ProjectSidebarServerInfo.vue` | +22 | -1 | +21 |
| `packages/ui/src/components/sharing/invite-players-modal/types.ts` | +22 | -0 | +22 |
| `packages/ui/src/layouts/shared/browse-tab/components/AdvancedFiltersPersistenceNote.vue` | +22 | -0 | +22 |
| `packages/ui/src/utils/loaders.ts` | +22 | -0 | +22 |
| `packages/ui/src/components/sharing/invite-players-modal/invite-players-modal-user-row.vue` | +21 | -25 | -4 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/InlineBackupCreator.vue` | +21 | -23 | -2 |
| `packages/ui/src/components/base/ErrorInformationCard.vue` | +21 | -21 | +0 |
| `packages/ui/src/components/base/Toggle.vue` | +21 | -13 | +8 |
| `packages/ui/src/components/external_files/ExternalProjectLookupCard.vue` | +21 | -11 | +10 |
| `packages/ui/src/layouts/shared/content-tab/composables/content-search.ts` | +21 | -2 | +19 |
| `packages/ui/src/composables/globals.ts` | +21 | -0 | +21 |
| `packages/ui/src/layouts/shared/content-tab/utils/update-channels.ts` | +21 | -0 | +21 |
| `packages/ui/src/components/flows/creation-flow-modal/components/ImportInstanceStage.vue` | +20 | -24 | -4 |
| `packages/ui/src/components/servers/access/RemoveAccessModal.vue` | +20 | -17 | +3 |
| `packages/ui/src/layouts/shared/browse-tab/components/SelectedProjectsFloatingBar.vue` | +20 | -17 | +3 |
| `packages/ui/src/composables/virtual-scroll.ts` | +20 | -5 | +15 |
| `packages/ui/src/components/modal/update-all-modal/update-all-modal-types.ts` | +20 | -0 | +20 |
| `packages/ui/src/components/servers/play-migration/messages.ts` | +20 | -0 | +20 |
| `packages/ui/src/layouts/shared/sharing-settings/providers/sharing-settings.ts` | +20 | -0 | +20 |
| `packages/ui/src/utils/auto-icons.ts` | +20 | -0 | +20 |
| `packages/ui/src/components/external_files/AddFilesToAttributionGroupModal.vue` | +19 | -20 | -1 |
| `packages/ui/src/layouts/wrapped/hosting/manage/[id]/access/access.vue` | +19 | -17 | +2 |
| `packages/ui/src/components/base/BackToParentLink.vue` | +19 | -0 | +19 |
| `packages/ui/src/utils/theme-color-transition.ts` | +19 | -0 | +19 |
| `packages/ui/src/stories/instances/ContentCardTable.stories.ts` | +18 | -31 | -13 |
| `packages/ui/src/components/servers/backups/BackupCreateModal.vue` | +18 | -19 | -1 |
| `packages/ui/src/components/servers/backups/BackupRestoreModal.vue` | +18 | -19 | -1 |
| `packages/ui/src/components/modal/OpenInAppModal.vue` | +18 | -18 | +0 |
| `packages/ui/src/components/base/BaseTerminal.vue` | +18 | -13 | +5 |
| `packages/ui/src/providers/project-page.ts` | +18 | -4 | +14 |
| `packages/ui/src/components/modal/update-all-modal/use-update-all-truncated-tooltip.ts` | +18 | -0 | +18 |
| `packages/ui/src/components/sharing/invited-players-table/types.ts` | +18 | -0 | +18 |
| `packages/ui/src/composables/server-preferences.ts` | +18 | -0 | +18 |
| `packages/ui/src/stories/base/Slider.stories.ts` | +18 | -0 | +18 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmModpackUpdateModal.vue` | +17 | -19 | -2 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ContentDependencyWarningModal.vue` | +17 | -17 | +0 |
| `packages/ui/src/components/billing/ServersUpgradeModalWrapper.vue` | +17 | -14 | +3 |
| `packages/ui/src/components/project/server/ServerRegion.vue` | +17 | -2 | +15 |
| `packages/ui/src/components/modal/update-all-modal/update-all-modal-truncated-project-title.vue` | +17 | -0 | +17 |
| `packages/ui/src/components/base/FloatingPanel.vue` | +16 | -14 | +2 |
| `packages/ui/src/components/servers/access/GrantAccessModal.vue` | +16 | -13 | +3 |
| `packages/ui/src/components/project/server/ServerModpackContentCard.vue` | +16 | -6 | +10 |
| `packages/ui/src/utils/vue-children.ts` | +16 | -4 | +12 |
| `packages/ui/src/components/flows/creation-flow-modal/components/InviteFriendsStage.vue` | +16 | -0 | +16 |
| `packages/ui/src/components/sharing/invite-players-modal/index.vue` | +15 | -360 | -345 |
| `packages/ui/src/components/billing/ServersRegionButton.vue` | +15 | -21 | -6 |
| `packages/ui/src/layouts/shared/files-tab/components/modals/FileCreateItemModal.vue` | +15 | -19 | -4 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmBulkUpdateModal.vue` | +15 | -17 | -2 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmDeletionModal.vue` | +15 | -17 | -2 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmDisableModal.vue` | +15 | -17 | -2 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmUnlinkModal.vue` | +15 | -17 | -2 |
| `packages/ui/src/utils/savable.ts` | +15 | -5 | +10 |
| `packages/ui/src/stories/base/Toggle.stories.ts` | +15 | -1 | +14 |
| `packages/ui/src/stories/servers/ServerPanelAdmonitions.stories.ts` | +15 | -1 | +14 |
| `packages/ui/src/components/floating/TooltipDirective.vue` | +15 | -0 | +15 |
| `packages/ui/src/components/image-viewer-editor/image-viewer-editor-censor-object.ts` | +15 | -0 | +15 |
| `packages/ui/src/components/servers/access/events/BasicStringEvent.vue` | +15 | -0 | +15 |
| `packages/ui/src/layouts/wrapped/settings/language-settings/language-settings-coverage.ts` | +15 | -0 | +15 |
| `packages/ui/src/providers/image-viewer-editor.ts` | +15 | -0 | +15 |
| `packages/ui/src/stories/nav/NotificationPanel.stories.ts` | +14 | -36 | -22 |
| `packages/ui/src/components/servers/ServersPromo.vue` | +14 | -10 | +4 |
| `packages/ui/src/layouts/shared/files-tab/components/editor/FileEditor.vue` | +14 | -3 | +11 |
| `packages/ui/src/providers/floating-menu.ts` | +14 | -0 | +14 |
| `packages/ui/src/layouts/shared/browse-tab/components/SelectedProjectsLeaveModal.vue` | +13 | -19 | -6 |
| `packages/ui/src/layouts/shared/files-tab/components/modals/FileUnsavedChangesModal.vue` | +13 | -19 | -6 |
| `packages/ui/src/components/base/IconSelect.vue` | +13 | -6 | +7 |
| `packages/ui/src/components/flows/creation-flow-modal/stages/final-config-stage.ts` | +13 | -6 | +7 |
| `packages/ui/src/utils/index.ts` | +13 | -2 | +11 |
| `packages/ui/src/stories/servers/EditServerIcon.stories.ts` | +13 | -1 | +12 |
| `packages/ui/src/components/sharing/index.ts` | +13 | -0 | +13 |
| `packages/ui/src/providers/index.ts` | +13 | -0 | +13 |
| `packages/ui/src/stories/servers/ServerPanelAdmonitionCopyDraft.stories.ts` | +12 | -22 | -10 |
| `packages/ui/src/components/servers/server-header/use-server-power-action.ts` | +12 | -12 | +0 |
| `packages/ui/package.json` | +12 | -7 | +5 |
| `packages/ui/src/components/servers/icons/ServerIcon.vue` | +12 | -4 | +8 |
| `packages/ui/src/providers/server-context.ts` | +12 | -3 | +9 |
| `packages/ui/src/layouts/shared/installation-settings/composables/use-installation-form.ts` | +12 | -2 | +10 |
| `packages/ui/src/components/base/SettingsInlineWarning.vue` | +12 | -0 | +12 |
| `packages/ui/src/stories/servers/audit-log-entry-examples.json` | +12 | -0 | +12 |
| `packages/ui/src/utils/server-billing.ts` | +12 | -0 | +12 |
| `packages/ui/src/utils/servers.ts` | +12 | -0 | +12 |
| `packages/ui/src/components/billing/ServersPurchase3Review.vue` | +11 | -25 | -14 |
| `packages/ui/.storybook/preview.ts` | +11 | -18 | -7 |
| `packages/ui/src/layouts/shared/files-tab/components/modals/FileMoveItemModal.vue` | +11 | -15 | -4 |
| `packages/ui/src/layouts/shared/files-tab/components/modals/FileRenameItemModal.vue` | +11 | -15 | -4 |
| `packages/ui/src/components/billing/AddPaymentMethodModal.vue` | +11 | -13 | -2 |
| `packages/ui/src/components/billing/PurchaseModal.vue` | +11 | -13 | -2 |
| `packages/ui/src/components/base/ServerNotice.vue` | +11 | -9 | +2 |
| `packages/ui/src/components/flows/creation-flow-modal/components/curseforge-stage/index.vue` | +11 | -0 | +11 |
| `packages/ui/src/layouts/shared/files-tab/components/editor/FileImageViewer.vue` | +10 | -16 | -6 |
| `packages/ui/src/components/modal/UnknownFileWarningModal.vue` | +10 | -14 | -4 |
| `packages/ui/src/composables/stripe.ts` | +10 | -8 | +2 |
| `packages/ui/src/components/chart/Chart.vue` | +10 | -7 | +3 |
| `packages/ui/src/components/base/OptionGroup.vue` | +10 | -6 | +4 |
| `packages/ui/src/components/servers/admonitions/UploadAdmonition.vue` | +10 | -6 | +4 |
| `packages/ui/.storybook/main.ts` | +10 | -4 | +6 |
| `packages/ui/src/components/base/BigOptionButton.vue` | +10 | -3 | +7 |
| `packages/ui/src/composables/index.ts` | +10 | -3 | +7 |
| `packages/ui/src/components/base/DropdownSelect.vue` | +10 | -2 | +8 |
| `packages/ui/src/components/modal/update-all-modal/update-all-modal-truncated-version.vue` | +10 | -0 | +10 |
| `packages/ui/src/components/servers/play-migration/types.ts` | +10 | -0 | +10 |
| `packages/ui/src/providers/server-play.ts` | +10 | -0 | +10 |
| `packages/ui/src/stories/instances/ContentUpdaterModal.stories.ts` | +9 | -17 | -8 |
| `packages/ui/src/components/modal/ConfirmLeaveModal.vue` | +9 | -13 | -4 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmReinstallModal.vue` | +9 | -13 | -4 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmRepairModal.vue` | +9 | -13 | -4 |
| `packages/ui/src/layouts/shared/files-tab/components/FileManagerError.vue` | +9 | -13 | -4 |
| `packages/ui/src/layouts/shared/files-tab/components/modals/FileDeleteItemModal.vue` | +9 | -13 | -4 |
| `packages/ui/src/layouts/shared/files-tab/components/modals/FileUploadConflictModal.vue` | +9 | -13 | -4 |
| `packages/ui/src/stories/project/ProjectPageVersions.stories.ts` | +9 | -13 | -4 |
| `packages/ui/src/components/billing/ServersGuestPlanModal.vue` | +9 | -12 | -3 |
| `packages/ui/src/components/base/SmartClickable.vue` | +9 | -5 | +4 |
| `packages/ui/src/components/index.ts` | +9 | -2 | +7 |
| `packages/ui/src/components/project/ProjectPageHeader.vue` | +9 | -2 | +7 |
| `packages/ui/src/composables/server-sharing/index.ts` | +9 | -0 | +9 |
| `packages/ui/src/layouts/shared/files-tab/providers/file-manager.ts` | +9 | -0 | +9 |
| `packages/ui/src/utils/webgl/skin-rendering.ts` | +8 | -115 | -107 |
| `packages/ui/src/stories/servers/BackupItem.stories.ts` | +8 | -83 | -75 |
| `packages/ui/src/stories/skin/SkinButton.stories.ts` | +8 | -12 | -4 |
| `packages/ui/src/stories/servers/ServerListing.stories.ts` | +8 | -8 | +0 |
| `packages/ui/src/composables/skin-rendering/use-skin-preview-animation.ts` | +8 | -6 | +2 |
| `packages/ui/src/components/base/Table.vue` | +8 | -5 | +3 |
| `packages/ui/src/components/base/icon-editor-modal/generated-icon.ts` | +8 | -0 | +8 |
| `packages/ui/src/components/base/inputs/index.ts` | +8 | -0 | +8 |
| `packages/ui/src/components/user/account-choice.ts` | +8 | -0 | +8 |
| `packages/ui/src/providers/icon-cache.ts` | +8 | -0 | +8 |
| `packages/ui/src/stories/base/Admonition.stories.ts` | +7 | -15 | -8 |
| `packages/ui/src/components/flows/creation-flow-modal/components/FinalConfigStage.vue` | +7 | -13 | -6 |
| `packages/ui/src/stories/instances/ContentDependencyWarningModal.stories.ts` | +7 | -13 | -6 |
| `packages/ui/src/stories/modal/ConfirmLeaveModal.stories.ts` | +7 | -13 | -6 |
| `packages/ui/src/utils/regions.ts` | +7 | -7 | +0 |
| `packages/ui/src/layouts/shared/browse-tab/providers/browse-manager.ts` | +7 | -4 | +3 |
| `packages/ui/src/components/modal/index.ts` | +7 | -1 | +6 |
| `packages/ui/src/providers/web-notifications.ts` | +7 | -1 | +6 |
| `packages/ui/src/components/skin/index.ts` | +7 | -0 | +7 |
| `packages/ui/src/layouts/wrapped/hosting/manage/overview.vue` | +6 | -12 | -6 |
| `packages/ui/src/components/base/Chips.vue` | +6 | -2 | +4 |
| `packages/ui/src/components/billing/AddPaymentMethod.vue` | +6 | -2 | +4 |
| `packages/ui/src/components/flows/creation-flow-modal/stages/index.ts` | +6 | -2 | +4 |
| `packages/ui/src/components/project/settings/index.ts` | +6 | -1 | +5 |
| `packages/ui/src/components/base/icon-editor-modal/index.ts` | +6 | -0 | +6 |
| `packages/ui/src/components/page/NormalPage.vue` | +6 | -0 | +6 |
| `packages/ui/src/composables/how-ago.ts` | +6 | -0 | +6 |
| `packages/ui/src/layouts/shared/sharing-settings/types.ts` | +6 | -0 | +6 |
| `packages/ui/src/layouts/shared/files-tab/types.ts` | +5 | -13 | -8 |
| `packages/ui/src/stories/modal/ShareModal.stories.ts` | +5 | -9 | -4 |
| `packages/ui/src/stories/modal/UnknownFileWarningModal.stories.ts` | +5 | -9 | -4 |
| `packages/ui/src/stories/servers/GrantAccessModal.stories.ts` | +5 | -9 | -4 |
| `packages/ui/src/stories/servers/RemoveAccessModal.stories.ts` | +5 | -9 | -4 |
| `packages/ui/src/components/project/TagsOverflow.vue` | +5 | -8 | -3 |
| `packages/ui/src/components/project/ProjectSidebarCompatibility.vue` | +5 | -7 | -2 |
| `packages/ui/src/components/servers/marketing/MedalServerCountdown.vue` | +5 | -4 | +1 |
| `packages/ui/src/utils/truncate.ts` | +5 | -3 | +2 |
| `packages/ui/src/components/project/EnvironmentTags.vue` | +5 | -2 | +3 |
| `packages/ui/tailwind.config.ts` | +5 | -1 | +4 |
| `packages/ui/src/components/base/FileInput.vue` | +5 | -0 | +5 |
| `packages/ui/src/components/project/index.ts` | +5 | -0 | +5 |
| `packages/ui/src/components/servers/index.ts` | +5 | -0 | +5 |
| `packages/ui/src/components/servers/play-migration/index.ts` | +5 | -0 | +5 |
| `packages/ui/src/components/user/index.ts` | +5 | -0 | +5 |
| `packages/ui/src/layouts/shared/server-settings/providers/server-settings.ts` | +5 | -0 | +5 |
| `packages/ui/src/layouts/shared/user-profile/index.ts` | +5 | -0 | +5 |
| `packages/ui/src/components/servers/access/events/EventEntityList.vue` | +4 | -15 | -11 |
| `packages/ui/src/stories/base/StackedAdmonitions.stories.ts` | +4 | -8 | -4 |
| `packages/ui/src/components/base/Card.vue` | +4 | -6 | -2 |
| `packages/ui/src/stories/add-stories.md` | +4 | -6 | -2 |
| `packages/ui/src/providers/create-context.ts` | +4 | -5 | -1 |
| `packages/ui/src/layouts/shared/content-tab/composables/use-inline-backup.ts` | +4 | -4 | +0 |
| `packages/ui/src/layouts/shared/files-tab/components/upload/FileUploadDropdown.vue` | +4 | -4 | +0 |
| `packages/ui/src/layouts/shared/content-tab/index.ts` | +4 | -3 | +1 |
| `packages/ui/src/layouts/shared/user-profile/providers/user-profile.ts` | +4 | -2 | +2 |
| `packages/ui/src/components/base/ProgressBar.vue` | +4 | -1 | +3 |
| `packages/ui/src/composables/debug-logger.ts` | +4 | -0 | +4 |
| `packages/ui/src/providers/file-drop.ts` | +4 | -0 | +4 |
| `packages/ui/src/components/base/MarkdownEditor.vue` | +3 | -1237 | -1234 |
| `packages/ui/src/components/skin/SkinPreviewRenderer.vue` | +3 | -386 | -383 |
| `packages/ui/src/layouts/shared/user-profile/utils.ts` | +3 | -22 | -19 |
| `packages/ui/src/components/user/UserBadge.vue` | +3 | -5 | -2 |
| `packages/ui/src/stories/base/EmptyState.stories.ts` | +3 | -5 | -2 |
| `packages/ui/src/stories/sharing/InvitePlayersModal.stories.ts` | +3 | -5 | -2 |
| `packages/ui/src/components/servers/labels/ServerSubdomainLabel.vue` | +3 | -4 | -1 |
| `packages/ui/src/components/base/CopyCode.vue` | +3 | -3 | +0 |
| `packages/ui/src/components/content/CollectionWidget.vue` | +3 | -3 | +0 |
| `packages/ui/src/components/project/server/ServerPing.vue` | +3 | -3 | +0 |
| `packages/ui/src/layouts/wrapped/index.ts` | +3 | -3 | +0 |
| `packages/ui/src/components/base/TagTagItem.vue` | +3 | -0 | +3 |
| `packages/ui/src/components/floating/index.ts` | +3 | -0 | +3 |
| `packages/ui/src/layouts/shared/appearance-settings/index.ts` | +3 | -0 | +3 |
| `packages/ui/src/layouts/shared/server-settings/pages/index.ts` | +3 | -0 | +3 |
| `packages/ui/src/layouts/shared/sharing-settings/index.ts` | +3 | -0 | +3 |
| `packages/ui/src/layouts/wrapped/settings/index.ts` | +3 | -0 | +3 |
| `packages/ui/src/layouts/wrapped/settings/language-settings/language-settings-coverage.generated.d.ts` | +3 | -0 | +3 |
| `packages/ui/src/providers/app-backup.ts` | +3 | -0 | +3 |
| `packages/ui/src/layouts/shared/files-tab/composables/file-sorting.ts` | +2 | -16 | -14 |
| `packages/ui/src/components/base/Badge.vue` | +2 | -2 | +0 |
| `packages/ui/src/components/base/EmptyState.vue` | +2 | -2 | +0 |
| `packages/ui/src/components/billing/FormattedPaymentMethod.vue` | +2 | -2 | +0 |
| `packages/ui/src/components/servers/labels/ServerLoaderLabel.vue` | +2 | -2 | +0 |
| `packages/ui/src/components/servers/marketing/MedalBackgroundImage.vue` | +2 | -2 | +0 |
| `packages/ui/src/components/version/VersionPage.vue` | +2 | -2 | +0 |
| `packages/ui/src/stories/{base => inputs}/DatePicker.stories.ts` | +2 | -2 | +0 |
| `packages/ui/src/components/flows/creation-flow-modal/stages/custom-setup-stage.ts` | +2 | -1 | +1 |
| `packages/ui/src/components/base/inputs/types.ts` | +2 | -0 | +2 |
| `packages/ui/src/components/content/ArticleBody.vue` | +2 | -0 | +2 |
| `packages/ui/src/components/servers/backups/index.ts` | +2 | -0 | +2 |
| `packages/ui/src/layouts/index.ts` | +2 | -0 | +2 |
| `packages/ui/src/layouts/shared/content-tab/composables/index.ts` | +2 | -0 | +2 |
| `packages/ui/src/stories/servers/MedalServerListing.stories.ts` | +2 | -0 | +2 |
| `packages/ui/src/components/base/Accordion.vue` | +1 | -3 | -2 |
| `packages/ui/src/components/chart/CompactChart.vue` | +1 | -2 | -1 |
| `packages/ui/src/components/flows/creation-flow-modal/stages/import-instance-stage.ts` | +1 | -1 | +0 |
| `packages/ui/src/components/flows/creation-flow-modal/stages/setup-type-stage.ts` | +1 | -1 | +0 |
| `packages/ui/src/components/project/card/ProjectCard.vue` | +1 | -1 | +0 |
| `packages/ui/src/components/servers/access/events/ConfigEvent.vue` | +1 | -1 | +0 |
| `packages/ui/src/components/servers/access/events/UserAccessEvent.vue` | +1 | -1 | +0 |
| `packages/ui/src/components/servers/flows/index.ts` | +1 | -1 | +0 |
| `packages/ui/src/components/skin/skin-preview-shader.ts` | +1 | -1 | +0 |
| `packages/ui/src/providers/content-manager.ts` | +1 | -1 | +0 |
| `packages/ui/src/providers/i18n.ts` | +1 | -1 | +0 |
| `packages/ui/wrangler.jsonc` | +1 | -1 | +0 |
| `packages/ui/src/components/base/icon-editor-modal/types.ts` | +1 | -0 | +1 |
| `packages/ui/src/components/external_files/OriginalPageLink.vue` | +1 | -0 | +1 |
| `packages/ui/src/components/servers/access/events/index.ts` | +1 | -0 | +1 |
| `packages/ui/src/components/servers/admonitions/index.ts` | +1 | -0 | +1 |
| `packages/ui/src/components/servers/sharing/index.ts` | +1 | -0 | +1 |
| `packages/ui/src/layouts/shared/appearance-settings/providers/index.ts` | +1 | -0 | +1 |
| `packages/ui/src/layouts/shared/browse-tab/composables/index.ts` | +1 | -0 | +1 |
| `packages/ui/src/layouts/shared/installation-settings/index.ts` | +1 | -0 | +1 |
| `packages/ui/src/layouts/shared/installation-settings/providers/installation-settings.ts` | +1 | -0 | +1 |
| `packages/ui/src/layouts/shared/installation-settings/types.ts` | +1 | -0 | +1 |
| `packages/ui/src/providers/page-context.ts` | +1 | -0 | +1 |
| `packages/ui/src/layouts/wrapped/hosting/manage/backups.vue` | +0 | -822 | -822 |
| `packages/ui/src/layouts/shared/content-tab/components/modals/ModpackContentModal.vue` | +0 | -671 | -671 |
| `packages/ui/src/stories/instances/ContentModpackCard.stories.ts` | +0 | -633 | -633 |
| `packages/ui/src/components/base/TeleportOverflowMenu.vue` | +0 | -522 | -522 |
| `packages/ui/src/components/base/ButtonStyled.vue` | +0 | -397 | -397 |
| `packages/ui/src/layouts/shared/content-tab/components/ContentModpackCard.vue` | +0 | -305 | -305 |
| `packages/ui/src/components/servers/icons/LoaderIcon.vue` | +0 | -236 | -236 |
| `packages/ui/src/stories/base/ButtonStyled.stories.ts` | +0 | -226 | -226 |
| `packages/ui/src/components/base/StyledInput.vue` | +0 | -216 | -216 |
| `packages/ui/src/utils/server-content-installing.ts` | +0 | -203 | -203 |
| `packages/ui/src/layouts/shared/files-tab/components/FileContextMenu.vue` | +0 | -181 | -181 |
| `packages/ui/src/components/affiliate/AffiliateLinkCreateModal.vue` | +0 | -158 | -158 |
| `packages/ui/src/components/base/JoinedButtons.vue` | +0 | -151 | -151 |
| `packages/ui/src/components/base/OverflowMenu.vue` | +0 | -149 | -149 |
| `packages/ui/src/components/base/Button.vue` | +0 | -142 | -142 |
| `packages/ui/src/composables/use-server-image.ts` | +0 | -134 | -134 |
| `packages/ui/src/stories/base/JoinedButtons.stories.ts` | +0 | -122 | -122 |
| `packages/ui/CLAUDE.md` | +0 | -96 | -96 |
| `packages/ui/src/stories/modal/UploadProgressModal.stories.ts` | +0 | -95 | -95 |
| `packages/ui/src/stories/base/PopoutMenu.stories.ts` | +0 | -94 | -94 |
| `packages/ui/src/components/base/PopoutMenu.vue` | +0 | -93 | -93 |
| `packages/ui/src/stories/base/Button.stories.ts` | +0 | -83 | -83 |
| `packages/ui/src/stories/base/OverflowMenu.stories.ts` | +0 | -81 | -81 |
| `packages/ui/src/components/affiliate/AffiliateLinkCard.vue` | +0 | -74 | -74 |
| `packages/ui/src/composables/hosting/backups-selection.ts` | +0 | -74 | -74 |
| `packages/ui/src/composables/server-backup.ts` | +0 | -54 | -54 |
| `packages/ui/src/components/modal/UploadProgressModal.vue` | +0 | -50 | -50 |
| `packages/ui/src/components/flows/creation-flow-modal/stages/modpack-stage.ts` | +0 | -22 | -22 |
| `packages/ui/src/utils/billing.ts` | +0 | -8 | -8 |
| `packages/ui/src/composables/sticky-observer.ts` | +0 | -6 | -6 |
| `packages/ui/src/components/skin/CapeButton.vue` | +0 | -3 | -3 |
| `packages/ui/src/components/affiliate/index.ts` | +0 | -2 | -2 |
| `packages/ui/src/components/settings/index.ts` | +0 | -2 | -2 |
| `packages/ui/src/components/servers/icons/index.ts` | +0 | -1 | -1 |
| `packages/ui/src/components/skin/CapeLikeTextButton.vue` | +0 | -1 | -1 |
| `packages/ui/src/assets/servers/server-list-empty/boris.png` | binary | binary | — |
| `packages/ui/src/assets/servers/server-list-empty/fetch.png` | binary | binary | — |
| `packages/ui/src/assets/servers/server-list-empty/geometrically.png` | binary | binary | — |
| `packages/ui/src/assets/servers/server-list-empty/imb11.png` | binary | binary | — |
| `packages/ui/src/assets/servers/server-list-empty/josh.png` | binary | binary | — |
| `packages/ui/src/assets/servers/server-list-empty/michael.png` | binary | binary | — |
| `packages/ui/src/assets/servers/server-list-empty/modrinth-smp.png` | binary | binary | — |
| `packages/ui/src/assets/servers/server-list-empty/prospector.png` | binary | binary | — |
| `packages/ui/src/assets/servers/server-list-empty/saya.png` | binary | binary | — |
| `packages/ui/src/assets/servers/server-list-empty/truman.png` | binary | binary | — |
| `packages/ui/src/assets/welcome/frog.png` | binary | binary | — |
| `packages/ui/src/assets/welcome/icon-texture.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/aircraft.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/alex's.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/artifacts.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/biomes.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/catac.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/cobble.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/comforts.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/create.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/create1.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/create2.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/create3.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/creeper.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/friends.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/geo.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/naturalist.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/seasons.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/travellers.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/tree.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/yum1.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/yum2.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/yum3.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/grid-images/yung.png` | binary | binary | — |
| `packages/ui/src/components/servers/server-list-empty/Pointer.png` | binary | binary | — |

<details><summary>Локализации `packages/ui` (38 файлов, +54917 / -8876)</summary>

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/ui/src/locales/uk-UA/index.json` | +3368 | -521 | +2847 |
| `packages/ui/src/locales/it-IT/index.json` | +3266 | -508 | +2758 |
| `packages/ui/src/locales/ko-KR/index.json` | +3205 | -348 | +2857 |
| `packages/ui/src/locales/de-DE/index.json` | +3156 | -440 | +2716 |
| `packages/ui/src/locales/hu-HU/index.json` | +3136 | -388 | +2748 |
| `packages/ui/src/locales/de-CH/index.json` | +3086 | -370 | +2716 |
| `packages/ui/src/locales/pt-BR/index.json` | +3051 | -336 | +2715 |
| `packages/ui/src/locales/ru-RU/index.json` | +2895 | -396 | +2499 |
| `packages/ui/src/locales/pl-PL/index.json` | +2846 | -323 | +2523 |
| `packages/ui/src/locales/en-US/index.json` | +2825 | -371 | +2454 |
| `packages/ui/src/locales/sv-SE/index.json` | +2539 | -286 | +2253 |
| `packages/ui/src/locales/zh-TW/index.json` | +2446 | -313 | +2133 |
| `packages/ui/src/locales/zh-CN/index.json` | +2315 | -343 | +1972 |
| `packages/ui/src/locales/vi-VN/index.json` | +2238 | -308 | +1930 |
| `packages/ui/src/locales/es-419/index.json` | +1902 | -302 | +1600 |
| `packages/ui/src/locales/fr-FR/index.json` | +1716 | -318 | +1398 |
| `packages/ui/src/locales/ja-JP/index.json` | +1521 | -302 | +1219 |
| `packages/ui/src/locales/es-ES/index.json` | +1479 | -309 | +1170 |
| `packages/ui/src/locales/tr-TR/index.json` | +1403 | -293 | +1110 |
| `packages/ui/src/locales/nl-NL/index.json` | +1373 | -332 | +1041 |
| `packages/ui/src/locales/ar-SA/index.json` | +1184 | -56 | +1128 |
| `packages/ui/src/locales/cs-CZ/index.json` | +815 | -256 | +559 |
| `packages/ui/src/locales/sr-CS/index.json` | +730 | -339 | +391 |
| `packages/ui/src/locales/fi-FI/index.json` | +611 | -16 | +595 |
| `packages/ui/src/locales/he-IL/index.json` | +599 | -47 | +552 |
| `packages/ui/src/locales/pt-PT/index.json` | +523 | -93 | +430 |
| `packages/ui/src/locales/th-TH/index.json` | +342 | -29 | +313 |
| `packages/ui/src/locales/ro-RO/index.json` | +235 | -154 | +81 |
| `packages/ui/src/locales/no-NO/index.json` | +46 | -99 | -53 |
| `packages/ui/src/locales/ms-MY/index.json` | +34 | -318 | -284 |
| `packages/ui/src/locales/da-DK/index.json` | +25 | -123 | -98 |
| `packages/ui/src/locales/id-ID/index.json` | +1 | -126 | -125 |
| `packages/ui/src/locales/fil-PH/index.json` | +1 | -108 | -107 |
| `packages/ui/src/locales/ar-SA/meta.json` | +1 | -1 | +0 |
| `packages/ui/src/locales/de-DE/meta.json` | +1 | -1 | +0 |
| `packages/ui/src/locales/fr-FR/meta.json` | +1 | -1 | +0 |
| `packages/ui/src/locales/hu-HU/meta.json` | +1 | -1 | +0 |
| `packages/ui/src/locales/ko-KR/meta.json` | +1 | -1 | +0 |

</details>

### `packages/api-client` (66 файлов, +4496 / -649)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/api-client/src/modules/labrinth/types.ts` | +723 | -91 | +632 |
| `packages/api-client/src/modules/archon/types.ts` | +635 | -13 | +622 |
| `packages/api-client/AGENTS.md` | +208 | -1 | +207 |
| `packages/api-client/src/modules/kyros/flameanvil/v1.ts` | +195 | -0 | +195 |
| `packages/api-client/src/modules/kyros/types.ts` | +189 | -0 | +189 |
| `packages/api-client/src/modules/labrinth/tech-review/internal.ts` | +159 | -4 | +155 |
| `packages/api-client/src/modules/archon/content/v1.ts` | +150 | -0 | +150 |
| `packages/api-client/src/modules/kyros/files/v1.ts` | +145 | -0 | +145 |
| `packages/api-client/src/modules/archon/servers/internal.ts` | +144 | -0 | +144 |
| `packages/api-client/src/modules/labrinth/project-flags/internal.ts` | +134 | -0 | +134 |
| `packages/api-client/src/modules/labrinth/projects/v3.ts` | +122 | -0 | +122 |
| `packages/api-client/src/modules/labrinth/project-flags/types.ts` | +102 | -0 | +102 |
| `packages/api-client/src/modules/archon/icons/v1.ts` | +96 | -0 | +96 |
| `packages/api-client/src/modules/archon/servers/v1.ts` | +96 | -0 | +96 |
| `packages/api-client/src/utils/pingtest.ts` | +93 | -73 | +20 |
| `packages/api-client/src/modules/labrinth/users/v3.ts` | +85 | -0 | +85 |
| `packages/api-client/src/modules/labrinth/moderation/internal.ts` | +77 | -0 | +77 |
| `packages/api-client/src/platform/websocket-generic.ts` | +76 | -18 | +58 |
| `packages/api-client/src/platform/xhr-upload-client.ts` | +76 | -9 | +67 |
| `packages/api-client/src/modules/shared-instances/instances/v1.ts` | +63 | -2 | +61 |
| `packages/api-client/src/modules/shared-instances/types.ts` | +62 | -2 | +60 |
| `packages/api-client/src/modules/archon/backup-repositories/internal.ts` | +62 | -0 | +62 |
| `packages/api-client/src/types/upload.ts` | +54 | -3 | +51 |
| `packages/api-client/src/modules/kyros/content/v1.ts` | +53 | -15 | +38 |
| `packages/api-client/src/modules/labrinth/analytics/internal.ts` | +51 | -0 | +51 |
| `packages/api-client/src/core/abstract-client.ts` | +49 | -2 | +47 |
| `packages/api-client/src/modules/labrinth/copyright-archives/internal.ts` | +47 | -0 | +47 |
| `packages/api-client/src/modules/kyros/backups/v1.ts` | +46 | -0 | +46 |
| `packages/api-client/src/modules/paste/pastes/v0.ts` | +40 | -0 | +40 |
| `packages/api-client/src/modules/archon/backups-queue/v1.ts` | +38 | -0 | +38 |
| `packages/api-client/src/modules/labrinth/state/index.ts` | +37 | -10 | +27 |
| `packages/api-client/src/modules/shared-instances/invites/v1.ts` | +37 | -1 | +36 |
| `packages/api-client/src/core/errors.ts` | +36 | -15 | +21 |
| `packages/api-client/src/modules/shared-instances/moderation/v1.ts` | +36 | -1 | +35 |
| `packages/api-client/src/modules/labrinth/threads/v3.ts` | +35 | -0 | +35 |
| `packages/api-client/src/core/abstract-websocket.ts` | +28 | -1 | +27 |
| `packages/api-client/src/modules/labrinth/geoip.ts` | +23 | -0 | +23 |
| `packages/api-client/src/modules/index.ts` | +22 | -2 | +20 |
| `packages/api-client/src/modules/labrinth/auth/v2.ts` | +19 | -2 | +17 |
| `packages/api-client/src/modules/kyros/files/v0.ts` | +19 | -1 | +18 |
| `packages/api-client/src/modules/labrinth/billing/internal.ts` | +18 | -0 | +18 |
| `packages/api-client/src/platform/sync-generic.ts` | +14 | -12 | +2 |
| `packages/api-client/src/modules/kyros/upload-sessions/v1.ts` | +9 | -5 | +4 |
| `packages/api-client/src/modules/archon/actions/v1.ts` | +9 | -0 | +9 |
| `packages/api-client/src/modules/labrinth/tags/v2.ts` | +9 | -0 | +9 |
| `packages/api-client/src/modules/paste/types.ts` | +9 | -0 | +9 |
| `packages/api-client/src/types/icons.ts` | +9 | -0 | +9 |
| `packages/api-client/src/modules/labrinth/versions/v2.ts` | +8 | -2 | +6 |
| `packages/api-client/src/types/index.ts` | +8 | -0 | +8 |
| `packages/api-client/src/types/client.ts` | +7 | -0 | +7 |
| `packages/api-client/README.md` | +5 | -0 | +5 |
| `packages/api-client/src/types/errors.ts` | +5 | -0 | +5 |
| `packages/api-client/src/platform/generic.ts` | +3 | -2 | +1 |
| `packages/api-client/src/modules/archon/index.ts` | +3 | -0 | +3 |
| `packages/api-client/src/modules/labrinth/index.ts` | +3 | -0 | +3 |
| `packages/api-client/src/types/download.ts` | +3 | -0 | +3 |
| `packages/api-client/src/types/request.ts` | +3 | -0 | +3 |
| `packages/api-client/src/index.ts` | +2 | -2 | +0 |
| `packages/api-client/src/modules/labrinth/reports/v3.ts` | +2 | -1 | +1 |
| `packages/api-client/src/modules/types.ts` | +2 | -0 | +2 |
| `packages/api-client/src/modules/labrinth/analytics/v3.ts` | +1 | -45 | -44 |
| `packages/api-client/src/platform/tauri.ts` | +1 | -1 | +0 |
| `packages/api-client/src/platform/nuxt.ts` | +1 | -0 | +1 |
| `packages/api-client/CLAUDE.md` | +0 | -208 | -208 |
| `packages/api-client/src/modules/labrinth/affiliate/internal.ts` | +0 | -72 | -72 |
| `packages/api-client/src/modules/archon/servers/v0.ts` | +0 | -33 | -33 |

### `packages/modrinth-skin-rendering` (17 файлов, +4374 / -0)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/modrinth-skin-rendering/src/ears/parts.rs` | +644 | -0 | +644 |
| `packages/modrinth-skin-rendering/src/ears/features.rs` | +631 | -0 | +631 |
| `packages/modrinth-skin-rendering/src/ears/pixels.rs` | +500 | -0 | +500 |
| `packages/modrinth-skin-rendering/src/scene.rs` | +429 | -0 | +429 |
| `packages/modrinth-skin-rendering/src/render.rs` | +376 | -0 | +376 |
| `packages/modrinth-skin-rendering/src/ears/builder.rs` | +371 | -0 | +371 |
| `packages/modrinth-skin-rendering/src/texture.rs` | +355 | -0 | +355 |
| `packages/modrinth-skin-rendering/src/ears/mod.rs` | +308 | -0 | +308 |
| `packages/modrinth-skin-rendering/src/raster.rs` | +305 | -0 | +305 |
| `packages/modrinth-skin-rendering/src/model/mod.rs` | +210 | -0 | +210 |
| `packages/modrinth-skin-rendering/src/model/gltf.rs` | +103 | -0 | +103 |
| `packages/modrinth-skin-rendering/examples/render.rs` | +43 | -0 | +43 |
| `packages/modrinth-skin-rendering/THIRD_PARTY.md` | +33 | -0 | +33 |
| `packages/modrinth-skin-rendering/Cargo.toml` | +20 | -0 | +20 |
| `packages/modrinth-skin-rendering/src/lib.rs` | +20 | -0 | +20 |
| `packages/modrinth-skin-rendering/src/error.rs` | +19 | -0 | +19 |
| `packages/modrinth-skin-rendering/README.md` | +7 | -0 | +7 |

### `packages/modrinth-content-management` (12 файлов, +1478 / -58)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/modrinth-content-management/tests/diff.rs` | +529 | -0 | +529 |
| `packages/modrinth-content-management/tests/install.rs` | +201 | -1 | +200 |
| `packages/modrinth-content-management/src/diff/model.rs` | +198 | -0 | +198 |
| `packages/modrinth-content-management/src/icons/mod.rs` | +159 | -0 | +159 |
| `packages/modrinth-content-management/src/{install.rs => install/mod.rs}` | +114 | -22 | +92 |
| `packages/modrinth-content-management/src/shared/mod.rs` | +83 | -0 | +83 |
| `packages/modrinth-content-management/src/diff/mod.rs` | +72 | -0 | +72 |
| `packages/modrinth-content-management/src/diff/configuration.rs` | +68 | -0 | +68 |
| `packages/modrinth-content-management/src/{ => install}/model.rs` | +33 | -27 | +6 |
| `packages/modrinth-content-management/src/lib.rs` | +14 | -7 | +7 |
| `packages/modrinth-content-management/Cargo.toml` | +5 | -0 | +5 |
| `packages/modrinth-content-management/src/{provider/mod.rs => install/provider.rs}` | +2 | -1 | +1 |

### `packages/assets` (130 файлов, +1585 / -127)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/assets/styles/classes.scss` | +163 | -94 | +69 |
| `packages/assets/generated-icons.ts` | +134 | -0 | +134 |
| `packages/assets/external/color/google.svg` | +102 | -16 | +86 |
| `packages/assets/icons/brain-cog.svg` | +29 | -0 | +29 |
| `packages/assets/icons/brain-circuit.svg` | +27 | -0 | +27 |
| `packages/assets/icons/monitor-cog.svg` | +26 | -0 | +26 |
| `packages/assets/icons/microchip.svg` | +24 | -0 | +24 |
| `packages/assets/icons/radio-tower.svg` | +21 | -0 | +21 |
| `packages/assets/icons/shredder.svg` | +21 | -0 | +21 |
| `packages/assets/icons/calendar-clock.svg` | +20 | -0 | +20 |
| `packages/assets/icons/file-scan.svg` | +20 | -0 | +20 |
| `packages/assets/icons/package-search.svg` | +20 | -0 | +20 |
| `packages/assets/icons/anvil.svg` | +19 | -0 | +19 |
| `packages/assets/icons/circuit-board.svg` | +19 | -0 | +19 |
| `packages/assets/icons/git-fork.svg` | +19 | -0 | +19 |
| `packages/assets/icons/list-chevrons-down-up.svg` | +19 | -0 | +19 |
| `packages/assets/icons/list-chevrons-up-down.svg` | +19 | -0 | +19 |
| `packages/assets/icons/list-plus.svg` | +19 | -0 | +19 |
| `packages/assets/icons/monitor-x.svg` | +19 | -0 | +19 |
| `packages/assets/icons/text-search.svg` | +19 | -0 | +19 |
| `packages/assets/styles/variables.scss` | +19 | -0 | +19 |
| `packages/assets/icons/file-search-corner.svg` | +18 | -0 | +18 |
| `packages/assets/icons/layout-grid.svg` | +18 | -0 | +18 |
| `packages/assets/icons/organization-plus.svg` | +18 | -0 | +18 |
| `packages/assets/icons/user-lock.svg` | +18 | -0 | +18 |
| `packages/assets/icons/user-round-x.svg` | +18 | -0 | +18 |
| `packages/assets/icons/arrow-right-to-line.svg` | +17 | -0 | +17 |
| `packages/assets/icons/arrow-up-from-line.svg` | +17 | -0 | +17 |
| `packages/assets/icons/circle-dollar-sign.svg` | +17 | -0 | +17 |
| `packages/assets/icons/file-exclamation-point.svg` | +17 | -0 | +17 |
| `packages/assets/icons/git-commit-horizontal.svg` | +17 | -0 | +17 |
| `packages/assets/icons/layout-panel-left.svg` | +17 | -0 | +17 |
| `packages/assets/icons/link-2.svg` | +17 | -0 | +17 |
| `packages/assets/icons/megaphone.svg` | +17 | -0 | +17 |
| `packages/assets/icons/message-square-warning.svg` | +17 | -0 | +17 |
| `packages/assets/icons/octagon-alert.svg` | +17 | -0 | +17 |
| `packages/assets/icons/panel-left-close.svg` | +17 | -0 | +17 |
| `packages/assets/icons/panel-left-open.svg` | +17 | -0 | +17 |
| `packages/assets/icons/panel-right-close.svg` | +17 | -0 | +17 |
| `packages/assets/icons/panel-right-open.svg` | +17 | -0 | +17 |
| `packages/assets/icons/panel-top-close.svg` | +17 | -0 | +17 |
| `packages/assets/icons/panel-top-open.svg` | +17 | -0 | +17 |
| `packages/assets/icons/square-arrow-out-up-right.svg` | +17 | -0 | +17 |
| `packages/assets/icons/square-plus.svg` | +17 | -0 | +17 |
| `packages/assets/icons/type.svg` | +17 | -0 | +17 |
| `packages/assets/icons/user-pen.svg` | +17 | -0 | +17 |
| `packages/assets/icons/volume-2.svg` | +17 | -0 | +17 |
| `packages/assets/icons/volume-x.svg` | +17 | -0 | +17 |
| `packages/assets/icons/chevrons-down-up.svg` | +16 | -0 | +16 |
| `packages/assets/icons/chevrons-up-down.svg` | +16 | -0 | +16 |
| `packages/assets/icons/circle-dot.svg` | +16 | -0 | +16 |
| `packages/assets/icons/circle-slash.svg` | +16 | -0 | +16 |
| `packages/assets/icons/crop.svg` | +16 | -0 | +16 |
| `packages/assets/icons/eraser.svg` | +16 | -0 | +16 |
| `packages/assets/icons/highlighter.svg` | +16 | -0 | +16 |
| `packages/assets/icons/move-up-right.svg` | +16 | -0 | +16 |
| `packages/assets/icons/panel-top.svg` | +16 | -0 | +16 |
| `packages/assets/icons/smartphone.svg` | +16 | -0 | +16 |
| `packages/assets/icons/tablet.svg` | +16 | -0 | +16 |
| `packages/assets/icons/server-plus.svg` | +15 | -1 | +14 |
| `packages/assets/icons/arrow-big-up.svg` | +15 | -0 | +15 |
| `packages/assets/icons/box-plus.svg` | +15 | -0 | +15 |
| `packages/assets/icons/circle.svg` | +15 | -0 | +15 |
| `packages/assets/icons/collection-plus.svg` | +15 | -0 | +15 |
| `packages/assets/icons/mouse-pointer-2.svg` | +15 | -0 | +15 |
| `packages/assets/icons/square.svg` | +15 | -0 | +15 |
| `packages/assets/icons/server-search.svg` | +13 | -0 | +13 |
| `packages/assets/external/thegameawards.svg` | +12 | -0 | +12 |
| `packages/assets/styles/inter.scss` | +10 | -10 | +0 |
| `packages/assets/icons/page-round.svg` | +9 | -0 | +9 |
| `packages/assets/index.ts` | +5 | -3 | +2 |
| `packages/assets/icons/play.svg` | +4 | -1 | +3 |
| `packages/assets/icons/virus.svg` | +4 | -0 | +4 |
| `packages/assets/icons/tags/loaders/neoforge.svg` | +1 | -1 | +0 |
| `packages/assets/package.json` | +1 | -1 | +0 |
| `packages/assets/icons/loader-spinner.svg` | +1 | -0 | +1 |
| `packages/assets/icons/map-pin.svg` | +1 | -0 | +1 |
| `packages/assets/icons/sticky-note-plus.svg` | +1 | -0 | +1 |
| `packages/assets/illustrations/instance-icons/backpack.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/beacon.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/blue-shark.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/bookshelf.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/brown-bear.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/cake.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/campfire.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/chest.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/cogwheel.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/command-block.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/cooking-pot.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/couch.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/crafting-table.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/creeper.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/enchanting-table.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/ender-chest.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/ender-dragon.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/engine.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/fabric.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/forge.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/furnace.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/gizmo.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/globe.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/grass-block.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/lantern.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/moobloom.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/mr-pack.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/neoforge.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/orb.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/oxygen-distributor.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/pancakes.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/pickaxe.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/poke-ball.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/quilt.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/redstone-block.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/sculk-sensor.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/skeleton.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/skillet.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/slime-block.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/space-helmet.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/sticky-piston.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/sword.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/terminal.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/tiny-potato.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/tire.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/tnt.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/wrench-rinth.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/wrench.png` | binary | binary | — |
| `packages/assets/illustrations/instance-icons/zombie.png` | binary | binary | — |
| `packages/assets/illustrations/server-invite-friends.png` | binary | binary | — |
| `packages/assets/illustrations/server-sharing/server-play-demo.webm` | binary | binary | — |
| `packages/assets/illustrations/server-sharing/server-play-demo.webp` | binary | binary | — |

### `packages/blog` (44 файлов, +1702 / -8)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/blog/changelog.ts` | +1252 | -1 | +1251 |
| `packages/blog/articles/app-personalization.md` | +99 | -0 | +99 |
| `packages/blog/articles/ai-policy-and-disclosures.md` | +96 | -0 | +96 |
| `packages/blog/articles/sync-settings.md` | +94 | -0 | +94 |
| `packages/blog/articles/server-play.md` | +90 | -0 | +90 |
| `packages/blog/compiled/ai_policy_and_disclosures.ts` | +12 | -0 | +12 |
| `packages/blog/compiled/app_personalization.ts` | +12 | -0 | +12 |
| `packages/blog/compiled/server_play.ts` | +12 | -0 | +12 |
| `packages/blog/compiled/sync_settings.ts` | +12 | -0 | +12 |
| `packages/blog/compiled/index.ts` | +8 | -0 | +8 |
| `packages/blog/articles/streamlined-version-creation.md` | +4 | -4 | +0 |
| `packages/blog/compiled/ai_policy_and_disclosures.content.ts` | +2 | -0 | +2 |
| `packages/blog/compiled/app_personalization.content.ts` | +2 | -0 | +2 |
| `packages/blog/compiled/server_play.content.ts` | +2 | -0 | +2 |
| `packages/blog/compiled/sync_settings.content.ts` | +2 | -0 | +2 |
| `packages/blog/articles/new-environments.md` | +1 | -1 | +0 |
| `packages/blog/compiled/new_environments.content.ts` | +1 | -1 | +0 |
| `packages/blog/compiled/streamlined_version_creation.content.ts` | +1 | -1 | +0 |
| `packages/blog/public/ai-policy-and-disclosures/details.webp` | binary | binary | — |
| `packages/blog/public/ai-policy-and-disclosures/filters.webp` | binary | binary | — |
| `packages/blog/public/ai-policy-and-disclosures/settings.webp` | binary | binary | — |
| `packages/blog/public/ai-policy-and-disclosures/thumbnail.webp` | binary | binary | — |
| `packages/blog/public/app-personalization/groups-demo.mp4` | binary | binary | — |
| `packages/blog/public/app-personalization/hosting.webp` | binary | binary | — |
| `packages/blog/public/app-personalization/icon-editor.webp` | binary | binary | — |
| `packages/blog/public/app-personalization/instance-creation.webp` | binary | binary | — |
| `packages/blog/public/app-personalization/play-page.webp` | binary | binary | — |
| `packages/blog/public/app-personalization/sign-in.webp` | binary | binary | — |
| `packages/blog/public/app-personalization/thumbnail.webp` | binary | binary | — |
| `packages/blog/public/app-personalization/welcome.webp` | binary | binary | — |
| `packages/blog/public/server-play/enabled-for.webm` | binary | binary | — |
| `packages/blog/public/server-play/migration.webm` | binary | binary | — |
| `packages/blog/public/server-play/play-tab.webp` | binary | binary | — |
| `packages/blog/public/server-play/player-content.webm` | binary | binary | — |
| `packages/blog/public/server-play/share-link.webm` | binary | binary | — |
| `packages/blog/public/server-play/thumbnail.webp` | binary | binary | — |
| `packages/blog/public/sync-settings/game-options.webp` | binary | binary | — |
| `packages/blog/public/sync-settings/resource-packs-sync.webm` | binary | binary | — |
| `packages/blog/public/sync-settings/screenshot-editor.webm` | binary | binary | — |
| `packages/blog/public/sync-settings/screenshot-viewer.webp` | binary | binary | — |
| `packages/blog/public/sync-settings/screenshots-page.webp` | binary | binary | — |
| `packages/blog/public/sync-settings/sync-source.webm` | binary | binary | — |
| `packages/blog/public/sync-settings/synced-settings.webp` | binary | binary | — |
| `packages/blog/public/sync-settings/thumbnail.webp` | binary | binary | — |

### `packages/utils` (5 файлов, +221 / -220)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/utils/parse.ts` | +119 | -12 | +107 |
| `packages/utils/projects.ts` | +67 | -39 | +28 |
| `packages/utils/licenses.ts` | +30 | -75 | -45 |
| `packages/utils/types.ts` | +4 | -93 | -89 |
| `packages/utils/users.ts` | +1 | -1 | +0 |

### `packages/daedalus` (8 файлов, +0 / -1011)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/daedalus/src/minecraft.rs` | +0 | -573 | -573 |
| `packages/daedalus/src/modded.rs` | +0 | -293 | -293 |
| `packages/daedalus/src/lib.rs` | +0 | -102 | -102 |
| `packages/daedalus/Cargo.toml` | +0 | -20 | -20 |
| `packages/daedalus/package.json` | +0 | -11 | -11 |
| `packages/daedalus/LICENSE` | +0 | -7 | -7 |
| `packages/daedalus/README.md` | +0 | -4 | -4 |
| `packages/daedalus/.prettierignore` | +0 | -1 | -1 |

### `packages/tooling-config` (1 файлов, +1 / -0)

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `packages/tooling-config/tailwind/tailwind-preset.ts` | +1 | -0 | +1 |

---

## 5. Остальные файлы монорепозитория (веб, бэкенд, утилиты — 2407 файлов, +259624 / -89890)

<details><summary>Показать все 2407 остальных изменённых файлов</summary>

| Файл | +Добавлено | -Удалено | Δ |
|---|---:|---:|---:|
| `Cargo.lock` | +6626 | -3124 | +3502 |
| `pnpm-lock.yaml` | +4421 | -4167 | +254 |
| `apps/labrinth/src/routes/v3/projects/mod.rs` | +4358 | -0 | +4358 |
| `packages/toasty/src/engine/lower.rs` | +2678 | -0 | +2678 |
| `packages/toasty/src/engine/plan/statement.rs` | +2666 | -0 | +2666 |
| `apps/labrinth/tests/project.rs` | +2142 | -67 | +2075 |
| `apps/frontend/src/locales/ja-JP/index.json` | +1995 | -240 | +1755 |
| `apps/frontend/src/locales/ar-SA/index.json` | +1888 | -139 | +1749 |
| `apps/frontend/src/locales/es-ES/index.json` | +1686 | -258 | +1428 |
| `apps/frontend/src/pages/moderation/technical-review/rules.vue` | +1669 | -0 | +1669 |
| `apps/frontend/src/locales/vi-VN/index.json` | +1668 | -201 | +1467 |
| `apps/frontend/src/locales/uk-UA/index.json` | +1660 | -481 | +1179 |
| `apps/labrinth/src/models/v3/thread_issues.rs` | +1590 | -0 | +1590 |
| `apps/frontend/src/locales/it-IT/index.json` | +1587 | -459 | +1128 |
| `apps/frontend/src/locales/ru-RU/index.json` | +1551 | -444 | +1107 |
| `apps/frontend/src/locales/ko-KR/index.json` | +1515 | -360 | +1155 |
| `apps/frontend/src/locales/hu-HU/index.json` | +1437 | -306 | +1131 |
| `apps/frontend/src/locales/de-DE/index.json` | +1396 | -277 | +1119 |
| `apps/{daedalus_client => meta-generator/src/import/mojang/library}/library-patches.json` | +1372 | -0 | +1372 |
| `apps/frontend/src/locales/sv-SE/index.json` | +1367 | -278 | +1089 |
| `packages/toasty/src/engine/lower/relation.rs` | +1352 | -0 | +1352 |
| `apps/frontend/src/locales/zh-CN/index.json` | +1347 | -261 | +1086 |
| `apps/frontend/src/locales/es-419/index.json` | +1345 | -208 | +1137 |
| `apps/frontend/src/locales/de-CH/index.json` | +1332 | -213 | +1119 |
| `apps/labrinth/src/routes/internal/flows.rs` | +1312 | -578 | +734 |
| `apps/frontend/src/locales/pt-BR/index.json` | +1303 | -214 | +1089 |
| `apps/frontend/src/locales/en-US/index.json` | +1281 | -210 | +1071 |
| `apps/labrinth/src/search/backend/elasticsearch/mod.rs` | +1273 | -0 | +1273 |
| `apps/frontend/src/locales/zh-TW/index.json` | +1265 | -236 | +1029 |
| `apps/meta-generator/src/import/extract/fabriclike.rs` | +1216 | -0 | +1216 |
| `apps/frontend/src/locales/pl-PL/index.json` | +1185 | -231 | +954 |
| `apps/labrinth/src/routes/internal/moderation/tech_review/rules_scan.rs` | +1158 | -0 | +1158 |
| `apps/labrinth/src/validate/project/text.rs` | +1135 | -0 | +1135 |
| `apps/frontend/src/locales/tr-TR/index.json` | +1125 | -195 | +930 |
| `apps/frontend/src/pages/[type]/[project].vue` | +1056 | -576 | +480 |
| `apps/frontend/src/providers/project-review/review-panels.ts` | +1040 | -0 | +1040 |
| `apps/frontend/src/locales/fr-FR/index.json` | +1038 | -234 | +804 |
| `packages/toasty/src/engine/verify.rs` | +933 | -0 | +933 |
| `apps/frontend/src/components/ui/project-issue-card/index.vue` | +926 | -0 | +926 |
| `apps/labrinth/src/util/cel.rs` | +905 | -0 | +905 |
| `apps/frontend/src/components/project-review/tech-review/code-viewer/index.vue` | +896 | -0 | +896 |
| `apps/frontend/src/components/project-review/tech-review/file-tree/index.vue` | +895 | -0 | +895 |
| `apps/labrinth/fixtures/minecraft-meta-seed-data-202508052143.sql` | +868 | -0 | +868 |
| `apps/meta-generator/src/import/forgelike/mod.rs` | +862 | -0 | +862 |
| `apps/frontend/src/components/project-review/layout/use-layout.ts` | +855 | -0 | +855 |
| `apps/labrinth/src/database/models/project_flag_item.rs` | +848 | -0 | +848 |
| `apps/labrinth/src/routes/internal/billing.rs` | +840 | -695 | +145 |
| `packages/toasty/src/engine/lower/lift_in_subquery.rs` | +831 | -0 | +831 |
| `apps/labrinth/src/routes/v3/projects/mutation.rs` | +812 | -0 | +812 |
| `apps/frontend/src/components/project-review/tech-review/index.vue` | +811 | -0 | +811 |
| `apps/frontend/src/components/project-review/tech-review/archive-review/index.vue` | +809 | -0 | +809 |
| `packages/toasty/src/stmt/path.rs` | +797 | -0 | +797 |
| `packages/toasty/src/engine/lower/include.rs` | +783 | -0 | +783 |
| `apps/labrinth/src/routes/internal/moderation/tech_review/rules.rs` | +780 | -0 | +780 |
| `apps/frontend/src/layouts/default.vue` | +773 | -550 | +223 |
| `apps/labrinth/src/routes/internal/moderation/tech_review.rs` | +771 | -244 | +527 |
| `apps/labrinth/src/validate/project/links.rs` | +771 | -0 | +771 |
| `packages/toasty/src/engine/simplify/tests/expr_and.rs` | +760 | -0 | +760 |
| `apps/frontend/src/components/ui/project-settings/modpack-permissions/ProjectPermissions.vue` | +739 | -0 | +739 |
| `packages/moderation/src/data/issues/disclosures.ts` | +715 | -0 | +715 |
| `packages/toasty/src/engine/index/tests.rs` | +692 | -0 | +692 |
| `packages/toasty/src/stmt/query.rs` | +677 | -0 | +677 |
| `packages/toasty/CHANGELOG.md` | +654 | -0 | +654 |
| `packages/toasty/src/engine/simplify/tests/expr_or.rs` | +652 | -0 | +652 |
| `apps/frontend/src/components/project-review/versions/version-card.vue` | +646 | -0 | +646 |
| `apps/frontend/src/composables/sign-in.ts` | +638 | -0 | +638 |
| `apps/meta-generator/toasty/snapshots/20261018_170446_snapshot.toml` | +628 | -0 | +628 |
| `apps/labrinth/src/routes/internal/moderation/project_flag/rule.rs` | +616 | -0 | +616 |
| `apps/labrinth/src/routes/internal/moderation/mod.rs` | +615 | -181 | +434 |
| `apps/labrinth/src/routes/v3/threads.rs` | +613 | -103 | +510 |
| `packages/toasty/src/schema/field.rs` | +613 | -0 | +613 |
| `apps/frontend/src/composables/accounts.ts` | +607 | -0 | +607 |
| `apps/meta-generator/toasty/snapshots/20261014_180018_snapshot.toml` | +603 | -0 | +603 |
| `packages/toasty/src/stmt/assignment.rs` | +587 | -0 | +587 |
| `apps/labrinth/src/routes/v3/versions.rs` | +585 | -379 | +206 |
| `packages/toasty/src/engine/lower/insert.rs` | +580 | -0 | +580 |
| `packages/toasty/src/engine/plan/nested_merge.rs` | +577 | -0 | +577 |
| `apps/labrinth/src/queue/moderation/project_flag.rs` | +575 | -0 | +575 |
| `apps/frontend/src/components/ui/thread/ConversationThread.vue` | +570 | -365 | +205 |
| `apps/frontend/src/components/project-review/review-panel/context.ts` | +567 | -0 | +567 |
| `apps/labrinth/src/routes/mod.rs` | +563 | -197 | +366 |
| `apps/frontend/src/components/project-review/issue-list/issue-card.vue` | +553 | -0 | +553 |
| `packages/toasty/tests/pool_sweep.rs` | +553 | -0 | +553 |
| `apps/frontend/src/pages/[type]/[project]/settings/links.vue` | +551 | -517 | +34 |
| `apps/labrinth/src/models/v3/projects.rs` | +545 | -178 | +367 |
| `apps/docs/public/openapi.yaml` | +541 | -287 | +254 |
| `apps/meta-generator/src/export/forgelike.rs` | +535 | -0 | +535 |
| `packages/toasty/tests/query_macro.rs` | +533 | -0 | +533 |
| `apps/frontend/src/providers/project-review/review-submission.ts` | +531 | -0 | +531 |
| `packages/toasty/src/engine/bind/tests.rs` | +530 | -0 | +530 |
| `apps/frontend/src/locales/nl-NL/index.json` | +528 | -222 | +306 |
| `packages/toasty/src/engine/simplify/tests/expr_binary_op.rs` | +525 | -0 | +525 |
| `apps/labrinth/src/bin/check_project.rs` | +522 | -0 | +522 |
| `packages/toasty/src/engine/bind/infer.rs` | +519 | -0 | +519 |
| `apps/labrinth/src/queue/moderation/project_flag_run.rs` | +518 | -0 | +518 |
| `apps/frontend/src/pages/moderation/reports/index.vue` | +517 | -224 | +293 |
| `packages/toasty/src/engine/index/index_match.rs` | +511 | -0 | +511 |
| `apps/labrinth/src/routes/v3/users.rs` | +508 | -196 | +312 |
| `apps/labrinth/src/routes/internal/billing/payments.rs` | +508 | -189 | +319 |
| `apps/frontend/src/components/ui/moderation/project-flag/ProjectFlagRuns.vue` | +501 | -0 | +501 |
| `packages/toasty/src/engine/lower/returning.rs` | +489 | -0 | +489 |
| `packages/toasty/src/db/pool.rs` | +484 | -0 | +484 |
| `packages/toasty/src/stmt/into_expr.rs` | +481 | -0 | +481 |
| `packages/moderation/src/data/issues/links.ts` | +479 | -0 | +479 |
| `apps/labrinth/tests/content_resolve.rs` | +476 | -0 | +476 |
| `packages/toasty/src/stmt/json.rs` | +475 | -0 | +475 |
| `packages/moderation/src/locales/th-TH/index.json` | +474 | -6 | +468 |
| `apps/frontend/src/components/ui/auth/screens/ReauthenticateScreen.vue` | +472 | -0 | +472 |
| `apps/frontend/src/components/ui/moderation/shared-instance-inspector/index.vue` | +471 | -0 | +471 |
| `packages/toasty/src/engine/simplify/tests/merge_in_subqueries.rs` | +466 | -0 | +466 |
| `apps/meta-generator/src/export/fabriclike.rs` | +460 | -0 | +460 |
| `apps/frontend/src/providers/project-review/review-previous-issues.ts` | +458 | -0 | +458 |
| `apps/frontend/src/pages/[type]/[project]/settings/index.vue` | +457 | -301 | +156 |
| `packages/toasty/src/engine/simplify/expr_binary_op.rs` | +454 | -0 | +454 |
| `apps/labrinth/tests/v2/bulk_project_versions.rs` | +449 | -0 | +449 |
| `apps/labrinth/src/bin/check_project/profanity.rs` | +446 | -0 | +446 |
| `apps/frontend/src/pages/[type]/[project]/settings/license.vue` | +440 | -127 | +313 |
| `apps/labrinth/.sqlx/query-19c00b0677f41a9678fb9ea38d2e1ac3d9266171b623570f7e21f0475c574966.json` | +439 | -0 | +439 |
| `apps/labrinth/src/validate/project/language.rs` | +437 | -0 | +437 |
| `apps/frontend/src/components/project-review/index.vue` | +433 | -0 | +433 |
| `apps/labrinth/src/routes/v3/teams.rs` | +432 | -268 | +164 |
| `packages/toasty/src/engine/exec/nested_merge.rs` | +432 | -0 | +432 |
| `apps/frontend/src/pages/settings/account.vue` | +431 | -261 | +170 |
| `apps/labrinth/src/routes/v3/organizations.rs` | +428 | -289 | +139 |
| `apps/frontend/src/components/project-review/queue-bar.vue` | +420 | -0 | +420 |
| `packages/toasty/src/engine/bind/extract.rs` | +420 | -0 | +420 |
| `apps/frontend/src/pages/moderation/project-flag.vue` | +413 | -0 | +413 |
| `apps/labrinth/src/database/models/user_item.rs` | +411 | -90 | +321 |
| `packages/moderation/src/data/keybinds.ts` | +406 | -43 | +363 |
| `apps/frontend/src/components/ui/thread/ThreadMessage.vue` | +405 | -322 | +83 |
| `packages/minecraft-meta-manifest/src/minecraft.rs` | +399 | -0 | +399 |
| `apps/frontend/src/components/project-review/project-info/edit/links.vue` | +394 | -0 | +394 |
| `standards/frontend/INPUTS.md` | +394 | -0 | +394 |
| `apps/labrinth/src/search/backend/elasticsearch/filter.rs` | +393 | -0 | +393 |
| `packages/serde-binhum/src/lib.rs` | +393 | -0 | +393 |
| `apps/frontend/src/locales/pt-PT/index.json` | +392 | -218 | +174 |
| `apps/labrinth/src/search/indexing.rs` | +388 | -354 | +34 |
| `apps/frontend/src/components/ui/moderation/shared-instance-inspector/owner-panel.vue` | +387 | -0 | +387 |
| `apps/labrinth/src/routes/internal/moderation/copyright_archives/mod.rs` | +386 | -0 | +386 |
| `apps/frontend/src/pages/settings/pats.vue` | +384 | -180 | +204 |
| `apps/labrinth/src/routes/v2/versions.rs` | +384 | -91 | +293 |
| `apps/frontend/src/components/ui/project-settings/disclosures/use-disclosure-editor.ts` | +384 | -0 | +384 |
| `apps/labrinth/src/routes/v3/version_file.rs` | +377 | -224 | +153 |
| `apps/labrinth/src/database/models/thread_issue_item.rs` | +377 | -0 | +377 |
| `standards/frontend/BUTTONS.md` | +375 | -0 | +375 |
| `apps/frontend/src/components/ui/moderation/SharedInstanceUserInstancesPanel.vue` | +373 | -0 | +373 |
| `packages/moderation/src/data/issues/rules.ts` | +373 | -0 | +373 |
| `apps/frontend/src/components/ui/moderation/ModerationReportCard.vue` | +371 | -573 | -202 |
| `apps/meta-generator/src/import/extract/mojang.rs` | +371 | -0 | +371 |
| `packages/toasty/src/engine/simplify.rs` | +371 | -0 | +371 |
| `packages/toasty/src/engine/exec/exec_statement.rs` | +368 | -0 | +368 |
| `packages/toasty/tests/stmt_into_expr.rs` | +366 | -0 | +366 |
| `apps/frontend/src/components/ui/moderation/settings/ModerationAppearance.vue` | +362 | -0 | +362 |
| `packages/moderation/src/data/issues/component-builders/targets.ts` | +359 | -0 | +359 |
| `apps/frontend/src/components/project-review/review-panel/controls/index.vue` | +357 | -0 | +357 |
| `packages/toasty/src/engine/lower/via_join.rs` | +356 | -0 | +356 |
| `apps/labrinth/.sqlx/query-18b4f9a39f59df78a937cff897a7ffce2080bc6910b76d0c91dfeb12d73a0207.json` | +355 | -0 | +355 |
| `apps/frontend/src/components/ui/project-settings/disclosures/form.ts` | +353 | -0 | +353 |
| `apps/frontend/src/components/ui/moderation/SharedInstanceReportContext.vue` | +350 | -371 | -21 |
| `packages/moderation/src/locales/it-IT/index.json` | +348 | -98 | +250 |
| `apps/frontend/src/services/moderation/queue.ts` | +347 | -0 | +347 |
| `packages/toasty/src/schema/load.rs` | +347 | -0 | +347 |
| `apps/frontend/src/pages/[type]/[project]/settings/tags.vue` | +345 | -362 | -17 |
| `apps/frontend/src/components/ui/auth/SignIn.vue` | +345 | -186 | +159 |
| `apps/labrinth/src/database/models/project_item.rs` | +344 | -226 | +118 |
| `apps/labrinth/.sqlx/query-081706789d719f01ef1f86cceadbd42a2cb409e19d2f50059e292dbe7e0fd5ee.json` | +344 | -0 | +344 |
| `apps/labrinth/fixtures/delphi-trace-rules.sql` | +342 | -0 | +342 |
| `flake.lock` | +336 | -0 | +336 |
| `packages/toasty/src/engine/fold/tests/expr_binary_op.rs` | +335 | -0 | +335 |
| `packages/toasty/src/stmt/association.rs` | +334 | -0 | +334 |
| `apps/labrinth/src/database/redis/mod.rs` | +331 | -0 | +331 |
| `packages/toasty/src/db/builder.rs` | +331 | -0 | +331 |
| `apps/frontend/src/components/ui/moderation/ModerationProjectNags.vue` | +330 | -73 | +257 |
| `apps/frontend/src/components/project-review/message-thread/markdown-template-picker.vue` | +330 | -0 | +330 |
| `apps/frontend/src/pages/[type]/[project]/version/[version].vue` | +329 | -252 | +77 |
| `packages/toasty/src/stmt/expr.rs` | +329 | -0 | +329 |
| `apps/labrinth/tests/limits.rs` | +328 | -2 | +326 |
| `apps/frontend/src/components/project-review/disclosures/view.vue` | +328 | -0 | +328 |
| `apps/labrinth/src/queue/moderation/project_flag_files.rs` | +328 | -0 | +328 |
| `packages/moderation/src/locales/ko-KR/index.json` | +327 | -87 | +240 |
| `apps/frontend/src/components/project-review/review-outcome-buttons/index.vue` | +327 | -0 | +327 |
| `packages/moderation/src/locales/uk-UA/index.json` | +326 | -86 | +240 |
| `packages/toasty/src/engine/normalize/tests/variant_guards.rs` | +325 | -0 | +325 |
| `apps/labrinth/src/routes/v3/disclosures.rs` | +323 | -0 | +323 |
| `packages/moderation/src/locales/nl-NL/index.json` | +318 | -78 | +240 |
| `apps/labrinth/src/routes/v3/project_creation.rs` | +317 | -201 | +116 |
| `apps/labrinth/src/util/error.rs` | +317 | -38 | +279 |
| `apps/frontend/src/components/ui/moderation/ModerationProjectNags.stories.ts` | +317 | -0 | +317 |
| `packages/minecraft-meta-manifest/src/util/maven.rs` | +316 | -0 | +316 |
| `apps/frontend/src/locales/cs-CZ/index.json` | +315 | -171 | +144 |
| `packages/moderation/src/locales/fr-FR/index.json` | +315 | -75 | +240 |
| `packages/moderation/src/locales/hu-HU/index.json` | +313 | -73 | +240 |
| `packages/moderation/src/locales/zh-TW/index.json` | +313 | -73 | +240 |
| `apps/frontend/src/locales/ro-RO/index.json` | +311 | -167 | +144 |
| `packages/moderation/src/locales/de-DE/index.json` | +310 | -70 | +240 |
| `apps/labrinth/src/routes/v2/projects.rs` | +310 | -63 | +247 |
| `packages/moderation/src/locales/zh-CN/index.json` | +309 | -69 | +240 |
| `packages/toasty/src/engine/hir.rs` | +309 | -0 | +309 |
| `packages/moderation/src/locales/es-419/index.json` | +308 | -74 | +234 |
| `packages/moderation/src/locales/de-CH/index.json` | +308 | -68 | +240 |
| `packages/moderation/src/locales/en-US/index.json` | +308 | -68 | +240 |
| `packages/moderation/src/locales/pl-PL/index.json` | +308 | -68 | +240 |
| `packages/moderation/src/locales/ru-RU/index.json` | +308 | -68 | +240 |
| `packages/moderation/src/locales/pt-BR/index.json` | +306 | -70 | +236 |
| `packages/moderation/src/locales/cs-CZ/index.json` | +303 | -67 | +236 |
| `apps/labrinth/src/queue/moderation/project_flag_attribution.rs` | +303 | -0 | +303 |
| `apps/frontend/src/providers/project-review/review-lock.ts` | +302 | -0 | +302 |
| `packages/toasty/src/sql.rs` | +299 | -0 | +299 |
| `packages/toasty/src/engine/index.rs` | +297 | -0 | +297 |
| `packages/toasty/src/db/tx.rs` | +296 | -0 | +296 |
| `packages/moderation/src/data/settings.ts` | +295 | -18 | +277 |
| `apps/frontend/src/pages/[type]/[project]/settings/gallery.vue` | +294 | -177 | +117 |
| `apps/frontend/src/components/ui/moderation/ModerateByIdsModal.vue` | +294 | -0 | +294 |
| `packages/toasty/src/engine/fold/tests/expr_not.rs` | +291 | -0 | +291 |
| `packages/toasty/src/engine/simplify/merge_in_subqueries.rs` | +287 | -0 | +287 |
| `packages/toasty/src/stmt/paginate.rs` | +287 | -0 | +287 |
| `packages/toasty/src/engine/fold/tests/expr_and.rs` | +285 | -0 | +285 |
| `packages/toasty/src/engine/index/or_rewrite.rs` | +285 | -0 | +285 |
| `apps/frontend/src/components/project-review/issue-list/stories/IssueCatalogueRow.vue` | +284 | -0 | +284 |
| `apps/labrinth/src/validate/project/description/markdown.rs` | +284 | -0 | +284 |
| `apps/labrinth/src/routes/v3/version_creation.rs` | +283 | -186 | +97 |
| `apps/frontend/src/components/ui/auth/TwoFactorAuthCodeInput.vue` | +283 | -0 | +283 |
| `packages/toasty/src/stmt.rs` | +283 | -0 | +283 |
| `packages/moderation/src/data/issues/reupload.ts` | +282 | -0 | +282 |
| `packages/component-derive/src/component.rs` | +279 | -0 | +279 |
| `apps/labrinth/src/validate/project/mod.rs` | +278 | -0 | +278 |
| `apps/frontend/src/pages/settings/applications.vue` | +276 | -205 | +71 |
| `apps/frontend/src/pages/[type]/[project]/versions.vue` | +276 | -185 | +91 |
| `packages/toasty/src/db/connection_task.rs` | +276 | -0 | +276 |
| `packages/toasty/src/engine/legalize/document.rs` | +275 | -0 | +275 |
| `packages/toasty/src/engine/lower/tests/expr_or.rs` | +275 | -0 | +275 |
| `apps/frontend/src/components/copyright-archives/use-archive-editor.ts` | +273 | -0 | +273 |
| `packages/toasty/src/engine/lower/relation_expr.rs` | +273 | -0 | +273 |
| `apps/frontend/src/components/project-review/issue-list/issue-toggles.vue` | +272 | -0 | +272 |
| `apps/frontend/src/components/project-review/project-info/edit/tags.vue` | +271 | -0 | +271 |
| `packages/toasty/src/engine/fold/tests/expr_in_list.rs` | +271 | -0 | +271 |
| `apps/frontend/src/components/ui/auth/screens/SignUpScreen.vue` | +270 | -0 | +270 |
| `apps/meta-generator/src/store/mod.rs` | +268 | -0 | +268 |
| `packages/toasty/src/engine/lower/tests/association.rs` | +267 | -0 | +267 |
| `apps/labrinth/src/routes/internal/delphi/tech_review_queue.rs` | +266 | -0 | +266 |
| `apps/frontend/src/components/project-review/project-info/edit/license.vue` | +265 | -0 | +265 |
| `apps/frontend/src/composables/queries/shared-instance.ts` | +262 | -0 | +262 |
| `apps/labrinth/.sqlx/query-64896f98bfae26766b97bafb13227638e2d60a18c7c2b4fd0db42f58d201835a.json` | +261 | -0 | +261 |
| `apps/frontend/src/pages/moderation/index.vue` | +258 | -207 | +51 |
| `apps/labrinth/.sqlx/query-e530cccaa8f0c302258bab0abe08c9d69ce09919667fe4cac28b45118ad53be5.json` | +258 | -0 | +258 |
| `apps/frontend/src/pages/settings/billing/index.vue` | +257 | -214 | +43 |
| `packages/toasty/src/codegen_support.rs` | +255 | -0 | +255 |
| `apps/frontend/src/components/ui/auth/screens/ResetPasswordScreen.vue` | +254 | -0 | +254 |
| `apps/frontend/src/components/ui/project-settings/disclosures/DisclosureCards.vue` | +254 | -0 | +254 |
| `apps/frontend/src/helpers/shared-instance-content.ts` | +254 | -0 | +254 |
| `packages/toasty/src/codegen_support/storage.rs` | +253 | -0 | +253 |
| `packages/toasty/src/engine/lower/association.rs` | +253 | -0 | +253 |
| `apps/frontend/src/components/ui/moderation/settings/ModerationSettings.vue` | +252 | -71 | +181 |
| `packages/moderation/src/data/issues/component-builders/item-panels.ts` | +251 | -0 | +251 |
| `apps/frontend/src/components/project-review/message-thread/message-box.vue` | +250 | -0 | +250 |
| `packages/toasty/Cargo.toml` | +250 | -0 | +250 |
| `packages/toasty/src/engine/fold/tests/expr_or.rs` | +250 | -0 | +250 |
| `apps/frontend/src/components/ui/moderation/shared-instance-inspector/use-inspector-content.ts` | +248 | -0 | +248 |
| `apps/labrinth/src/util/usercheck.rs` | +247 | -0 | +247 |
| `apps/frontend/src/components/copyright-archives/index.vue` | +246 | -0 | +246 |
| `apps/frontend/src/components/project-review/tech-review/archive-review/file-review.vue` | +246 | -0 | +246 |
| `apps/frontend/src/components/project-review/tech-review/code-viewer/string-viewer/index.vue` | +246 | -0 | +246 |
| `packages/toasty/src/schema/deferred.rs` | +246 | -0 | +246 |
| `apps/frontend/src/components/project-review/message-thread/template-markdown-editor.vue` | +245 | -0 | +245 |
| `apps/frontend/src/components/project-review/tech-review/verdict-buttons/remaining-menu.vue` | +243 | -0 | +243 |
| `apps/meta-generator/src/import/download.rs` | +243 | -0 | +243 |
| `apps/frontend/src/components/project-review/tech-review/archive-picker/item.stories.ts` | +242 | -0 | +242 |
| `packages/toasty/src/engine/simplify/expr_and.rs` | +242 | -0 | +242 |
| `apps/labrinth/.sqlx/query-3b0d78d18738798fd6be69c040bcb1a9986509413b2115de367a82eb58bc62f3.json` | +241 | -0 | +241 |
| `apps/frontend/src/components/project-review/review-panel/index.vue` | +240 | -0 | +240 |
| `apps/labrinth/src/routes/internal/admin/user_credentials.rs` | +238 | -0 | +238 |
| `packages/moderation/src/locales/ro-RO/index.json` | +236 | -59 | +177 |
| `apps/meta-generator/src/store/fs.rs` | +236 | -0 | +236 |
| `packages/toasty/src/engine/exec.rs` | +233 | -0 | +233 |
| `apps/labrinth/src/queue/billing.rs` | +232 | -245 | -13 |
| `packages/moderation/src/locales/es-ES/index.json` | +232 | -67 | +165 |
| `apps/labrinth/src/routes/v3/payouts.rs` | +231 | -133 | +98 |
| `apps/frontend/src/components/project-review/tech-review/use-tech-review-decisions.ts` | +231 | -0 | +231 |
| `apps/labrinth/src/util/kafka.rs` | +230 | -16 | +214 |
| `apps/frontend/src/components/project-review/tech-review/file-tree/project-card.vue` | +228 | -0 | +228 |
| `apps/meta-generator/src/import/forgelike/data.rs` | +228 | -0 | +228 |
| `apps/frontend/src/pages/collection/[collection].vue` | +227 | -247 | -20 |
| `packages/toasty/src/engine/simplify/tests/expr_match.rs` | +227 | -0 | +227 |
| `packages/toasty/src/engine/upsert.rs` | +227 | -0 | +227 |
| `apps/frontend/src/components/project-review/project-info/project/server-details.vue` | +226 | -0 | +226 |
| `packages/moderation/src/data/issues/versions.ts` | +226 | -0 | +226 |
| `packages/toasty/src/engine/exec/var.rs` | +226 | -0 | +226 |
| `apps/labrinth/src/routes/v3/reports.rs` | +225 | -116 | +109 |
| `packages/moderation/src/locales/vi-VN/index.json` | +225 | -69 | +156 |
| `apps/labrinth/src/routes/internal/delphi/mod.rs` | +224 | -109 | +115 |
| `apps/frontend/src/pages/settings/sessions.vue` | +224 | -60 | +164 |
| `apps/frontend/src/components/ui/project-settings/disclosures/DerivativeDisclosureCard.vue` | +224 | -0 | +224 |
| `packages/toasty/src/engine/lower/tests/lift_in_subquery.rs` | +224 | -0 | +224 |
| `packages/moderation/src/locales/sv-SE/index.json` | +222 | -87 | +135 |
| `apps/meta-generator/src/lib.rs` | +222 | -0 | +222 |
| `apps/labrinth/src/routes/v3/projects/validate.rs` | +220 | -0 | +220 |
| `apps/frontend/src/components/ui/auth/screens/VerifyEmailScreen.vue` | +219 | -0 | +219 |
| `apps/frontend/src/components/project-review/project-info/project/details.vue` | +218 | -0 | +218 |
| `apps/frontend/src/components/project-review/project-info/project/links.vue` | +217 | -0 | +217 |
| `apps/frontend/src/pages/settings/index.vue` | +216 | -400 | -184 |
| `apps/frontend/src/components/ui/moderation/settings/ModerationKeybinds.vue` | +216 | -17 | +199 |
| `Cargo.toml` | +215 | -140 | +75 |
| `apps/frontend/src/components/project-review/layout/layout-storage.ts` | +215 | -0 | +215 |
| `apps/frontend/src/components/project-review/tech-review/verdict-buttons/index.vue` | +215 | -0 | +215 |
| `apps/labrinth/.sqlx/query-aae536dedabfa73d602f86e76bf888a32a74a82eb86e4b93120fa009756b8f2d.json` | +215 | -0 | +215 |
| `apps/labrinth/src/validate/project/links/description.rs` | +214 | -0 | +214 |
| `packages/toasty/src/db/connection.rs` | +214 | -0 | +214 |
| `packages/toasty/src/stmt/update.rs` | +214 | -0 | +214 |
| `apps/meta-generator/src/import/quilt.rs` | +213 | -0 | +213 |
| `apps/labrinth/src/routes/maven.rs` | +210 | -62 | +148 |
| `packages/moderation/src/types/keybinds.ts` | +210 | -44 | +166 |
| `scripts/coverage-i18n.ts` | +210 | -7 | +203 |
| `packages/toasty/src/engine/exec/rmw.rs` | +209 | -0 | +209 |
| `packages/moderation/src/data/issues/component-builders/types.ts` | +208 | -0 | +208 |
| `apps/frontend/src/components/ui/moderation/settings/ModerationKeybindTransfer.vue` | +207 | -0 | +207 |
| `apps/frontend/src/helpers/thread-issues.ts` | +207 | -0 | +207 |
| `packages/toasty/src/stmt/insert.rs` | +207 | -0 | +207 |
| `apps/frontend/src/components/project-review/issue-list/stories/issue-catalogue.ts` | +204 | -0 | +204 |
| `apps/frontend/src/components/project-review/project-info/members/member-actions.vue` | +204 | -0 | +204 |
| `apps/frontend/src/pages/[type]/[project]/gallery.vue` | +203 | -324 | -121 |
| `apps/frontend/src/composables/use-server-install-content.ts` | +203 | -231 | -28 |
| `apps/frontend/src/composables/version-download.ts` | +203 | -0 | +203 |
| `packages/toasty/src/engine/effect/tests.rs` | +203 | -0 | +203 |
| `packages/toasty/src/engine/simplify/tests/expr_cast.rs` | +203 | -0 | +203 |
| `apps/labrinth/.sqlx/query-bb08891e6ad48863335244539a87a7f1235db5a21e02ef9f2e267c02cf3fe3a5.json` | +202 | -0 | +202 |
| `apps/labrinth/src/database/models/version_item.rs` | +201 | -212 | -11 |
| `apps/frontend/src/locales/fi-FI/index.json` | +201 | -90 | +111 |
| `apps/labrinth/.sqlx/query-a26673f34772ab181adda35117c7b68bd36d1267caa8a59facbafe8ed3760f84.json` | +200 | -0 | +200 |
| `apps/frontend/src/components/ui/moderation/shared-instance-inspector/files-panel.vue` | +199 | -0 | +199 |
| `apps/meta-generator/src/util/http.rs` | +199 | -0 | +199 |
| `packages/toasty/src/schema/via.rs` | +198 | -0 | +198 |
| `apps/labrinth/src/util/ratelimit.rs` | +197 | -68 | +129 |
| `packages/toasty/src/db.rs` | +197 | -0 | +197 |
| `apps/frontend/src/components/project-review/review-panel/popover.vue` | +196 | -0 | +196 |
| `apps/meta-generator/src/import/mojang/library/mod.rs` | +196 | -0 | +196 |
| `apps/frontend/src/components/project-review/shortcuts.ts` | +195 | -0 | +195 |
| `apps/meta-generator/src/import/forge.rs` | +195 | -0 | +195 |
| `apps/frontend/src/public/ads.txt` | +194 | -432 | -238 |
| `apps/frontend/src/locales/ms-MY/index.json` | +194 | -212 | -18 |
| `apps/frontend/src/components/project-review/tech-review/code-viewer/match-toolbar.vue` | +194 | -0 | +194 |
| `apps/frontend/src/providers/project-review/project.ts` | +194 | -0 | +194 |
| `apps/frontend/src/pages/admin/docs.vue` | +192 | -70 | +122 |
| `apps/frontend/src/components/project-review/project-info/edit/server-details.vue` | +192 | -0 | +192 |
| `apps/labrinth/src/routes/internal/analytics_event.rs` | +192 | -0 | +192 |
| `apps/frontend/src/components/ProjectStatusStats.vue` | +191 | -0 | +191 |
| `apps/labrinth/src/auth/validate.rs` | +190 | -114 | +76 |
| `apps/labrinth/.sqlx/query-99985f5d2dbb61dae4794b8546063661efa32b4bef83cff364940b2fcb5908ee.json` | +190 | -0 | +190 |
| `packages/moderation/src/utils.ts` | +189 | -230 | -41 |
| `apps/labrinth/src/database/models/project_disclosure_item.rs` | +188 | -0 | +188 |
| `apps/labrinth/src/models/v2/projects.rs` | +187 | -43 | +144 |
| `packages/toasty/tests/embedded_migrations.rs` | +187 | -0 | +187 |
| `packages/toasty/src/engine/simplify/expr_or.rs` | +186 | -0 | +186 |
| `apps/frontend/src/components/ui/moderation/settings/ModerationAppearanceThemes.vue` | +185 | -0 | +185 |
| `packages/toasty/src/engine/fold/tests/expr_match.rs` | +184 | -0 | +184 |
| `apps/labrinth/tests/loader_fields.rs` | +183 | -109 | +74 |
| `apps/labrinth/src/models/v3/disclosures.rs` | +183 | -0 | +183 |
| `apps/labrinth/src/validate/project/description.rs` | +183 | -0 | +183 |
| `packages/moderation/src/data/issues/description.ts` | +183 | -0 | +183 |
| `apps/frontend/src/composables/shared-instance-moderation.ts` | +182 | -0 | +182 |
| `packages/moderation/src/data/issues/tech-review.ts` | +182 | -0 | +182 |
| `apps/frontend/src/components/project-review/slicer/index.vue` | +179 | -0 | +179 |
| `apps/frontend/src/components/project-review/tech-review/archive-picker/item.vue` | +178 | -0 | +178 |
| `apps/frontend/src/components/project-review/versions/index.vue` | +178 | -0 | +178 |
| `packages/moderation/src/data/nags/links.ts` | +177 | -342 | -165 |
| `apps/frontend/src/pages/[type]/[project]/settings/versions.vue` | +177 | -193 | -16 |
| `apps/labrinth/src/validate/mod.rs` | +177 | -42 | +135 |
| `apps/labrinth/src/routes/v3/collections.rs` | +176 | -88 | +88 |
| `apps/frontend/src/composables/moderation.ts` | +176 | -19 | +157 |
| `apps/labrinth/src/models/v3/preferences.rs` | +176 | -0 | +176 |
| `apps/frontend/src/pages/report.vue` | +175 | -132 | +43 |
| `apps/frontend/src/components/project-review/link-info/providers/forges.ts` | +175 | -0 | +175 |
| `scripts/collect-changelog.ts` | +174 | -29 | +145 |
| `apps/frontend/src/components/project-review/layout/popout-window.ts` | +173 | -0 | +173 |
| `apps/labrinth/.sqlx/query-e5957ab23e9bc5e69bf2126bf498f3765abb9c4208cb3a27f23a3c27187a7bae.json` | +173 | -0 | +173 |
| `apps/frontend/src/components/project-review/project-wide-checks.vue` | +172 | -0 | +172 |
| `apps/frontend/src/components/ui/moderation/shared-instance-inspector/members-panel.vue` | +172 | -0 | +172 |
| `apps/frontend/src/components/ui/project-settings/disclosures/DisclosureToggleCard.vue` | +172 | -0 | +172 |
| `apps/labrinth/.sqlx/query-805ce02d79139b5c80a33321a690f37ed3d8104f239148e614eb5ebe66a37090.json` | +172 | -0 | +172 |
| `apps/labrinth/.sqlx/query-d3c3bb0d2fd0ec440fdce1357be5438b973e942accd11608280f4247e3252439.json` | +172 | -0 | +172 |
| `apps/frontend/src/components/project-review/tech-review/panel-divider.vue` | +170 | -0 | +170 |
| `apps/labrinth/.sqlx/query-cd998091abca3723b3c356ecff256c8f4e7e97b41de37fa6c205eee1e7d0092e.json` | +168 | -0 | +168 |
| `apps/frontend/src/providers/project-review/queue.ts` | +167 | -0 | +167 |
| `apps/meta-generator/src/store/s3.rs` | +166 | -0 | +166 |
| `packages/minecraft-meta-model/src/model/forgelike/name.rs` | +166 | -0 | +166 |
| `packages/toasty/src/schema/jiff.rs` | +165 | -0 | +165 |
| `apps/frontend/src/components/project-review/layout/drag-popout.ts` | +164 | -0 | +164 |
| `apps/frontend/src/components/project-review/layout/index.client.vue` | +164 | -0 | +164 |
| `apps/frontend/src/components/ui/moderation/ProjectC2paScanModal.vue` | +164 | -0 | +164 |
| `packages/toasty/src/engine/mir/guards.rs` | +164 | -0 | +164 |
| `apps/labrinth/src/routes/v3/oauth_clients.rs` | +163 | -90 | +73 |
| `apps/frontend/src/components/project-review/project-info/tag-labels.ts` | +163 | -0 | +163 |
| `apps/frontend/src/composables/creator-project-stats.ts` | +163 | -0 | +163 |
| `apps/frontend/src/public/inmobi.js` | +163 | -0 | +163 |
| `packages/toasty/src/lib.rs` | +163 | -0 | +163 |
| `standards/frontend/MODALS.md` | +162 | -147 | +15 |
| `apps/frontend/src/pages/app.vue` | +161 | -166 | -5 |
| `apps/meta-generator/src/import/neoforge.rs` | +161 | -0 | +161 |
| `packages/toasty/src/schema/relation_one.rs` | +161 | -0 | +161 |
| `apps/frontend/src/components/ui/auth/SignUp.vue` | +160 | -133 | +27 |
| `apps/frontend/src/components/project-review/layout/tab-selection.ts` | +160 | -0 | +160 |
| `apps/frontend/src/composables/launcher-auth.ts` | +160 | -0 | +160 |
| `apps/labrinth/src/routes/internal/moderation/user_restrictions.rs` | +160 | -0 | +160 |
| `packages/toasty/src/schema/model.rs` | +160 | -0 | +160 |
| `packages/toasty/src/db/connect.rs` | +159 | -0 | +159 |
| `apps/frontend/src/pages/[type]/[project]/settings/server.vue` | +158 | -77 | +81 |
| `apps/labrinth/src/queue/delphi_scan.rs` | +158 | -0 | +158 |
| `apps/frontend/src/pages/admin/shared-instances/[user].vue` | +157 | -0 | +157 |
| `packages/toasty/tests/relation_load.rs` | +157 | -0 | +157 |
| `apps/labrinth/src/models/exp/minecraft.rs` | +156 | -5 | +151 |
| `apps/labrinth/src/validate/project/tags.rs` | +156 | -0 | +156 |
| `apps/frontend/src/components/project-review/slicer/bridge.js` | +155 | -0 | +155 |
| `apps/frontend/src/pages/admin/servers/locks.vue` | +155 | -0 | +155 |
| `packages/moderation/src/locales/sr-CS/index.json` | +154 | -89 | +65 |
| `apps/frontend/src/components/project-review/link-info/tooltip.vue` | +154 | -0 | +154 |
| `apps/frontend/src/composables/project-nag-validation.ts` | +154 | -0 | +154 |
| `packages/serde-binhum/README.md` | +154 | -0 | +154 |
| `apps/frontend/src/components/ui/moderation/project-flag/ace-rhai.ts` | +153 | -0 | +153 |
| `apps/frontend/src/pages/[type]/[project]/settings/disclosures.vue` | +153 | -0 | +153 |
| `apps/meta-generator/src/import/extract/quilt.rs` | +153 | -0 | +153 |
| `packages/toasty/src/engine/mir/operation.rs` | +153 | -0 | +153 |
| `apps/frontend/src/locales/sr-CS/index.json` | +152 | -137 | +15 |
| `packages/moderation/src/data/nags/index.ts` | +152 | -5 | +147 |
| `packages/toasty/src/engine/fold/tests/expr_let.rs` | +152 | -0 | +152 |
| `apps/labrinth/src/routes/internal/admin/user_lock.rs` | +151 | -0 | +151 |
| `packages/toasty/src/engine/plan/execution.rs` | +151 | -0 | +151 |
| `apps/labrinth/src/routes/internal/attribution.rs` | +149 | -136 | +13 |
| `apps/frontend/src/components/project-review/message-thread/index.vue` | +149 | -0 | +149 |
| `packages/toasty/src/engine/normalize/variant_guards.rs` | +149 | -0 | +149 |
| `apps/labrinth/.sqlx/query-0fe6c80b9d078cf9457ba72716c793f4eeb9fedaa2cfd6ac7bdd99f10b14c511.json` | +148 | -0 | +148 |
| `apps/frontend/src/pages/discover/[type]/index.vue` | +147 | -47 | +100 |
| `apps/labrinth/.sqlx/query-042291ae24040d907adfca767efc74e4422645060687135cdc46aadecfbb23d0.json` | +147 | -21 | +126 |
| `apps/labrinth/.sqlx/query-372c03a6daf0045f615faa9a6205558cd0ea1d9dba5948e8fa2496ed99de8fea.json` | +147 | -21 | +126 |
| `apps/labrinth/.sqlx/query-4a0e5c7ebd4565b95fb99983484cec76952f1505a75eb1a006b3ad9b8aa91a51.json` | +147 | -21 | +126 |
| `apps/labrinth/.sqlx/query-4ed57832b7c02e1f4c683e256455c76e645cde49f95b0e5bfecd3d3d2330ed5c.json` | +147 | -21 | +126 |
| `apps/labrinth/.sqlx/query-64233913683d187ee6c449eb106bd1a27929e05b497aaea93e9e8f318770c64c.json` | +147 | -21 | +126 |
| `apps/labrinth/.sqlx/query-70236e8be98967070160f703ed0242239eb5a4c6bef3748dac57fa339260c9c1.json` | +147 | -21 | +126 |
| `apps/labrinth/.sqlx/query-91866517bf34fb8bf31a7a49832b18fca60c293ad349eaec07b573d22a28301c.json` | +147 | -21 | +126 |
| `apps/labrinth/.sqlx/query-caf16ed13389398c1ee3456c0e2534310be545293b2693f1c747425295b367a8.json` | +147 | -21 | +126 |
| `apps/labrinth/.sqlx/query-f0618e69765ba605b1db7f25a233cbf6f13bddc80a9719cbd401395db718b2f2.json` | +147 | -21 | +126 |
| `packages/toasty/src/schema/register.rs` | +147 | -0 | +147 |
| `apps/frontend/src/components/project-review/tech-review/trace-list/trace-item.vue` | +146 | -0 | +146 |
| `apps/frontend/src/components/project-review/versions/modpack-tools.vue` | +146 | -0 | +146 |
| `apps/labrinth/src/models/minecraft.rs` | +146 | -0 | +146 |
| `apps/frontend/src/components/ValidationMessage.vue` | +145 | -0 | +145 |
| `apps/labrinth/src/routes/internal/moderation/project_flag/schema_example.rs` | +145 | -0 | +145 |
| `.github/workflows/labrinth-build.yml` | +144 | -0 | +144 |
| `packages/toasty/README.md` | +144 | -0 | +144 |
| `apps/frontend/src/components/project-review/tech-review/code-viewer/source-matches.ts` | +142 | -0 | +142 |
| `apps/labrinth/src/validate/project/summary.rs` | +142 | -0 | +142 |
| `apps/labrinth/.sqlx/query-0cf618abf01774d1af5c9a7f23fe515f204468685333be953b746da8620af127.json` | +141 | -0 | +141 |
| `apps/frontend/src/locales/da-DK/index.json` | +140 | -152 | -12 |
| `apps/labrinth/.sqlx/query-beac242c6a4f0f8502dcba5078d7aff5475e1b6e8f1cc63c8ea08c602efe0f12.json` | +140 | -0 | +140 |
| `apps/labrinth/src/database/models/loader_item.rs` | +140 | -0 | +140 |
| `packages/toasty/src/engine/mir/store.rs` | +140 | -0 | +140 |
| `apps/frontend/src/components/ui/project-settings/disclosures/AiDisclosureCard.vue` | +139 | -0 | +139 |
| `packages/toasty/src/stmt/page.rs` | +139 | -0 | +139 |
| `apps/frontend/src/components/project-review/issue-list/issue-picker.vue` | +138 | -0 | +138 |
| `apps/frontend/src/components/project-review/layout/tabs/tabs.vue` | +136 | -0 | +136 |
| `apps/labrinth/.sqlx/query-a11edc6b4f33ca20fa8d03d6a104d290979589d5404e10b0f0fa4c6a60c4fba5.json` | +136 | -0 | +136 |
| `apps/labrinth/.sqlx/query-b377db61ca0dc8dde1eb4e55aa0ed932e80ff2262fa1eb5fdd1511aae3774808.json` | +136 | -0 | +136 |
| `apps/meta-generator/src/export/mojang.rs` | +136 | -0 | +136 |
| `packages/minecraft-meta-manifest/src/util/sha1.rs` | +136 | -0 | +136 |
| `packages/minecraft-meta-manifest/src/util/sha256.rs` | +136 | -0 | +136 |
| `packages/toasty/src/stmt/create_many.rs` | +136 | -0 | +136 |
| `apps/labrinth/src/routes/v3/tags.rs` | +135 | -117 | +18 |
| `packages/toasty/src/engine/plan/statement/tests.rs` | +135 | -0 | +135 |
| `packages/toasty/src/engine/select_item.rs` | +135 | -0 | +135 |
| `apps/frontend/src/pages/admin/analytics/events.vue` | +134 | -132 | +2 |
| `apps/labrinth/src/routes/v2/project_creation.rs` | +134 | -99 | +35 |
| `apps/frontend/src/components/ui/moderation/SharedInstanceQuarantineModal.vue` | +134 | -0 | +134 |
| `apps/frontend/src/components/ui/project-settings/disclosures/TelemetryDisclosureCard.vue` | +134 | -0 | +134 |
| `apps/frontend/src/composables/auth-modal.ts` | +134 | -0 | +134 |
| `apps/frontend/src/pages/admin/user_lookup.vue` | +134 | -0 | +134 |
| `apps/frontend/src/providers/project-review/content.ts` | +134 | -0 | +134 |
| `apps/frontend/src/components/ui/moderation/settings/ModerationKeybind.vue` | +133 | -85 | +48 |
| `apps/labrinth/src/routes/v3/project_creation/new.rs` | +133 | -59 | +74 |
| `apps/frontend/src/components/project-review/tech-review/trace-list/trace-data.vue` | +133 | -0 | +133 |
| `apps/frontend/src/providers/project-review/review-session.ts` | +133 | -0 | +133 |
| `packages/toasty/src/engine.rs` | +133 | -0 | +133 |
| `packages/moderation/src/data/nags/description.ts` | +132 | -388 | -256 |
| `packages/moderation/src/locales/id-ID/index.json` | +132 | -84 | +48 |
| `AGENTS.md` | +132 | -1 | +131 |
| `.github/scripts/notify-app-build.mjs` | +132 | -0 | +132 |
| `apps/frontend/src/components/project-review/gallery/index.vue` | +132 | -0 | +132 |
| `apps/frontend/src/components/project-review/link-info/providers/discord.ts` | +132 | -0 | +132 |
| `apps/meta-generator/src/import/extract/fabric.rs` | +132 | -0 | +132 |
| `packages/toasty/src/stmt/delete.rs` | +132 | -0 | +132 |
| `packages/toasty/tests/migration_generate.rs` | +132 | -0 | +132 |
| `apps/frontend/src/components/project-review/queue-project-list.vue` | +131 | -0 | +131 |
| `apps/frontend/src/components/ui/moderation/project-flag/ProjectFlagRuleTester.vue` | +131 | -0 | +131 |
| `packages/toasty/src/engine/fold/tests/expr_cast.rs` | +131 | -0 | +131 |
| `packages/toasty/src/engine/lower/tests/relation_expr.rs` | +131 | -0 | +131 |
| `.github/workflows/frontend-docker.yml` | +130 | -0 | +130 |
| `apps/frontend/src/components/copyright-archives/validation.ts` | +130 | -0 | +130 |
| `apps/frontend/src/components/project-review/review-panel/controls/slug-input.vue` | +130 | -0 | +130 |
| `packages/toasty/src/engine/mir/logical_plan.rs` | +130 | -0 | +130 |
| `apps/frontend/src/composables/auth.ts` | +129 | -120 | +9 |
| `apps/frontend/src/components/project-review/link-info/providers/github.ts` | +129 | -0 | +129 |
| `packages/moderation/src/data/issues/server.ts` | +129 | -0 | +129 |
| `apps/labrinth/src/routes/internal/session.rs` | +128 | -41 | +87 |
| `apps/frontend/Dockerfile` | +128 | -0 | +128 |
| `apps/frontend/src/components/project-review/layout/panel.vue` | +128 | -0 | +128 |
| `apps/frontend/src/helpers/download-files.ts` | +128 | -0 | +128 |
| `apps/frontend/src/pages/[type]/[project]/settings/members.vue` | +126 | -108 | +18 |
| `apps/frontend/src/components/ui/project-settings/disclosures/DisclosureLockControls.vue` | +126 | -0 | +126 |
| `packages/toasty/src/engine/bind.rs` | +126 | -0 | +126 |
| `packages/toasty/src/engine/lower/paginate.rs` | +126 | -0 | +126 |
| `apps/frontend/src/components/project-review/tech-review/file-tree/folder-menu.vue` | +125 | -0 | +125 |
| `apps/labrinth/.sqlx/query-48ec43b768e372807e3873bdc0d2466a348cbed0cfc2447524c04e0f64f06029.json` | +125 | -0 | +125 |
| `apps/labrinth/src/file_hosting/kafka_host.rs` | +125 | -0 | +125 |
| `packages/moderation/src/data/issues/index.ts` | +125 | -0 | +125 |
| `packages/toasty/src/migration/snapshot.rs` | +125 | -0 | +125 |
| `apps/frontend/src/composables/project-slug-suggestions.ts` | +124 | -0 | +124 |
| `apps/frontend/src/utils/favicon.ts` | +124 | -0 | +124 |
| `packages/moderation/src/data/nags/summary.ts` | +124 | -0 | +124 |
| `apps/labrinth/src/util/refreshed_data.rs` | +123 | -0 | +123 |
| `apps/labrinth/src/validate/project/server_settings.rs` | +123 | -0 | +123 |
| `scripts/migrate-changelog-stack-notes.ts` | +123 | -0 | +123 |
| `packages/toasty/src/stmt/upsert.rs` | +122 | -0 | +122 |
| `apps/frontend/src/components/project-review/project-info/edit/details.vue` | +120 | -0 | +120 |
| `packages/moderation/src/data/issues/title.ts` | +120 | -0 | +120 |
| `apps/labrinth/src/routes/internal/pats.rs` | +119 | -55 | +64 |
| `packages/xredis/src/lib.rs` | +119 | -51 | +68 |
| `apps/frontend/src/components/project-review/issue-list/index.vue` | +119 | -0 | +119 |
| `apps/frontend/src/components/project-review/link-info/providers/content.ts` | +119 | -0 | +119 |
| `apps/labrinth/migrations/20261013133422_prepare_loader_fields.sql` | +119 | -0 | +119 |
| `apps/labrinth/src/validate/project/gallery.rs` | +119 | -0 | +119 |
| `packages/moderation/src/data/issues/post-approval.ts` | +119 | -0 | +119 |
| `apps/frontend/src/components/ui/moderation/QueueSummaryModal.vue` | +118 | -0 | +118 |
| `patches/@vue-email__markdown@0.0.7.patch` | +118 | -0 | +118 |
| `turbo.jsonc` | +117 | -24 | +93 |
| `apps/frontend/src/components/ui/servers/ServerSharingUpdate.vue` | +117 | -0 | +117 |
| `packages/moderation/src/data/issues/categories.ts` | +117 | -0 | +117 |
| `packages/toasty/src/engine/exec/kv.rs` | +117 | -0 | +117 |
| `packages/toasty/src/stmt/into_statement.rs` | +117 | -0 | +117 |
| `apps/labrinth/src/search/incremental/consume.rs` | +116 | -24 | +92 |
| `apps/frontend/src/app.vue` | +116 | -3 | +113 |
| `apps/frontend/src/components/project-review/project-info/project/title.vue` | +116 | -0 | +116 |
| `apps/labrinth/src/util/minecraft_meta.rs` | +116 | -0 | +116 |
| `apps/frontend/src/providers/project-review/context.ts` | +115 | -0 | +115 |
| `apps/frontend/src/pages/[type]/[project]/settings/general.vue` | +114 | -15 | +99 |
| `standards/frontend/app-frontend/APP_FRONTEND_STRUCTURE.md` | +114 | -0 | +114 |
| `apps/labrinth/src/database/models/product_item.rs` | +113 | -75 | +38 |
| `.github/workflows/minecraft-meta-build.yml` | +113 | -0 | +113 |
| `apps/frontend/src/components/project-review/link-info/index.vue` | +113 | -0 | +113 |
| `apps/frontend/src/components/ui/project-issue-card/message-blocks.ts` | +113 | -0 | +113 |
| `apps/labrinth/.sqlx/query-4b5ae530df1467e490fb7c2c02ef35f18d45db9476dcdeeeb6ffef851f30a582.json` | +113 | -0 | +113 |
| `apps/meta-generator/toasty/migrations/20261014_180018_initial.sql` | +113 | -0 | +113 |
| `apps/labrinth/src/auth/checks.rs` | +112 | -61 | +51 |
| `apps/labrinth/src/routes/v3/images.rs` | +112 | -61 | +51 |
| `apps/frontend/src/components/project-review/tech-review/helpers.ts` | +112 | -0 | +112 |
| `apps/frontend/src/providers/project-review/prefetch.ts` | +112 | -0 | +112 |
| `packages/toasty/src/engine/simplify/tests/prop_const.rs` | +112 | -0 | +112 |
| `apps/frontend/src/components/ui/thread/ThreadView.vue` | +111 | -48 | +63 |
| `apps/frontend/src/components/ui/project-settings/disclosures/ProjectReviewDisclosureCard.vue` | +111 | -0 | +111 |
| `apps/frontend/src/pages/admin/servers/lookup.vue` | +111 | -0 | +111 |
| `packages/toasty/src/engine/exec/eval.rs` | +111 | -0 | +111 |
| `.github/workflows/turbo-ci.yml` | +110 | -71 | +39 |
| `apps/frontend/src/pages/[type]/[project]/settings/description.vue` | +110 | -32 | +78 |
| `apps/labrinth/.sqlx/{query-055f71ec6d193c5f5259cafc989a04f3f791205e6c2df15c5bf9d5afcf71a76a.json => query-36ffcc9010d1f70deba53483cc2bcbc274f4b55db499bf83b990634b9a805575.json}` | +110 | -17 | +93 |
| `packages/moderation/src/handles/keybinds.ts` | +110 | -14 | +96 |
| `apps/frontend/src/components/project-review/project-info/project/icon.vue` | +110 | -0 | +110 |
| `apps/frontend/src/components/project-review/review-panel/anchor.vue` | +110 | -0 | +110 |
| `apps/labrinth/src/routes/v3/notifications.rs` | +109 | -60 | +49 |
| `apps/frontend/src/components/project-review/tech-review/menus.ts` | +109 | -0 | +109 |
| `packages/moderation/src/data/issues/gallery.ts` | +109 | -0 | +109 |
| `packages/moderation/src/data/nags/destinations.ts` | +109 | -0 | +109 |
| `packages/toasty/src/codegen_support/index.rs` | +109 | -0 | +109 |
| `packages/toasty/src/engine/normalize/paginate.rs` | +109 | -0 | +109 |
| `apps/labrinth/src/queue/email/templates.rs` | +108 | -45 | +63 |
| `apps/labrinth/src/routes/v2/version_creation.rs` | +107 | -101 | +6 |
| `apps/labrinth/src/database/models/pat_item.rs` | +107 | -25 | +82 |
| `apps/frontend/src/components/project-review/review-panel/controls/message-preview.vue` | +107 | -0 | +107 |
| `apps/frontend/src/components/ui/auth/AuthModal.vue` | +107 | -0 | +107 |
| `packages/moderation/src/data/issues/summary.ts` | +107 | -0 | +107 |
| `apps/labrinth/src/database/models/thread_item.rs` | +106 | -31 | +75 |
| `apps/frontend/src/pages/admin.vue` | +106 | -3 | +103 |
| `apps/labrinth/src/routes/internal/moderation/external_license.rs` | +105 | -55 | +50 |
| `apps/frontend/src/components/project-review/tech-review/menu-controller.ts` | +105 | -0 | +105 |
| `apps/meta-generator/src/export/mod.rs` | +105 | -0 | +105 |
| `apps/labrinth/src/models/v3/user_limits.rs` | +104 | -13 | +91 |
| `apps/frontend/src/components/project-review/review-panel/controls/action-button.vue` | +104 | -0 | +104 |
| `apps/labrinth/.sqlx/query-052ac329820a9e2fa9951f4b39a10dee885caa54ae8082b6cf9417ce8dd17597.json` | +104 | -0 | +104 |
| `apps/labrinth/.sqlx/query-3ea3b382fd37491079984f165801d969860f2758c6ef2354997d8451abdc4468.json` | +104 | -0 | +104 |
| `packages/toasty/src/engine/fold.rs` | +104 | -0 | +104 |
| `apps/labrinth/src/queue/file_scan.rs` | +103 | -77 | +26 |
| `packages/xredis/src/cache.rs` | +103 | -65 | +38 |
| `apps/frontend/src/helpers/infer/loader-parsers.ts` | +103 | -34 | +69 |
| `apps/frontend/src/components/project-review/tech-review/height-divider.vue` | +103 | -0 | +103 |
| `apps/labrinth/migrations/20260720105358_delphi_trace_rules.sql` | +103 | -0 | +103 |
| `packages/moderation/src/data/issues/metadata.ts` | +103 | -0 | +103 |
| `packages/toasty/src/migration/embed.rs` | +103 | -0 | +103 |
| `apps/labrinth/src/database/models/session_item.rs` | +102 | -30 | +72 |
| `apps/labrinth/tests/user.rs` | +102 | -2 | +100 |
| `apps/labrinth/src/validate/fabric.rs` | +102 | -1 | +101 |
| `apps/frontend/src/components/ui/project-settings/disclosures/PaidFeaturesDisclosureCard.vue` | +102 | -0 | +102 |
| `apps/labrinth/.sqlx/query-b69bb764f5b415b75e830fb11d272c89491848279a33298d20218cfeea9dc2b4.json` | +102 | -0 | +102 |
| `packages/toasty/src/engine/mir.rs` | +102 | -0 | +102 |
| `apps/frontend/src/components/ui/moderation/ModerationItemHeader.vue` | +101 | -0 | +101 |
| `apps/labrinth/.sqlx/query-13d3731070096afa00698998459ea32ead13b547476e3900ee767d4fedd3cb68.json` | +101 | -0 | +101 |
| `packages/toasty/src/engine/eval.rs` | +101 | -0 | +101 |
| `packages/toasty/src/engine/plan.rs` | +101 | -0 | +101 |
| `apps/frontend/src/locales/th-TH/index.json` | +100 | -40 | +60 |
| `apps/labrinth/src/test/dummy_data.rs` | +100 | -8 | +92 |
| `apps/frontend/src/components/project-review/project-info/edit/icon.vue` | +100 | -0 | +100 |
| `apps/labrinth/.sqlx/query-15ca266ff7c1f2f7f6dfe10defafacb4b5b6b6eeb3519ac614e2aea07dad5dfb.json` | +100 | -0 | +100 |
| `packages/moderation/src/data/message-library.ts` | +100 | -0 | +100 |
| `apps/labrinth/src/database/models/notification_item.rs` | +99 | -133 | -34 |
| `apps/labrinth/src/search/filter/parse.rs` | +99 | -44 | +55 |
| `apps/frontend/src/components/project-review/project-info/members/index.vue` | +99 | -0 | +99 |
| `apps/frontend/src/composables/reauth.ts` | +99 | -0 | +99 |
| `packages/minecraft-meta-model/src/model/forgelike/mod.rs` | +99 | -0 | +99 |
| `packages/toasty/src/engine/simplify/expr_list.rs` | +99 | -0 | +99 |
| `apps/labrinth/src/routes/v3/analytics_get/mod.rs` | +98 | -209 | -111 |
| `apps/frontend/src/components/ui/NotificationItem.vue` | +98 | -87 | +11 |
| `apps/labrinth/.sqlx/query-760df5118dcd1f9d28db991caabb3c1ce6fb8ac08829345445b027e5a46c4860.json` | +98 | -14 | +84 |
| `apps/labrinth/.sqlx/query-059765ac84ce39c47f99bcf415bd307f5bf46989fdbae4d0829141301f61b36d.json` | +98 | -0 | +98 |
| `packages/toasty/src/engine/mir/eval.rs` | +98 | -0 | +98 |
| `packages/toasty/src/engine/normalize.rs` | +98 | -0 | +98 |
| `packages/toasty/src/engine/simplify/tests/expr_any.rs` | +98 | -0 | +98 |
| `packages/toasty/src/engine/simplify/tests/stmt_query.rs` | +98 | -0 | +98 |
| `apps/frontend/src/components/project-review/description/index.vue` | +97 | -0 | +97 |
| `apps/frontend/src/components/ui/thread/ThreadIssueHistory.vue` | +97 | -0 | +97 |
| `apps/frontend/src/composables/link-network-validation/github.ts` | +96 | -0 | +96 |
| `apps/labrinth/src/validate/project/license.rs` | +95 | -0 | +95 |
| `packages/minecraft-meta-model/src/upstream/quilt.rs` | +95 | -0 | +95 |
| `packages/toasty/src/engine/fold/tests/prop_idempotence.rs` | +95 | -0 | +95 |
| `.github/workflows/theseus-build.yml` | +94 | -34 | +60 |
| `apps/frontend/src/pages/legal/rules.vue` | +94 | -7 | +87 |
| `standards/maintaining/CHANGELOG.md` | +93 | -68 | +25 |
| `packages/xredis/src/connection.rs` | +93 | -47 | +46 |
| `apps/labrinth/tests/pats.rs` | +93 | -5 | +88 |
| `apps/frontend/src/components/project-review/project-info/members/member-controls.vue` | +93 | -0 | +93 |
| `packages/moderation/src/data/nags/server-settings.ts` | +93 | -0 | +93 |
| `apps/frontend/src/pages/organization/[organization]/settings/projects.vue` | +92 | -101 | -9 |
| `apps/frontend/src/components/ui/auth/PasskeySettings.vue` | +92 | -84 | +8 |
| `apps/frontend/src/components/project-review/link-info/providers/classification.ts` | +92 | -0 | +92 |
| `apps/frontend/src/components/project-review/tech-review/use-fast-scroll.ts` | +92 | -0 | +92 |
| `apps/frontend/src/components/ui/project-issue-card/facet-label.vue` | +92 | -0 | +92 |
| `apps/frontend/src/composables/project-save-validation.ts` | +92 | -0 | +92 |
| `packages/toasty/src/db/executor.rs` | +92 | -0 | +92 |
| `standards/frontend/DEPENDENCY_INJECTION.md` | +91 | -90 | +1 |
| `packages/moderation/src/locales/he-IL/index.json` | +91 | -70 | +21 |
| `apps/labrinth/src/routes/v3/friends.rs` | +91 | -48 | +43 |
| `apps/labrinth/.sqlx/query-74854bb35744be413458d0609d6511aa4c9802b5fc4ac73abb520cf2577e1d84.json` | +91 | -13 | +78 |
| `apps/frontend/src/components/project-review/project-info/project/slug.vue` | +91 | -0 | +91 |
| `apps/frontend/src/components/project-review/tech-review/trace-list/index.vue` | +91 | -0 | +91 |
| `apps/frontend/src/components/ui/auth/LauncherOpening.vue` | +91 | -0 | +91 |
| `apps/frontend/src/providers/project-review/review-messages.ts` | +91 | -0 | +91 |
| `packages/toasty/src/engine/simplify/stmt_query.rs` | +91 | -0 | +91 |
| `apps/frontend/src/pages/dashboard/projects.vue` | +90 | -103 | -13 |
| `apps/labrinth/tests/v2/version.rs` | +90 | -2 | +88 |
| `apps/frontend/src/providers/project-review/review-decision.ts` | +90 | -0 | +90 |
| `packages/minecraft-meta-manifest/src/fabriclike.rs` | +90 | -0 | +90 |
| `packages/toasty/src/engine/mir/input.rs` | +90 | -0 | +90 |
| `apps/frontend/src/composables/generated.ts` | +89 | -35 | +54 |
| `apps/labrinth/src/main.rs` | +89 | -22 | +67 |
| `apps/labrinth/src/routes/internal/privacy.rs` | +89 | -0 | +89 |
| `standards/frontend/CROSS_PLATFORM_PAGES.md` | +88 | -55 | +33 |
| `apps/frontend/src/pages/auth/create/oauth.vue` | +88 | -46 | +42 |
| `apps/frontend/src/composables/oauth-pkce.ts` | +88 | -0 | +88 |
| `apps/labrinth/.sqlx/query-5cedfe2fc7d10c4ca4a52217a55eabf299d678ce7c49faff116db17455c130af.json` | +88 | -0 | +88 |
| `apps/labrinth/.sqlx/query-63c0675524e625a090cfb56b1cb8d561f635ffcc0891f4c2e8dbfadedc8fe651.json` | +88 | -0 | +88 |
| `apps/labrinth/.sqlx/query-a5be998d152ad5ca04e3873571cc07f304b456751cf69f97321ab273c8763add.json` | +88 | -0 | +88 |
| `apps/labrinth/.sqlx/query-b29282c47f6768fdb629d1add77bac85b1c4cec7216aa11ded2032c5a80b889e.json` | +88 | -0 | +88 |
| `apps/meta-generator/src/export/maven.rs` | +88 | -0 | +88 |
| `packages/moderation/src/data/issues/permissions.ts` | +88 | -0 | +88 |
| `apps/frontend/src/services/moderation/queue-eligibility.ts` | +87 | -0 | +87 |
| `apps/meta-generator/src/import/mojang/mod.rs` | +87 | -0 | +87 |
| `apps/frontend/src/components/project-review/project-info/server-labels.ts` | +86 | -0 | +86 |
| `apps/labrinth/.sqlx/query-586cafb513106c720c32a5463101ba03b96132372e2303d994810a488300f052.json` | +86 | -0 | +86 |
| `packages/toasty/src/engine/simplify/tests/expr_project.rs` | +86 | -0 | +86 |
| `packages/moderation/src/locales/ar-SA/index.json` | +85 | -91 | -6 |
| `apps/labrinth/src/util/non_empty_vec.rs` | +85 | -0 | +85 |
| `packages/toasty/src/instrument.rs` | +85 | -0 | +85 |
| `apps/labrinth/.sqlx/query-25d6977fa2db63f979fbe391f3475445fa92c9bbb5b034531f5e033a18c2a6a3.json` | +84 | -12 | +72 |
| `apps/frontend/src/components/copyright-archives/components/BulkImportModal.vue` | +84 | -0 | +84 |
| `packages/moderation/src/data/issues/license.ts` | +84 | -0 | +84 |
| `apps/frontend/src/components/ui/project-settings/disclosures/types.ts` | +83 | -0 | +83 |
| `apps/frontend/src/components/ui/thread/timeline.ts` | +83 | -0 | +83 |
| `apps/labrinth/.sqlx/query-2026e6f5ceac9e6591acf88fc741a24d798a699f43f9c2bef8198244efc57038.json` | +83 | -0 | +83 |
| `packages/toasty/src/engine/exec/update_by_key.rs` | +83 | -0 | +83 |
| `apps/labrinth/src/queue/payouts/mod.rs` | +82 | -970 | -888 |
| `apps/frontend/wrangler.jsonc` | +82 | -12 | +70 |
| `apps/frontend/src/components/project-review/link-info/validation.ts` | +82 | -0 | +82 |
| `apps/frontend/src/components/ui/project-settings/disclosures/ArchivedDisclosureCard.vue` | +82 | -0 | +82 |
| `apps/frontend/src/composables/use-discover-project-type-links.ts` | +82 | -0 | +82 |
| `apps/labrinth/src/routes/internal/admin/user_sessions.rs` | +82 | -0 | +82 |
| `apps/frontend/src/pages/organization/[organization]/settings/members.vue` | +81 | -78 | +3 |
| `apps/frontend/src/error.vue` | +81 | -47 | +34 |
| `apps/frontend/src/components/ui/create/ProjectCreateModal.vue` | +81 | -37 | +44 |
| `apps/frontend/src/composables/queries/project.ts` | +81 | -2 | +79 |
| `apps/frontend/src/components/ui/project-settings/disclosures/AdvertisingDisclosureCard.vue` | +81 | -0 | +81 |
| `apps/frontend/src/composables/link-network-validation/index.ts` | +81 | -0 | +81 |
| `packages/toasty/src/engine/fold/tests/expr_list.rs` | +81 | -0 | +81 |
| `docker-compose.yml` | +80 | -114 | -34 |
| `apps/labrinth/src/database/models/team_item.rs` | +80 | -49 | +31 |
| `apps/labrinth/.sqlx/query-ebb2f650d476af928d57d4c3f2601c0295aca54829d28c223895a063e1672770.json` | +80 | -18 | +62 |
| `apps/labrinth/src/models/exp/version.rs` | +80 | -3 | +77 |
| `apps/frontend/src/components/project-review/project-info/project/compatibility.vue` | +80 | -0 | +80 |
| `apps/frontend/src/components/project-review/project-info/members/member-item.vue` | +79 | -0 | +79 |
| `packages/minecraft-meta-model/src/model/fabriclike.rs` | +79 | -0 | +79 |
| `packages/minecraft-meta-model/src/model/profile.rs` | +79 | -0 | +79 |
| `standards/frontend/INTERNATIONALIZATION.md` | +78 | -51 | +27 |
| `apps/frontend/src/components/project-review/project-info/edit/use-project-edit.ts` | +78 | -0 | +78 |
| `apps/frontend/src/components/ui/moderation/project-flag/FileScanPatternsEditor.vue` | +78 | -0 | +78 |
| `apps/frontend/src/public/dev-favicons/favicon-local-light-settings.svg` | +78 | -0 | +78 |
| `apps/frontend/src/public/dev-favicons/favicon-local-settings.svg` | +78 | -0 | +78 |
| `apps/labrinth/.sqlx/query-add8b9dee6dcfbe08ee016271176deefdcb436d56c8db90a51039ce43cbaac86.json` | +78 | -0 | +78 |
| `packages/moderation/src/locales/ja-JP/index.json` | +77 | -89 | -12 |
| `apps/frontend/src/pages/[type]/[project]/moderation.vue` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-03d85f360d4c603688d0662d24caee7b59985adba006fb531beb09f195582277.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-0e9e528a008a9dd24acfabbffcfe8ee4fd48fbae7c6197bfbbf1923e6256658b.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-0fcbb92442bdab97fd1b44a0eecb28c05a4c6d482b3fa7874902ee8e846d20b0.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-23fed658506cab399009f2e9ff8d092020ac9a06582a2c183c1b430b5919c6ce.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-2d2cb03a63c4692080dd58f88f34ac63b20f89c9e7d6f520865133de60b9e911.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-5f847946ce63d3773b9a5822971ee7acaafeed018ce0540b2826bd878f213b87.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-6cc4e708db6ba1fa1fffdc5e0e40a11b5c512c25b113df984ab2a9557c5f5232.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-74b354b3b79eba18040f8dcf401dd872a08f497d6628147a81b3e015e3a35ad8.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-944286604bdef4ee40f79af358d1b68cc93bfd2067619d9cc1d03013f73e5424.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-b539eccb9fbb13270748f5c102dc0eb3325a39daa45f8964704713fb704a3e26.json` | +77 | -11 | +66 |
| `apps/labrinth/.sqlx/query-ec8f310133cef187e8a6d101105210d6fcc194f67f671a8c4021ac23e0fb5dfc.json` | +77 | -11 | +66 |
| `apps/labrinth/src/database/models/user_limits.rs` | +77 | -6 | +71 |
| `apps/frontend/src/components/project-review/layout/wrapped-tabs.ts` | +77 | -0 | +77 |
| `apps/frontend/src/components/project-review/project-info/members/organization-item.vue` | +77 | -0 | +77 |
| `apps/frontend/src/components/ui/AiImageWarningModal.vue` | +77 | -0 | +77 |
| `apps/meta-generator/src/import/extract/mod.rs` | +77 | -0 | +77 |
| `apps/meta-generator/src/import/fabric.rs` | +77 | -0 | +77 |
| `packages/toasty/src/engine/lower/tests/constantize.rs` | +77 | -0 | +77 |
| `packages/toasty/src/stmt/relation_remove.rs` | +77 | -0 | +77 |
| `apps/frontend/src/components/project-review/image-viewer-actions.vue` | +76 | -0 | +76 |
| `apps/frontend/src/components/project-review/project-info/project/license.vue` | +76 | -0 | +76 |
| `apps/frontend/src/components/stories/ProjectStatusStats.stories.ts` | +76 | -0 | +76 |
| `apps/frontend/src/composables/link-network-validation/network.ts` | +76 | -0 | +76 |
| `apps/frontend/src/public/dev-favicons/favicon-preview-light-settings.svg` | +76 | -0 | +76 |
| `apps/frontend/src/public/dev-favicons/favicon-preview-settings.svg` | +76 | -0 | +76 |
| `apps/frontend/src/public/dev-favicons/favicon-staging-light-settings.svg` | +76 | -0 | +76 |
| `apps/frontend/src/public/dev-favicons/favicon-staging-settings.svg` | +76 | -0 | +76 |
| `apps/labrinth/.sqlx/query-bd136bb9dd2a23ca73f61e90b77c21c5637665e9ef49e2a0239656ae3c59c2a5.json` | +76 | -0 | +76 |
| `apps/labrinth/.sqlx/query-f07c8b1dc869c8c7836d769efe2c03a7444a882da3364be924c2c220e8402b8f.json` | +76 | -0 | +76 |
| `apps/meta-generator/src/util/task.rs` | +76 | -0 | +76 |
| `packages/moderation/src/data/issues/component-builders/locations.ts` | +76 | -0 | +76 |
| `packages/toasty/src/engine/simplify/tests/expr_exists.rs` | +76 | -0 | +76 |
| `packages/toasty/src/schema/num.rs` | +76 | -0 | +76 |
| `apps/labrinth/src/database/models/flow_item.rs` | +75 | -27 | +48 |
| `apps/frontend/src/providers/manage-server-compatibility-modal.ts` | +75 | -5 | +70 |
| `apps/frontend/src/components/project-review/tech-review/file-actions.vue` | +75 | -0 | +75 |
| `apps/frontend/src/components/ui/moderation/project-flag/RhaiExpressionEditor.vue` | +75 | -0 | +75 |
| `apps/labrinth/src/database/models/user_lock_item.rs` | +75 | -0 | +75 |
| `apps/labrinth/src/database/models/user_preferences_item.rs` | +75 | -0 | +75 |
| `packages/toasty/src/engine/fold/expr_binary_op.rs` | +75 | -0 | +75 |
| `packages/toasty/src/engine/fold/tests/expr_is_null.rs` | +75 | -0 | +75 |
| `apps/frontend/src/locales/id-ID/index.json` | +74 | -194 | -120 |
| `apps/labrinth/src/database/models/categories.rs` | +74 | -106 | -32 |
| `apps/labrinth/.sqlx/query-5cb1aea414894c4720c7297a2bd8b411871a26b0163c4e87fba3b8988a0becff.json` | +74 | -12 | +62 |
| `apps/frontend/src/components/project-review/image-viewer-info.vue` | +74 | -0 | +74 |
| `apps/frontend/src/components/ui/moderation/IssueDetailPath.vue` | +74 | -0 | +74 |
| `apps/frontend/src/components/ui/project-settings/disclosures/DisclosureUpdatedBy.vue` | +74 | -0 | +74 |
| `apps/labrinth/.sqlx/query-75f8301d28fba148dabe81017c334696e71a91ea0e0789ea9cabfaa1f214cbc6.json` | +74 | -0 | +74 |
| `packages/toasty/src/codegen_support/via.rs` | +74 | -0 | +74 |
| `packages/toasty/src/engine/exec/query_pk.rs` | +74 | -0 | +74 |
| `packages/toasty/src/engine/simplify/expr_in_list.rs` | +74 | -0 | +74 |
| `packages/toasty/src/stmt/include.rs` | +74 | -0 | +74 |
| `packages/toasty/src/stmt/relation_insert.rs` | +74 | -0 | +74 |
| `apps/labrinth/.sqlx/{query-63a9a89443566baa880ddbe05f741e2a83b50d89f5954ab8d951a090e702de73.json => query-e9e3b660bde18834f77aba2d4c3615ed333ab037dfc450c1715b31952dba43f9.json}` | +73 | -10 | +63 |
| `apps/frontend/src/components/project-review/project-info/edit/use-project-text-edit.ts` | +73 | -0 | +73 |
| `apps/frontend/src/components/ui/auth/Turnstile.vue` | +73 | -0 | +73 |
| `apps/frontend/src/components/ui/create/RestrictedActionAlert.vue` | +73 | -0 | +73 |
| `packages/moderation/src/data/issues/icon.ts` | +73 | -0 | +73 |
| `apps/labrinth/.sqlx/query-1d28c47c125cb4c6cff8ff373a56484d43a485f607a66b0753de07aceb02d274.json` | +72 | -11 | +61 |
| `apps/labrinth/tests/version.rs` | +72 | -1 | +71 |
| `apps/frontend/src/components/project-review/link-info/labels.ts` | +72 | -0 | +72 |
| `apps/frontend/src/components/project-review/tech-review/archive-picker/index.vue` | +72 | -0 | +72 |
| `packages/toasty/src/engine/effect.rs` | +72 | -0 | +72 |
| `apps/labrinth/src/util/webhook.rs` | +71 | -126 | -55 |
| `apps/frontend/src/pages/hosting/index.vue` | +71 | -101 | -30 |
| `apps/labrinth/src/database/models/organization_item.rs` | +71 | -28 | +43 |
| `apps/frontend/src/components/copyright-archives/components/ArchiveJsonForm.vue` | +71 | -0 | +71 |
| `apps/frontend/src/composables/external-auth.ts` | +71 | -0 | +71 |
| `apps/frontend/src/helpers/moderation-appearance.ts` | +71 | -0 | +71 |
| `apps/frontend/src/providers/project-review/review-slicer.ts` | +71 | -0 | +71 |
| `apps/labrinth/src/validate/project/name.rs` | +71 | -0 | +71 |
| `packages/toasty/src/schema/has_many.rs` | +71 | -0 | +71 |
| `packages/toasty/tests/stmt_into_scope.rs` | +71 | -0 | +71 |
| `apps/labrinth/.sqlx/query-2aa9704c9ead520fb61b4ca1e94c7c70a245b0cc48ae3f4883393bfd57a685f1.json` | +70 | -10 | +60 |
| `apps/labrinth/.sqlx/query-389a48e2e5dec4370013f3cada400d83da45214984f8a2ec48f3f1343a28240e.json` | +70 | -10 | +60 |
| `apps/labrinth/.sqlx/query-a5007d03b1b5b2a95814a3070d114c55731403dcd75d44420acce8df5bd2009b.json` | +70 | -10 | +60 |
| `apps/labrinth/.sqlx/query-ebdcc29fc24bd31514ccdf0202a35768180e8d4fc103239806d2da7ea2540e5d.json` | +70 | -10 | +60 |
| `apps/labrinth/src/database/advisory_lock.rs` | +70 | -0 | +70 |
| `apps/meta-generator/src/store/cas.rs` | +70 | -0 | +70 |
| `packages/moderation/src/data/nags/name.ts` | +70 | -0 | +70 |
| `packages/toasty/src/schema/auto.rs` | +70 | -0 | +70 |
| `apps/labrinth/src/models/v3/users.rs` | +69 | -14 | +55 |
| `apps/frontend/src/components/project-review/link-info/detail-icons.ts` | +69 | -0 | +69 |
| `apps/frontend/src/public/dev-favicons/favicon-local-review.svg` | +69 | -0 | +69 |
| `apps/labrinth/src/database/models/user_restriction_item.rs` | +69 | -0 | +69 |
| `apps/labrinth/src/validate/risugami.rs` | +69 | -0 | +69 |
| `packages/toasty/src/codegen_support/auto.rs` | +69 | -0 | +69 |
| `packages/toasty/src/engine/exec/branch.rs` | +69 | -0 | +69 |
| `apps/labrinth/src/routes/internal/external_notifications.rs` | +68 | -35 | +33 |
| `apps/frontend/src/public/dev-favicons/favicon-local.svg` | +68 | -0 | +68 |
| `apps/meta-generator/src/config.rs` | +68 | -0 | +68 |
| `packages/minecraft-meta-model/src/upstream/fabric.rs` | +68 | -0 | +68 |
| `packages/toasty/src/engine/simplify/expr_cast.rs` | +68 | -0 | +68 |
| `packages/toasty/src/engine/simplify/expr_project.rs` | +68 | -0 | +68 |
| `packages/toasty/src/schema/net.rs` | +68 | -0 | +68 |
| `apps/frontend/src/components/ui/ProjectDownloadModal/index.vue` | +67 | -150 | -83 |
| `apps/frontend/src/pages/admin/file_lookup.vue` | +67 | -71 | -4 |
| `apps/labrinth/src/routes/internal/statuses.rs` | +67 | -44 | +23 |
| `apps/labrinth/src/database/models/moderation_note_item.rs` | +67 | -29 | +38 |
| `apps/frontend/src/components/project-review/disclosures/index.vue` | +67 | -0 | +67 |
| `apps/frontend/src/public/dev-favicons/favicon-preview-review.svg` | +67 | -0 | +67 |
| `apps/frontend/src/public/dev-favicons/favicon-staging-review.svg` | +67 | -0 | +67 |
| `packages/minecraft-meta-manifest/src/util/time.rs` | +67 | -0 | +67 |
| `apps/frontend/src/components/ui/moderation/ModerationQueueToolbar.vue` | +66 | -0 | +66 |
| `apps/frontend/src/components/ui/moderation/settings/ModerationColorSetting.vue` | +66 | -0 | +66 |
| `apps/frontend/src/components/ui/project-settings/disclosures/SystemInteractionsDisclosureCard.vue` | +66 | -0 | +66 |
| `apps/frontend/src/public/dev-favicons/favicon-preview.svg` | +66 | -0 | +66 |
| `apps/frontend/src/public/dev-favicons/favicon-staging.svg` | +66 | -0 | +66 |
| `apps/labrinth/.sqlx/query-7930f84e1e3155ae638ba05b0cdf5698f2d50aeea16526a8440a739c7886be7f.json` | +66 | -0 | +66 |
| `apps/labrinth/.sqlx/query-a9450319c2576b9a3076fed184e0e0b2f1028be4ef44d663c0ea09127ad9f1b7.json` | +66 | -0 | +66 |
| `apps/labrinth/.sqlx/query-0339cb166cfc7e78fc1269d5d1547a772977b269d6d01a64a1f93acb86f9e411.json` | +65 | -10 | +55 |
| `apps/labrinth/.sqlx/query-bc21f3bef3585780f445725576ca6a1a9e89a896a8e8cfaae46137d22d40a837.json` | +65 | -10 | +55 |
| `apps/labrinth/.sqlx/query-f0068d4e1303bfa69bf1c8d536e74395de5d6b6f7ba7389e8c934eeb8c10286f.json` | +65 | -10 | +55 |
| `apps/frontend/src/composables/link-network-validation/targets.ts` | +65 | -0 | +65 |
| `apps/labrinth/.sqlx/query-efd46cf24f6d768c7ae99f4ce2f9ad87466f34bd5071788dc21b11ae65984b4f.json` | +65 | -0 | +65 |
| `packages/minecraft-meta-model/src/model/blob.rs` | +65 | -0 | +65 |
| `packages/toasty/src/engine/fold/expr_not.rs` | +65 | -0 | +65 |
| `apps/frontend/src/pages/organization/[organization].vue` | +64 | -149 | -85 |
| `apps/frontend/src/components/ui/moderation/ModerationQueueCard.vue` | +64 | -53 | +11 |
| `apps/frontend/src/providers/version/manage-version-modal.ts` | +64 | -11 | +53 |
| `apps/frontend/src/components/ui/create-project-version/EditVersionMenu.vue` | +64 | -0 | +64 |
| `apps/frontend/src/pages/moderation/project-review.vue` | +64 | -0 | +64 |
| `apps/labrinth/.sqlx/query-0fe059fc4a9430c807795fd7b909723b6889d7e462ca1c7e87320caed28f9a7c.json` | +64 | -0 | +64 |
| `apps/labrinth/.sqlx/query-2c3c38f8129fa0792ee1c6c4606a103e271ec688ffb52f7317823ecdd8eafa0f.json` | +64 | -0 | +64 |
| `apps/labrinth/.sqlx/query-4d054c6ee9be77d93f638c7882531473c354ea829a522d64370ad2580f27cf6b.json` | +64 | -0 | +64 |
| `apps/labrinth/.sqlx/query-87c0b050d77309d568a361ae1cd987be53ee30f967cd6726606f20a71e234106.json` | +64 | -0 | +64 |
| `apps/labrinth/.sqlx/query-e2e1ca468494236b6d96e3a5ab8cec0235d7c0cdc5dee362081d7818630d4ca5.json` | +64 | -0 | +64 |
| `packages/toasty/src/engine/legalize.rs` | +64 | -0 | +64 |
| `standards/frontend/app-frontend/APP_FRONTEND_COMPOSABLES.md` | +64 | -0 | +64 |
| `apps/frontend/src/locales/he-IL/index.json` | +63 | -96 | -33 |
| `apps/labrinth/.sqlx/query-7174cd941ff95260ad9c564daf92876c5ae253df538f4cd4c3701e63137fb01b.json` | +63 | -9 | +54 |
| `apps/frontend/src/components/ui/SlugSuggestions.vue` | +63 | -0 | +63 |
| `apps/labrinth/src/models/v3/pats.rs` | +63 | -0 | +63 |
| `packages/moderation/src/data/issues/component-builders/builders.ts` | +63 | -0 | +63 |
| `apps/frontend/src/components/ui/thread/ThreadTimeline.vue` | +62 | -0 | +62 |
| `apps/labrinth/.sqlx/query-e08df13a2829ce06d826dc05bf8ff386ba20e6443dde34efa1ea4ff1e38ca677.json` | +62 | -0 | +62 |
| `apps/meta-generator/README.md` | +62 | -0 | +62 |
| `packages/moderation/src/locales/tr-TR/index.json` | +61 | -94 | -33 |
| `packages/moderation/src/types/settings.ts` | +61 | -4 | +57 |
| `apps/frontend/src/components/copyright-archives/components/JsonEditor.vue` | +61 | -0 | +61 |
| `apps/frontend/src/components/project-review/link-info/detail-badge.vue` | +61 | -0 | +61 |
| `apps/frontend/src/components/project-review/review-panel/use-action-keybinds.ts` | +61 | -0 | +61 |
| `apps/labrinth/src/validate/project/disclosures.rs` | +61 | -0 | +61 |
| `packages/toasty/src/codegen_support/version.rs` | +61 | -0 | +61 |
| `packages/toasty/src/engine/lower/relation_path.rs` | +61 | -0 | +61 |
| `apps/frontend/src/components/ui/moderation/MaliciousSummaryModal.vue` | +60 | -84 | -24 |
| `apps/labrinth/src/routes/v2/tags.rs` | +60 | -65 | -5 |
| `apps/labrinth/src/search/incremental.rs` | +60 | -6 | +54 |
| `apps/frontend/src/components/project-review/issue-list/stories/Issues.stories.ts` | +60 | -0 | +60 |
| `apps/labrinth/.sqlx/query-ffca905cc54942581efa461115fac2260bbc8d593aab70a2510491724981d56d.json` | +60 | -0 | +60 |
| `apps/meta-generator/src/util/fastly.rs` | +60 | -0 | +60 |
| `packages/minecraft-meta-manifest/src/profile.rs` | +60 | -0 | +60 |
| `packages/toasty/src/engine/fold/expr_in_list.rs` | +60 | -0 | +60 |
| `packages/toasty/src/engine/mir/node.rs` | +60 | -0 | +60 |
| `packages/xredis/src/commands.rs` | +59 | -45 | +14 |
| `apps/frontend/src/providers/analytics/analytics.ts` | +59 | -36 | +23 |
| `apps/frontend/src/components/ui/dashboard/withdraw-stages/LegacyPaypalDetailsStage.vue` | +59 | -35 | +24 |
| `apps/frontend/src/components/ui/project-settings/disclosures/AiFunctionalityDisclosureCard.vue` | +59 | -0 | +59 |
| `apps/frontend/src/components/ui/project-settings/disclosures/PhotosensitivityDisclosureCard.vue` | +59 | -0 | +59 |
| `packages/toasty/src/engine/exec/plan.rs` | +59 | -0 | +59 |
| `packages/toasty/src/engine/fold/tests/expr_record.rs` | +59 | -0 | +59 |
| `packages/moderation/src/data/nags/tags.ts` | +58 | -213 | -155 |
| `apps/labrinth/src/queue/email.rs` | +58 | -15 | +43 |
| `apps/labrinth/.sqlx/query-3689ca9f16fb80c55a0d2fd3c08ae4d0b70b92c8ab9a75afb96297748ec36bd4.json` | +58 | -9 | +49 |
| `apps/frontend/src/components/project-review/format.ts` | +58 | -0 | +58 |
| `apps/frontend/src/components/project-review/project-info/project/summary.vue` | +58 | -0 | +58 |
| `apps/frontend/src/components/project-review/project-info/section.vue` | +58 | -0 | +58 |
| `packages/toasty/src/engine/simplify/tests/expr_is_superset.rs` | +58 | -0 | +58 |
| `packages/toasty/src/stmt/batch.rs` | +58 | -0 | +58 |
| `apps/labrinth/src/clickhouse/mod.rs` | +57 | -51 | +6 |
| `apps/labrinth/src/search/mod.rs` | +57 | -24 | +33 |
| `apps/frontend/src/pages/auth/authorize.vue` | +57 | -17 | +40 |
| `apps/frontend/src/components/ui/create-project-version/CreateProjectVersionModal.vue` | +57 | -3 | +54 |
| `apps/frontend/src/components/project-review/project-info/edit/edit-modal.vue` | +57 | -0 | +57 |
| `apps/frontend/src/components/project-review/review-panel/controls/preview-hover.ts` | +57 | -0 | +57 |
| `apps/frontend/src/plugins/open-on-modrinth.client.ts` | +57 | -0 | +57 |
| `apps/meta-generator/src/util/error.rs` | +57 | -0 | +57 |
| `apps/frontend/src/components/ui/ProjectCollectionSaveButton.vue` | +56 | -70 | -14 |
| `apps/labrinth/src/database/models/charge_item.rs` | +56 | -44 | +12 |
| `apps/frontend/src/components/ui/create-project-version/components/McVersionPicker.vue` | +56 | -24 | +32 |
| `apps/labrinth/.sqlx/query-06f51ba9bfc8ddf76c3ac2ad0a93849a3ff19649835bcdb1d44697d9a229725a.json` | +56 | -8 | +48 |
| `apps/labrinth/.sqlx/query-31de3bbe7e8768bf32ae60d1cd32a26032e5cdb0e7f64eb4ac791855d7256cc8.json` | +56 | -8 | +48 |
| `apps/labrinth/.sqlx/query-5894d30f04a5413a607f2417cd3b7a9710aeadd5f97e3c25521202e9e21e261e.json` | +56 | -8 | +48 |
| `apps/labrinth/.sqlx/query-5f7ce5881b9051f2a2e88577f8851a8e367c8914fa40ff2224dcb907284339d8.json` | +56 | -8 | +48 |
| `apps/labrinth/.sqlx/query-a04c04cfb025e36dddd78638fd042792dbf6a1d83a15d0d08b5ce589063eefd4.json` | +56 | -8 | +48 |
| `apps/labrinth/.sqlx/query-a1331f7c6f33234e413978c0d9318365e7de5948b93e8c0c85a1d179f4968517.json` | +56 | -8 | +48 |
| `apps/labrinth/.sqlx/query-ad49878323e942bdbaac87c351621e51871ec591bc0e7ff29119834e3ed8bf53.json` | +56 | -8 | +48 |
| `apps/frontend/src/components/project-review/issue-list/re-review-issues.ts` | +56 | -0 | +56 |
| `apps/frontend/src/components/project-review/layout/tabs/tab.vue` | +56 | -0 | +56 |
| `apps/frontend/src/composables/link-network-validation/queries.ts` | +56 | -0 | +56 |
| `apps/labrinth/src/util/stripe.rs` | +56 | -0 | +56 |
| `packages/toasty/src/schema/embed.rs` | +56 | -0 | +56 |
| `apps/labrinth/src/database/models/notifications_template_item.rs` | +55 | -24 | +31 |
| `apps/frontend/src/helpers/donation-links.ts` | +55 | -0 | +55 |
| `apps/labrinth/src/routes/v3/content/mod.rs` | +54 | -24 | +30 |
| `apps/frontend/src/components/project-review/queue-project-cache.ts` | +54 | -0 | +54 |
| `apps/frontend/src/composables/link-network-validation/discord.ts` | +54 | -0 | +54 |
| `apps/labrinth/migrations/20261119120000_canonical_project_state.sql` | +54 | -0 | +54 |
| `apps/meta-generator/src/import/mod.rs` | +54 | -0 | +54 |
| `packages/minecraft-meta-model/src/upstream/fabriclike.rs` | +54 | -0 | +54 |
| `apps/labrinth/src/routes/internal/moderation/tech_review/global.rs` | +53 | -24 | +29 |
| `packages/sqlx-tracing/tests/sqlite.rs` | +53 | -1 | +52 |
| `apps/frontend/src/components/project-review/layout/controls/sidebar-control.vue` | +53 | -0 | +53 |
| `apps/frontend/src/components/project-review/tech-review/code-viewer/string-viewer/string-contents.ts` | +53 | -0 | +53 |
| `apps/labrinth/.sqlx/query-6a5340b4dd676537d71ec52cbc74e9f1b258aa9c878e22c35114a06140a1aa3d.json` | +53 | -0 | +53 |
| `apps/labrinth/.sqlx/query-95974041e1fd70dae7c0d1c398cbe518858c3c9167c4fba8d5e4c1df4b099515.json` | +53 | -0 | +53 |
| `apps/labrinth/.sqlx/query-9f4860805a42483f2c333736a18d78543322077331deb65146830efd66b09a80.json` | +53 | -0 | +53 |
| `apps/labrinth/migrations/20261028145153_project_flags_backend.sql` | +53 | -0 | +53 |
| `apps/labrinth/src/routes/internal/moderation/project_flag/run_response.rs` | +53 | -0 | +53 |
| `packages/moderation/src/data/nags/license.ts` | +53 | -0 | +53 |
| `package.json` | +52 | -74 | -22 |
| `apps/labrinth/src/env.rs` | +52 | -67 | -15 |
| `apps/labrinth/src/queue/payouts/flow/mural.rs` | +52 | -21 | +31 |
| `apps/frontend/src/components/project-review/project-info/edit/button.vue` | +52 | -0 | +52 |
| `apps/frontend/src/components/project-review/project-info/index.vue` | +52 | -0 | +52 |
| `apps/frontend/src/components/ui/auth/PasswordSignInForm.vue` | +52 | -0 | +52 |
| `apps/frontend/src/components/ui/moderation/project-flag/ProjectFlagInputSchema.vue` | +52 | -0 | +52 |
| `apps/frontend/src/components/ui/project-issue-card/issue-message.vue` | +52 | -0 | +52 |
| `apps/frontend/src/components/ui/project-issue-card/issue-targets.ts` | +52 | -0 | +52 |
| `apps/labrinth/.sqlx/query-398cd48fc641dc32a126232835cf3be21abbde6bd5dfe4ec064b471f6959f0c0.json` | +52 | -0 | +52 |
| `packages/toasty/src/engine/exec/filter.rs` | +52 | -0 | +52 |
| `packages/toasty/src/engine/lower/expr_or.rs` | +52 | -0 | +52 |
| `packages/toasty/src/engine/mir/nested_merge.rs` | +52 | -0 | +52 |
| `packages/toasty/src/stmt/scope.rs` | +52 | -0 | +52 |
| `standards/frontend/app-frontend/APP_FRONTEND_DEPENDENCY_INJECTION.md` | +52 | -0 | +52 |
| `apps/labrinth/src/routes/internal/campaign.rs` | +51 | -44 | +7 |
| `apps/frontend/src/pages/user/[user].vue` | +51 | -11 | +40 |
| `apps/frontend/src/components/project-review/link-info/query.ts` | +51 | -0 | +51 |
| `apps/frontend/src/components/project-review/tech-review/trace-presentation.ts` | +51 | -0 | +51 |
| `apps/labrinth/.sqlx/query-7bac4e23534619c79e18b3f832cd96e2f0cdebdf44c449ee8199d6b26618ac9a.json` | +51 | -0 | +51 |
| `apps/labrinth/migrations/20260921120000_link_platform_text.sql` | +51 | -0 | +51 |
| `flake.nix` | +51 | -0 | +51 |
| `packages/toasty/src/engine/lower/lift_update_query.rs` | +51 | -0 | +51 |
| `apps/labrinth/src/lib.rs` | +50 | -81 | -31 |
| `packages/sqlx-tracing/src/connection.rs` | +50 | -36 | +14 |
| `apps/frontend/AGENTS.md` | +50 | -1 | +49 |
| `apps/labrinth/src/models/link_platform.rs` | +50 | -0 | +50 |
| `packages/toasty/src/codegen_support/newtype.rs` | +50 | -0 | +50 |
| `packages/toasty/src/engine/exec/delete_by_key.rs` | +50 | -0 | +50 |
| `standards/frontend/COMPONENT_STRUCTURE.md` | +49 | -51 | -2 |
| `standards/frontend/ADDING_API_MODULES.md` | +49 | -49 | +0 |
| `apps/frontend/src/pages/index.vue` | +49 | -45 | +4 |
| `apps/frontend/src/components/ui/dashboard/CreatorWithdrawModal.vue` | +49 | -32 | +17 |
| `apps/labrinth/Cargo.toml` | +49 | -28 | +21 |
| `apps/labrinth/src/routes/internal/mod.rs` | +49 | -19 | +30 |
| `apps/frontend/src/components/ui/dashboard/withdraw-stages/MuralpayKycStage.vue` | +49 | -11 | +38 |
| `apps/labrinth/.sqlx/query-05d26562a95715d65bbb2fd1c4163ebb067931f4c3caeb93601c98f1d533983b.json` | +49 | -7 | +42 |
| `apps/labrinth/.sqlx/query-0e722c03740252645acea786fae2e9a3e406cc58059d0c21dc95ed8b5d0634d9.json` | +49 | -7 | +42 |
| `apps/labrinth/.sqlx/query-58ccda393820a272d72a3e41eccc5db30ab6ad0bb346caf781efdb5aab524286.json` | +49 | -7 | +42 |
| `apps/labrinth/.sqlx/query-806c5ed76a076bfd060fca40aa4cff8823503afefd68c2a2a7a6b879dfdaea2d.json` | +49 | -7 | +42 |
| `apps/labrinth/.sqlx/query-a25ee30b6968dc98b66b1beac5124f39c64ad8815ff0ec0a98903fee0b4167c7.json` | +49 | -7 | +42 |
| `apps/labrinth/.sqlx/query-aafa63e08f9d556dcd55c4687f0323aa502ce9feb3f439a614bb7759dcb03b23.json` | +49 | -7 | +42 |
| `apps/labrinth/.sqlx/query-af1a10f0fa88c7893cff3a451fd890762fd7068cab7822a5b60545b44e6ba775.json` | +49 | -7 | +42 |
| `apps/labrinth/.sqlx/query-b49cd556b85c3e74ebb4f1b7d48930c0456321799f20e63f1c3fd3ea0f03f198.json` | +49 | -7 | +42 |
| `apps/frontend/src/components/project-review/kdb-chip.vue` | +49 | -0 | +49 |
| `apps/labrinth/fixtures/minecraft-meta-dummy-data.sql` | +49 | -0 | +49 |
| `apps/labrinth/src/database/models/copyright_archive_item.rs` | +49 | -0 | +49 |
| `apps/labrinth/src/routes/internal/moderation/project_flag/project.rs` | +49 | -0 | +49 |
| `packages/moderation/src/data/nags/gallery.ts` | +49 | -0 | +49 |
| `packages/toasty/src/engine/exec/find_pk_by_index.rs` | +49 | -0 | +49 |
| `packages/toasty/src/engine/exec/scan.rs` | +49 | -0 | +49 |
| `packages/toasty/src/schema.rs` | +49 | -0 | +49 |
| `apps/frontend/src/pages/admin/billing/[user].vue` | +48 | -88 | -40 |
| `apps/labrinth/src/queue/session.rs` | +48 | -16 | +32 |
| `apps/labrinth/src/validate/plugin.rs` | +48 | -9 | +39 |
| `apps/labrinth/tests/v2/project.rs` | +48 | -9 | +39 |
| `apps/frontend/src/composables/auth/scopes.ts` | +48 | -4 | +44 |
| `packages/moderation/src/data/issues/re-review.ts` | +48 | -0 | +48 |
| `packages/toasty/src/engine/mir/query_pk.rs` | +48 | -0 | +48 |
| `apps/labrinth/src/util/captcha.rs` | +47 | -8 | +39 |
| `apps/frontend/src/components/project-review/review-outcome-buttons/moderation-locked-card.vue` | +47 | -0 | +47 |
| `apps/frontend/src/components/project-review/tech-review/file-tree/project-member.vue` | +47 | -0 | +47 |
| `apps/frontend/src/middleware/redirect-version.global.ts` | +47 | -0 | +47 |
| `packages/toasty/src/engine/exec/repeat.rs` | +47 | -0 | +47 |
| `packages/toasty/src/engine/fold/expr_let.rs` | +47 | -0 | +47 |
| `apps/frontend/src/components/ui/create-project-version/components/VersionFileRow.vue` | +46 | -39 | +7 |
| `packages/toasty/src/engine/exec/get_by_key.rs` | +46 | -0 | +46 |
| `packages/toasty/src/engine/normalize/tests.rs` | +46 | -0 | +46 |
| `packages/toasty/src/engine/simplify/tests/expr_intersects.rs` | +46 | -0 | +46 |
| `packages/toasty/tests/generate_unique_id.rs` | +46 | -0 | +46 |
| `apps/frontend/src/components/ui/ProjectDownloadModal/DownloadProject.vue` | +45 | -23 | +22 |
| `apps/labrinth/.sqlx/{query-3afdd6b9070ea0951682facf207b9056ac842c402bd0941c45ebd1dc6d627d43.json => query-f6a6c13ea37c75065cbd24799bee5ef8a9129d4b54f60ed5050a7f4228d74ad9.json}` | +45 | -10 | +35 |
| `apps/frontend/src/helpers/c2pa.ts` | +45 | -0 | +45 |
| `apps/labrinth/src/validate/project/versions.rs` | +45 | -0 | +45 |
| `packages/moderation/src/data/issues/slug.ts` | +45 | -0 | +45 |
| `packages/toasty/src/engine/index/index_plan.rs` | +45 | -0 | +45 |
| `apps/labrinth/src/database/models/user_subscription_item.rs` | +44 | -27 | +17 |
| `apps/labrinth/src/util/neverbounce.rs` | +44 | -6 | +38 |
| `apps/frontend/src/plugins/theme/index.ts` | +44 | -4 | +40 |
| `apps/frontend/src/components/project-review/tech-review/source-request-queue.ts` | +44 | -0 | +44 |
| `apps/frontend/src/components/project-review/tech-review/verdict-buttons/file-path.vue` | +44 | -0 | +44 |
| `apps/frontend/src/components/ui/auth/OpeningAuthProvider.vue` | +44 | -0 | +44 |
| `apps/frontend/src/providers/project-review/queries.ts` | +44 | -0 | +44 |
| `packages/moderation/src/data/nags/gallery-text.ts` | +44 | -0 | +44 |
| `packages/toasty/src/engine/fold/expr_and.rs` | +44 | -0 | +44 |
| `packages/toasty/src/engine/fold/expr_match.rs` | +44 | -0 | +44 |
| `packages/toasty/src/engine/fold/expr_or.rs` | +44 | -0 | +44 |
| `packages/toasty/src/engine/mir/exec_statement.rs` | +44 | -0 | +44 |
| `packages/toasty/src/schema/relation.rs` | +44 | -0 | +44 |
| `packages/toasty/src/schema/scope.rs` | +44 | -0 | +44 |
| `apps/labrinth/src/routes/internal/medal.rs` | +43 | -23 | +20 |
| `apps/frontend/src/components/copyright-archives/components/ArchiveModal.vue` | +43 | -0 | +43 |
| `apps/frontend/src/components/project-review/project-info/project/tags.vue` | +43 | -0 | +43 |
| `apps/frontend/src/components/ui/thread/ThreadRoleBadge.vue` | +43 | -0 | +43 |
| `packages/moderation/src/data/messages/checklist/messages/tech-review/request-source-obf-modpack.md` | +43 | -0 | +43 |
| `packages/sqlx-tracing/src/query.rs` | +43 | -0 | +43 |
| `packages/toasty/src/engine/mir/update_by_key.rs` | +43 | -0 | +43 |
| `packages/toasty/src/engine/simplify/tests/expr_map.rs` | +43 | -0 | +43 |
| `packages/modrinth-util/src/error.rs` | +42 | -67 | -25 |
| `apps/labrinth/.sqlx/query-16e13baf35118cda943abf259a0e24cfe13436844b7909e6502ec15a249fc856.json` | +42 | -6 | +36 |
| `apps/labrinth/.sqlx/query-b3371c0ff555f8f90ced4c4b1f397863e65d9aafe06f77703db18b492e6a9c03.json` | +42 | -6 | +36 |
| `apps/labrinth/.sqlx/query-caa4f261950f027cd34e2099e5489c02de214299004ea182f5eae93396e1d313.json` | +42 | -6 | +36 |
| `apps/labrinth/src/routes/index.rs` | +42 | -3 | +39 |
| `apps/frontend/src/components/project-review/permissions/index.vue` | +42 | -0 | +42 |
| `apps/frontend/src/components/project-review/tech-review/code-viewer/source-search.ts` | +42 | -0 | +42 |
| `apps/frontend/src/components/project-review/tech-review/types.ts` | +42 | -0 | +42 |
| `apps/labrinth/.sqlx/query-7331438df9133f505d27c9f772a347335aefa82740df1d6a917a1d45adc685fb.json` | +42 | -0 | +42 |
| `apps/labrinth/.sqlx/query-c60b772698eaf55b50c83a1266590628cd8663d14ce8c21466728c556d1bac4a.json` | +42 | -0 | +42 |
| `packages/toasty/src/engine/simplify/expr_any.rs` | +42 | -0 | +42 |
| `packages/toasty/src/migration/generate.rs` | +42 | -0 | +42 |
| `apps/frontend/src/components/ui/create-project-version/stages/MetadataStage.vue` | +41 | -49 | -8 |
| `apps/frontend/src/components/ui/admin/TransferModal.vue` | +41 | -34 | +7 |
| `apps/labrinth/src/util/img.rs` | +41 | -20 | +21 |
| `apps/frontend/src/components/project-review/link-info/types.ts` | +41 | -0 | +41 |
| `apps/frontend/src/components/project-review/tech-review/use-traces-notification-offset.ts` | +41 | -0 | +41 |
| `apps/frontend/src/composables/project-issue-field-action.ts` | +41 | -0 | +41 |
| `apps/frontend/src/providers/setup/user-country.ts` | +41 | -0 | +41 |
| `apps/labrinth/.sqlx/query-60decf7fbabdebf749dba72cd7e339e87357ba1f464f8300aba713fcfda20d52.json` | +41 | -0 | +41 |
| `apps/labrinth/.sqlx/query-79f71646f1905cb031aaa23c9e2e1b34daf3f3e5dd2ea07d867803e97aaa844b.json` | +41 | -0 | +41 |
| `apps/labrinth/.sqlx/query-c2805f2bb7b696d83459b000b58d45941a22417e18ed5612ef28694728e70f79.json` | +41 | -0 | +41 |
| `packages/toasty/src/engine/normalize/upsert.rs` | +41 | -0 | +41 |
| `apps/frontend/src/pages/admin/servers/notices.vue` | +40 | -58 | -18 |
| `apps/frontend/src/components/ui/ModrinthFooter.vue` | +40 | -29 | +11 |
| `apps/labrinth/src/database/models/collection_item.rs` | +40 | -23 | +17 |
| `apps/labrinth/src/routes/v3/blocked_users.rs` | +40 | -18 | +22 |
| `.agents/skills/review-changelog/SKILL.md` | +40 | -0 | +40 |
| `apps/frontend/src/components/project-review/tech-review/trace-name.vue` | +40 | -0 | +40 |
| `apps/labrinth/.sqlx/query-020b692a64fb8eef0252621a2df47f07e97cbe0b616dba4fb639525b590cf62f.json` | +40 | -0 | +40 |
| `apps/labrinth/.sqlx/query-4f71596f731158bdf72079623b147944e4d9193d8fbd43696f958e21018fb376.json` | +40 | -0 | +40 |
| `apps/labrinth/.sqlx/query-93b19a49ae305ab760792d22c5b955a75323663880b47aa9ed42c9f33cd65f16.json` | +40 | -0 | +40 |
| `packages/toasty/src/schema/option.rs` | +40 | -0 | +40 |
| `apps/frontend/src/components/ui/moderation/ModpackScanModal.vue` | +39 | -50 | -11 |
| `apps/frontend/src/components/ui/project-settings/CompatibilityCard.vue` | +39 | -36 | +3 |
| `standards/frontend/FETCHING_DATA.md` | +39 | -26 | +13 |
| `apps/labrinth/src/routes/internal/gdpr.rs` | +39 | -25 | +14 |
| `apps/labrinth/src/database/models/analytics_event_item.rs` | +39 | -18 | +21 |
| `apps/frontend/src/components/ui/NavStack.vue` | +39 | -12 | +27 |
| `.agents/skills/tanstack-query/SKILL.md` | +39 | -0 | +39 |
| `apps/frontend/src/components/project-review/slicer/bridge-storage.ts` | +39 | -0 | +39 |
| `apps/frontend/src/components/project-review/tech-review/menu.vue` | +39 | -0 | +39 |
| `apps/frontend/src/composables/privileged-session.ts` | +39 | -0 | +39 |
| `apps/frontend/src/pages/hosting/manage/[id]/play.vue` | +39 | -0 | +39 |
| `apps/labrinth/.sqlx/query-a51dbcd9a76717fca0f6c28fc884a882dc4771527ff5f9700126cee91c12044b.json` | +39 | -0 | +39 |
| `packages/toasty/src/engine/fold/tests/expr_intersects.rs` | +39 | -0 | +39 |
| `packages/toasty/src/engine/fold/tests/expr_is_superset.rs` | +39 | -0 | +39 |
| `apps/labrinth/src/routes/internal/delphi/rescan.rs` | +38 | -128 | -90 |
| `.github/workflows/frontend-preview.yml` | +38 | -45 | -7 |
| `apps/labrinth/tests/redis.rs` | +38 | -39 | -1 |
| `apps/labrinth/src/database/models/ids.rs` | +38 | -22 | +16 |
| `apps/labrinth/src/models/v3/notifications.rs` | +38 | -8 | +30 |
| `apps/labrinth/src/test/database.rs` | +38 | -7 | +31 |
| `apps/frontend/src/providers/setup/modrinth-client.ts` | +38 | -2 | +36 |
| `.agents/skills/cross-platform-pages/SKILL.md` | +38 | -0 | +38 |
| `apps/labrinth/.sqlx/query-8c7f17ad005b42b4c6cac5ddb6a1f2d13592cc6995d1b87e79397ab592ad7675.json` | +38 | -0 | +38 |
| `apps/labrinth/.sqlx/query-8f1e3b6c2c33639f3127857595dbea726751ecac5876d51a41cd4559e640e9c6.json` | +38 | -0 | +38 |
| `packages/toasty/src/engine/mir/filter.rs` | +38 | -0 | +38 |
| `apps/frontend/src/pages/[type]/[project]/settings/permissions.vue` | +37 | -683 | -646 |
| `standards/frontend/SURFACE_SYSTEM.md` | +37 | -12 | +25 |
| `.github/workflows/theseus-release.yml` | +37 | -4 | +33 |
| `.github/workflows/cmd-deploy.yml` | +37 | -0 | +37 |
| `apps/labrinth/.sqlx/query-6f1e755a90bdc960e164785b16e1794cfb4dd6f8bf54985c182840dfeffd05f8.json` | +37 | -0 | +37 |
| `packages/minecraft-meta-manifest/src/util/json.rs` | +37 | -0 | +37 |
| `apps/labrinth/src/background_task.rs` | +36 | -297 | -261 |
| `.github/workflows/frontend-deploy.yml` | +36 | -70 | -34 |
| `apps/frontend/src/public/news/feed/rss.xml` | +36 | -4 | +32 |
| `apps/frontend/src/components/ui/project-issue-card/issue-markdown.vue` | +36 | -0 | +36 |
| `apps/frontend/src/composables/thread-project-owner.ts` | +36 | -0 | +36 |
| `apps/labrinth/.sqlx/query-a0ce31766162d74a7b8c2fc2b0ee988a4ee9773eb26947c54a5859a2b80bcd61.json` | +36 | -0 | +36 |
| `apps/labrinth/.sqlx/query-e497b7ee2bb69ec23bc091c525a69666544b850f66b01635a1674bc50704f688.json` | +36 | -0 | +36 |
| `apps/meta-generator/Cargo.toml` | +36 | -0 | +36 |
| `packages/toasty/src/engine/mir/scan.rs` | +36 | -0 | +36 |
| `packages/toasty/src/engine/simplify/tests/expr_is_null.rs` | +36 | -0 | +36 |
| `packages/toasty/src/engine/test_util.rs` | +36 | -0 | +36 |
| `apps/frontend/src/components/ui/ShareArticleButtons.vue` | +35 | -71 | -36 |
| `packages/sqlx-tracing/src/transaction.rs` | +35 | -28 | +7 |
| `apps/frontend/src/pages/share/[inviteId].vue` | +35 | -15 | +20 |
| `apps/labrinth/.sqlx/query-08f6bc80d18c171e54dd1db90e15569a02b526d708a9c918c90d79c764cb02fa.json` | +35 | -5 | +30 |
| `apps/labrinth/.sqlx/query-15ce2cf3154ba3358461b375504ca2de7f5b8b742c0196e71ab2139174fcc12f.json` | +35 | -5 | +30 |
| `apps/labrinth/.sqlx/query-1d96df0ac64801641f9af796d482d2964c1acf2d03e15b8f1397340d0c994af6.json` | +35 | -5 | +30 |
| `apps/labrinth/.sqlx/query-65ddadc9d103ccb9d81e1f52565cff1889e5490f0d0d62170ed2b9515ffc5104.json` | +35 | -5 | +30 |
| `apps/labrinth/.sqlx/query-72012eb0655d9130a7c7894f7682015c170b2fb325aaef554f08aac34457a3fa.json` | +35 | -5 | +30 |
| `apps/labrinth/.sqlx/query-81b65298ddf4c58b884b15e64f1f4f5aa006944c05980a5b5da366135d17c912.json` | +35 | -5 | +30 |
| `apps/labrinth/.sqlx/query-c5319631c46ffa46e218fcf308f17ef99fae60e5fbff5f0396f70787156de322.json` | +35 | -5 | +30 |
| `apps/labrinth/.sqlx/query-06696a82c94e8ac23e36ab70c38f9d512dd32357312f1969b6e593ae5f777e7e.json` | +35 | -0 | +35 |
| `apps/labrinth/.sqlx/query-0b94bdb7bf42fdfd0fb1b015fe582bfe8c43582acd17e726616da863e35742c5.json` | +35 | -0 | +35 |
| `apps/labrinth/.sqlx/query-d4d04f7cfd6efa582970ec0636f16df646df14ec647f7f2017d59fe786b9ad5b.json` | +35 | -0 | +35 |
| `apps/labrinth/.sqlx/query-d6e93e0a270a07b66147c2bc3fb4375f636e9afc4bd3a10e9315377942c1d914.json` | +35 | -0 | +35 |
| `apps/meta-generator/src/store/maven.rs` | +35 | -0 | +35 |
| `packages/toasty/src/engine/mir/delete_by_key.rs` | +35 | -0 | +35 |
| `packages/toasty/src/engine/mir/find_pk_by_index.rs` | +35 | -0 | +35 |
| `packages/toasty/src/engine/simplify/expr_intersects.rs` | +35 | -0 | +35 |
| `packages/toasty/src/engine/simplify/expr_is_superset.rs` | +35 | -0 | +35 |
| `pnpm-workspace.yaml` | +35 | -0 | +35 |
| `apps/labrinth/src/routes/v3/analytics_get/metrics/project_downloads.rs` | +34 | -29 | +5 |
| `packages/xredis/src/blocking.rs` | +34 | -24 | +10 |
| `apps/labrinth/src/database/models/image_item.rs` | +34 | -23 | +11 |
| `apps/labrinth/.sqlx/query-3debbe788f5f609580d6019da8fd524d7babc31fe07bd320925dbc03a56c5739.json` | +34 | -0 | +34 |
| `apps/labrinth/.sqlx/query-51d41fa35d1fb0c159c738c2e1c5eddced144162872e8a00e1b8a11ffb07a39e.json` | +34 | -0 | +34 |
| `apps/labrinth/.sqlx/query-544956a0183eb884281f303121e2d1bcb7074ee614ca9ea5caf6dd5ee0559d6b.json` | +34 | -0 | +34 |
| `apps/labrinth/src/database/models/moderation_lock_item.rs` | +34 | -0 | +34 |
| `packages/moderation/src/data/nags/disclosures.ts` | +34 | -0 | +34 |
| `packages/toasty/src/engine/exec/upsert.rs` | +34 | -0 | +34 |
| `packages/toasty/src/engine/mir/get_by_key.rs` | +34 | -0 | +34 |
| `apps/frontend/src/pages/organization/[organization]/settings/index.vue` | +33 | -33 | +0 |
| `packages/sqlx-tracing/src/pool.rs` | +33 | -20 | +13 |
| `packages/moderation/src/types/nags.ts` | +33 | -13 | +20 |
| `apps/frontend/src/components/ui/moderation/ModerationOwnerLink.vue` | +33 | -0 | +33 |
| `apps/frontend/src/utils/muralpay-rails.ts` | +33 | -0 | +33 |
| `packages/minecraft-meta-model/src/model/minecraft.rs` | +33 | -0 | +33 |
| `packages/minecraft-meta-model/src/model/neoforge.rs` | +33 | -0 | +33 |
| `packages/toasty/src/engine/mir/read_modify_write.rs` | +33 | -0 | +33 |
| `packages/toasty/src/stmt/numeric.rs` | +33 | -0 | +33 |
| `packages/toasty/src/update_target.rs` | +33 | -0 | +33 |
| `apps/frontend/src/pages/moderation/external-projects.vue` | +32 | -51 | -19 |
| `apps/frontend/src/pages/admin/emails.vue` | +32 | -49 | -17 |
| `apps/labrinth/src/database/models/oauth_client_item.rs` | +32 | -19 | +13 |
| `apps/labrinth/src/routes/v2/version_file.rs` | +32 | -12 | +20 |
| `apps/labrinth/src/routes/v2/teams.rs` | +32 | -11 | +21 |
| `apps/labrinth/src/models/v3/threads.rs` | +32 | -7 | +25 |
| `apps/labrinth/.sqlx/query-21c44c435bf9a6c138d40cd40d70ccecfd09d877e84f3fbe5cd190dd69d3b7e1.json` | +32 | -6 | +26 |
| `.agents/skills/i18n-pass/SKILL.md` | +32 | -0 | +32 |
| `apps/labrinth/migrations/20260902120000_delphi_file_scans.sql` | +32 | -0 | +32 |
| `packages/moderation/src/data/nags/types.ts` | +32 | -0 | +32 |
| `packages/moderation/src/data/nags/versions.ts` | +32 | -0 | +32 |
| `packages/moderation/vite-plugin.ts` | +32 | -0 | +32 |
| `packages/toasty/src/engine/eval/tests.rs` | +32 | -0 | +32 |
| `packages/toasty/src/engine/fold/expr_is_null.rs` | +32 | -0 | +32 |
| `apps/frontend/src/components/ui/moderation/GlobalDetailTracesList.vue` | +31 | -36 | -5 |
| `apps/labrinth/src/sync/friends.rs` | +31 | -8 | +23 |
| `apps/labrinth/.sqlx/query-7999f140124c52fb0bebc8641fc5650a0ea70e4443c86f72f71274dd3cce6eb1.json` | +31 | -0 | +31 |
| `apps/labrinth/.sqlx/query-9465275368217cfaeed5319a5fc3695a9c2541c8a8f36292a7173d7868984bfd.json` | +31 | -0 | +31 |
| `apps/frontend/src/components/ui/ProjectDownloadModal/CompatibleVersionCard.vue` | +30 | -22 | +8 |
| `packages/xredis/src/config.rs` | +30 | -22 | +8 |
| `apps/frontend/src/components/ui/admin/AssignNoticeModal.vue` | +30 | -21 | +9 |
| `apps/frontend/src/pages/news/article/[slug].vue` | +30 | -17 | +13 |
| `apps/labrinth/src/util/avalara1099.rs` | +30 | -10 | +20 |
| `apps/labrinth/.sqlx/{query-adef48e6edd40766c05946e1cb71bc6c7700c31726c4f4f39a1bdcdc4f84e1fd.json => query-c4f6960ec3bf09660a18707463f1cf3dc69b01e102d006848af5fb3f1cedcbf0.json}` | +30 | -6 | +24 |
| `apps/labrinth/.sqlx/query-9a0a10cd75d0c9317ea599d21e7935c4ec289b1fc6417eb0bdb2feddd94f175e.json` | +30 | -5 | +25 |
| `apps/frontend/src/components/project-review/tech-review/source-link.ts` | +30 | -0 | +30 |
| `apps/frontend/src/components/ui/moderation/ModerateByIdsModal.stories.ts` | +30 | -0 | +30 |
| `apps/frontend/src/components/ui/project-settings/disclosures/DisclosureExplanation.vue` | +30 | -0 | +30 |
| `apps/frontend/src/providers/frontend-popup-notifications.ts` | +30 | -0 | +30 |
| `apps/labrinth/.sqlx/query-09b53be246c239325abee5bfa297c403aade9dd1dcd79f71ec6d7ba193bbbf3b.json` | +30 | -0 | +30 |
| `apps/labrinth/.sqlx/query-f2da823eec249eff44007c002148f793b4a78979b437e458f79dcd87ce523444.json` | +30 | -0 | +30 |
| `apps/labrinth/migrations/20261005120000_project-initial-queued.sql` | +30 | -0 | +30 |
| `packages/minecraft-meta-model/src/upstream/mod.rs` | +30 | -0 | +30 |
| `apps/frontend/src/components/analytics-dashboard/analytics-table/index.vue` | +29 | -25 | +4 |
| `apps/frontend/src/pages/plus.vue` | +29 | -15 | +14 |
| `.github/workflows/zizmor.yml` | +29 | -0 | +29 |
| `apps/frontend/src/components/project-review/queue-project-preview.vue` | +29 | -0 | +29 |
| `apps/frontend/src/components/project-review/review-panel/highlight.vue` | +29 | -0 | +29 |
| `apps/labrinth/.sqlx/query-59db8a5c75686ae28ba432603252ea85dd0a1a47f05078781b74e5e199d0bfdb.json` | +29 | -0 | +29 |
| `apps/labrinth/.sqlx/query-964f1acc9dfc7b0c6b2ce6adec3c535c77a6e6e98d13c4543f503cf8a86a743c.json` | +29 | -0 | +29 |
| `apps/labrinth/.sqlx/query-b5233d5b729fae87fdf24e7d5f9ee6c96fe5a33015ba94bc2c606c31f87af9c9.json` | +29 | -0 | +29 |
| `packages/toasty/src/engine/eval/as_expr.rs` | +29 | -0 | +29 |
| `packages/toasty/src/engine/fold/expr_cast.rs` | +29 | -0 | +29 |
| `packages/toasty/src/engine/mir/repeat.rs` | +29 | -0 | +29 |
| `standards/frontend/app-frontend/APP_FRONTEND_FETCHING_DATA.md` | +29 | -0 | +29 |
| `apps/frontend/src/pages/moderation.vue` | +28 | -18 | +10 |
| `packages/xredis/src/metrics.rs` | +28 | -14 | +14 |
| `apps/labrinth/.sqlx/query-042ddb5fa773bb2b7031bdf75e151761e69bbd12af70bf3b6cc1506394a1ff60.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-0867c10a6e4a2f259c957abfbc8696ef9be817baed61a8b515a07733f9be2f83.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-09e411b2d15dd49a62f7b09fd1cebb487bd5fffe0858cd9e0356cea10fea83a3.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-1cedeb3367e780314d99b4c069c5a98383277e0db6240394c9a36bbf5fd5d597.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-2f56a06b78a810936a77547ab5890943d6aa3e9143a8e2617d025be960880223.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-3c4b6b837f44183633327fef511efa2009d55ae6cd3f3d9312cce4912ad51558.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-4d4315ae19dd87814c6a7f714366cb695ac1000bfee0a7a5b0d5f4db8ec3a8b1.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-53845c65f224a5ab0526d2d02806bd82ee2c40bb32bbb1a72c3a625853caeed8.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-91e4b5a08579246e2eca91c1c38f0e8ff3d11077e172f103b65044aab2f90a91.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-971bbd54f168da93b39b8550776157ff82a679798ea198e52091c75d31bc5e7c.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-aa67ead690b28a8f5ae17b236a4658dfd834fc8cc9142d9e9d60f92cce82b5cf.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-b2a0e2820b4f464b16918613efc043ea52381e27f651f6eae38bc64768f27d5b.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-b67a10297f583fe7e3f4d0fadf3bc4a92975781c1a354beba8d04ee7b2ddd25b.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-c7817c07dc91b562dfabc3b8c4bade55b8c920df7d98adde36c9e5d1cf5801f1.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-dac21bfc23fe361a6133e69892224351aefa03f14efec1be31a21441419e19b9.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-deef2cd808aab305336fbc8e556da37ca07f64462085382f2fd0eabaefceec50.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-f19b07bc8c23f51cc17f497801c8ff8db0b451dcdcb896afcf82b5351389e263.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-f39c5338f0776255c35d13c98e4d4e10bb9a871d420a3315aa8617bb2aa0d679.json` | +28 | -4 | +24 |
| `apps/labrinth/.sqlx/query-f786bd5afbde34fe166e5535a66ff53036be39958038eaf7c539fd8a9383b724.json` | +28 | -4 | +24 |
| `apps/frontend/src/helpers/infer/infer.ts` | +28 | -1 | +27 |
| `apps/frontend/src/components/CreatorStatusStats.vue` | +28 | -0 | +28 |
| `apps/frontend/src/public/news/feed/articles.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-052a70e917cdfea5d29785ec8607a3fa040e842dfbcce1e3420d9986bb12017d.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-2c5eaf5fe4a303de0dc848e84b28770dc4d19ce2968a4a97be5f4705710191b1.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-4613cebc157a79883bf409d98223caf7d41faa3844353d5d5f3947d6c5434ebd.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-4b70a15870e361f09e4c45fcebbb7abe942cdbf08743b35d02e2b922862f7c6a.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-4ba07b347fdc231d59e66677f6bce7eab8a066d0d90f93e19abf62cad6b22eeb.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-4d434f2ec68539ec88460fb325be96bcee32af66a8a754a5e1dcac03929a224f.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-5037929f9ef2c47da0890a08443e2bd431b199cb238859619ab499e71cbee727.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-51cddb892fcef35e8930e64cd7e71b061fb31572ab53ea58f7b9b44a47d7d508.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-56a9276c3bb5d826fc5d791fccb5badea62230cf9447d490463196adf5d04da8.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-60e3f59ec2ba6bff1d747aa75697cf363c21902608b15fd57cd9f6db64398238.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-7f46fbe0d71881039fff48a46daaa1df4277617ca79a16d4335036aaca435f6c.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-829fa6bb9dd88f401abc4b5164d69f43909750257d6b4f86cfecc89568b86cb9.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-8dbeaf19d138c060ed71a61c439f8d189ef85edeff374899ffc6e2bab4b8c405.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-9c97cb31c02777c10c329d17504267e8328df9846d35c4df149752098a750caa.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-9e5170dddcd089edd4a5c89ec8929f0bdf6f6c2c56d944e7af3b2b13d9d95f3d.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-a0d1de0b13c8ffbc413064845e9d2f89d990c220ebb9b87c802da6018887dd38.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-a1f38a33cc3159108dd7deda48a60ebdae8d60a6d555a625ee2ec5780ab78fc3.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-b63be585098b8d80b613f05b229a3b5c06a19502763a2972af8f1018f16f61f4.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-ba61bfb0ed7f2a6ec9939ee22007304900c54d812ed6dec17626c59345f19153.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-c1e150a9a958dcb9fc06ee3b997bb9e44c2a1d6b167904e6b8b6af3800440fd2.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-de3230de507ca1e11d2ca40bef8a5b8470628ddbaa454af4f49f6fe6953f9014.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-e19110b3c4230a260b0007d8d35edf55b6de4c4a124216006512dc05572ed78e.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-f2726e5a70cf171654cebb3c909234fc041e6d9f9610b443a26edae44925b358.json` | +28 | -0 | +28 |
| `apps/labrinth/.sqlx/query-fd32658580c72883f746369d2a064b885b55320c2213ca2b5c56544204745495.json` | +28 | -0 | +28 |
| `packages/toasty/src/codegen_support/shared_column.rs` | +28 | -0 | +28 |
| `packages/toasty/src/engine/simplify/expr_is_null.rs` | +28 | -0 | +28 |
| `apps/frontend/src/components/ui/report/ReportInfo.vue` | +27 | -2 | +25 |
| `apps/frontend/src/components/copyright-archives/types.ts` | +27 | -0 | +27 |
| `packages/moderation/README.md` | +26 | -220 | -194 |
| `apps/labrinth/src/queue/server_ping.rs` | +26 | -30 | -4 |
| `apps/labrinth/src/routes/updates.rs` | +26 | -15 | +11 |
| `apps/frontend/src/providers/project-review/review-target-labels.ts` | +26 | -0 | +26 |
| `apps/frontend/src/providers/project-review/review.ts` | +26 | -0 | +26 |
| `apps/labrinth/.sqlx/query-0a541871989f0139a7f6f52e8cbae110b88a9cc05985c6cddc325ab913c9731a.json` | +26 | -0 | +26 |
| `apps/labrinth/.sqlx/query-45c24662c6baad0d3d2340440614beeef119e52d36039207deb8fecb3aa1ebd3.json` | +26 | -0 | +26 |
| `apps/labrinth/.sqlx/query-a14621ef6ca02af546ae5d2319956c6910d380eb1996c8692bc771a1a67b5937.json` | +26 | -0 | +26 |
| `apps/labrinth/.sqlx/query-abef4603febf18dae62ca424b0433f2bacc2555433277ee195ed6fbedb7be537.json` | +26 | -0 | +26 |
| `apps/labrinth/.sqlx/query-ad899f6d91b282f748b2d8a0bb8051f8ac6a5a819b6047a0d6e1252180088114.json` | +26 | -0 | +26 |
| `packages/moderation/src/data/issues/undefined-project.ts` | +26 | -0 | +26 |
| `packages/toasty/src/engine/mir/alias.rs` | +26 | -0 | +26 |
| `packages/toasty/src/engine/mir/upsert.rs` | +26 | -0 | +26 |
| `apps/frontend/src/components/ui/servers/marketing/ServerPlanSelector.vue` | +25 | -19 | +6 |
| `apps/frontend/src/components/ui/create/CollectionCreateModal.vue` | +25 | -17 | +8 |
| `apps/labrinth/src/routes/v2_reroute.rs` | +25 | -11 | +14 |
| `apps/labrinth/.sqlx/query-006813fc9b61e5333484e7c6443f0325fd64f9ab965fed3f973adeced8719128.json` | +25 | -5 | +20 |
| `apps/labrinth/.sqlx/query-48a83bc9de9bea73eac5c43e71f43fb8a1ac7eb67079d16e3de92f5ff6bf72b8.json` | +25 | -5 | +20 |
| `apps/labrinth/src/models/v2/notifications.rs` | +25 | -5 | +20 |
| `apps/frontend/src/components/project-review/tech-review/code-viewer/string-viewer/format-contents.ts` | +25 | -0 | +25 |
| `apps/frontend/src/components/ui/moderation/SharedInstanceBanModal.vue` | +25 | -0 | +25 |
| `apps/frontend/src/composables/link-network-validation/submission.ts` | +25 | -0 | +25 |
| `apps/frontend/src/providers/project-review/project-links.ts` | +25 | -0 | +25 |
| `apps/labrinth/.sqlx/query-4bc29c1316daef64e05fd10b9c34dfcad8f45097d93f41597cb9bf906171cf51.json` | +25 | -0 | +25 |
| `apps/labrinth/.sqlx/query-c973d0165b4d59c1574ea24136bb9fe8b81f278ed7b0ccc396af3878e69b5d3d.json` | +25 | -0 | +25 |
| `apps/labrinth/.sqlx/query-ca131abca78068efa5f6edafece50300802f2c092b4e385bce113dbfbae7f0ac.json` | +25 | -0 | +25 |
| `packages/minecraft-meta-model/src/model/mod.rs` | +25 | -0 | +25 |
| `packages/moderation/src/data/messages/checklist/messages/tech-review/request-source-bin-modpack.md` | +25 | -0 | +25 |
| `apps/labrinth/src/util/routes.rs` | +24 | -19 | +5 |
| `apps/labrinth/src/database/models/delphi_report_item.rs` | +24 | -14 | +10 |
| `apps/frontend/src/components/project-review/tech-review/archive-path.ts` | +24 | -0 | +24 |
| `apps/frontend/src/composables/floating-review-panel-appearance.ts` | +24 | -0 | +24 |
| `apps/labrinth/.sqlx/query-08c89420b7bb31235ce5fccf3f77cbaf79db836565767ef2bf13a8890c144475.json` | +24 | -0 | +24 |
| `apps/labrinth/.sqlx/query-d1aecab83032c7125381944b11ec0f064792b9314f737fe86c85f7527a83aa68.json` | +24 | -0 | +24 |
| `apps/labrinth/.sqlx/query-ff9139f6a7a23e2f25f960f81726085938a42d6506dac1cfdd141ab143d1d28f.json` | +24 | -0 | +24 |
| `apps/labrinth/migrations/20260825120000_ai-functionality-disclosure.sql` | +24 | -0 | +24 |
| `packages/minecraft-meta-manifest/Cargo.toml` | +24 | -0 | +24 |
| `packages/minecraft-meta-model/src/model/fabric.rs` | +24 | -0 | +24 |
| `apps/frontend/src/components/ui/admin/BatchCreditModal.vue` | +23 | -34 | -11 |
| `apps/labrinth/src/routes/v3/statistics.rs` | +23 | -34 | -11 |
| `apps/labrinth/src/queue/payouts/flow/paypal.rs` | +23 | -23 | +0 |
| `apps/frontend/src/components/ui/create/OrganizationCreateModal.vue` | +23 | -19 | +4 |
| `apps/labrinth/.sqlx/query-f9b96c70c83f1bf0112243602843abae6ddc8851fc623ccf0a23f87567763485.json` | +23 | -4 | +19 |
| `apps/labrinth/.sqlx/query-fc99699ff89c3245c7288718ff15d16058b00bf5df286923c0c6b1db2dbbde4f.json` | +23 | -4 | +19 |
| `apps/labrinth/build.rs` | +23 | -1 | +22 |
| `.agents/skills/api-module/SKILL.md` | +23 | -0 | +23 |
| `.mergify.yml` | +23 | -0 | +23 |
| `apps/frontend/src/components/project-review/message-thread/markdown-templates.ts` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-18b4cd2bb06995aebdd157900b14d2a0476843c808a03f54a7e628dfa479ec0b.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-4f2874a54a427c8c3d1513b653d78da4fb58df880eb1d0d33a4cafe14e2a3b56.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-5048d41501ee8bedfd7431c1bd790a695fe4d99fd94d501e2148b1181f97eb3e.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-58a1fc9e1d76a891c961e02544b6d08579dff663d5146c2bdfa0812fed6a4587.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-6776dc50f184188756ad7fe263b0304333536768527525a43bdd45aedffa3c4f.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-6fbfb47078c1eda4819df932f76be69a561a4f267537ac69248f603e7e20a2f0.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-751f836dc8f78c330387456dd68a8803972c7b3e2b6a2b95c27f15068bed2ca5.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-852eff37ff36e1e87fcbc6c50f27bab003a40537c191eb6cb64a01d92b57e25f.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-9be4613d7af7c3d061bbcc8a5784f6850842a93071bf9ed776dbef216e3c3812.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-a06e1d9f6f95e4c4c2b98310ebddcc9d963cc033582bf2e945e8bf3a301b4247.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-af3ab3a5cbe832973acbe05ac87d5dbbe03de9a010a1f08ea98dbebe813aa78b.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-af507761229768301fe0f1678c8a0af688631d1ea349314e62e4556a9ad2cb1c.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-e460db637bd3b934ba17986f0dbb84c27e03bf7c5048114d03e7add129d2de6f.json` | +23 | -0 | +23 |
| `apps/labrinth/.sqlx/query-f89f819f83e7df9171ff5d10edeb190237990d3e5bfd1328005d3bbad8e25469.json` | +23 | -0 | +23 |
| `apps/labrinth/src/queue/socket.rs` | +23 | -0 | +23 |
| `apps/meta-generator/.env.local` | +23 | -0 | +23 |
| `packages/minecraft-meta-model/src/upstream/forge.rs` | +23 | -0 | +23 |
| `apps/frontend/src/pages/settings/language.vue` | +22 | -71 | -49 |
| `apps/frontend/src/components/ui/OrganizationProjectTransferModal.vue` | +22 | -23 | -1 |
| `apps/frontend/src/components/ui/ProjectDownloadModal/DownloadDependency.vue` | +22 | -21 | +1 |
| `apps/frontend/src/pages/[type]/[project]/changelog.vue` | +22 | -20 | +2 |
| `apps/frontend/src/components/ui/SharedInstanceInviteOpenInAppModal.vue` | +22 | -19 | +3 |
| `apps/frontend/src/components/analytics-dashboard/query-builder/index.vue` | +22 | -15 | +7 |
| `apps/labrinth/src/database/models/passkey_item.rs` | +22 | -15 | +7 |
| `apps/labrinth/src/test/db.rs` | +22 | -8 | +14 |
| `apps/frontend/src/providers/setup.ts` | +22 | -4 | +18 |
| `apps/labrinth/src/routes/internal/globals.rs` | +22 | -4 | +18 |
| `apps/frontend/src/composables/auth-form.ts` | +22 | -0 | +22 |
| `apps/frontend/src/composables/favicon.ts` | +22 | -0 | +22 |
| `apps/frontend/src/composables/review-highlight.ts` | +22 | -0 | +22 |
| `apps/frontend/src/helpers/env.ts` | +22 | -0 | +22 |
| `apps/frontend/src/helpers/shared-instance-moderation.ts` | +22 | -0 | +22 |
| `apps/frontend/src/plugins/auth-token-payload.ts` | +22 | -0 | +22 |
| `apps/labrinth/migrations/20260916120001_thread_issues.sql` | +22 | -0 | +22 |
| `packages/minecraft-meta-manifest/src/forgelike.rs` | +22 | -0 | +22 |
| `packages/minecraft-meta-model/src/model/forge.rs` | +22 | -0 | +22 |
| `packages/minecraft-meta-model/src/model/mojang.rs` | +22 | -0 | +22 |
| `packages/minecraft-meta-model/src/model/quilt.rs` | +22 | -0 | +22 |
| `packages/moderation/src/data/issues/component-builders/gallery-images.ts` | +22 | -0 | +22 |
| `packages/toasty/src/engine/mir/const.rs` | +22 | -0 | +22 |
| `apps/labrinth/src/util/guards.rs` | +21 | -19 | +2 |
| `apps/frontend/src/components/ui/dashboard/withdraw-stages/MethodSelectionStage.vue` | +21 | -18 | +3 |
| `apps/labrinth/src/auth/mod.rs` | +21 | -16 | +5 |
| `apps/labrinth/src/database/models/notifications_type_item.rs` | +21 | -8 | +13 |
| `README.md` | +21 | -6 | +15 |
| `_typos.toml` | +21 | -5 | +16 |
| `apps/labrinth/.sqlx/query-0e29dad2b228ca4922811bb45f05f39145489302a4e9bc25eeed49c97d3dc01e.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-17f415f1140df5b3dd42a161c0f77b2475edb8041bc2b9701d51cf9cbfd69ba1.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-3c875a8a1c03432f258040c436e19dbab6e78bd1789dc70f445578c779c7b995.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-47a0c91292a3052237e20836ee1adbad085bc79eeefc53142ac8f220dc5390f6.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-502a0fcf14a874beb2709d5518fb7f4dd3ec2d110bd6e75caa1fbe3014d8e412.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-550dfe07e122a331b92e931ec2b4e4a3a77e8bacdd5a7e2e13b06aa6b55fceb3.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-654ca85d28573de9b532d0768e5250baa3a5f200fcf9ae990575073d0a1043e0.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-7720108c0a9e93119f5252e2102eeea0ee67b228924e288d1d6c3e169e941688.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-8ef92ce880a7fdac4fc3a5dee50b30dc966b10872581c5932ae36dd28e930c6b.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-9548cc3de06c6090e945af17e9ffe0bd2faa48259745548d41b9f44f5d82e8f2.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-c69a7a5296941a52f15c3c073e65e8eff6516004d0636357f146047789f8f8c1.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-cfcc6970c0b469c4afd37bedfd386def7980f6b7006030d4783723861d0e3a38.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-d0cabd1c74fa04c77a02e99e201e3f3c54b41e9f606db1f18accee33afdddf49.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-d93ce03a186c03668d5eebab2bb4cbc4fc9dd002529e37575d94509b67908c8d.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-defc616ab6e602d87695371761563a023a96a860270a2f2afcdd48087e441dad.json` | +21 | -3 | +18 |
| `apps/labrinth/.sqlx/query-f1441ead59f221901f34d3f7c8e2b27bb020c083c333a1be518827d6df79846e.json` | +21 | -3 | +18 |
| `.agents/skills/figma-mcp/SKILL.md` | +21 | -0 | +21 |
| `apps/frontend/src/pages/admin/copyright-archives.vue` | +21 | -0 | +21 |
| `apps/labrinth/.sqlx/query-42579ab8ccb58b9b2553787327115af8dbb2a85db0affc67eac74cfb48fbaa3e.json` | +21 | -0 | +21 |
| `apps/labrinth/.sqlx/query-500eb2a79f8c8eac49dbfb4181cbad1b653ad58a4ad8242892c461dcd2ba0283.json` | +21 | -0 | +21 |
| `packages/toasty/src/engine/ty.rs` | +21 | -0 | +21 |
| `patches/@vue-email__tailwind@0.2.0.patch` | +21 | -0 | +21 |
| `scripts/seed-db.sh` | +21 | -0 | +21 |
| `apps/frontend/src/locales/no-NO/index.json` | +20 | -221 | -201 |
| `apps/frontend/src/components/ui/dashboard/CreatorTaxFormModal.vue` | +20 | -27 | -7 |
| `apps/frontend/src/middleware/project.global.ts` | +20 | -23 | -3 |
| `apps/frontend/src/components/analytics-dashboard/AnalyticsLoadingBar.vue => packages/ui/src/components/base/PageLoadingBar.vue` | +20 | -10 | +10 |
| `apps/frontend/src/components/ui/Accordion.vue` | +20 | -9 | +11 |
| `packages/muralpay/src/payout.rs` | +20 | -9 | +11 |
| `apps/labrinth/src/routes/v2/users.rs` | +20 | -8 | +12 |
| `apps/labrinth/src/database/postgres_database.rs` | +20 | -6 | +14 |
| `.github/workflows/slash-cmds.yml` | +20 | -0 | +20 |
| `apps/frontend/src/components/project-review/layout/columns.vue` | +20 | -0 | +20 |
| `apps/frontend/src/components/project-review/layout/context.ts` | +20 | -0 | +20 |
| `apps/frontend/src/components/ui/moderation/ModerationFilterCount.vue` | +20 | -0 | +20 |
| `apps/labrinth/.sqlx/query-ca342e3d1b3239c6b71ca9eeeaad0c795d796117eaae567ab88d3a6f879f4b6e.json` | +20 | -0 | +20 |
| `apps/labrinth/src/database/mod.rs` | +20 | -0 | +20 |
| `apps/labrinth/src/routes/internal/moderation/project_flag/mod.rs` | +20 | -0 | +20 |
| `apps/meta-generator/Dockerfile` | +20 | -0 | +20 |
| `apps/meta-generator/src/bin/toasty.rs` | +20 | -0 | +20 |
| `packages/moderation/src/data/nags/permissions.ts` | +20 | -0 | +20 |
| `packages/toasty/src/engine/fold/expr_list.rs` | +20 | -0 | +20 |
| `apps/frontend/src/components/ui/auth/CreateAccount.vue` | +19 | -20 | -1 |
| `packages/xredis/src/pubsub.rs` | +19 | -12 | +7 |
| `apps/labrinth/src/routes/v3/limits.rs` | +19 | -9 | +10 |
| `apps/frontend/src/composables/auth-cookie.ts` | +19 | -0 | +19 |
| `apps/frontend/src/composables/oauth-providers.ts` | +19 | -0 | +19 |
| `apps/frontend/src/plugins/update-game-versions.client.ts` | +19 | -0 | +19 |
| `apps/frontend/src/utils/license-messages.ts` | +19 | -0 | +19 |
| `apps/labrinth/.sqlx/query-a15df2b9e6cdedc9d811d58e9de9d3d134eddae9c5f20bffde64104d7c295076.json` | +19 | -0 | +19 |
| `apps/labrinth/migrations/20261013133423_delete_loader_fields.sql` | +19 | -0 | +19 |
| `apps/labrinth/src/validate/project/moderation.rs` | +19 | -0 | +19 |
| `packages/moderation/src/data/nags/moderation.ts` | +19 | -0 | +19 |
| `packages/toasty/src/engine/fold/expr_record.rs` | +19 | -0 | +19 |
| `packages/toasty/src/engine/simplify/expr_map.rs` | +19 | -0 | +19 |
| `standards/frontend/POPOUT-WINDOWS.md` | +19 | -0 | +19 |
| `apps/labrinth/src/routes/internal/admin.rs` | +18 | -290 | -272 |
| `packages/moderation/src/locales/ms-MY/index.json` | +18 | -96 | -78 |
| `apps/frontend/nuxt.config.ts` | +18 | -51 | -33 |
| `apps/labrinth/src/database/models/mod.rs` | +18 | -27 | -9 |
| `apps/frontend/src/components/ui/OrganizationPageHeader.vue` | +18 | -23 | -5 |
| `apps/frontend/src/components/analytics-dashboard/index.vue` | +18 | -20 | -2 |
| `apps/frontend/src/pages/admin/servers/transfers.vue` | +18 | -18 | +0 |
| `apps/labrinth/tests/moderation_lock.rs` | +18 | -16 | +2 |
| `apps/labrinth/src/util/gotenberg.rs` | +18 | -15 | +3 |
| `apps/frontend/src/pages/dashboard/collections.vue` | +18 | -12 | +6 |
| `apps/frontend/src/providers/creator-withdraw.ts` | +18 | -6 | +12 |
| `.github/workflows/check-generic.yml` | +18 | -5 | +13 |
| `apps/frontend/src/pages/[type]/[project]/settings.vue` | +18 | -5 | +13 |
| `apps/frontend/src/components/project-review/review-panel/re-review-findings-count-badge.vue` | +18 | -0 | +18 |
| `apps/frontend/src/components/ui/auth/AuthCard.vue` | +18 | -0 | +18 |
| `apps/labrinth/.sqlx/query-e026a87aa99897bf75642d2944556634ccf3fd3930356affa3837ffab3e54d7e.json` | +18 | -0 | +18 |
| `packages/serde-binhum/Cargo.toml` | +18 | -0 | +18 |
| `packages/toasty/LICENSE` | +18 | -0 | +18 |
| `packages/toasty/src/stmt/into_insert.rs` | +18 | -0 | +18 |
| `apps/frontend/src/pages/dashboard/revenue/index.vue` | +17 | -37 | -20 |
| `apps/frontend/src/components/ui/banner/RussiaBanner.vue` | +17 | -21 | -4 |
| `apps/frontend/src/components/ui/ConfirmTransferOrgModal.vue` | +17 | -16 | +1 |
| `apps/frontend/src/components/ui/ConfirmTransferProjectModal.vue` | +17 | -16 | +1 |
| `apps/labrinth/src/queue/payouts/flow/tremendous.rs` | +17 | -13 | +4 |
| `apps/labrinth/src/routes/v3/mod.rs` | +17 | -11 | +6 |
| `apps/frontend/src/pages/dashboard/organizations.vue` | +17 | -10 | +7 |
| `apps/labrinth/src/database/models/report_item.rs` | +17 | -8 | +9 |
| `apps/labrinth/.sqlx/{query-5e5fcfa6ac68f296ba5238e8211f8e206473f11fe1796fc2feda15f8d0ee7f41.json => query-f952ab269d0aa1b98bb86b58debfd4ab14cea8575e4a15cf8c1c57e9c1e367a1.json}` | +17 | -4 | +13 |
| `apps/labrinth/src/models/v3/ids.rs` | +17 | -1 | +16 |
| `apps/frontend/src/components/project-review/layout/center.vue` | +17 | -0 | +17 |
| `apps/frontend/src/components/project-review/layout/types.ts` | +17 | -0 | +17 |
| `apps/labrinth/.sqlx/query-034efaedb02e28d7e3a48f474f3c2145a8fb9183e4e3b6d82f705468e50b8214.json` | +17 | -0 | +17 |
| `apps/labrinth/.sqlx/query-7bd11bb105e2f3072160b6ce7349a71fc88f9e779f8d84be372430269c2b06c3.json` | +17 | -0 | +17 |
| `apps/labrinth/.sqlx/query-94c9cdc82a131b9053fe33c7d32acfcbd4acb90d5c1bb4c8807c95728f42359b.json` | +17 | -0 | +17 |
| `apps/labrinth/.sqlx/query-bcfe1a5dc34a9f65e2a8de9b1b00ae5a1ffad6e9af8e0435180f743bcbfb2a18.json` | +17 | -0 | +17 |
| `apps/labrinth/.sqlx/query-ca976dee555cef5affd47c5ca69179c9862e760eb5ebb3951d0546f59e46a2fb.json` | +17 | -0 | +17 |
| `apps/labrinth/.sqlx/query-fe94b8e26665ba77421fdb4d436d9a40ea223bf3407fb1f84b5263198f67c32b.json` | +17 | -0 | +17 |
| `packages/minecraft-meta-model/Cargo.toml` | +17 | -0 | +17 |
| `packages/minecraft-meta-model/src/upstream/neoforge.rs` | +17 | -0 | +17 |
| `packages/toasty/src/engine/simplify/expr_exists.rs` | +17 | -0 | +17 |
| `packages/toasty/src/engine/simplify/tests.rs` | +17 | -0 | +17 |
| `apps/frontend/src/server/middleware/site-url.ts` | +16 | -16 | +0 |
| `apps/frontend/src/middleware/auth.ts` | +16 | -11 | +5 |
| `apps/frontend/src/components/ui/report/ReportsList.vue` | +16 | -3 | +13 |
| `apps/labrinth/.sqlx/query-34fcb1b5ff6d29fbf4e617cdde9a296e9312aec9ff074dd39a83ee1ccb7678ff.json` | +16 | -3 | +13 |
| `apps/labrinth/.sqlx/query-4838777a8ef4371f4f5bb4f4f038bb6d041455f0849a3972a5418d75165ae9c7.json` | +16 | -3 | +13 |
| `apps/labrinth/src/api_v2_description.md` | +16 | -3 | +13 |
| `.gitignore` | +16 | -2 | +14 |
| `apps/frontend/src/helpers/infer/version-ranges.ts` | +16 | -1 | +15 |
| `apps/docs/src/content/docs/contributing/minecraft-meta.md` | +16 | -0 | +16 |
| `apps/labrinth/.sqlx/query-178b4a10ccacb4cd512d5fe3042bd0830ef7acc3a3bd1fed4d03a82ca5e8aac3.json` | +16 | -0 | +16 |
| `apps/labrinth/.sqlx/query-423e54060fb4bc548ac6a5d4f01e142f355db0252ff85de40b0052f6a4109bbe.json` | +16 | -0 | +16 |
| `apps/labrinth/.sqlx/query-67bb142029832e4b808ab7dbfc4dfc5a202dcde5c43090e0eb0bd9e1730e3f7f.json` | +16 | -0 | +16 |
| `apps/labrinth/.sqlx/query-731d2b9c961ad15777025c2f06d59a25e34c91b2719118e3a72823de73fb927a.json` | +16 | -0 | +16 |
| `apps/labrinth/.sqlx/query-800109f073b405e797a1bab23dcc0ebff8e7f21216c729e6bb1ac59e96168ca4.json` | +16 | -0 | +16 |
| `apps/labrinth/.sqlx/query-8cffb5d575fd7721a71084d692ae79d2cb1ec93f66093ada746313e7b6435146.json` | +16 | -0 | +16 |
| `apps/labrinth/.sqlx/query-e05063b59efc9892796844b8c162bbcbe050a65128b3c89346510bde79d43487.json` | +16 | -0 | +16 |
| `apps/labrinth/.sqlx/query-e314cbc3c29bb39d9c94d7cd8a4ebb03dd4ca3b667a5672f429ad85ea1160745.json` | +16 | -0 | +16 |
| `apps/labrinth/src/test/mod.rs` | +16 | -0 | +16 |
| `apps/labrinth/src/validate/project/permissions.rs` | +16 | -0 | +16 |
| `packages/moderation/src/data/nags/icon.ts` | +16 | -0 | +16 |
| `packages/toasty/build.rs` | +16 | -0 | +16 |
| `packages/toasty/src/migration.rs` | +16 | -0 | +16 |
| `apps/frontend/src/pages/moderation/global-traces/[key].vue` | +15 | -22 | -7 |
| `apps/frontend/src/components/ui/dashboard/RevenueTransaction.vue` | +15 | -17 | -2 |
| `apps/labrinth/src/routes/debug/pprof.rs` | +15 | -11 | +4 |
| `apps/labrinth/src/routes/internal/blocked_users.rs` | +15 | -10 | +5 |
| `apps/labrinth/src/models/exp/component.rs` | +15 | -9 | +6 |
| `apps/labrinth/src/models/v3/teams.rs` | +15 | -8 | +7 |
| `apps/labrinth/src/auth/oauth/mod.rs` | +15 | -7 | +8 |
| `apps/labrinth/tests/scopes.rs` | +15 | -5 | +10 |
| `apps/frontend/src/composables/user.js` | +15 | -4 | +11 |
| `.idea/code.iml` | +15 | -2 | +13 |
| `apps/labrinth/src/models/v2/search.rs` | +15 | -1 | +14 |
| `apps/frontend/src/components/project-review/review-panel/findings-count-badge.vue` | +15 | -0 | +15 |
| `apps/frontend/src/components/ui/project-settings/disclosures/messages.ts` | +15 | -0 | +15 |
| `apps/frontend/src/pages/settings/moderation/keybinds.vue` | +15 | -0 | +15 |
| `apps/frontend/src/pages/settings/social.vue` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-140bcf99ddc0edccdba4e6f7969be662b2369714104184cac8d29f645073d06c.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-26144040271adbbbc4101bb0b8cd09c43e58c09285e56f5128482204a3b83a61.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-3145f80885ee73f4c57d19c0cd3703f1139658c3bb16a926a5c805669b11c54a.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-41be620bf2da4c4edb962a19f1c4a0de8056a2a08498bd66f1c0f30d2aff68c3.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-4c8bbeb507e28b1f6418429c7d676d39e66b4cf70fce3f5c79a8204b30150248.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-732d5c5eb966a38218f6dcfd6a150b84cf002d82233a042c005ba049849d6cb5.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-86f062b5801e9a7e62ab6760e13327713f6116c827a39d451db32804c10e464a.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-8d75fb4aa2c9f79ed7054ac4b63090e66bfc8fe6679e49c34a30d3b0343ecf9a.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-96f8c4ee1f18a0b02fe8545245e45117a1b551bf6c4a6ef98add8722ff9e9a73.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-9f7ff2549578c7664141fab64904161f50375fbd420c1c2c09d0a5c6d58e59b1.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-a34c946ec03bc8edc25d72b40e154dc39b81f087a1526940731bd98a406f3171.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-b301f61d9e57ba351cc12f47066823cd02c215c4b219859724928ebdb99e493f.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-c44139a78305a398294dfeed4c517554edd5970b2decefaa27784d18239e15df.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-e24ca588e17ef86c9e49982e06da925c3c153c1d60b56acf20b051522b4974ea.json` | +15 | -0 | +15 |
| `apps/labrinth/.sqlx/query-ea65f977e55e7d974162fc4dabf636e53a8d55578ce61c364626bd5bc3341519.json` | +15 | -0 | +15 |
| `apps/meta-generator/src/export/fabric.rs` | +15 | -0 | +15 |
| `apps/meta-generator/src/export/quilt.rs` | +15 | -0 | +15 |
| `packages/toasty/src/engine/fold/expr_intersects.rs` | +15 | -0 | +15 |
| `packages/toasty/src/engine/fold/expr_is_superset.rs` | +15 | -0 | +15 |
| `apps/frontend/src/components/ui/admin/AdminBillingChargeCard.vue` | +14 | -20 | -6 |
| `apps/labrinth/tests/v2/tags.rs` | +14 | -18 | -4 |
| `packages/moderation/src/index.ts` | +14 | -16 | -2 |
| `apps/frontend/src/components/ui/banner/GeneratedStateErrorsBanner.vue` | +14 | -13 | +1 |
| `apps/frontend/src/helpers/api.ts` | +14 | -13 | +1 |
| `apps/labrinth/src/database/models/oauth_client_authorization_item.rs` | +14 | -11 | +3 |
| `apps/frontend/src/services/{moderation-queue-storage.ts => moderation/queue-storage.ts}` | +14 | -5 | +9 |
| `.github/workflows/i18n-push.yml` | +14 | -4 | +10 |
| `apps/labrinth/.sqlx/query-043f8c91cc63fefaf56b4d59f1b46addf63c85056d9bc47f1f7a4eba86b914cd.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-262070fb8ef00ba6e7c7e7b3b5262e959448892945bf56117ba74446808cea76.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-31c1a2872410a5834e9995ad73cdc1cdeda4f3386e385dd66bec5be2aaa75b5b.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-424b975139004d2854d9365ef950984dd1a65e333bb80924b5883df5e7d3cad2.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-683e186dc086ef21d2f82c0d427fcee16c613fb93ea74d6eb0da684363ca7b13.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-6b881555e610ddc6796cdcbfd2de26e68b10522d0f1df3f006d58f6b72be9911.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-80d8a5b72bf5381cb228a67d2228c014bd29995af8409ea66155820617f7172a.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-98e3a6418947b037d45bf3b9b1b24ee0fb3c8b499b8f794c151e0c655b8f9365.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-a6422c468cf5121b44ceb33f7cf90c3aebf59dfdbff277533e507ae3ef08c652.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-cc1f2f568a0ba1d285a95fd9b6e3b118a0eaa26e2851bcc3f1920ae0140b48ae.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-ce9b408d416b4782ad501e14cb1ff006964818e81855bb299b269ffaa4c3f7fa.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-e425e8fce0571388d90cbe861223e47d858deca66530ffdba4d0eac3aeac1433.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-e88ab785893c4ea26e633eef766e7259623eb4323337a480d99f5448310e65eb.json` | +14 | -2 | +12 |
| `apps/labrinth/.sqlx/query-f3da0156702de4b91b6cf3cb4c34c38807b2594efab47312066c71b85897fec5.json` | +14 | -2 | +12 |
| `apps/frontend/src/pages/settings/profile.vue` | +14 | -1 | +13 |
| `.prettierignore` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-0a1106008e49501cc33f418974c0dce39f0d8deaca7775e9d5ff8f0d41a044b0.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-11769eb1c8764857579505a52cd9ab18ca959bce216193d8c1aa7cb61d9c1ffc.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-1697315d3414e911c9be30fa16164f884d1941120499ba076c7393c942131848.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-30c9f1b529c782e4bbc4e7e5fec4db7b5b2914f4e34546df387ab1a3a2bd5eec.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-325c48f77ec92f11c104c5c4353c04dd48751a393877b9923e047eef5bb1d9e4.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-50a5f3a116ebe5cf88452a9aac89f73135491f170e3d619a93144b36ef429705.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-5d7d7e33c2952199225d7b93f5a74f3436ba18aa24e6ef1840becbf236447fd6.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-6f23a7cd9f7d0ff70d63bb58228042cf53c2e26c050205a52a147c500fad6a97.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-72dddc5476dc73d178ce0eeb238aa71f1cce88f329617f3ac3f887188d242db5.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-7a90dee627fc9b2e2c7522d7822be104bb704b941e4f3b9be82a4629ff7c8983.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-7db7de3b3fd7c028714720cce6a93fe1b02540fe272f12d038e7fe592f21c11e.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-91dafadcd637b3f8bfc78f0ea06b8a2a0a0d0d37636e98191e2a9d7453686391.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-99a623492d62c03e0c9f4dfe5358d4c2c10d4c95bdc084a9e87288b87d37fd1a.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-a0cac63d98cc6b5617e5acf3c3b70330d57b8ce09ff311553dc2be793f47c0c1.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-a0e896f1b339936e7477e9bf5a265db82a0bd0a743414520410bcc75fb82a1e3.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-ab87c1771628979a051e4b30cd6afa32576d95e5861cc857276e099b18a5e1f4.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-ad304be193a1e7846c0f09fc8cce1925a06f3445113c91a56498ae78b7e51d06.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-b1051b1a545a7ca86b4fb35ea4347017b98bc1e80321a112fa937179b0d571d6.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-b69a37a0372af343f6e360ef1336b5421cffbf6ea0ed9548a5eba2ccbe53657e.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-c2cc000527f4a47c7d7f44c2245e4160a6e456f022a4f88c8e409f0441a30400.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-e15c4034543482a2cfaafc704d31d605812c8c810cf8b2ded413677d22598a50.json` | +14 | -0 | +14 |
| `apps/labrinth/.sqlx/query-e8b537da45864ca001d74485a118b6ac860ceece6a3cd45ef26860cd78737dad.json` | +14 | -0 | +14 |
| `apps/labrinth/migrations/20261007120000_thread_issue_facet_flags.sql` | +14 | -0 | +14 |
| `apps/labrinth/src/validate/project/icon.rs` | +14 | -0 | +14 |
| `packages/toasty/src/engine/fold/tests.rs` | +14 | -0 | +14 |
| `apps/labrinth/fixtures/dummy_data.sql` | +13 | -51 | -38 |
| `apps/frontend/src/components/analytics-dashboard/analytics-chart/analytics-chart-header/AnalyticsChartControls.vue` | +13 | -50 | -37 |
| `apps/frontend/src/components/ui/ProjectDownloadModal/InstallWithModrinthApp.vue` | +13 | -13 | +0 |
| `apps/frontend/src/pages/news/index.vue` | +13 | -12 | +1 |
| `apps/labrinth/tests/tags.rs` | +13 | -10 | +3 |
| `apps/frontend/src/components/ui/NewsletterButton.vue` | +13 | -9 | +4 |
| `apps/labrinth/src/database/models/notifications_deliveries_item.rs` | +13 | -9 | +4 |
| `apps/labrinth/src/database/models/payout_item.rs` | +13 | -8 | +5 |
| `packages/neverbounce/src/lib.rs` | +13 | -8 | +5 |
| `apps/labrinth/src/routes/v3/analytics_get/metrics/project_revenue.rs` | +13 | -5 | +8 |
| `apps/frontend/src/pages/settings.vue` | +13 | -4 | +9 |
| `apps/labrinth/.sqlx/query-c2e40b00e2764be89a162feb1f1cc927e873e51a0d3b6e3e142efa3ba9e0e76f.json` | +13 | -4 | +9 |
| `apps/frontend/src/components/project-review/layout/empty-popout.vue` | +13 | -0 | +13 |
| `apps/frontend/src/components/project-review/layout/labels.ts` | +13 | -0 | +13 |
| `apps/frontend/src/components/ui/auth/screens/SignInScreen.vue` | +13 | -0 | +13 |
| `apps/frontend/src/components/ui/project-settings/disclosures/index.ts` | +13 | -0 | +13 |
| `apps/frontend/src/public/favicon-light-review.svg` | +13 | -0 | +13 |
| `apps/frontend/src/public/favicon-review.svg` | +13 | -0 | +13 |
| `apps/frontend/src/public/project-review-popout.html` | +13 | -0 | +13 |
| `apps/frontend/src/server/plugins/json-logging.ts` | +13 | -0 | +13 |
| `apps/frontend/src/pages/dashboard/revenue/transfers.vue` | +12 | -14 | -2 |
| `.github/instructions/i18n-convert.instructions.md` | +12 | -12 | +0 |
| `apps/frontend/src/components/ui/create/CreateLimitAlert.vue` | +12 | -11 | +1 |
| `apps/frontend/src/providers/analytics/analytics-data-utils.ts` | +12 | -11 | +1 |
| `apps/frontend/src/pages/[type]/[project]/settings/environment.vue` | +12 | -9 | +3 |
| `apps/labrinth/src/queue/payouts/flow/mod.rs` | +12 | -8 | +4 |
| `apps/labrinth/src/auth/oauth/errors.rs` | +12 | -7 | +5 |
| `.github/workflows/check-rust.yml` | +12 | -4 | +8 |
| `apps/labrinth/.sqlx/{query-f2054ae7dcc89b21ed6b2f04526de1e7cddd68ac956143bef994104280a8dc07.json => query-4c6e9aa4cb6b394072b52dd4d4f46aa4bbb5dad689cbc0567fb65c1d791fbc83.json}` | +12 | -4 | +8 |
| `.github/workflows/i18n-pull.yml` | +12 | -3 | +9 |
| `apps/frontend/src/pages/settings/moderation/index.vue` | +12 | -3 | +9 |
| `apps/labrinth/src/routes/v3/analytics_get/metrics/project_playtime.rs` | +12 | -3 | +9 |
| `apps/labrinth/src/routes/v3/analytics_get/metrics/project_views.rs` | +12 | -3 | +9 |
| `apps/frontend/src/plugins/i18n.ts` | +12 | -2 | +10 |
| `apps/frontend/src/components/project-review/layout/controls/left-control.vue` | +12 | -0 | +12 |
| `apps/frontend/src/components/project-review/layout/controls/right-control.vue` | +12 | -0 | +12 |
| `apps/frontend/src/server/middleware/served-by.ts` | +12 | -0 | +12 |
| `apps/labrinth/.sqlx/query-20a88febcaf673264ff7f00a11848f97f334779cd871caa93a6de25c6c871e61.json` | +12 | -0 | +12 |
| `apps/labrinth/.sqlx/query-62d548639ed397f3619a8c3a4503f472fceb6ee0e120b511c1ed64cb200e0e9c.json` | +12 | -0 | +12 |
| `apps/labrinth/.sqlx/query-6961d60deb320868179e48ab146145bba6ea033d4236be8b3b5e0a4a310c7fee.json` | +12 | -0 | +12 |
| `apps/labrinth/.sqlx/query-70c0efa5f4cf84030531d2f7a75790d37660394cbf68debe0efb1ad965034cd0.json` | +12 | -0 | +12 |
| `apps/labrinth/.sqlx/query-820810b83ce47f32bf5b0dc20e5fc3223f66e83a2b5f6efbf10eec3a927f31b2.json` | +12 | -0 | +12 |
| `apps/labrinth/.sqlx/query-e67fda05dacea7a0b6290e8b69932ad27e5a0dd128af9273d1d6179e60f9ea0b.json` | +12 | -0 | +12 |
| `packages/moderation/src/data/issues/component-builders/priority.ts` | +12 | -0 | +12 |
| `packages/moderation/src/data/messages/checklist/messages/rules/ai-generated-fork.md` | +12 | -0 | +12 |
| `apps/frontend/src/components/ui/moderation/GlobalDetailLocalTraceCard.vue` | +11 | -25 | -14 |
| `apps/frontend/src/components/ui/project-settings/ServerCompatibilityModal/stages/UploadCustomModpack.vue` | +11 | -18 | -7 |
| `apps/frontend/src/server/utils/api-client.ts` | +11 | -12 | -1 |
| `apps/labrinth/src/util/ip.rs` | +11 | -12 | -1 |
| `apps/labrinth/src/queue/analytics/cache.rs` | +11 | -11 | +0 |
| `apps/frontend/src/components/analytics-dashboard/stat-cards/StatCards.vue` | +11 | -7 | +4 |
| `apps/frontend/src/components/ui/banner/TaxIdMismatchBanner.vue` | +11 | -7 | +4 |
| `apps/labrinth/src/database/models/users_notifications_preferences_item.rs` | +11 | -7 | +4 |
| `packages/async-minecraft-ping/src/server.rs` | +11 | -5 | +6 |
| `packages/moderation/src/handles/settings.ts` | +11 | -5 | +6 |
| `apps/labrinth/.sqlx/query-5e6c981d0f6b42ee926f59dbe3e42fa9a2351eab68ddacbd91aa3cdc9c5cff7a.json` | +11 | -3 | +8 |
| `apps/frontend/src/layouts/empty.vue` | +11 | -1 | +10 |
| `apps/frontend/src/components/project-review/project-info/type-labels.ts` | +11 | -0 | +11 |
| `apps/frontend/src/components/project-review/tech-review/source-status.ts` | +11 | -0 | +11 |
| `apps/frontend/src/components/ui/moderation/settings/ModerationTechReview.vue` | +11 | -0 | +11 |
| `apps/frontend/src/components/ui/project-issue-card/filled-check-icon.vue` | +11 | -0 | +11 |
| `apps/frontend/src/components/ui/thread/ThreadSummary.vue` | +11 | -0 | +11 |
| `apps/labrinth/migrations/20260803120000_delphi_detail_verdict_timestamps.sql` | +11 | -0 | +11 |
| `apps/labrinth/migrations/20261104143023_copyright_archives_db.sql` | +11 | -0 | +11 |
| `apps/meta-generator/toasty/history.toml` | +11 | -0 | +11 |
| `packages/minecraft-meta-manifest/src/util/mod.rs` | +11 | -0 | +11 |
| `apps/labrinth/.idea/labrinth.iml` | +10 | -10 | +0 |
| `apps/frontend/src/composables/fetch.js` | +10 | -9 | +1 |
| `apps/frontend/src/components/ui/servers/marketing/MedalPlanPromotion.vue` | +10 | -8 | +2 |
| `apps/frontend/src/pages/hosting/manage/index.vue` | +10 | -8 | +2 |
| `apps/labrinth/.idea/modules.xml` | +10 | -7 | +3 |
| `apps/frontend/package.json` | +10 | -5 | +5 |
| `apps/labrinth/src/routes/v2/reports.rs` | +10 | -4 | +6 |
| `apps/labrinth/src/validate/shader.rs` | +10 | -4 | +6 |
| `apps/frontend/src/components/ui/project-settings/ServerCompatibilityModal/ServerCompatibilityModal.vue` | +10 | -3 | +7 |
| `apps/labrinth/src/routes/v3/analytics_get/facets/mod.rs` | +10 | -3 | +7 |
| `apps/labrinth/.sqlx/query-9369f0659c5fbd08463923a9b2bba49f4963315fd7667c6db96e6153e54a2fd2.json` | +10 | -2 | +8 |
| `apps/frontend/src/composables/project-settings-head.ts` | +10 | -0 | +10 |
| `packages/moderation/src/types/review.ts` | +10 | -0 | +10 |
| `apps/frontend/src/components/ui/ProjectMemberHeader.vue` | +9 | -13 | -4 |
| `apps/frontend/src/pages/dashboard/notifications.vue` | +9 | -13 | -4 |
| `apps/frontend/src/components/ui/dashboard/RevenueInputField.vue` | +9 | -11 | -2 |
| `apps/labrinth/src/models/v3/moderation_notes.rs` | +9 | -11 | -2 |
| `apps/frontend/src/components/ui/banner/VerifyEmailBanner.vue` | +9 | -10 | -1 |
| `apps/labrinth/src/util/tags.rs` | +9 | -9 | +0 |
| `apps/frontend/src/pages/settings/flags.vue` | +9 | -7 | +2 |
| `apps/labrinth/src/database/models/oauth_token_item.rs` | +9 | -6 | +3 |
| `apps/labrinth/AGENTS.md` | +9 | -5 | +4 |
| `apps/labrinth/src/models/v2/threads.rs` | +9 | -4 | +5 |
| `apps/labrinth/.sqlx/{query-e3c356bd41074ba4b3474dfab5cc0349636abea5b21faf5fc18d9f69fd21db1d.json => query-6fa83172261e64445f2fa18d2c98eb68f2617f6f57a31edda36c2f861e7da7f7.json}` | +9 | -3 | +6 |
| `apps/labrinth/src/models/exp/base.rs` | +9 | -3 | +6 |
| `apps/labrinth/.sqlx/query-2a1ff72f76182befb81169989290bfadc8a9707c623f20cd15264ef81b90141f.json` | +9 | -2 | +7 |
| `apps/labrinth/.sqlx/query-58fbda9daed27c5c466849a944ab3df193679cef17e8588ac3be79978b60bdab.json` | +9 | -2 | +7 |
| `apps/labrinth/.sqlx/query-652a5765bda0b78034a291e382a063126529d91f308cbafed2c6e635a3013b30.json` | +9 | -2 | +7 |
| `apps/labrinth/.sqlx/query-6e4ff5010b19890e26867611a243a308fb32f7439a18c83d1e16d3e537a43e7d.json` | +9 | -2 | +7 |
| `apps/frontend/COPYING.md` | +9 | -0 | +9 |
| `apps/frontend/src/components/analytics-dashboard/query-builder/TimeframePicker.vue` | +9 | -0 | +9 |
| `apps/frontend/src/components/ui/moderation/ModerationQueueSkeleton.vue` | +9 | -0 | +9 |
| `apps/frontend/src/composables/visitor-user-agent.ts` | +9 | -0 | +9 |
| `apps/frontend/src/pages/admin/index.vue` | +9 | -0 | +9 |
| `apps/labrinth/migrations/20260730120000_project_disclosures.sql` | +9 | -0 | +9 |
| `apps/labrinth/migrations/20260803130000_archived-status-to-disclosure.sql` | +9 | -0 | +9 |
| `apps/labrinth/migrations/20260916120000_version_limits.sql` | +9 | -0 | +9 |
| `apps/labrinth/src/util/mod.rs` | +9 | -0 | +9 |
| `apps/meta-generator/src/util/mod.rs` | +9 | -0 | +9 |
| `packages/moderation/src/data/messages/checklist/messages/icon/flashing.md` | +9 | -0 | +9 |
| `packages/toasty/src/stmt/list.rs` | +9 | -0 | +9 |
| `scripts/reset-db.sh` | +9 | -0 | +9 |
| `apps/frontend/src/composables/country.ts` | +8 | -41 | -33 |
| `apps/frontend/src/components/ui/banner/StagingBanner.vue` | +8 | -12 | -4 |
| `apps/frontend/src/components/ui/dashboard/withdraw-stages/MuralpayDetailsStage.vue` | +8 | -9 | -1 |
| `apps/labrinth/src/routes/internal/gotenberg.rs` | +8 | -8 | +0 |
| `apps/labrinth/src/routes/internal/moderation/ownership.rs` | +8 | -8 | +0 |
| `apps/frontend/src/components/ui/banner/PreviewBanner.vue` | +8 | -6 | +2 |
| `apps/labrinth/src/test/api_common/models.rs` | +8 | -6 | +2 |
| `apps/labrinth/src/database/models/products_tax_identifier_item.rs` | +8 | -4 | +4 |
| `apps/labrinth/src/validate/forge.rs` | +8 | -4 | +4 |
| `apps/labrinth/src/routes/internal/search.rs` | +8 | -2 | +6 |
| `apps/labrinth/src/routes/v2/notifications.rs` | +8 | -2 | +6 |
| `apps/labrinth/src/models/v3/reports.rs` | +8 | -1 | +7 |
| `apps/frontend/src/server/plugins/error-handling.ts` | +8 | -0 | +8 |
| `apps/labrinth/migrations/20261002120000_user_restrictions.sql` | +8 | -0 | +8 |
| `packages/moderation/src/data/messages/checklist/messages/rules/ai-generated.md` | +8 | -0 | +8 |
| `apps/labrinth/src/queue/payouts/mural.rs` | +7 | -689 | -682 |
| `apps/labrinth/src/routes/v3/analytics_event.rs` | +7 | -188 | -181 |
| `apps/labrinth/src/test/api_v3/project.rs` | +7 | -77 | -70 |
| `apps/frontend/src/components/analytics-dashboard/analytics-chart/analytics-chart-header/AnalyticsChartRenderLimitModal.vue` | +7 | -11 | -4 |
| `apps/frontend/src/templates/emails/shared/StyledEmail.vue` | +7 | -7 | +0 |
| `apps/frontend/src/components/ui/moderation/BatchScanProgressAlert.vue` | +7 | -4 | +3 |
| `apps/labrinth/src/routes/internal/billing/update_subscriptions.rs` | +7 | -4 | +3 |
| `scripts/run.mjs` | +7 | -4 | +3 |
| `apps/labrinth/.sqlx/query-08baa3d4e15821d791a1981a6abf653991dcc0901cea49156cd202d10ed2968c.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-147e143aaaff82c71b89daddcc8805a0874d1c5ad8469dd83133ac771b86ea4e.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-147f31c59219c5485531914897618427375b203777a68fd6ece1a50feaf41df9.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-164e5168aabe47d64f99ea851392c9d8479022cff360a610f185c342a24e88d8.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-1ca9b7c343ccdc4b0ac66c67d1b456440d1a4d687235c28d71bec7aea7bff6e7.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-1d356243ac743720af11e6a49d17148618caa3be7cf33bc0859e51b06eede6e9.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-220e59ae72edef546e3c7682ae91336bfba3e4230add1543910d80e846e0ad95.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-25131559cb73a088000ab6379a769233440ade6c7511542da410065190d203fc.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-26c8f1dbb233bfcdc555344e9d41525ed4f616d17bb3aa76430e95492caa5c74.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-2d68489b978c7a19bbea6a9736d23ca253f4038c0e3e060720d669825073b242.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-2db59a4a696bb287f8df30c0605c157de8cfe1b140c73869e0388605fa2389f3.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-2f883a2641f3276be6e57f7fcce0f1c7cc2ba03e09094750dc501df45d8421d5.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-304aaf99f8909f8315b57fb42b4320de66e7abb2fe1e7bdd19d8c4fd7d5b06be.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-33f26ce7e262d7c5707d05fe926390683636bbde53a51ee61fa18ef49cea8c3a.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-34354792d062d1d4e4d80d28c1bbc3c9b0abe0c6fb03e0387f102903d2b397b5.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-365d51d5c56e9420618bd23ec2f0624cb261a1aeb1f929277fa063d730c2d99a.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-3bf93aa9204bc5c52441e0a3789aeaae55206a459299c2e63cc303d2a7615588.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-3eacabccb1da975ceba03932880681c39ef3190c365e292c49dfe4acd7671395.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-4c20de487460718c8c523fce28716900f5195d12397eba09a3c437d194ff2b2e.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-505543e3e6aa69a9b9d4ee50938a305e86949fefc8ba11f4b10992fa507d136c.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-54f62537bf546f8ad8185357a8294b6dd666f2e27e192937b82f25895e9bc975.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-5944eb30a2bc0381c4d15eb1cf6ccf6e146a54381f2da8ab224960430e951976.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-5a86ade76259aafdd5b778e5b1909e1653c4442d9ace4105dd18aa5333c52aa2.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-5c3b340d278c356b6bc2cd7110e5093a7d1ad982ae0f468f8fff7c54e4e6603a.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-5d0b9862547d0920a5fd5ccc3460c6bf28bc7c0b1b832274ada6ce5d48b705a9.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-5dd9503c98266d44dfef73dda81f0051789280b78d1b0fb4de509ac6ccfcb86a.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-5ee2dc5cda9bfc0395da5a4ebf234093e9b8135db5e4a0258b00fa16fb825faa.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-66f890fcf2761869e5580c82ea5054c8e5ce839fb4a6c2d94b9621b57cb0e02c.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-67d021f0776276081d3c50ca97afa6b78b98860bf929009e845e9c00a192e3b5.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-683e08f3b71aca0d004ebf83a9e6b7b0b30291d595e5ae9f7e0fd38d347c3f74.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-68619337ef34b588af21a40e5a60b54ce3a1dad45fb50bbc24a3ea34d2506578.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-68968755bd5eacce9009d1d873d08ef679e6638e57e4711c2c215f32e691d856.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-6fac7682527a4a9dc34e121e8b7c356cb8fe1d0ff1f9a19d29937721acaa8842.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-71abd207410d123f9a50345ddcddee335fea0d0cc6f28762713ee01a36aee8a0.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-752eb66451b57e9595b8a1671b1f98465ddb903a57d566de9e472b0b78ad2d39.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-75a860ca8087536a9fcf932846341c8bd322d314231bb8acac124d1cea93270b.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-78f66d65d665210fd8334d2e1e8a793ce8128f7d6b53b3b408b030bfee4b3841.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-7af44414304c8be404d32daa3cadf99fc4ecf97b74aeb5d39c890b0f35a51f96.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-7c88d4f3a4342676773ae0c90ec17703fe59b218c851aaee02ba89f30385a315.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-889a4f79b7031436b3ed31d1005dc9b378ca9c97a128366cae97649503d5dfdf.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-8a67a27f45a743f8679ec6021ef125c242cb339db8914afcc3e2c90b0c307053.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-8f74918aa923e516b6b2967b7d1afbd02c8bde5466d22ad60ad735f8358cbf04.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-96ebe21d1430779e88dcaf8872a8c939b3889f91df9a0e404d4c63d466869fe5.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-9cabb8fd373e6ebf76e6d6a6711e83b71b766d64e05cecbfab58194eff89ec08.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-a29d71466a0842f634d0a068a45951273c087bc112a9848e9bdda37c7fe61747.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-a3e25b24e1364fb6cecd33797923b24948050c0974bc267d938f05c893beed00.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-a47f1d4140d9b93d99934c0b2af0ab0ae9119509d6fc72760e5f0390bfe40543.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-a68a8b6e1fb06fac7021657120e8446067fcc40dc1cf7f75670fdf2486b19f41.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-a911bd1b5d19d305e5dae51941c169cba3afed4b6c7d9b99fc2d6a0db853cc5c.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-aaec67a66b58dec36339c14000b319aed1b0ebb1324fc85e34d14c6430c26657.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-af770d434cbfc6bb73239a8af03f5cde101fa7cfd35f550973a77bb40e46cfe1.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-afca60d223bee04c7e4bdfa6a4f2771f9b9c5b3fce475085e1482d751bbc7675.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-b782ed64e0df1e83623c8a8e55c00716f5338c85b6dfbb15c3465ff0cec339a7.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-bfc67441eb246ac6b155db36919a7a62e19e0dd0c87916e761175ec909add15b.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-c03c8c00fe93569d0f464b7a058a903d9b3bbd09fc7f70136c3c09e1c15a9062.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-c308d4eb45008d0ff9f2cbc955e06268bc67eb546f9a14354fb668a0b2d2a78a.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-c56dd77e35bf5372cd35ca981d248738b55f39d74428ed7d0c5ca2957a656eb6.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-c8ae8b814a1877a5fd3919a87ad41ed4ac11e74f3640594939fd964ee7bf75c0.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-c8fde56e5d03eda085519b4407768de7ddf48cae18ce7138a97e8e8fba967e15.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-d1566672369ea22cb1f638f073f8e3fb467b354351ae71c67941323749ec9bcd.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-d446d0fe439ea6d8ea7df14419955d93660afa7b634cb7b5edb77c277d89e986.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-e01fc27d68a5c41a56700508633881813c2bdb753e1afa5ca6072ca2b04c09d5.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-e3235e872f98eb85d3eb4a2518fb9dc88049ce62362bfd02623e9b49ac2e9fed.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-e4b58fe6e5d19ded48ab9e457b4e96fb51c8f74a7532bb9ab2e7a945b95bbe78.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-e4dbbb18adfd748ab7659462f940a5d1741a16971b01662b9281eb5720e109b1.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-e60ea75112db37d3e73812e21b1907716e4762e06aa883af878e3be82e3f87d3.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-e89c5b87467dc019925f58ec789e15599d0f6121c41a4224746cfe2fde41ab60.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-ed47f363296ef7f8b3a8bedfd8108ca692811be1b9dce4a89ad151a6932e44c5.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-ee2bca5618c3974147a4541bac1b2d8ca2c4a930769c11e10f6a97e3cac6ee2e.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-ee375e658423156a758cc372400961f627fa5a620a3f61e37ec09fee1d7bb4e3.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-f6432d7a3c67e058c0e9da42f23ea29fa063b416c18dc857132127db95ff17f3.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-f775506213dbf4bf0ee05fd53c693412e3baae64b6dc0aead8082059f16755bc.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-f8ede4a0cd843e8f5622d6e0fb26df14fbc3a47b17c4d628a1bb21cff387238e.json` | +7 | -1 | +6 |
| `apps/labrinth/.sqlx/query-ffb5c12a0af95670946839a2f17247fc27601850a7b74b92863b740efbf794c9.json` | +7 | -1 | +6 |
| `packages/moderation/tsconfig.json` | +7 | -1 | +6 |
| `apps/frontend/src/components/ui/project-settings/disclosures/draft-context.ts` | +7 | -0 | +7 |
| `apps/frontend/src/pages/auth/reauthenticate.vue` | +7 | -0 | +7 |
| `apps/frontend/src/plugins/theme/theme-settings.ts` | +7 | -0 | +7 |
| `apps/labrinth/migrations/20260917120000_raise_versions_per_day_limit.sql` | +7 | -0 | +7 |
| `apps/labrinth/migrations/20260922120000_project_redirects.sql` | +7 | -0 | +7 |
| `packages/minecraft-meta-manifest/src/lib.rs` | +7 | -0 | +7 |
| `packages/moderation/src/data/messages/checklist/messages/permissions/excessive-externals.md` | +7 | -0 | +7 |
| `packages/toasty/proptest-regressions/engine/fold/tests/prop_idempotence.txt` | +7 | -0 | +7 |
| `.github/workflows/changelog-comment.yml` | +6 | -51 | -45 |
| `packages/sqlx-tracing/Cargo.toml` | +6 | -11 | -5 |
| `apps/frontend/src/components/ui/AuthorizationCard.vue` | +6 | -8 | -2 |
| `apps/labrinth/src/routes/debug/mod.rs` | +6 | -6 | +0 |
| `apps/labrinth/src/util/tiltify.rs` | +6 | -6 | +0 |
| `apps/frontend/src/providers/setup/auth.ts` | +6 | -5 | +1 |
| `apps/labrinth/.sqlx/{query-c3598ed9f64f7151b83d47a15fabfdcf015bda1b3c0a7f2358c7f284feb532c3.json => query-0082cce2f6ee34b338fa1dcd2143a35adc01109b87eedd245ba90b38f96bb972.json}` | +6 | -4 | +2 |
| `apps/labrinth/src/routes/v2/statistics.rs` | +6 | -4 | +2 |
| `apps/labrinth/.sqlx/query-2fb4c034099267e2268821d1806fe28d540625e9713fcd88b4a965130245c1ee.json` | +6 | -3 | +3 |
| `apps/labrinth/Dockerfile` | +6 | -3 | +3 |
| `apps/frontend/src/plugins/promote-sign-in-oauth-provider.client.ts` | +6 | -2 | +4 |
| `.github/workflows/api-client-release.yml` | +6 | -1 | +5 |
| `apps/frontend/src/pages/moderation/reports/[report].vue` | +6 | -1 | +5 |
| `apps/labrinth/src/routes/v3/analytics_get/facets/fixed.rs` | +6 | -1 | +5 |
| `.github/zizmor.yml` | +6 | -0 | +6 |
| `apps/frontend/src/providers/project-review/page-context.ts` | +6 | -0 | +6 |
| `apps/frontend/src/providers/project-review/review-submission-context.ts` | +6 | -0 | +6 |
| `apps/frontend/src/server/plugins/no-store-html.ts` | +6 | -0 | +6 |
| `apps/labrinth/migrations/20260811120000_disclosure-lock-status.sql` | +6 | -0 | +6 |
| `apps/labrinth/migrations/20260928120000_user_locks.sql` | +6 | -0 | +6 |
| `apps/labrinth/migrations/20261105120000_shared-instance-quarantined-notification.sql` | +6 | -0 | +6 |
| `packages/minecraft-meta-model/src/lib.rs` | +6 | -0 | +6 |
| `packages/moderation/src/data/messages/checklist/messages/tech-review/unsafe-functionality.md` | +6 | -0 | +6 |
| `packages/moderation/src/data/quick-replies/permissions-quick-replies.ts` | +6 | -0 | +6 |
| `packages/toasty/.cargo_vcs_info.json` | +6 | -0 | +6 |
| `packages/toasty/src/schema/lazy_slot.rs` | +6 | -0 | +6 |
| `packages/toasty/tests/fixtures/embedded_migrations/base/history.toml` | +6 | -0 | +6 |
| `packages/toasty/tests/fixtures/embedded_migrations/log/history.toml` | +6 | -0 | +6 |
| `packages/toasty/toasty/history.toml` | +6 | -0 | +6 |
| `apps/labrinth/src/database/models/payouts_values_notifications.rs` | +5 | -67 | -62 |
| `apps/frontend/src/pages/discover.vue` | +5 | -44 | -39 |
| `apps/frontend/src/components/analytics-dashboard/analytics-chart/analytics-chart-header/AnalyticsChartLegend.vue` | +5 | -25 | -20 |
| `apps/frontend/src/pages/dashboard.vue` | +5 | -19 | -14 |
| `apps/frontend/src/components/ui/banner/SubscriptionPaymentFailedBanner.vue` | +5 | -7 | -2 |
| `apps/frontend/src/components/ui/news/LatestNewsRow.vue` | +5 | -7 | -2 |
| `apps/frontend/src/pages/dashboard/index.vue` | +5 | -7 | -2 |
| `apps/labrinth/.sqlx/{query-6e07cc68675d0f583182eaa9f50853fa5996b9f83543fe8b6c2a073cf6a9cb5d.json => query-b6e1ee8f6507e0d4b52130151e15f5beb4140e146e0a33e707dc5cd468e1dcb5.json}` | +5 | -6 | -1 |
| `apps/labrinth/.sqlx/{query-aaec611bae08eac41c163367dc508208178170de91165095405f1b41e47f5e7f.json => query-fb795597dfbbf28a359c7f5ce2c15ace9eefae6f55923ac8b67c2fd5ce0dca64.json}` | +5 | -6 | -1 |
| `apps/labrinth/.idea/copilot.data.migration.ask2agent.xml` | +5 | -5 | +0 |
| `apps/labrinth/.idea/vcs.xml` | +5 | -5 | +0 |
| `apps/labrinth/src/util/anrok.rs` | +5 | -5 | +0 |
| `packages/ariadne/src/ids.rs` | +5 | -5 | +0 |
| `packages/modrinth-log/src/lib.rs` | +5 | -5 | +0 |
| `packages/sqlx-tracing/src/any_connection.rs` | +5 | -5 | +0 |
| `apps/labrinth/.sqlx/{query-2265be690ec4c6b03fd142bb8b81a5ebec67d09a08c05e9dba122f5acf2fc98a.json => query-c36400ad07a8f07627030be29874df507b3ccca4c835e88bfba849403d16f840.json}` | +5 | -4 | +1 |
| `packages/sqlx-tracing/README.md` | +5 | -4 | +1 |
| `apps/labrinth/src/validate/modpack.rs` | +5 | -3 | +2 |
| `packages/moderation/src/data/messages/checklist/messages/reupload/request-proof-server.md` | +5 | -3 | +2 |
| `packages/moderation/src/data/messages/checklist/messages/reupload/insufficient-fork.md` | +5 | -2 | +3 |
| `apps/frontend/src/pages/legal/terms.vue` | +5 | -1 | +4 |
| `apps/labrinth/src/test/search.rs` | +5 | -1 | +4 |
| `.gitattributes` | +5 | -0 | +5 |
| `apps/docs/README.md` | +5 | -0 | +5 |
| `apps/frontend/src/helpers/project-url.ts` | +5 | -0 | +5 |
| `apps/frontend/src/helpers/user-agent.ts` | +5 | -0 | +5 |
| `apps/frontend/src/plugins/floating.ts` | +5 | -0 | +5 |
| `apps/labrinth/migrations/20260917120001_delphi_rule_effects_pagination.sql` | +5 | -0 | +5 |
| `apps/labrinth/migrations/20261110120000_project_flag_pending_jobs.sql` | +5 | -0 | +5 |
| `apps/labrinth/src/queue/{moderation.rs => moderation/mod.rs}` | +5 | -0 | +5 |
| `apps/labrinth/tests/v2/search.rs` | +5 | -0 | +5 |
| `apps/meta-generator/Toasty.toml` | +5 | -0 | +5 |
| `apps/meta-generator/toasty/migrations/20261018_170446_maven_exports.sql` | +5 | -0 | +5 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/header-listless.md` | +5 | -0 | +5 |
| `packages/moderation/src/data/messages/checklist/messages/metadata/game-version/inaccurate.md` | +5 | -0 | +5 |
| `packages/moderation/src/data/messages/checklist/messages/metadata/loader/inaccurate.md` | +5 | -0 | +5 |
| `packages/moderation/src/data/messages/checklist/messages/metadata/loaders.md` | +5 | -0 | +5 |
| `packages/moderation/src/data/messages/checklist/messages/rules/ai-images-targeted.md` | +5 | -0 | +5 |
| `packages/moderation/src/data/messages/checklist/messages/rules/ai-images.md` | +5 | -0 | +5 |
| `packages/moderation/src/data/messages/checklist/messages/status-alerts/temporary-server.md` | +5 | -0 | +5 |
| `packages/toasty/src/engine/lower/tests.rs` | +5 | -0 | +5 |
| `apps/frontend/src/components/ui/AdPlaceholder.vue` | +4 | -15 | -11 |
| `apps/frontend/src/components/ui/banner/TaxComplianceBanner.vue` | +4 | -10 | -6 |
| `apps/docs/src/content/docs/contributing/labrinth.md` | +4 | -9 | -5 |
| `apps/frontend/src/components/ui/create-project-version/components/AddedDependencyRow.vue` | +4 | -6 | -2 |
| `apps/frontend/src/components/ui/create-project-version/components/SuggestedDependencies/SuggestedDependency.vue` | +4 | -6 | -2 |
| `apps/frontend/src/components/ui/dashboard/withdraw-stages/TaxFormStage.vue` | +4 | -6 | -2 |
| `apps/frontend/src/pages/hosting/manage/[id]/backups.vue` | +4 | -5 | -1 |
| `apps/labrinth/src/models/exp/project.rs` | +4 | -5 | -1 |
| `apps/frontend/src/components/ui/dashboard/withdraw-stages/TremendousDetailsStage.vue` | +4 | -4 | +0 |
| `apps/labrinth/.sqlx/{query-2d460f25461e95c744c835af5d67f8a7dd2438a46e3033611dfc0edd74fb9180.json => query-6f22b34c4ce0a045e568409aaaf9e25d8fb7c5be3477445036b43d8d102e688f.json}` | +4 | -4 | +0 |
| `apps/labrinth/.sqlx/{query-a1ba3b5cc50b1eb24f5529e06be1439f4a313c4ea8845c2733db752e53f5ae1c.json => query-d14187aa9387695d903bda1e8fe310ff85beb7482250becc639c75c19e76515e.json}` | +4 | -4 | +0 |
| `apps/labrinth/src/search/backend/common.rs` | +4 | -4 | +0 |
| `packages/async-minecraft-ping/Cargo.toml` | +4 | -4 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/description/clarity.md` | +4 | -4 | +0 |
| `apps/frontend/src/composables/featureFlags.ts` | +4 | -3 | +1 |
| `apps/labrinth/.sqlx/{query-0f3d943e4fc48a94363b77c8a7d36eb1dd626e77331d8278c406df952691be4c.json => query-d44d2f06d662fde8b887ebba4003acbcc45d2a99ce7379b29caafd74ddca5461.json}` | +4 | -3 | +1 |
| `apps/labrinth/.sqlx/{query-829a4523233e957f8876d248a17ec04c245af41f43fa40aff9ee07e893dabf3a.json => query-494ee2a632bee6721a10b7e196fd003783d307ab078d166617d4aac99beb51fa.json}` | +4 | -3 | +1 |
| `apps/labrinth/.sqlx/{query-b36457e1aa73b5517ca4f41e4144084a0aa996168d2660c13a1d4c9fc4594859.json => query-2d80817cd1d196c7b3e49cf22e0ec4ea94470b3734e1d82a05d6e3f47d58e77d.json}` | +4 | -3 | +1 |
| `apps/labrinth/.sqlx/{query-b3b3f8dd54cbec783ad4b872352117ad520507e2230482454e3caabbb153e482.json => query-dc0550f3c988f5a08edd5f3b6028c53b575aed95305d47b99c38fce2fddf2475.json}` | +4 | -3 | +1 |
| `apps/labrinth/src/routes/internal/server_ping.rs` | +4 | -3 | +1 |
| `packages/moderation/package.json` | +4 | -3 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/reupload/request-proof.md` | +4 | -3 | +1 |
| `apps/frontend/src/components/ui/ProjectDownloadModal/download-modal-provider.ts` | +4 | -2 | +2 |
| `apps/labrinth/.sqlx/query-5942afe6eef37e3833a9a25f943a864d9eff046fcb74780fb49ffda96eabc2a9.json` | +4 | -2 | +2 |
| `apps/labrinth/.sqlx/query-686994a5bfc061b4c6e1ca594fae9d5d3fb18974de6605a650f666d440dfe684.json` | +4 | -2 | +2 |
| `apps/labrinth/.sqlx/query-a91d793778d92844cfe338007e8f25daca0d711e0569b99f14d820ddb1685405.json` | +4 | -2 | +2 |
| `apps/labrinth/src/validate/neoforge.rs` | +4 | -2 | +2 |
| `packages/moderation/src/data/messages/checklist/messages/gallery/showcase-clarity.md` | +4 | -2 | +2 |
| `packages/moderation/src/data/messages/checklist/messages/versions/incorrect-additional-files.md` | +4 | -2 | +2 |
| `standards/README.md` | +4 | -2 | +2 |
| `apps/frontend/README.md` | +4 | -1 | +3 |
| `apps/frontend/src/components/ui/servers/Globe.vue` | +4 | -1 | +3 |
| `apps/labrinth/README.md` | +4 | -1 | +3 |
| `apps/labrinth/src/file_hosting/mod.rs` | +4 | -1 | +3 |
| `apps/labrinth/src/models/v3/organizations.rs` | +4 | -1 | +3 |
| `.agents/skills/api-module/agents/openai.yaml` | +4 | -0 | +4 |
| `.agents/skills/cross-platform-pages/agents/openai.yaml` | +4 | -0 | +4 |
| `.agents/skills/figma-mcp/agents/openai.yaml` | +4 | -0 | +4 |
| `.agents/skills/i18n-pass/agents/openai.yaml` | +4 | -0 | +4 |
| `.agents/skills/review-changelog/agents/openai.yaml` | +4 | -0 | +4 |
| `.agents/skills/tanstack-query/agents/openai.yaml` | +4 | -0 | +4 |
| `apps/frontend/src/pages/[type]/[project]/settings/analytics.vue` | +4 | -0 | +4 |
| `apps/labrinth/migrations/20260806120000_user-preferences.sql` | +4 | -0 | +4 |
| `apps/labrinth/src/models/mod.rs` | +4 | -0 | +4 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/header.md` | +4 | -0 | +4 |
| `packages/moderation/src/data/messages/checklist/messages/icon/similarities.md` | +4 | -0 | +4 |
| `packages/moderation/src/data/messages/checklist/messages/index.d.ts` | +4 | -0 | +4 |
| `packages/moderation/src/data/messages/checklist/messages/metadata/dependencies.md` | +4 | -0 | +4 |
| `packages/moderation/src/data/messages/checklist/messages/metadata/game-versions.md` | +4 | -0 | +4 |
| `packages/moderation/src/data/messages/checklist/messages/reupload/missing-attribution.md` | +4 | -0 | +4 |
| `packages/moderation/src/data/quick-replies/shared-instance-quarantine-reasons.ts` | +4 | -0 | +4 |
| `apps/frontend/src/pages/auth/reset-password.vue` | +3 | -298 | -295 |
| `apps/frontend/src/pages/auth/sign-in.vue` | +3 | -260 | -257 |
| `apps/frontend/src/pages/auth/verify-email.vue` | +3 | -248 | -245 |
| `apps/labrinth/.env.local` | +3 | -49 | -46 |
| `apps/labrinth/src/test/api_v3/tags.rs` | +3 | -20 | -17 |
| `apps/frontend/src/services/{moderation-db.ts => moderation/db.ts}` | +3 | -19 | -16 |
| `packages/xredis/src/cache/locking/local.rs` | +3 | -14 | -11 |
| `packages/xredis/Cargo.toml` | +3 | -7 | -4 |
| `COPYING.md` | +3 | -6 | -3 |
| `apps/frontend/src/components/ui/create-project-version/stages/DetailsStage.vue` | +3 | -3 | +0 |
| `apps/frontend/src/components/ui/servers/ServersUpgradeModalWrapper.vue` | +3 | -3 | +0 |
| `apps/frontend/src/pages/settings/authorizations.vue` | +3 | -3 | +0 |
| `apps/frontend/src/templates/emails/account/LoginNewDevice.vue` | +3 | -3 | +0 |
| `apps/labrinth/.sqlx/{query-268af672e8e475885c18da9edd81bac19f3a78a8a462bf9bb2dbe0a72c2f1ff7.json => query-264a074b652dbf044f2b21915ea6705cdaf9118930dcd57aac5018e03841b4f8.json}` | +3 | -3 | +0 |
| `apps/labrinth/.sqlx/{query-5db4b2678406a9977c1e37409920804e0225181befe8b784dea48e37e30fedcc.json => query-0846648daa18f2b83bc66bc22274e45efa0b01173c7bc503a4c3e1c22808d041.json}` | +3 | -3 | +0 |
| `apps/labrinth/src/test/api_v3/request_data.rs` | +3 | -3 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/license/no-source-fork.md` | +3 | -3 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/title-slug/title/minecraft-branding.md` | +3 | -3 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/title-slug/title/useless-info.md` | +3 | -3 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/versions/alternate-versions/primary.md` | +3 | -3 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/versions/alternate-versions/server.md` | +3 | -3 | +0 |
| `packages/modrinth-util/src/lib.rs` | +3 | -3 | +0 |
| `apps/docs/src/styles/modrinth.css` | +3 | -2 | +1 |
| `apps/labrinth/.sqlx/{query-914f186afcc80dcbaed00a2cb16d398ba57e653c1a2d896201ccc39b2912cae2.json => query-4d9c93a745ef80cd2513dd1b9064e2faed17c2326a35addeeb49ee07d49c8713.json}` | +3 | -2 | +1 |
| `apps/labrinth/src/models/v3/billing.rs` | +3 | -2 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/reupload/reupload.md` | +3 | -2 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/reupload/unclear-fork.md` | +3 | -2 | +1 |
| `packages/moderation/src/data/messages/quick-replies/reports/suspected-ai.md` | +3 | -2 | +1 |
| `apps/labrinth/src/models/v3/mod.rs` | +3 | -1 | +2 |
| `apps/labrinth/src/routes/v2/threads.rs` | +3 | -1 | +2 |
| `packages/moderation/src/data/messages/checklist/messages/gallery/not-relevant.md` | +3 | -1 | +2 |
| `.cargo/config.toml` | +3 | -0 | +3 |
| `apps/frontend/src/components/analytics-dashboard/query-builder/QueryFilter.vue` | +3 | -0 | +3 |
| `apps/frontend/src/helpers/moderation.ts` | +3 | -0 | +3 |
| `apps/frontend/src/plugins/tanstack.ts` | +3 | -0 | +3 |
| `apps/frontend/src/providers/project-review/index.ts` | +3 | -0 | +3 |
| `apps/frontend/src/providers/project-review/types.ts` | +3 | -0 | +3 |
| `apps/labrinth/migrations/20260831020434_fix-archived-requested-status.sql` | +3 | -0 | +3 |
| `apps/labrinth/migrations/20261019120000_user_rate_limits.sql` | +3 | -0 | +3 |
| `apps/labrinth/src/models/v3/collections.rs` | +3 | -0 | +3 |
| `apps/meta-generator/src/main.rs` | +3 | -0 | +3 |
| `packages/minecraft-meta-manifest/README.md` | +3 | -0 | +3 |
| `packages/minecraft-meta-model/README.md` | +3 | -0 | +3 |
| `packages/minecraft-meta-model/src/upstream/mojang.rs` | +3 | -0 | +3 |
| `packages/moderation/src/data/messages/checklist/messages/icon/inappropriate.md` | +3 | -0 | +3 |
| `packages/moderation/src/data/messages/checklist/messages/rules/server-side-opt-in-header-listless.md` | +3 | -0 | +3 |
| `packages/moderation/src/data/messages/checklist/messages/text-suggestion.md` | +3 | -0 | +3 |
| `packages/toasty/tests/fixtures/embedded_migrations/base/migrations/0000_base.sql` | +3 | -0 | +3 |
| `packages/toasty/tests/fixtures/embedded_migrations/log/migrations/0000_log.sql` | +3 | -0 | +3 |
| `packages/toasty/toasty/migrations/0000_default.sql` | +3 | -0 | +3 |
| `scripts/i18n-import-check.ts` | +3 | -0 | +3 |
| `apps/frontend/src/pages/auth/sign-up.vue` | +2 | -285 | -283 |
| `apps/labrinth/src/routes/v3/analytics_get/metrics/mod.rs` | +2 | -51 | -49 |
| `apps/frontend/src/assets/styles/global.scss` | +2 | -12 | -10 |
| `apps/frontend/src/server/routes/api/intercom/messenger-jwt.get.ts` | +2 | -12 | -10 |
| `apps/frontend/src/components/ui/project-settings/ServerCompatibilityModal/stages/SelectPublishedModpack.vue` | +2 | -5 | -3 |
| `apps/frontend/src/components/ui/create-project-version/stages/LoadersStage.vue` | +2 | -4 | -2 |
| `apps/frontend/src/components/ui/create-project-version/stages/McVersionsStage.vue` | +2 | -4 | -2 |
| `apps/frontend/src/components/analytics-dashboard/analytics-chart/index.vue` | +2 | -3 | -1 |
| `apps/labrinth/src/test/api_v2/request_data.rs` | +2 | -3 | -1 |
| `.github/workflows/cancel-pr-workflow-on-merge.yml` | +2 | -2 | +0 |
| `apps/frontend/src/components/analytics-dashboard/stat-cards/StatCard.vue` | +2 | -2 | +0 |
| `apps/frontend/src/middleware/staff.ts` | +2 | -2 | +0 |
| `apps/labrinth/.sqlx/{query-10200da00caaa8f1c0976b9b705bf6d74a59bb62ee5da6dccffec99f36eddac7.json => query-1622fdd617535795f3bd9600eba0ade0cde67da2111cf88096c875476a4d297e.json}` | +2 | -2 | +0 |
| `apps/labrinth/.sqlx/{query-329c009635ad2a4c214da2f4651b8c14fe329deac983bc2f43ba74e066f9cf8d.json => query-0ae942531531854df1ddfa64c18701bb06b742a6eb63d0746f42afe36c3967f3.json}` | +2 | -2 | +0 |
| `apps/labrinth/.sqlx/{query-371048e45dd74c855b84cdb8a6a565ccbef5ad166ec9511ab20621c336446da6.json => query-92f99f640e78d43d03b9ccd9f206034c7a4450e5e89d24a6f2e2b326da6abcbe.json}` | +2 | -2 | +0 |
| `apps/labrinth/.sqlx/{query-7ca85bcc45e7d53106ea75b606ce2219bd37be7bb33588179cca6f1a26e5bb23.json => query-7ca9b8f5699f4d60acc50647b7577935ac84730b52a2ee090512a460cf512432.json}` | +2 | -2 | +0 |
| `apps/labrinth/.sqlx/{query-c55d2132e3e6e92dd50457affab758623dca175dc27a2d3cd4aace9cfdecf789.json => query-b4a8dcdf9db2a62c445383600cbd244fa341ff98f31b3eb1010697e3939ab6d4.json}` | +2 | -2 | +0 |
| `apps/labrinth/src/routes/internal/mural.rs` | +2 | -2 | +0 |
| `apps/labrinth/src/search/backend/mod.rs` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/links/header.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/metadata/environment/inaccurate.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/reupload/custom-pack-verification.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/summary/formatting.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/summary/insufficient.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/summary/repeat-title.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/title-slug/title/similarities.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/title-slug/title/similarities/fork.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/versions/alternate-versions/additional.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/versions/alternate-versions/zip.md` | +2 | -2 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/versions/incorrect-loader.md` | +2 | -2 | +0 |
| `apps/labrinth/.sqlx/query-0f29bb5ba767ebd0669c860994e48e3cb2674f0d53f6c4ab85c79d46b04cbb40.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-1220d15a56dbf823eaa452fbafa17442ab0568bc81a31fa38e16e3df3278e5f9.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-1280600bf1bf7b4f0d19d0de0ca5adc8115925320edc35d189bf177ad2b7317a.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-165a4e679a0063dbf20832f298b4af3bb350f2e7128b0a91d6c1b8a25e56b0f6.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-1931ff3846345c0af4e15c3a84dcbfc7c9cbb92c98d2e73634f611a1e5358c7a.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-1ffce9b2d5c9fa6c8b9abce4bad9f9419c44ad6367b7463b979c91b9b5b4fea1.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-2248f0698a4195e8f1309d89d9ea78aeb06db699c469cdef0719486d9b938647.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-263c6c447ee7070e0b503ffe3e98a7edd9a97a125aee3142904bb0a057a82d98.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-352185977065c9903c2504081ef7c400075807785d4b62fdb48d0a45ca560f51.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-38429340be03cc5f539d9d14c156e6b6710051d2826b53a5ccfdbd231af964ca.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-3f8bd0280a59ad4561ca652cebc7734a9af0e944f1671df71f9f4e25d835ffd9.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-4065dd9c79f220db9daa3e162d791eeeddd9b913fb848602dca5e35570a56b27.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-46c32719ad68b667e816f58f55b5b4829bff8f0fbb039a0eda7bf08a430ba466.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-49d5360751072cc2cb5954cdecb31044f41d210dd64bbbb5e7c2347acc2304e9.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-4c9e2190e2a68ffc093a69aaa1fc9384957138f57ac9cd85cbc6179613c13a08.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-520b6b75e79245e9ec19dbe5c30f041d8081eb317a21b122c0d61d7b13f58072.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-57c6a529e636f947f46c8e92265f678af507b0a6883dd7bb21f9757df85f3524.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-66d61a9077fd4fdf3c56e9cd6599095409ff3b46aad164210a1359a3154dbdb8.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-6c8b8a2f11c0b4e7a5973547fe1611a0fa4ef366d5c8a91d9fb9a1360ea04d46.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-6fbff950c4c996976a29898b120b9b8b562f25729166c21d6f5ed45c240c71be.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-73f7542b4b6738c4baf1e2a3513645c3bf07a960b7b9fac529f23099675ec0cc.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-797cddf8f779025726a4a42c42985b8bc4c14094b76d9cd66dca20a7da3dec2a.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-861109ec01101bac6935903fabd619ce98aa96afd9ff43c415212256e4423890.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-879bf4cc2e305c7e3e2456e2e0a0d910865d622f3add8ad6d99e9cddcc1d2f1a.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-8ffcb0c2bd82eaf64b143745adab359db6fcc448d6306292a7b345277a075883.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-94cec16e1be48761fe78a87fcead205bb294479eaae95fd1e9cb00b0975ca297.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-95b52480a3fc7257a95e1cbc0e05f13c7934e3019675c04d9d3f240eb590bdc4.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-97690dda7edea8c985891cae5ad405f628ed81e333bc88df5493c928a4324d43.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-9851b2891716958cb2e0eb8f2deccd25d6f36dfc03b69e83079bfce0bf2030fb.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-9898e9962ba497ef8482ffa57d6590f7933e9f2465e9458fab005fe33d96ec7a.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-ad27195af9964c34803343c22abcb9aa6b52f2d1a370550ed4fb68bce2297e71.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-b562b547271c94a1ea3db93c7b75ff7d7d79642345c93002dd774d7b30ac3d66.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-bad800084766fcbaf584066304a5a7e4484859e1326c765e5ebd403fbc7e188b.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-bf7f721664f5e0ed41adc41b5483037256635f28ff6c4e5d3cbcec4387f9c8ef.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-c0d0cd9a1a80e6aa2f82decd9b46eb5a74e238e352fe7745f98ce264074adde5.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-c1a3f6dcef6110d6ea884670fb82bac14b98e922bb5673c048ccce7b7300539b.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-c47f6e360d4771339345c48f1eb62b36241639858e1f8e6aa72a2db6b6def51e.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-c88172a879d9c2e9cb7fa1480e274e650cd29bc04083708a5fc8580c25be7747.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-ccd913bb2f3006ffe881ce2fc4ef1e721d18fe2eed6ac62627046c955129610c.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-d0b2ddba90ce69a50d0260a191bf501784de06acdddeed1db8f570cb04755f1a.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-d6453e50041b5521fa9e919a9162e533bb9426f8c584d98474c6ad414db715c8.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-d698ca87442da9d26bd1f4636af9a58509c2687f7621765663bdf18988c9c79e.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-da218303ffcd4c45dbad7e90fd649e2eae4dd8d0fba64bc28b4af4f22eef97e8.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-e15ff50bd75a49d50975d337f61f3412349dd6bc5c836d2634bbcb376a6f7c12.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-e7d0a64a08df6783c942f2fcadd94dd45f8d96ad3d3736e52ce90f68d396cdab.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-e8d4589132b094df1e7a3ca0440344fc8013c0d20b3c71a1142ccbee91fb3c70.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-eb32f61d58b71eb55c348abe51bcc020a8ba20811d92cb6f2bcd225aa08b6210.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-f2711811ac8f67ead8e307259692b6a9bb08ac99448208895946cb010141cde2.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-f7d3a57e0a0bc81392d712a08944cf929ee73f620507ac868b28afc08d8ed6f5.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-f85fc13148aafc03a4df68eaa389945e9dc6472a759525a48cfb23d31181535c.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-fabba52b34e14196b6305671c060d934b9afc6dccc5fc77454fbe45365bdf429.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-fb955ca41b95120f66c98c0b528b1db10c4be4a55e9641bb104d772e390c9bb7.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-fbd89475ed4a963bfced02d56aec048c797855bbd1e57c18d1f0a5392493c9ec.json` | +2 | -1 | +1 |
| `apps/labrinth/.sqlx/query-fe571872262fe7d119b4b6eb1e55d818fde0499d8e5a08e9e22bee42014877f3.json` | +2 | -1 | +1 |
| `apps/labrinth/src/routes/v2/openapi.rs` | +2 | -1 | +1 |
| `packages/moderation/src/data/messages/{quick-replies => checklist/messages}/tech-review/request-source-bin.md` | +2 | -1 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/metadata/environment/correction.md` | +2 | -1 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/post-approval/metadata-issue.md` | +2 | -1 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/rules/excessive-languages.md` | +2 | -1 | +1 |
| `apps/app-playground/src/main.rs` | +2 | -0 | +2 |
| `apps/frontend/Dockerfile.dockerignore` | +2 | -0 | +2 |
| `apps/labrinth/migrations/20260812120000_soft-delete-disclosures.sql` | +2 | -0 | +2 |
| `apps/labrinth/migrations/20260828065709_reports-organization.sql` | +2 | -0 | +2 |
| `apps/labrinth/migrations/20260830120001_delphi_rule_issue_types.sql` | +2 | -0 | +2 |
| `apps/labrinth/migrations/20261107120000_project_flag_run_applied_by.sql` | +2 | -0 | +2 |
| `apps/labrinth/migrations/20261116120000_project_approved_because.sql` | +2 | -0 | +2 |
| `packages/moderation/src/data/messages/checklist/messages/rules/prohibited-content/illegal-activity/piracy.md` | +2 | -0 | +2 |
| `apps/frontend/src/assets/styles/components.scss` | +1 | -182 | -181 |
| `packages/moderation/src/locales/fi-FI/index.json` | +1 | -40 | -39 |
| `packages/moderation/src/locales/da-DK/index.json` | +1 | -31 | -30 |
| `web-types.json` | +1 | -13 | -12 |
| `apps/frontend/src/middleware/user.global.ts` | +1 | -4 | -3 |
| `packages/moderation/src/data/messages/checklist/messages/description/insufficient/header.md` | +1 | -3 | -2 |
| `apps/frontend/src/components/ui/create-project-version/stages/AddFilesStage.vue` | +1 | -2 | -1 |
| `.editorconfig` | +1 | -1 | +0 |
| `apps/docs/src/content/docs/contributing/getting-started.md` | +1 | -1 | +0 |
| `apps/frontend/src/components/ui/create-project-version/components/LoaderPicker.vue` | +1 | -1 | +0 |
| `apps/frontend/src/pages/hosting/manage/[id]/content.vue` | +1 | -1 | +0 |
| `apps/frontend/src/pages/news/changelog.vue` | +1 | -1 | +0 |
| `apps/labrinth/src/file_hosting/mock.rs` | +1 | -1 | +0 |
| `apps/labrinth/src/file_hosting/s3_host.rs` | +1 | -1 | +0 |
| `apps/labrinth/src/sync/status.rs` | +1 | -1 | +0 |
| `apps/labrinth/src/util/validate.rs` | +1 | -1 | +0 |
| `apps/labrinth/src/validate/liteloader.rs` | +1 | -1 | +0 |
| `apps/labrinth/src/validate/quilt.rs` | +1 | -1 | +0 |
| `apps/labrinth/src/validate/rift.rs` | +1 | -1 | +0 |
| `apps/labrinth/tests/oauth_clients.rs` | +1 | -1 | +0 |
| `packages/{labrinth-derive => component-derive}/Cargo.toml` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/description/headers-as-body.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/description/image-only.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/description/insufficient/piece/fork.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/description/non-english-server.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/description/non-english.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/description/non-standard-text.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/gallery/insufficient.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/permissions/missing-permissions.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/reupload/identity-verification-server.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/rules/cheat-or-hack-advertising.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/rules/prohibited-content-header.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/rules/server-side-opt-in-header.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/rules/server-side-opt-out.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/status-alerts/corrections-applied-approved.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/status-alerts/corrections-applied.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/summary/non-english.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/tags/inaccurate.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/versions/alternate-versions/server-additional.md` | +1 | -1 | +0 |
| `packages/moderation/src/data/messages/checklist/messages/versions/vanilla-assets.md` | +1 | -1 | +0 |
| `packages/modrinth-log/Cargo.toml` | +1 | -1 | +0 |
| `packages/modrinth-util/Cargo.toml` | +1 | -1 | +0 |
| `packages/sqlx-tracing/tests/common.rs` | +1 | -1 | +0 |
| `apps/frontend/src/pages/hosting/manage/[id].vue` | +1 | -0 | +1 |
| `apps/frontend/src/plugins/cosmetics.ts` | +1 | -0 | +1 |
| `apps/labrinth/migrations/20260830120000_friends-friend-id-index.sql` | +1 | -0 | +1 |
| `apps/labrinth/prettier.config.cjs` | +1 | -0 | +1 |
| `apps/labrinth/src/models/v2/reports.rs` | +1 | -0 | +1 |
| `apps/labrinth/src/queue/mod.rs` | +1 | -0 | +1 |
| `apps/labrinth/src/util/ext.rs` | +1 | -0 | +1 |
| `apps/labrinth/tests/v2_tests.rs` | +1 | -0 | +1 |
| `packages/moderation/.prettierignore` | +1 | -0 | +1 |
| `packages/moderation/src/data/issues/priorities.ts` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/ads.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/ai/ai-functionality.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/ai/ai-usages/assets.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/ai/ai-usages/code.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/ai/ai-usages/text.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/ai/ai.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/ai/list-intro.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/archive.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/derivative-content.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/paid-features.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/photosensitivity.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/system-interactions.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/telemetry.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/telemetry/consent-model/always.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/telemetry/consent-model/opt-in.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/disclosure-list-items/telemetry/consent-model/opt-out.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/formatting-disclosures/list-intro.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/ads.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/ai/ai-functionality.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/ai/ai-usages/assets.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/ai/ai-usages/code.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/ai/ai-usages/text.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/ai/ai.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/ai/list-intro.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/archive.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/derivative-content.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/list-intro.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/paid-features.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/photosensitivity.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/system-interactions.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/telemetry.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/telemetry/consent-model/always.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/telemetry/consent-model/opt-in.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/missing-disclosures/telemetry/consent-model/opt-out.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/misused-disclosures/list-intro.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/disclosures/non-english-disclosures/list-intro.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/metadata/game-version/correction.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/checklist/messages/metadata/loader/correction.md` | +1 | -0 | +1 |
| `packages/moderation/src/data/messages/quick-replies/externals-permissions/ai-content.md` | +1 | -0 | +1 |
| `packages/moderation/src/types/reports.ts` | +1 | -0 | +1 |
| `packages/sqlx-tracing/src/lib.rs` | +1 | -0 | +1 |
| `packages/sqlx-tracing/tests/api.rs` | +1 | -0 | +1 |
| `apps/labrinth/assets/disposable_email_blocklist.txt` | +0 | -8069 | -8069 |
| `apps/labrinth/src/routes/v3/projects.rs` | +0 | -3132 | -3132 |
| `apps/frontend/src/components/ui/moderation/ModerationTechRevCard.vue` | +0 | -2233 | -2233 |
| `apps/frontend/src/components/ui/moderation/checklist/ModerationChecklist.vue` | +0 | -1920 | -1920 |
| `apps/labrinth/src/search/backend/typesense/mod.rs` | +0 | -1494 | -1494 |
| `apps/labrinth/src/database/models/loader_fields.rs` | +0 | -1348 | -1348 |
| `apps/labrinth/fixtures/labrinth-seed-data-202508052143.sql` | +0 | -942 | -942 |
| `packages/moderation/src/types/node.ts` | +0 | -880 | -880 |
| `apps/daedalus_client/src/forge.rs` | +0 | -841 | -841 |
| `apps/frontend/src/components/ui/moderation/checklist/NodeRenderer.vue` | +0 | -780 | -780 |
| `apps/frontend/src/pages/moderation/technical-review/index.vue` | +0 | -741 | -741 |
| `apps/labrinth/src/routes/v3/analytics_get/old.rs` | +0 | -729 | -729 |
| `apps/daedalus_client/src/fabric.rs` | +0 | -523 | -523 |
| `apps/frontend/src/components/ui/moderation/checklist/ModpackPermissionsFlow.vue` | +0 | -521 | -521 |
| `apps/labrinth/src/search/backend/typesense/filter.rs` | +0 | -518 | -518 |
| `apps/daedalus_client/src/main.rs` | +0 | -434 | -434 |
| `apps/labrinth/src/routes/internal/affiliate.rs` | +0 | -423 | -423 |
| `apps/labrinth/src/routes/internal/delphi/tech_review_sync.rs` | +0 | -411 | -411 |
| `apps/labrinth/src/routes/analytics.rs` | +0 | -375 | -375 |
| `apps/labrinth/src/queue/analytics/mod.rs` | +0 | -347 | -347 |
| `packages/moderation/src/data/stages/title-slug.tsx` | +0 | -340 | -340 |
| `apps/frontend/src/services/moderation-queue.ts` | +0 | -325 | -325 |
| `apps/frontend/src/pages/moderation/technical-review/[project].vue` | +0 | -317 | -317 |
| `apps/daedalus_client/src/util.rs` | +0 | -314 | -314 |
| `packages/moderation/src/types/actions.ts` | +0 | -298 | -298 |
| `apps/frontend/src/pages/admin/affiliates.vue` | +0 | -273 | -273 |
| `packages/moderation/src/data/nags/core.ts` | +0 | -272 | -272 |
| `apps/labrinth/src/queue/payouts/affiliate.rs` | +0 | -269 | -269 |
| `apps/labrinth/tests/analytics.rs` | +0 | -247 | -247 |
| `apps/daedalus_client/src/minecraft.rs` | +0 | -231 | -231 |
| `apps/labrinth/src/database/models/legacy_loader_fields.rs` | +0 | -231 | -231 |
| `apps/frontend/src/locales/fil-PH/index.json` | +0 | -207 | -207 |
| `apps/labrinth/.env.docker-compose` | +0 | -200 | -200 |
| `apps/frontend/src/pages/dashboard/affiliate-links.vue` | +0 | -196 | -196 |
| `apps/labrinth/.sqlx/query-3ca51012492b969bb6a474ee22c9e53e57b6da3a1145f0d86a2bab36be436eb6.json` | +0 | -185 | -185 |
| `apps/labrinth/.sqlx/query-59b6eea93ce248d2b1eaf14fe8970bba8ccd2df0995a21bdb34ae3214cef6377.json` | +0 | -185 | -185 |
| `packages/moderation/src/data/nags/server-projects.ts` | +0 | -184 | -184 |
| `packages/modrinth-maxmind/src/lib.rs` | +0 | -174 | -174 |
| `.github/merge-queue-ci-skipper/action.yml` | +0 | -171 | -171 |
| `packages/moderation/src/data/stages/metadata.tsx` | +0 | -170 | -170 |
| `apps/labrinth/src/clickhouse/fetch.rs` | +0 | -164 | -164 |
| `.github/workflows/labrinth-docker.yml` | +0 | -161 | -161 |
| `packages/labrinth-derive/src/component.rs` | +0 | -161 | -161 |
| `packages/moderation/src/data/stages/links.tsx` | +0 | -156 | -156 |
| `apps/labrinth/.sqlx/query-87d30e8802ebe69858141d0d918cafb5286f984cfe55ad1a7ac2219ec50539a4.json` | +0 | -147 | -147 |
| `apps/daedalus_client/src/metadata_groups.rs` | +0 | -145 | -145 |
| `apps/labrinth/.sqlx/query-ca8493b59004511e8d26200638951d55a61c2b6466db69a81be975e150b3ef41.json` | +0 | -138 | -138 |
| `apps/labrinth/src/database/models/affiliate_code_item.rs` | +0 | -138 | -138 |
| `packages/moderation/src/data/stages/status-alerts.tsx` | +0 | -136 | -136 |
| `apps/labrinth/.sqlx/query-5a68c53bd00c08edf9dfb9ffdabc28f86cdd77cd06bbb10c9a8e5199509f9c4b.json` | +0 | -135 | -135 |
| `.github/workflows/daedalus-docker.yml` | +0 | -133 | -133 |
| `apps/frontend/src/components/ui/OptionGroup.vue` | +0 | -128 | -128 |
| `apps/labrinth/src/routes/v3/analytics_get/metrics/affiliate_code_conversions.rs` | +0 | -123 | -123 |
| `apps/frontend/src/services/moderation-checklist-storage.ts` | +0 | -118 | -118 |
| `apps/labrinth/src/routes/v3/analytics_get/metrics/affiliate_code_revenue.rs` | +0 | -117 | -117 |
| `CLAUDE.md` | +0 | -110 | -110 |
| `packages/moderation/src/data/stages/versions.tsx` | +0 | -110 | -110 |
| `packages/moderation/src/locales/no-NO/index.json` | +0 | -105 | -105 |
| `packages/moderation/src/locales/pt-PT/index.json` | +0 | -105 | -105 |
| `packages/moderation/src/data/stages/other-rules.tsx` | +0 | -104 | -104 |
| `packages/moderation/src/data/stages/reupload.tsx` | +0 | -104 | -104 |
| `apps/frontend/src/components/ui/Chips.vue` | +0 | -103 | -103 |
| `apps/labrinth/src/routes/v3/analytics_get/metrics/affiliate_code_clicks.rs` | +0 | -102 | -102 |
| `packages/moderation/src/locales/fil-PH/index.json` | +0 | -99 | -99 |
| `apps/labrinth/.sqlx/query-b760951120c1885530f3fb8208a5874fc472ec160a673abeeee10c778b9cf23f.json` | +0 | -96 | -96 |
| `apps/labrinth/.sqlx/query-881de045a10c1debe041ec558fd92fdfbf8b8ffa1b21d3d4a271ab6f9c8adb78.json` | +0 | -95 | -95 |
| `apps/frontend/src/pages/auth.vue` | +0 | -94 | -94 |
| `apps/labrinth/.sqlx/query-de085413113d832b534db925b8bf1e50b852afea1c6e751664cae4fd9e789aab.json` | +0 | -88 | -88 |
| `packages/moderation/src/data/stages/description.tsx` | +0 | -87 | -87 |
| `apps/labrinth/src/database/models/users_subscriptions_affiliations.rs` | +0 | -86 | -86 |
| `apps/frontend/src/components/ui/auth/HCaptcha.vue` | +0 | -80 | -80 |
| `packages/moderation/src/data/stages/categories.tsx` | +0 | -76 | -76 |
| `packages/moderation/src/data/stages/license.tsx` | +0 | -72 | -72 |
| `packages/moderation/src/data/stages/post-approval.tsx` | +0 | -72 | -72 |
| `apps/daedalus_client/src/error.rs` | +0 | -69 | -69 |
| `packages/moderation/src/data/stages/summary.tsx` | +0 | -69 | -69 |
| `apps/labrinth/.sqlx/query-e8225fa8dae7e1ca57bc8f259cda40c3eb8b12943db05884386a456c5eb91117.json` | +0 | -68 | -68 |
| `apps/labrinth/.sqlx/query-ff7ff5b202609f1e68dc4a18eed1183b1077b15577b52083c2cf0b2cc0818a29.json` | +0 | -65 | -65 |
| `apps/labrinth/.sqlx/query-c07277bcf62120ac4fac8678e09512f3984031919a71af59fc10995fb21f480c.json` | +0 | -64 | -64 |
| `packages/moderation/src/types/stage.ts` | +0 | -64 | -64 |
| `apps/frontend/src/pages/admin/user_email.vue` | +0 | -62 | -62 |
| `apps/labrinth/.sqlx/query-bb94018c84f3809b9ad89f35ff08501addc8f203a0a152346aaebd32db52be30.json` | +0 | -60 | -60 |
| `apps/labrinth/.sqlx/query-887a217868178265ac9e1011a889173d608e064a3a1b69a135273de380efe44c.json` | +0 | -58 | -58 |
| `apps/labrinth/.sqlx/query-846b66683e6abd40acd158195d8836a02ff5dc408c9fc233e8b5ad3b48125dc4.json` | +0 | -56 | -56 |
| `apps/labrinth/.sqlx/query-d69ee7051e3bf4b66eab2010134e0d771f929c7a6ed96245ba5b37dc9d49844c.json` | +0 | -56 | -56 |
| `apps/labrinth/src/database/redis.rs` | +0 | -56 | -56 |
| `apps/labrinth/.sqlx/query-04c04958c71c4fab903c46c9185286e7460a6ff7b03cbc90939ac6c7cb526433.json` | +0 | -52 | -52 |
| `apps/labrinth/.sqlx/query-43d4eafdbcb449a56551d3d6edeba0d6e196fa6539e3f9df107c23a74ba962af.json` | +0 | -52 | -52 |
| `apps/labrinth/.sqlx/query-7fa5098b1083af58b86083b659cb647498fcc20e38265b9d316ca8c0a2cbc02a.json` | +0 | -52 | -52 |
| `apps/labrinth/.sqlx/query-8d37c8c2633b7d601c7ba74d63608ff40af3b6b56f43540ec3798ef30e5c0b9d.json` | +0 | -52 | -52 |
| `apps/labrinth/.sqlx/query-d9c4d536ce0bea290f445c3bccb56b4743f2f3a9ce4b170fb439e0e135ca9d51.json` | +0 | -52 | -52 |
| `apps/labrinth/src/models/v3/affiliate_code.rs` | +0 | -52 | -52 |
| `.github/workflows/daedalus-run.yml` | +0 | -51 | -51 |
| `apps/labrinth/.sqlx/query-ab9b4b383ce8431214eb26abde734d36eff6902ae55b7ed4d89a10c4d69506a9.json` | +0 | -50 | -50 |
| `apps/labrinth/.sqlx/query-fe34673ce6d7bcb616a5ab2e8900d7dfb4e0fa2ee640128d29d6e4beafe60f4c.json` | +0 | -50 | -50 |
| `packages/moderation/src/data/checklist.ts` | +0 | -49 | -49 |
| `packages/moderation/src/data/quick-replies/tech-review-quick-replies.ts` | +0 | -48 | -48 |
| `apps/labrinth/.sqlx/query-4016797b6c41821d98dd024859088459c9b7157697b2b2fa745bdd21916a4ffc.json` | +0 | -47 | -47 |
| `apps/labrinth/.sqlx/query-4680c4a59c6679f90e3b9e1a33ed1cb1fb60b93ffb79ba5b99e01ee0c14c991a.json` | +0 | -47 | -47 |
| `apps/labrinth/.sqlx/query-00a733e8ea78f15743afe6a9d637fa4fb87a205854905fb16cf1b8e715f1e01d.json` | +0 | -46 | -46 |
| `apps/labrinth/.sqlx/query-057b0fda8e0ad34fc880121b6461ddfc3c61d4a0bf95e376e24440b6a58d2844.json` | +0 | -46 | -46 |
| `apps/labrinth/.sqlx/query-0d0f736e563abba7561c9b5de108c772541ad0049f706602d01460238f88ffd8.json` | +0 | -46 | -46 |
| `apps/labrinth/.sqlx/query-10f81e605c9ef63153f6879d507dc1d1bb38846e16d9fa6cbd6cceea2efbfd51.json` | +0 | -46 | -46 |
| `apps/labrinth/.sqlx/query-1bd7365eaeac25b1286030a900767eef3b1b6e200ab0dbb3a4274eeba95f9568.json` | +0 | -46 | -46 |
| `apps/labrinth/.sqlx/query-53c50911a9e98ac6d0c83fec4117d340e5970b27edc76f21b903f362329a6542.json` | +0 | -46 | -46 |
| `packages/moderation/src/data/stages/permissions.tsx` | +0 | -46 | -46 |
| `packages/moderation/src/data/stages/re-review.tsx` | +0 | -46 | -46 |
| `apps/labrinth/.sqlx/query-cc95f1b143399b5ecebc91fa74820bfe8c1057c26471b17efa4213a09520a65e.json` | +0 | -44 | -44 |
| `apps/labrinth/.sqlx/query-ee2924461357098fd535608f5219635bddfe43342ee549fad2433a271f8feeee.json` | +0 | -44 | -44 |
| `apps/frontend/CLAUDE.md` | +0 | -42 | -42 |
| `apps/daedalus_client/Cargo.toml` | +0 | -40 | -40 |
| `apps/labrinth/.sqlx/query-282ec0ee4a4ef739fc24af40d2c9be2a335ea9a32a1d19a450aef02f1c58334e.json` | +0 | -40 | -40 |
| `apps/labrinth/.sqlx/query-52431524eac4f9d821fd0ee0ca5acbc88c191dd7660d5ef7cd6376f36f3a49af.json` | +0 | -39 | -39 |
| `apps/labrinth/.sqlx/query-8c2bc4b2b4c659091415058357eebd31e3546e74ff948ddbc76484178dc2956c.json` | +0 | -39 | -39 |
| `apps/labrinth/.sqlx/query-33181ac6fe503d4ca6b396d6ddd7070d2abac466048c870b2f23497848cf55b3.json` | +0 | -37 | -37 |
| `apps/labrinth/.sqlx/query-41da353ec0bfb3209f095e1e4f932beedc4b3b1c6de8365b7b523b9d917977b2.json` | +0 | -37 | -37 |
| `.claude/skills/review-changelog/SKILL.md` | +0 | -36 | -36 |
| `apps/labrinth/.sqlx/query-7f5cccc8927d3675f91c2b2f5c260466d989b5cd4a73926abacc3989b9e887ab.json` | +0 | -36 | -36 |
| `apps/labrinth/.sqlx/query-a8bfce13de871daf0bb1cf73b4c5ded611ff58d94461404182942210492e8010.json` | +0 | -36 | -36 |
| `apps/labrinth/.sqlx/query-b82d35429e009e515ae1e0332142b3bd0bec55f38807eded9130b932929f2ebe.json` | +0 | -36 | -36 |
| `packages/modrinth-maxmind/examples/maxmind.rs` | +0 | -35 | -35 |
| `apps/labrinth/.sqlx/query-0ed2e6e3149352d12a673fddc50f9530c311eef084abb6fce35de5f37d79bcea.json` | +0 | -34 | -34 |
| `apps/labrinth/.sqlx/query-1a6d4ac11af078439cff5c772f4dc2392729f99ba1f8c7892831235f341fb276.json` | +0 | -34 | -34 |
| `apps/labrinth/.sqlx/query-2900514e9ff89519201700d3a96848690959f9ef946c8e7cf730e03cb92563b0.json` | +0 | -34 | -34 |
| `apps/labrinth/.sqlx/query-501a52c136866b024ab42317ec156a7021063a15d7a4eabbfb2c646a7b3becd0.json` | +0 | -34 | -34 |
| `apps/labrinth/.sqlx/query-7f483288e82d8c40adaed79463396e871f1a2303df9bdd4ab1b38171a8596065.json` | +0 | -34 | -34 |
| `apps/labrinth/.sqlx/query-86e59f16918c0197b4e1492d3f72e191a8deb05f7753743f48f1b6647f83f544.json` | +0 | -34 | -34 |
| `packages/moderation/src/types/priority.ts` | +0 | -34 | -34 |
| `apps/labrinth/.sqlx/query-0f9aa21316eb3ef0ff92f0c74d5b367a5b03dd86543c7a859fd6b7f2dfef2967.json` | +0 | -33 | -33 |
| `packages/moderation/src/data/stages/gallery.tsx` | +0 | -33 | -33 |
| `apps/labrinth/.sqlx/query-382e4cceddc6b51f925e467b1e3d976d837777e31abee642df80cb1460ac0845.json` | +0 | -32 | -32 |
| `apps/labrinth/.sqlx/query-cf0ce4ce54edc7533332f0bfab27d977a9613f8aa22669c0f8fe7bab2d5d6192.json` | +0 | -32 | -32 |
| `apps/labrinth/.sqlx/query-fef7802edefa1a6957fa43ccf64b987c3547294f0c8581028ac6b83de42b3a00.json` | +0 | -32 | -32 |
| `standards/frontend/FIGMA_MCP_USAGE.md` | +0 | -32 | -32 |
| `apps/labrinth/.sqlx/query-02843e787de72594e186a14734bd02099ca6d2f07dcc06da8d6d8a069638ca2a.json` | +0 | -30 | -30 |
| `apps/labrinth/.sqlx/query-ccdee0f8f60e0ac8997eacba6993ed0c61cd80c0d9eacd3053fadd09f7c67e6d.json` | +0 | -30 | -30 |
| `apps/labrinth/.sqlx/query-debd4b2909fdb3318bcee18fa462da7dd5e9f2334a6eb4768847078db70fd6aa.json` | +0 | -30 | -30 |
| `apps/labrinth/.sqlx/query-080e2f0068c0c1c248dcfacf39798aefed70d9a61610fc7f4f1c8f291706fa4a.json` | +0 | -29 | -29 |
| `apps/labrinth/.sqlx/query-b2c71f0b227d11cf9d26f8c3eaf9a9f7293a8a57be522db81dcacf594ea913a4.json` | +0 | -29 | -29 |
| `apps/labrinth/.sqlx/query-e8b6e423aaf62046afd19fb1e177a3ef1f18f4814df8924926c47d4b0c7145c7.json` | +0 | -29 | -29 |
| `apps/labrinth/tests/games.rs` | +0 | -29 | -29 |
| `apps/labrinth/.sqlx/query-155361716f9d697c0d961b7bbad30e70698a8e5c9ceaa03b2091e058b58fb938.json` | +0 | -28 | -28 |
| `apps/labrinth/.sqlx/query-22fbd4bf1c2088903842b2c0070fd08431fc3f984263faed7aaeb311fa6ac2a9.json` | +0 | -28 | -28 |
| `apps/labrinth/.sqlx/query-aa60ab1baa25beefdf6dff23ab6f4a08619011ced36c34d7c251af7fe7b9ccc5.json` | +0 | -28 | -28 |
| `apps/labrinth/.sqlx/query-cd630ba950611b387fb5b04999a061d930ff06a8a928ff1cea6a723bb37c1b75.json` | +0 | -28 | -28 |
| `apps/labrinth/.sqlx/query-f6e0f4c2f9e28706b7fc2abe306179e5c600b1449444e96ef0000fc14334dd5b.json` | +0 | -28 | -28 |
| `.claude/skills/tanstack-query/SKILL.md` | +0 | -27 | -27 |
| `.claude/skills/cross-platform-pages/SKILL.md` | +0 | -26 | -26 |
| `apps/labrinth/.sqlx/query-08310363d63462bf1d07f950f09b8e3b466c7d6fd7a6efd3984a3cbc87f996bc.json` | +0 | -26 | -26 |
| `apps/labrinth/.sqlx/query-0d9ae03c785ef21ecd9dc17d7c025431bf14c6e168a8350f1fe7602be4934ece.json` | +0 | -26 | -26 |
| `apps/labrinth/.sqlx/query-1adbd24d815107e13bc1440c7a8f4eeff66ab4165a9f4980032e114db4dc1286.json` | +0 | -26 | -26 |
| `apps/labrinth/.sqlx/query-212d808123a9b4c5d4e72f3f6bed1f0d11f0da5aa0c59385bbabd138d28cb154.json` | +0 | -25 | -25 |
| `apps/labrinth/.sqlx/query-82a8120805e27f9134ccaa02ea25e7ddaf51f952783f68eda706505a825f25a5.json` | +0 | -25 | -25 |
| `apps/labrinth/.sqlx/query-ad48051c9ac8f233ebfeeebec834ff96df8525a6ed872be7a64b8f349b36b276.json` | +0 | -25 | -25 |
| `packages/modrinth-maxmind/Cargo.toml` | +0 | -25 | -25 |
| `.claude/skills/i18n-pass/SKILL.md` | +0 | -24 | -24 |
| `apps/labrinth/.sqlx/query-1bff1c5714dd039814d7a9d9f25f4ceca0e84a42b3a4c414210739fec6308e2d.json` | +0 | -24 | -24 |
| `apps/labrinth/.sqlx/query-be8a5dd2b71fdc279a6fa68fe5384da31afd91d4b480527e2dd8402aef36f12c.json` | +0 | -24 | -24 |
| `apps/frontend/src/components/ui/moderation/checklist/checklist-context.ts` | +0 | -23 | -23 |
| `apps/frontend/src/composables/affiliates.ts` | +0 | -23 | -23 |
| `apps/labrinth/.sqlx/query-0d01a3991e7551a8b7936bf8f4cc1760d2e89af99dd71849eda35d6c6820aa43.json` | +0 | -23 | -23 |
| `apps/labrinth/.sqlx/query-0fb1cca8a2a37107104244953371fe2f8a5e6edd57f4b325c5842c6571eb16b4.json` | +0 | -23 | -23 |
| `apps/labrinth/.sqlx/query-1aea0d5e6936b043cb7727b779d60598aa812c8ef0f5895fa740859321092a1c.json` | +0 | -23 | -23 |
| `packages/moderation/src/data/stages/undefined-project.tsx` | +0 | -23 | -23 |
| `.claude/skills/figma-mcp/SKILL.md` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-48dfc2f2bcf8917f110b7b2b142167f1525cdea2ace9e6165e5c5f596cbd9fb3.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-52ef6d02f8d533fc4e4ceb141d07a2eb115dc88da24735fffeca3eb1c269ad53.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-6ebb0cffc875f50ebe95b91e4735f1c520155d65a5c51021224ab4461c688db8.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-b1bfb62f4a28ca0fae778738e8a8f325185a83c5d5a240c088a2397b35c55f2a.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-ba7585f55df2a4596caae265ac956eb23268f26aef664234b898b17d13c09f91.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-c9d5796b2c98dedd9f2f237a1a2cf7a059a49387c0c564b730733bda7358f7fe.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-d03688d1840db14dc10cc942a8aa0b819aa1ee54f121d2c47903d44fc871e45e.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-d5ad5a67fe53351b760335b80501f09a2799bf575af90beeac94193fe8c4388b.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-d8566db50fd8e8c31419f1ad596d3255af3f759d9d202b8a2cec59701c8b3ba6.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-fd5c773a61d35bcd71503ec4d5f86e8917cfab9679d5064074681663ba467e41.json` | +0 | -22 | -22 |
| `apps/labrinth/.sqlx/query-20cff8fdf7971e91c9d473b9a4663ce02ca16781e32232ae0fa7a0af1973d3a4.json` | +0 | -20 | -20 |
| `apps/labrinth/.sqlx/query-67d6f3431c2c78227c10c1ff2658e89ffec91b671e65915d7f6923dc2c95f82b.json` | +0 | -20 | -20 |
| `apps/labrinth/.sqlx/query-9b0edb6399bc5f38ee96677cb2539476ecf08549b914f96f0c23fbfbe3f17f2e.json` | +0 | -20 | -20 |
| `apps/labrinth/.sqlx/query-b92b5bb7d179c4fcdbc45600ccfd2402f52fea71e27b08e7926fcc2a9e62c0f3.json` | +0 | -20 | -20 |
| `.claude/skills/api-module/SKILL.md` | +0 | -18 | -18 |
| `apps/frontend/src/store/moderation.ts` | +0 | -18 | -18 |
| `apps/labrinth/.sqlx/query-0e6d18643a4a7834eb34fe519b073e290b1089d2d0cfdfdb45b5125a931d08ca.json` | +0 | -18 | -18 |
| `apps/labrinth/.sqlx/query-8cfa1380907e20fe18180d4f2ae929b7178f81056788ffb207a6c5e4bbcc7a7d.json` | +0 | -18 | -18 |
| `apps/labrinth/.sqlx/query-cd5ccd618fb3cc41646a6de86f9afedb074492b4ec7f2457c14113f5fd13aa02.json` | +0 | -18 | -18 |
| `apps/labrinth/.sqlx/query-fa5b05775f18d1268bbeece1f5f1b0c1930289eb797cf340d961ac69d2c2ceba.json` | +0 | -18 | -18 |
| `apps/daedalus_client/docker-compose.yml` | +0 | -17 | -17 |
| `apps/daedalus_client/Dockerfile` | +0 | -17 | -17 |
| `apps/frontend/src/plugins/update-game-versions.ts` | +0 | -17 | -17 |
| `apps/labrinth/.sqlx/query-5184ad30a3a276892248037d43de23dbc90c968f4342ec108e65fe3c455466d3.json` | +0 | -17 | -17 |
| `apps/labrinth/.sqlx/query-57fd45648479590a01e8da51b2ecd59cbe76a1ae8acb4c2d7c96ba397739873a.json` | +0 | -17 | -17 |
| `apps/labrinth/.sqlx/query-cec4240c7c848988b3dfd13e3f8e5c93783c7641b019fdb698a1ec0be1393606.json` | +0 | -17 | -17 |
| `apps/labrinth/package.json` | +0 | -17 | -17 |
| `apps/labrinth/.sqlx/query-64844433bb6c7e5a48890ec42786f56a5e220c21aa9d0fc0c03f57bee864fb63.json` | +0 | -16 | -16 |
| `apps/labrinth/.sqlx/query-69a1cb4b7f1115a990d1fc4805d58541fc78e910111c09ba3d50a12d9ca4a9f8.json` | +0 | -16 | -16 |
| `apps/labrinth/.sqlx/query-9a2ef6caddcebc17666be7d7d77d04d41102c426615e8623256efe5053b1c76c.json` | +0 | -16 | -16 |
| `apps/daedalus_client/.env.local` | +0 | -15 | -15 |
| `apps/daedalus_client/package.json` | +0 | -15 | -15 |
| `apps/docs/src/content/docs/contributing/daedalus.md` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-33893ae0a7d244c33b489e4d4fa444fa17a6bb5b7a834794a5482f4dc85c6ce0.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-3add5da682909ea515a65d27b385bbb47110c0f9c6bc9b7c4ef8864a03898900.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-527291243eb3684e956d7d49c579857ce857ff462c830dd0cb74574f415d4105.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-6678cd4c51771cfaae2be8021ba66908ea41a06ba858dc5b523aef6aae27b850.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-88a085c2f2b1aa11eacdeedb68b490a695ebf2a9efb24bd5715b8d903f57e2c5.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-a74230ad1bb1b13bab850e204436e7746a96f9605afe2ca62d6d8337530cb5ad.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-b7a3ebd72c8685c590298c154fb3da625f34589540efbb08201c0921f96d510b.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-d307116366d03315a8a01d1b62c5ca81624a42d01a43e1d5adf8881f8a71d495.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-e42e63db3ae4d1d745508b80651494da8738873b98aa608792af19e60b9fb998.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-e6287177bd5725f587327a9bd5bcce60358fe9401e0477c39c8a910412c3865c.json` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-fc6c20348de487e4039ee7d53212ecd1856bde7aa4be6e366c98cef1321a7279.json` | +0 | -15 | -15 |
| `apps/labrinth/src/models/v3/analytics.rs` | +0 | -15 | -15 |
| `apps/labrinth/.sqlx/query-270cf4cb3a56ee14f3671d8d3ad17ed8fbdc0ca791370ac52ff480c0e2d2cbf6.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-4ce906f3bec42a2d4b9ed8b8481bd168aaa2f791305f30adbf3b002ba39da7fa.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-52d947ff389e17378ff6d978916a85c2d6e7ef3cd4f09f4d5f070a6c33619cd9.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-8b3990f01c62c20fc2ff66566282db593fd6e8990a7e32305c2daa4aac3f6d74.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-92d805d2e13cfc0f2220f15b0a35ff71e654e5e6b386766e6c6047cf3861b26e.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-99e7779380ebae726051ba8e2810f37bee36f3fb36729c07ef11d0ac1b611d7e.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-9ab1f07c2968b5d445752c1480345c1fa3af3a899b232482aab9cc44b9336063.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-a2f510708f04ad72fe36af9fa96bfb775fb088579fe23bcb87f50f5a8578f3c0.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-abdda73294ec06970af162132e49c3b8116b282e0edb2d3c71b8a98e6353ce82.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-ba8b07d9cd62d9ec107b3ffaef3f153b01c2f9d8b14a0fa8078cfd908aa3255f.json` | +0 | -14 | -14 |
| `apps/labrinth/.sqlx/query-c6693ea80ab1675dd2da72d70add734a92bb25f17a0536968e4b9a4dbe05cf5b.json` | +0 | -14 | -14 |
| `apps/labrinth/nginx/meili-lb.conf` | +0 | -14 | -14 |
| `packages/moderation/src/data/nags.ts` | +0 | -14 | -14 |
| `apps/frontend/src/server/plugins/sentry-cloudflare-plugin.ts` | +0 | -13 | -13 |
| `packages/moderation/src/types/messages.ts` | +0 | -13 | -13 |
| `apps/app-playground/package.json` | +0 | -12 | -12 |
| `apps/frontend/src/composables/util.ts` | +0 | -12 | -12 |
| `.npmrc` | +0 | -11 | -11 |
| `apps/labrinth/.prettierignore` | +0 | -11 | -11 |
| `packages/moderation/src/data/priorities.ts` | +0 | -11 | -11 |
| `apps/daedalus_client/README.md` | +0 | -10 | -10 |
| `apps/frontend/src/utils/slugs.ts` | +0 | -10 | -10 |
| `apps/daedalus_client/LICENSE` | +0 | -7 | -7 |
| `apps/labrinth/.dockerignore` | +0 | -3 | -3 |
| `apps/frontend/.npmrc` | +0 | -2 | -2 |
| `packages/moderation/src/data/messages/checklist/messages/title-slug/slug/misused.md` | +0 | -2 | -2 |
| `apps/app-playground/.prettierignore` | +0 | -1 | -1 |
| `apps/daedalus_client/.prettierignore` | +0 | -1 | -1 |
| `apps/frontend/src/components/analytics-dashboard/analytics-chart/analytics-chart-plot/AnalyticsChartTooltip.vue` | +0 | -1 | -1 |
| `apps/frontend/src/components/analytics-dashboard/analytics-table/ProjectCell.vue` | +0 | -1 | -1 |
| `apps/labrinth/CLAUDE.md` | +0 | -1 | -1 |
| `apps/labrinth/src/api_v3_description.md` | +0 | -1 | -1 |
| `clippy.toml` | +0 | -1 | -1 |
| `packages/moderation/src/data/messages/checklist/messages/rules/rule-breaking-other.md` | +0 | -1 | -1 |
| `packages/modrinth-maxmind/README.md` | +0 | -1 | -1 |
| `.github/assets/api_client_cover_light.png` | binary | binary | — |
| `.github/assets/api_client_cover.png` | binary | binary | — |
| `.github/assets/api_cover_light.png` | binary | binary | — |
| `.github/assets/api_cover.png` | binary | binary | — |
| `.github/assets/app_cover_light.png` | binary | binary | — |
| `.github/assets/app_cover.png` | binary | binary | — |
| `.github/assets/docs_cover_light.png` | binary | binary | — |
| `.github/assets/docs_cover.png` | binary | binary | — |
| `.github/assets/meta_cover_light.png` | binary | binary | — |
| `.github/assets/meta_cover.png` | binary | binary | — |
| `.github/assets/monorepo_cover_light.png` | binary | binary | — |
| `.github/assets/monorepo_cover.png` | binary | binary | — |
| `.github/assets/social_preview.png` | binary | binary | — |
| `.github/assets/ui_cover_light.png` | binary | binary | — |
| `.github/assets/ui_cover.png` | binary | binary | — |
| `.github/assets/web_cover_light.png` | binary | binary | — |
| `.github/assets/web_cover.png` | binary | binary | — |
| `apps/frontend/src/public/favicon-32x32.png` | binary | binary | — |
| `apps/frontend/src/public/favicon-light-32x32.png` | binary | binary | — |
| `apps/frontend/src/public/favicon-light-settings-32x32.png` | binary | binary | — |
| `apps/frontend/src/public/favicon-light-settings.ico` | binary | binary | — |
| `apps/frontend/src/public/favicon-light.ico` | binary | binary | — |
| `apps/frontend/src/public/favicon-settings-32x32.png` | binary | binary | — |
| `apps/frontend/src/public/favicon-settings.ico` | binary | binary | — |
| `apps/frontend/src/public/favicon.ico` | binary | binary | — |
| `apps/frontend/src/public/news/article/ai-policy-and-disclosures/details.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/ai-policy-and-disclosures/filters.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/ai-policy-and-disclosures/settings.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/ai-policy-and-disclosures/thumbnail.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/app-personalization/groups-demo.mp4` | binary | binary | — |
| `apps/frontend/src/public/news/article/app-personalization/hosting.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/app-personalization/icon-editor.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/app-personalization/instance-creation.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/app-personalization/play-page.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/app-personalization/sign-in.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/app-personalization/thumbnail.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/app-personalization/welcome.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/server-play/enabled-for.webm` | binary | binary | — |
| `apps/frontend/src/public/news/article/server-play/migration.webm` | binary | binary | — |
| `apps/frontend/src/public/news/article/server-play/play-tab.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/server-play/player-content.webm` | binary | binary | — |
| `apps/frontend/src/public/news/article/server-play/share-link.webm` | binary | binary | — |
| `apps/frontend/src/public/news/article/server-play/thumbnail.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/sync-settings/game-options.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/sync-settings/resource-packs-sync.webm` | binary | binary | — |
| `apps/frontend/src/public/news/article/sync-settings/screenshot-editor.webm` | binary | binary | — |
| `apps/frontend/src/public/news/article/sync-settings/screenshot-viewer.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/sync-settings/screenshots-page.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/sync-settings/sync-source.webm` | binary | binary | — |
| `apps/frontend/src/public/news/article/sync-settings/synced-settings.webp` | binary | binary | — |
| `apps/frontend/src/public/news/article/sync-settings/thumbnail.webp` | binary | binary | — |
| `packages/{labrinth-derive => component-derive}/src/lib.rs` | +0 | -0 | +0 |
| `packages/moderation/src/data/messages/{quick-replies => checklist/messages}/tech-review/malware.md` | +0 | -0 | +0 |
| `packages/moderation/src/data/messages/{quick-replies => checklist/messages}/tech-review/misused-obfuscation.md` | +0 | -0 | +0 |
| `packages/moderation/src/data/messages/{quick-replies => checklist/messages}/tech-review/request-source-obf.md` | +0 | -0 | +0 |
| `packages/moderation/src/data/messages/{quick-replies => checklist/messages}/tech-review/request-source.md` | +0 | -0 | +0 |
| `packages/moderation/src/data/messages/{quick-replies => checklist/messages}/tech-review/unclear-misleading.md` | +0 | -0 | +0 |

</details>
