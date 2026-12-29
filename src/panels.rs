use super::*;
impl Ui {
    pub fn settings(self: &App, requested: &str) {
        let c = self.config.borrow().clone();
        self.footer
            .set_text(tr!("Ctrl ,   Настройки", "Ctrl ,   Settings"));
        let body = col(9);
        let modes = line(8);
        let local = g::ToggleButton::with_label(tr!("Локально  ·  Qwen 2.5", "Local  ·  Qwen 2.5"));
        let remote = g::ToggleButton::with_label(tr!("Внешний API", "External API"));
        remote.set_group(Some(&local));
        for b in [&local, &remote] {
            b.add_css_class("mode");
            b.set_hexpand(true);
            modes.append(b)
        }
        modes.set_homogeneous(true);
        body.append(&label(
            tr!("МОДЕЛЬ ДЛЯ ЧАТА И ПЕРЕВОДА", "CHAT AND TRANSLATION MODEL"),
            "eyebrow",
        ));
        body.append(&modes);
        let addr = entry(
            tr!("Адрес API, включая /v1", "API URL including /v1"),
            &c.base,
        );
        let model = entry(tr!("Идентификатор модели", "Model ID"), &c.model);
        let key = g::PasswordEntry::builder()
            .placeholder_text(tr!(
                "Ключ API  ·  оставить пустым, чтобы сохранить текущий",
                "API key  ·  leave blank to keep the current key"
            ))
            .build();
        let external = col(7);
        external.append(&label(
            tr!("Адрес сервера и модель", "Server URL and model"),
            "muted",
        ));
        external.append(&addr);
        external.append(&model);
        external.append(&key);
        let u = self.clone();
        let a = addr.clone();
        external.append(&btn(
            tr!("Удалить ключ этого сервера", "Delete key for this server"),
            "",
            move || {
                let base = a.text().to_string();
                let x = u.clone();
                background(
                    move || ai::set_key(&base, ""),
                    move |r| {
                        x.say(
                            r.as_ref()
                                .err()
                                .map_or(tr!("Ключ удалён", "Key deleted"), String::as_str),
                        )
                    },
                )
            },
        ));
        let info = wrap(
            if platform::sandbox() {
                tr!(
                    "Для загрузки модели выполните flatpak run --command=takt-model io.github.dreamw0rk.Takt. Модель работает до закрытия окна.",
                    "Run flatpak run --command=takt-model io.github.dreamw0rk.Takt to download the model. It runs until Takt closes."
                )
            } else {
                tr!(
                    "Модель запускается при первом обращении и выгружается через 30 минут.",
                    "The model starts on the first request and stops after 30 minutes."
                )
            },
            "muted",
            74,
        );
        body.append(&info);
        body.append(&external);
        let r = remote.clone();
        let ext = external.clone();
        let desc = info.clone();
        remote.connect_toggled(move|b|{let on=b.is_active();ext.set_visible(on);desc.set_text(if on{tr!("Текст и контекст текущего диалога будут отправлены выбранному серверу. Ключ хранится в системной связке ключей.", "Your message and conversation context go to the selected server. The key stays in the system keyring.")}else{tr!("Модель работает на этом компьютере. При первом обращении ей нужно несколько секунд на запуск.", "The model runs on this computer. It takes a few seconds to start on the first request.")})});
        external.set_visible(c.remote);
        remote.set_active(c.remote);
        local.set_active(!c.remote);
        let layout = line(12);
        let side = col(3);
        side.add_css_class("side");
        side.set_size_request(216, -1);
        let query = entry(tr!("Поиск настроек", "Search settings"), "");
        query.set_width_chars(14);
        self.settings_search.set(Some(&query));
        side.append(&query);
        layout.append(&side);
        let stack = g::Stack::new();
        stack.set_hexpand(true);
        stack.set_vexpand(true);
        layout.set_vexpand(true);
        layout.append(&stack);
        let general = col(12);
        let language_label = tr!("Язык интерфейса", "Interface language");
        let language =
            g::DropDown::from_strings(&[tr!("Системный", "System default"), "Русский", "English"]);
        language.set_selected(
            i18n::LANGUAGES
                .iter()
                .position(|v| *v == c.ui_language)
                .unwrap_or(0) as u32,
        );
        language.update_property(&[g::accessible::Property::Label(language_label)]);
        let language_row = line(12);
        let caption = label(language_label, "");
        caption.set_hexpand(true);
        language_row.append(&caption);
        language_row.append(&language);
        general.append(&language_row);
        let bind = col(7);
        let clipboard = col(10);
        let calendar = col(10);
        let widgets = col(8);
        let party = col(10);
        let links = col(9);
        let tools = col(9);
        let notes = col(9);
        let symbols = col(10);
        symbols.append(&label(tr!("Оттенок кожи", "Skin tone"), "title"));
        let tone = g::DropDown::from_strings(&symbols::tones());
        tone.set_selected(c.skin_tone.min(5) as u32);
        tone.set_halign(Align::Start);
        symbols.append(&tone);
        symbols.append(&wrap(tr!("Этот оттенок будет применяться к совместимым эмодзи. Ctrl и стрелки влево или вправо переключают группы. Page Up и Page Down листают страницы.", "Use this tone for supported emoji. Ctrl and the left or right arrow switch categories. Page Up and Page Down change pages."),"muted",74));
        let forget = g::CheckButton::with_label(tr!(
            "Очистить недавние при сохранении",
            "Clear recent items when saving"
        ));
        forget.set_sensitive(!c.recent.is_empty());
        symbols.append(&forget);
        symbols.append(&self.action(tr!("Открыть символы", "Open symbols"), "emoji", ""));

        let windows = col(9);
        if platform::sandbox() {
            general.append(&label(
                if platform::host() {
                    tr!("FLATPAK · ИНТЕГРАЦИЯ", "FLATPAK · DESKTOP INTEGRATION")
                } else {
                    tr!("FLATPAK · ОГРАНИЧЕННЫЙ РЕЖИМ", "FLATPAK · LIMITED MODE")
                },
                "eyebrow",
            ));
            general.append(&wrap(if platform::host() {
                tr!("Вы разрешили команды хоста на этот запуск. Буфер и виджет работают до конца сеанса или ручного отключения.", "You allowed host commands for this launch. The clipboard and widget services run until you turn them off or sign out.")
            } else {
                tr!("Приложения, окна, события Niti и фоновые службы требуют доступа к командам хоста. Для разового включения закройте Такт и запустите команду ниже. Разрешение даёт полный доступ к командам пользователя.", "Apps, windows, Niti events and background services need access to host commands. To enable access for one launch, close Takt and run the command below. This grants full access to commands as your user.")
            }, "muted", 71));
            if platform::limited() {
                let command = wrap(
                    "flatpak run --talk-name=org.freedesktop.Flatpak --env=TAKT_HOST=1 io.github.dreamw0rk.Takt",
                    "micro",
                    72,
                );
                command.set_selectable(true);
                general.append(&command);
            }
        }
        general.append(&label(tr!("ВНЕШНИЙ ВИД", "APPEARANCE"), "eyebrow"));
        general.append(&label(tr!("Тема системы", "System theme"), "title"));
        general.append(&wrap(tr!("Палитра и акцент обновляются вслед за Niti. Смена темы доступна в разделе «Оформление» системных настроек.", "Colors and accents follow Niti. To change themes, open Appearance in system settings."),"muted",72));
        if !platform::limited() {
            general.append(&self.action(
                tr!("Открыть настройки системы ↗", "Open system settings ↗"),
                "app:org.plafon.NitiSettings",
                "",
            ));
        }
        general.append(&g::Separator::new(H));
        general.append(&label(
            tr!("КЛАВИШИ И ЗАПУСК", "SHORTCUTS AND LAUNCH"),
            "eyebrow",
        ));
        for (k, t) in [
            (
                if platform::sandbox() {
                    tr!("Меню приложений", "Application menu")
                } else {
                    "Super P"
                },
                "Selecta",
            ),
            (
                if platform::sandbox() {
                    "/"
                } else {
                    "Super P × 2"
                },
                "Launcha",
            ),
            ("Ctrl ,", tr!("Настройки", "Settings")),
            ("Ctrl K", tr!("Действия", "Actions")),
        ] {
            let row = line(16);
            let l = label(k, "micro");
            l.set_size_request(135, -1);
            row.append(&l);
            row.append(&label(t, ""));
            general.append(&row)
        }
        let toggle = |view: &g::Box, s: &str, on: bool| {
            let b = g::CheckButton::with_label(s);
            b.set_active(on);
            view.append(&b);
            b
        };
        body.append(&g::Separator::new(H));
        body.append(&label(tr!("ИСТОРИЯ", "HISTORY"), "eyebrow"));
        let hist = toggle(
            &body,
            tr!(
                "Сохранять диалоги на этом компьютере",
                "Save conversations on this computer"
            ),
            c.history,
        );
        body.append(&wrap(tr!("У каждой модели свой список диалогов. В приватном режиме сообщения не записываются на диск.", "Each model has its own history. Private chats are never saved to disk."),"muted",70));
        body.append(&label(tr!("Переводчик", "Translator"), "title"));
        body.append(&wrap(tr!("Словарные варианты для русских и английских слов доступны локально. Перевод через выбранную модель запускается по Enter. В меню «Ещё языки» можно выбрать два дополнительных перевода.", "Russian and English dictionary entries are available offline. Press Enter to translate with the selected model. Choose up to two additional translations under More languages."),"muted",70));
        let clip = toggle(
            &clipboard,
            tr!(
                "Хранить последние 150 копирований на этом компьютере",
                "Save the last 150 clipboard items on this computer"
            ),
            c.clipboard,
        );
        clipboard.append(&wrap(tr!("При включении wl-paste и cliphist сохраняют содержимое буфера, включая чувствительные данные. Выключение останавливает запись и сохраняет старые элементы.", "When enabled, wl-paste and cliphist save clipboard contents, including sensitive data. Turning history off stops recording and keeps existing entries."),"muted",72));
        clipboard.append(&self.action(tr!("Открыть буфер", "Open clipboard"), "clipboard", ""));
        let hide = toggle(
            &calendar,
            tr!("Скрывать названия событий", "Hide event titles"),
            c.hide,
        );
        calendar.append(&label(
            tr!(
                "Календари Niti  ·  Evolution Data Server",
                "Niti calendars  ·  Evolution Data Server"
            ),
            "muted",
        ));
        calendar.append(&self.action(tr!("Открыть расписание", "Open schedule"), "calendar", ""));
        let burst = salute::editor(&party, &c);
        let dashboard = summary::editor(&widgets, &c);
        if platform::limited() {
            clip.set_sensitive(false);
            dashboard.enabled.set_sensitive(false);
            for page in [&clipboard, &widgets, &windows, &calendar] {
                page.prepend(&wrap(platform::limited_hint(), "muted", 70));
            }
        }
        links.append(&self.action(tr!("Добавить ссылку", "Add link"), "link", ""));
        links.append(&self.action(tr!("Все ссылки", "All links"), "links", ""));
        for (i, link) in c.links.iter().enumerate() {
            links.append(&self.action(&link.name, &format!("link:{i}"), ""))
        }
        for item in tools::micros() {
            tools.append(&self.action(&item.name, &item.action, ""))
        }
        notes.append(&label(
            tr!(
                "Автосохранение в локальный файл",
                "Autosave to a local file"
            ),
            "title",
        ));
        notes.append(&wrap(&cfg("scratchpad.md").to_string_lossy(), "micro", 65));
        notes.append(&wrap(tr!("Изменения в другом редакторе появятся в черновике автоматически. Ctrl + F открывает поиск, Ctrl + плюс и Ctrl + минус меняют размер текста.", "The scratchpad picks up changes from other editors. Press Ctrl + F to search, Ctrl + plus or minus to change the text size."), "muted",68));
        notes.append(&self.action(tr!("Открыть черновик", "Open scratchpad"), "notes", ""));
        windows.append(&self.action(tr!("Переключение окон", "Switch windows"), "windows", ""));
        windows.append(&self.action(
            tr!("Размеры и раскладки окон", "Window sizes and layouts"),
            "layout",
            "",
        ));
        let available = apps();
        let rows = preferences::bindings(&available, &c, &bind);
        let parent = self.stack.borrow().last().cloned().unwrap_or_default();
        preferences::sidebar(
            &side,
            &stack,
            &query,
            &[
                (
                    "general",
                    "takt-sliders-symbolic",
                    tr!("Основные", "General"),
                    &general,
                ),
                (
                    "home",
                    "takt-keys-symbolic",
                    tr!("Назначения", "Key bindings"),
                    &bind,
                ),
                (
                    "links",
                    "takt-link-symbolic",
                    tr!("Быстрые ссылки", "Quick links"),
                    &links,
                ),
                (
                    "windows",
                    "takt-windows-symbolic",
                    tr!("Окна", "Windows"),
                    &windows,
                ),
                (
                    "calendar",
                    "takt-calendar-symbolic",
                    tr!("Расписание", "Schedule"),
                    &calendar,
                ),
                (
                    "clipboard",
                    "takt-clipboard-symbolic",
                    tr!("Буфер", "Clipboard"),
                    &clipboard,
                ),
                (
                    "emoji",
                    "takt-smile-symbolic",
                    tr!("Символы", "Symbols"),
                    &symbols,
                ),
                (
                    "chat",
                    "takt-chat-symbolic",
                    tr!("Беседа и переводчик", "Chat and translation"),
                    &body,
                ),
                (
                    "notes",
                    "takt-notes-symbolic",
                    tr!("Черновик", "Scratchpad"),
                    &notes,
                ),
                (
                    "micro",
                    "takt-terminal-symbolic",
                    tr!("Мини-приложения", "Mini apps"),
                    &tools,
                ),
                (
                    "salute",
                    "takt-salute-symbolic",
                    tr!("Салют", "Confetti"),
                    &party,
                ),
                (
                    "widgets",
                    "takt-widgets-symbolic",
                    tr!("Сводка", "Overview"),
                    &widgets,
                ),
            ],
            match if matches!(requested, "salute" | "widgets") {
                requested
            } else {
                parent.as_str()
            } {
                "private" | "translate" | "history" => "chat",
                "search" | "apps" => "home",
                target => target,
            },
        );
        let controls = line(8);
        let u = self.clone();
        let save = btn(tr!("Сохранить", "Save"), "primary", move || {
            let is_remote = r.is_active();
            let mut c = u.config.borrow().clone();
            c.ui_language = i18n::LANGUAGES
                .get(language.selected() as usize)
                .copied()
                .unwrap_or_default();
            let addr = addr.text();
            let name = model.text();
            let key_text = key.text();
            if is_remote {
                match ai::endpoint(&addr) {
                    Ok(a) => c.base = a,
                    Err(e) => {
                        u.say(&e);
                        return;
                    }
                }
            } else if addr.trim().is_empty() {
                c.base.clear()
            }
            if is_remote && name.trim().is_empty() {
                u.say(tr!("Укажите идентификатор модели", "Enter a model ID"));
                return;
            }
            c.model = name.trim().to_owned();
            c.remote = is_remote;
            c.widget = dashboard.enabled.is_active();
            c.summary = dashboard.layout();
            c.salute = burst.borrow().clone();
            if c.widget && !c.summary.any_enabled() {
                u.say(tr!(
                    "Для сводки выберите хотя бы один блок",
                    "Select at least one overview block"
                ));
                return;
            }
            c.hide = hide.is_active();
            c.history = hist.is_active();
            c.clipboard = clip.is_active();
            c.skin_tone = tone.selected().min(5) as u8;
            if forget.is_active() {
                c.recent.clear()
            }
            c.bindings.clear();
            let mut used = std::collections::HashSet::new();
            for (entry, choice, values) in &rows {
                let k = entry.text().to_uppercase();
                let Some(v) = values.get(choice.selected() as usize) else {
                    continue;
                };
                if k.is_empty() || v.is_empty() {
                    continue;
                }
                if k.len() != 1
                    || !k.chars().all(|c| c.is_ascii_alphanumeric())
                    || !used.insert(k.clone())
                {
                    u.say(tr!(
                        "Назначьте каждой команде отдельную латинскую букву или цифру",
                        "Assign a unique Latin letter or digit to each command"
                    ));
                    return;
                }
                let default = match k.as_str() {
                    "C" => Some("calendar"),
                    "I" => Some("chat"),
                    "M" => Some("more"),
                    _ => "TFSPG"
                        .find(&k)
                        .and_then(|i| available.iter().filter(|x| x.hint == "★").nth(i))
                        .map(|x| x.action.as_str()),
                };
                if default != Some(v.as_str()) {
                    c.bindings.insert(k, v.clone());
                }
            }
            if c.bindings.len() > 16 {
                u.say(tr!(
                    "Доступно до 16 назначений",
                    "Up to 16 key bindings are available"
                ));
                return;
            }
            let changed = ai::identity(&c) != ai::identity(&u.config.borrow())
                || c.history != u.config.borrow().history;
            let old_widget = u.config.borrow().widget;
            let previous_layout = u.config.borrow().summary.clone();
            let old_clip = u.config.borrow().clipboard;
            let x = u.clone();
            let id = u.ticket.get();
            let k = key_text.to_string();
            let base = c.base.clone();
            if !k.is_empty() && is_remote {
                u.say(tr!(
                    "Сохраняю ключ в связке ключей…",
                    "Saving key to the keyring…"
                ))
            }
            background(
                move || {
                    if !k.is_empty() && is_remote {
                        ai::set_key(&base, &k)
                    } else {
                        Ok(())
                    }
                },
                move |res| {
                    if let Err(e) = res {
                        x.say(&e);
                        return;
                    }
                    if id != x.ticket.get() {
                        return;
                    }
                    if !x.update(|z| *z = c.clone()) {
                        return;
                    }
                    if i18n::apply(c.ui_language) {
                        x.refresh_language();
                    }
                    if changed {
                        x.chat.replace(ai::Chat::new(&c));
                        x.draft.borrow_mut().clear();
                    }
                    if old_clip != c.clipboard && !platform::service(c.clipboard, "clipboard") {
                        x.update(|config| config.clipboard = old_clip);
                        x.say(tr!(
                            "Проверьте службу takt-clipboard",
                            "Check the takt-clipboard service"
                        ));
                        return;
                    }
                    if old_widget != c.widget && !platform::service(c.widget, "widget") {
                        x.update(|cfg| {
                            cfg.widget = old_widget;
                            cfg.summary = previous_layout;
                        });
                        x.say(tr!(
                            "Не удалось изменить службу сводки. Проверьте takt-widget.service.",
                            "Could not change the overview service. Check takt-widget.service."
                        ));
                        return;
                    }
                    if x.stack.borrow().is_empty() {
                        x.show("home")
                    } else {
                        x.back()
                    }
                },
            )
        });
        let title = label(tr!("ТАКТ  ·  НАСТРОЙКИ", "TAKT  ·  SETTINGS"), "brand");
        title.set_hexpand(true);
        controls.append(&title);
        let x = self.clone();
        controls.append(&btn(tr!("Отмена", "Cancel"), "", move || x.back()));
        save.set_tooltip_text(Some(tr!(
            "Сохранить настройки · Ctrl S",
            "Save settings · Ctrl S"
        )));
        self.settings_save.set(Some(&save));
        controls.append(&save);
        self.body.append(&controls);
        self.body.append(&g::Separator::new(H));
        self.body.append(&layout)
    }
    pub fn edit(self: &App) {
        let Some(item) = self.rows.borrow().get(self.cursor.get()).cloned() else {
            return;
        };
        if let Some(i) = item
            .action
            .strip_prefix("link:")
            .and_then(|s| s.parse().ok())
        {
            self.stack.borrow_mut().push("links".into());
            self.show("edit-link");
            clear(&self.body);
            self.link(Some(i));
        } else if let Some(id) = item.action.strip_prefix("chat:") {
            let Some(c) = ai::history(&self.config.borrow())
                .into_iter()
                .find(|x| x.id == id)
            else {
                return;
            };
            let edit = entry(tr!("Название", "Name"), &c.title);
            let u = self.clone();
            edit.connect_activate(move |e| {
                let mut chat = c.clone();
                chat.title = e.text().to_string();
                if !chat.title.is_empty() && chat.persist().is_ok() {
                    u.show("history")
                }
            });
            self.body.prepend(&edit);
            edit.grab_focus();
        }
    }
    pub fn link(self: &App, idx: Option<usize>) {
        self.head
            .set_text(tr!("ТАКТ   /   БЫСТРАЯ ССЫЛКА", "TAKT   /   QUICK LINK"));
        let saved = idx
            .and_then(|i| self.config.borrow().links.get(i).cloned())
            .unwrap_or_default();
        let n = entry(tr!("Название", "Name"), &saved.name);
        let url = entry(
            tr!("Адрес сайта или путь к файлу", "Website URL or file path"),
            &saved.url,
        );
        let alias = entry(tr!("Короткое имя", "Short name"), &saved.alias);
        for e in [&n, &url, &alias] {
            self.body.append(e)
        }
        n.grab_focus();
        let u = self.clone();
        self.body.append(&btn(
            tr!("Сохранить", "Save"),
            "primary",
            move || {
                if n.text().trim().is_empty() || open_url(&url.text()).is_none() {
                    u.say(tr!(
                        "Укажите название и корректный адрес",
                        "Enter a name and a valid address"
                    ));
                    return;
                }
                let l = Link {
                    name: n.text().to_string(),
                    url: url.text().to_string(),
                    alias: alias.text().to_string(),
                };
                if u.update(|c| {
                    if let Some(i) = idx {
                        c.links[i] = l
                    } else {
                        c.links.push(l)
                    }
                }) {
                    u.back()
                }
            },
        ));
        self.footer
            .set_text(tr!("Tab  Следующее поле", "Tab  Next field"));
    }
}
