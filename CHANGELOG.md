# Changelog

## [0.0.50] - 2026-12-21

### Changed
- **База Modrinth App 0.24.2 → 0.25.0 (выборочный перенос без ломки привычных тулбаров):** перенесены ключевые исправления стабильности, безопасности и размеров модальных окон из `Modrinth App v0.25.0`, при этом сохранены привычные панели инструментов «Контента», «Файлов», «Миров», «Библиотеки» и все кастомные функции Bedringh.
- **Унифицированные размеры модальных окон (`NewModal.vue`, `TabbedModal.vue`, `update-all-modal`, `ExportModal`, `game-settings-modal`, `servers-modal`, `managed-content-modal`, `content-updater-modal`):** перенесён PR `#8684` (`8619081`) — в `NewModal.vue` добавлены CSS-переменные `--modal-max-width` / `--modal-width` и единые ограничения по вьюпорту (`calc(100vw - 6rem)`, `calc(100dvh - 6rem)`), а в `TabbedModal.vue` добавлен проп `height`. Исправлен выход настроек и модальных окон за края экрана.

### Fixed
- **Чёрный экран и зависание при переходе на страницу сборки (`pages/instance/layout.vue`, `NavTabs.vue`):** добавлен отсутствующий импорт `FolderOpenIcon` из `@modrinth/assets`, заменена некорректная запись в readonly `computed` (`instanceId.value = targetInstanceId` → `displayedInstanceRoute.value = to` в `onBeforeRouteUpdate`), добавлена защита `visible_tabs?.` и `(props.links ?? []).filter(...)` в `NavTabs.vue`.
- **Модалка настроек после удаления сборки (`modrinth/code#8666`):** в `GeneralSettings.vue` и `pages/instance/components/settings-modal/general-settings.vue` добавлен вызов `closeModal?.()` при удалении сборки, чтобы окно настроек не оставалось открытым поверх главной страницы.
- **Лишняя перекачка version JSON при каждом запуске (`modrinth/code#8649`):** в `refresh_installed_version_info` (`packages/app-lib/src/launcher/mod.rs`) флаг `force` изменён с `Some(true)` на `Some(false)`, чтобы лаунчер не перекачивал метаданные всех установленных версий при каждом старте.
- **CI и Gradle на Windows (`packages/app-lib/build.rs`, `packages/modrinth-sandbox/build.rs`):** добавлен автоматический повтор при транзиентном сбое Gradle (`Timeout waiting to connect to the Gradle daemon` / `#8730`).
- **Sandbox agent (`packages/modrinth-sandbox/agent/build.gradle`):** перенесён фикс `v0.25.0` (`#8694`) — отключён атрибут `addMultiReleaseAttribute` для `SandboxAgent.jar`.
- **Локализация (`en-US`):** исправлена форма множественного числа для `app.instance.mods.projects-were-added` (`1 projects were added` → `1 project was added`).
- **Очистка предупреждений (`launcher/horizon_mods.rs`):** устранено предупреждение `unused_assignments` на `by_id`.

## [0.0.49] - 2026-12-18

### Added
- **Стабильный релиз с полной поддержкой Horizon и базы Modrinth App 0.24.2:** включает все наработки `0.0.48-pre.1` (компиляция нативных модов Horizon, передача оффлайн-скинов и плащей с авто-даунскейлом, дублирование сборок с настройкой иконки, обновлённые контекстные меню и клавиатурная навигация, улучшения светлой темы, фиксы Fabric Java 8, ассетов и гонки авторизации).

## [0.0.48] - 2026-12-17

### Added
- **Компиляция нативных модов Horizon (`launcher/horizon_native.rs`):**
  - Добавлена автоматическая загрузка и кеширование компилятора `horizon-launcher.exe` (`launcher@0.2.107`, с проверкой SHA-256) и SDK-базы `nightly-2026-11-22-f1bb66f` с подготовкой ресурсов 26.3.
  - Определение нативных `.hmod` пакетов (`has_native_code` по `Cargo.toml` / `[native]` в `horizon-mod.toml`), сохранение исходного `horizon-mod.toml` без обрезки при установке, автосборка кастомного `native-<hash>/horizon-client.exe` перед запуском и переключение бинарника при старте игры.
  - Вкладка контента сборки Horizon теперь отображает статус сборки нативных модов (`Собрано` / `Нужна пересборка`) с кнопкой ручной сборки/пересборки (`horizon_native_status`, `horizon_build_native_mods`).
