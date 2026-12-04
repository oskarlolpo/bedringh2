# Changelog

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