- **Скины и плащи Horizon (`launcher/horizon.rs`):** передача выбранного оффлайн-скина (`HORIZON_OFFLINE_SKIN`, `HORIZON_OFFLINE_SKIN_MODEL`) и плаща (`HORIZON_OFFLINE_CAPE`) в процесс `horizon-client.exe` с автоматическим даунскейлом HD-скинов до 64x64 / 64x32.

### Changed
- **База Modrinth App 0.24.0 → 0.24.2:** перенесены все исправления и улучшения десктопного лаунчера из официальных релизов `Modrinth App v0.24.1` и `v0.24.2`.
  - **Дублирование сборок (`duplicate-instance-modal.vue`, `install/runner.rs`):** при дублировании сборки теперь можно сразу задать новое имя и иконку (загрузить, сгенерировать случайную, настроить или автоматически перекрасить сгенерированную иконку).
  - **Контекстные меню и клавиатурная навигация (`ContextMenu.vue`, `use-instance-menu.ts`):** унифицированы контекстные меню сборок (добавлены «Настройки» и «Создать ярлык», «Новая группа» в контекстном меню групп/библиотеки, зажатый `Shift` переключает «Открыть папку» на «Копировать путь»); `Shift+Enter` открывает контекстное меню для элемента в фокусе, а `Esc`/`Tab` возвращает фокус назад.
  - **Улучшения светлой темы (`variables.scss`, `classes.scss`, `tailwind-utilities.css`):** добавлены тени карточек (`--shadow-card`, `card-surface`) и согласованные контрасты поверхностей/чекбоксов/переключателей.
  - **Масштабирование интерфейса (Dev-флаг `app_zoom`):** добавлена настройка масштаба интерфейса от 50% до 200% во вкладке «Внешний вид» (при активации флага `app_zoom` в режиме разработчика).

### Fixed
- **Уведомления о приглашениях в общие сборки (`use-shared-instance-invite-handler.ts`):** приглашения к удалённым общим сборкам теперь автоматически помечаются прочитанными при попытке просмотра или установки.
- **Статус проекта на модерации (`ProjectPageHeader.vue`, `pages/project/Index.vue`):** бейдж статуса проверки показывается только участникам проекта и модераторам.
- **Оптимистичное обновление пользовательских настроек (`user-preferences.ts`):** устранено перезаписывание локально ожидающих изменений при параллельных запросах настроек.
- **Запуск Fabric на Java 8 (`launcher/args.rs`):** флаг `-XX:-UseBASE64Intrinsics` теперь автоматически удаляется из JVM-аргументов при запуске на Java ниже 17.
- **Ассеты 26.4 снапшотов и релизов (`launcher/download.rs`, `launcher/mod.rs`):** `download_assets_index` и предзапусковая проверка теперь валидируют SHA-1 кешированного `assets/indexes/*.json`, скачивают с проверкой SHA-1 и сохраняют оригинальные байты без пересборки JSON (с безопасным фоллбэком на кеш при ошибке сети).
- **Гонка авторизации (`state/minecraft_auth.rs`):** добавлена пер-аккаунтная синхронизация обновления токенов (`REFRESH_STATES` + 30s backoff при `429`/`5xx`/сетевых ошибках), а из `Credentials::get_active()` убран фоновый refresh, исправляющий ошибку `missing field access_token at line 3 column 1` при запуске лаунчера.

## [0.0.47] - 2026-12-13

### Fixed
- **База данных настроек (issue #3):**
  - Добавлена миграция `20261212120000_settings-legacy-ui-columns.sql`, создающая 19 отсутствующих колонок таблицы `settings` (`sync_features_across_devices`, `show_files_tab_in_instances`, `show_worlds_tab_in_instances`, `show_screenshots_tab_in_instances`, `show_skin_selector_in_sidebar`, `show_jump_in`, `always_show_copy_details`, `hide_installed_modpacks`, `advanced_filters_collapsed`, `dismissed_photosensitivity_filter_warning`, `friends_active_collapsed`, `friends_online_collapsed`, `friends_offline_collapsed`, `friends_pending_collapsed`, `refocus_on_game_close`, `compact_instance_cards`, `show_play_time`, `warn_on_unknown_modpacks`, `skip_non_essential_warnings`) со значениями по умолчанию из `settings.rs`. Исправлен сбой запуска `no such column: sync_features_across_devices` как на существующих, так и на чистых установках.
  - В `db.rs` добавлена идемпотентная проверка `ensure_settings_legacy_columns` на случай, если колонки уже были добавлены пользователем вручную.
- **Horizon (issue #4 и установка на чистых ПК):**
  - В релиз вошло удаление флага `--complete` из `horizon-prepare` (заменён необязательным вызовом `horizon-prepare sounds`), исправляющее ошибку `unrecognized argument: --complete` при создании сборки Horizon `v0.2.97.1`. Ранее коммит `716533806` не попал в `0.0.46` из-за сбоя Gradle в `modrinth-sandbox` на CI.
  - Исправлена ошибка `horizon-prepare: error: Missing C:\...\meta\libraries\...` на чистых ПК: `install_horizon` теперь напрямую использует pinned `manifest.json` (`11f1aefe...`) и через `ensure_pinned_manifest_files` докачивает нужные артефакты (включая `org/lwjgl/lwjgl-freetype/3.4.3/...`), `assetIndex` `34.json` и `26.3.jar`.
- **Bedrock Edition:**
  - В релиз вошли удаление отсутствующей зависимости `Microsoft.Services.Store.Engagement` из UWP `AppxManifest.xml` (`0x80073CF3`) и отображение реального прогресса распаковки в байтах.

## [0.0.46] - 2026-12-07

### Added
- **Новый лоадер Horizon (Minecraft: Java Edition 26.3 на Rust):**
  - В меню создания сборки добавлен лоадер **Horizon** (`26.3`) с выбором сборки (`0.2.97.1 (Offline)`, `0.2.97 + Oneshot`).
  - Реализована автоматическая загрузка клиента Horizon, оригинального манифеста `26.3` из `research-lock.json`, Java 25 и подготовка ресурсов через `horizon-prepare.exe` прямо при создании сборки с отображением прогресса.
  - Реализован запуск `horizon-client.exe` с пробросом сессии активного аккаунта (или оффлайн-профиля), отслеживанием процесса и логов.
- **Поиск и управление модами для Horizon:**
  - Добавлена страница поиска контента для Horizon (`/browse/horizon/:projectType`, `BrowseHorizon.vue`): вкладка **Моды** работает с каталогом `.hmod` (проверка SHA-256, установка в `horizon-mods/` и активация в `horizon-mods.txt`), а вкладки **Ресурспаки** и **Шейдеры** используют официальный поиск Modrinth под `26.3`.
  - На вкладке **Контент** внутри сборок Horizon отображаются установленные `.hmod` моды с возможностью включения/отключения и удаления.

### Changed
- **Меню загрузок и прогресс-бары:**
  - Индикаторы, бейджи и прогресс-бары загрузок в панели задач и уведомлениях переведены с захардкоженного зелёного на текущий акцентный цвет (`--color-brand` / `--color-brand-highlight`).
  - Обновлён заголовок фоновых загрузок по умолчанию (`Установка компонентов` вместо `Bedrock / Установка`).
- **Вкладка «Файлы»:** убран лишний описательный текст про оптимизацию дискового пространства и Hardlinks, оставлена кнопка «Дедупликация модов».

### Fixed
- **Локальные серверы:**
  - В `apps/app/build.rs` разрешены все 13 команд плагина `local-server`, исправлена ошибка `local_server_list_backups not allowed. Command not found`.
  - В `local_server_start` добавлен автоматический подбор и установка требуемой версии Java (включая Java 25 для серверов `26.x`) с поиском в `meta\java_versions`.
- **События и рендер:**
  - Обновлены сгенерированные `postcard`-биндинги `ModLoader` (убрана ошибка `Failed to decode app event from channel: variant not implemented`).
  - Добавлена защита от ошибки `TresJS` (`Cannot read properties of null (reading 'scene')`) при размонтировании 3D-превью скина.
- **Horizon (страница мода, поиск, моды и запуск):**
  - Страница мода Horizon (`HorizonProject.vue`) переведена на стандартные компоненты Modrinth UI (`ProjectPageHeader`, `ProjectSidebarLinks`, `ProjectSidebarCreators`, `ProjectSidebarTags`, `ProjectSidebarDetails`, `ProjectPageDescription` с рендером Markdown, `ProjectPageVersions`), с отображением авторов, лицензии и ссылок на GitHub / Issues.
  - Подключён живой индекс `dl.playhorizon.dev/mods/index.json` с категориями, тегами и поддержкой нативных модов (`native-mod` в `horizon-native-mods/`); в `BrowseHorizon.vue` подвязана фильтрация по категориям.
  - Добавлена очистка `horizon-mod.toml` внутри `.hmod` после проверки SHA-256 для совместимости с `Horizon Nightly`, а на вкладке «Контент» отображаются реальный автор и версия вместо «Неизвестно».
  - Убран ложный вызов «Установка компонентов» при каждом запуске (проверка по `asset-index.json` / `.horizon-prepare.lock` / `--check` и локальному кэшу без лишнего запроса к GitHub API), добавлены автоустановка `vc_redist.x64.exe` и синхронизация pinned-манифеста `26.3.json`.
  - Исправлены перевод описаний в поиске (`use-search-translation.ts`), краш `ProjectSidebarCompatibility` (`project_types?.includes`) и `ReferenceError: cleanTitle is not defined` в `project/Index.vue`.
  - Убран флаг `--complete` из `horizon-prepare` (заменён необязательным вызовом `horizon-prepare sounds`) для совместимости со сборкой `v0.2.97.1`.
- **Bedrock Edition:**
  - Исправлена ошибка регистрации старых UWP-версий (`0x80073CF3`): из `AppxManifest.xml` удаляется отсутствующая зависимость `Microsoft.Services.Store.Engagement`.
  - Исправлено отображение прогресса «Распаковка переопределений» (`extracting_overrides`): передаются реальные байты вместо `0..100 Б`.

## [0.0.45] - 2026-12-04

### Added
- **База Modrinth App 0.23.6 → 0.24.0:**
  - Перенесены песочница (`modrinth-sandbox`), автосохранение настроек, обновлённый store контента и синхронизация `game_options` / `synced_packs`.
  - Добавлены новые коллекции скинов из Modrinth 0.24.0 (`Dungeons Hero`, `Wilderness Bound` и другие).
  - Добавлена поддержка создания серверов на новых версиях Minecraft (`26.x`).
- **Настройки и визуальный стиль (порт AstralRinth):**
  - Добавлена отдельная вкладка настроек **Bedringh** (`KLauncher`, `Bedrock`, визуальные настройки, управление `Authlib Injector`).
  - Добавлен режим **Liquid Glass** (полупрозрачные поверхности и размытие интерфейса).
  - Добавлены миниатюры сборок (`thumbnails`), проброс логов WebView и улучшенный менеджер внешней библиотеки авторизации (`Authlib Injector`).

### Changed
- **Внешний вид и палитра:**
  - Восстановлены 16 оригинальных пресетов акцентного цвета, кастомная палитра и переключатель чиби-персонажа в настройках внешнего вида.
  - Тег `Beta` во вкладках настроек переведён на текущий акцентный цвет (`text-brand`) вместо захардкоженного зелёного.
  - Обновлены локализации интерфейса и адаптивная сетка карточек скинов при растягивании окна.

### Fixed
- **Авторизация и запуск игры:**
  - Исправлена ошибка команды `modrinth_login` (`invalid args flow: expected map with a single key`) при входе в аккаунт Modrinth.
  - Исправлен оффлайн-запуск Minecraft `1.16.4` и `1.16.5`.
  - Исправлена проверка окружения GDK для Bedrock-инструментов.
- **Интерфейс и окна:**
  - Исправлена обводка кнопки «Играть» на карточках в поиске серверов — рамка теперь корректно отображается как с включённым Liquid Glass, так и без него.
  - Восстановлен акцентный цвет кнопки «Играть» на главной странице.
  - Убраны лишние круги вокруг кнопок управления окном и рамки вокруг аккаунтов при включённом Liquid Glass.
  - Исправлены пробелы в сетке скинов из-за некорректного пересчёта ширины окна.
  - Исправлено отображение рамки окна Windows (`SWP_FRAMECHANGED`), модальное окно настроек и позиционирование выпадающих списков (`Combobox`).
  - Убран таймаут загрузки внешнего скрипта `tally.so` в консоли.

### Removed
- Удалён экран первичного онбординга (`OnboardingChecklist`).
- Убраны неактуальные пункты «Создать сборку по коду (Bedringh ID)» в окне создания инстанса и «Живая сборка» на вкладке «Поделиться».

## [0.0.44] - 2026-11-25

### Fixed
- **Контент-таб (моды, ресурс-паки, шейдеры):**
  - Исправлена гонка в `providers/content-install.ts` и переведена подписка событий установки с `instance_listener` на `appEvents.on('instance', ...)`, из-за чего скачанный контент оставался неактивным (`installing: true`) до перезапуска лаунчера.
  - Убрана лишняя сетевая перевалидация (`must_revalidate`) и блокировка реальных элементов через `installingBuffer` в `pages/instance/content/index.vue` после завершения установки — свежескачанный контент становится активным сразу.
- **Оффлайн-мультиплеер (LAN / Radmin VPN / ZeroTier):**
  - Добавлен встроенный локальный Yggdrasil-сервер (`127.0.0.1:<port>`) с автоматической инъекцией `authlib-injector` для оффлайн-аккаунтов (`packages/app-lib/src/launcher/bedringh.rs`, `mod.rs`), позволяющий подключаться друг к другу в LAN-мирах без ошибки «Недействительная сессия» и без внешнего хостинга.
- **Оффлайн / локальные скины:**
  - Убраны сетевые запросы на недоступный сервер `bedringh.duckdns.org:3100` при запуске игры (`packages/app-lib/src/launcher/mod.rs`, `bedringh.rs`) и смене скина (`packages/app-lib/src/api/minecraft_skins.rs`), оставлен локальный `CustomSkinLoader` + fallback `mc-heads.net`.

### Removed
- **Серверные функции, завязанные на закрытый хостинг (`bedringh.duckdns.org`):**
  - Удалены чаты и система друзей (`SocialChats.vue`, `BedringhChatThread.vue`, `BedringhFriendsList.vue`, `FriendsDrawer.vue`, `AddFriendModal.vue`, `SocialSettings.vue`, `bedringh-friends.ts`, `bedringh-play-invite.ts`), вкладка `/chats` из навигации и роутера.
  - Удалены Bedringh ID авторизация и облачная синхронизация (`BedringhAuthModal.vue`, `use-bedringh-account.ts`, `bedringh-settings-sync.ts`, `bedringh-servers-sync.ts`, `bedringh-game-accounts-sync.ts`) из `App.vue`, `AccountsCard.vue` и настроек.
  - Удалены облачные сборки / паки по коду (`BedringhCloudPackModal.vue`, `CloudPackPublishModal.vue`, `CloudPackVersionsModal.vue`, `bedringh-cloud-packs.ts`) из библиотеки, баннеров инстанса и вкладки «Поделиться» (оставлен локальный экспорт `.mrpack` и копирование списка модов).
  - Удалены Bedringh Хостинг / лобби / VDS-туннель (`Servers.vue`, `CreateHostModal.vue`, `bedringh-lobby.ts`, `bedringh-tunnel.ts`, `bedringh-network-config.ts`, `bedringh-lan-detect.ts`, `bedringh-server-categories.ts`) из боковой панели и `local-servers.ts` (локальные серверы на ПК продолжают работать автономно).
