use super::*;
impl Ui {
    pub fn settings(self: &App, requested: &str) {
        let c = self.config.borrow().clone();
        self.footer.set_text("Ctrl ,   Настройки");
        let body = col(9);
        let modes = line(8);
        let local = g::ToggleButton::with_label("Локально  ·  Qwen 2.5");
        let remote = g::ToggleButton::with_label("Внешний API");
        remote.set_group(Some(&local));
        for b in [&local, &remote] {
            b.add_css_class("mode");
            b.set_hexpand(true);
            modes.append(b)
        }
        modes.set_homogeneous(true);
        body.append(&label("МОДЕЛЬ ДЛЯ ЧАТА И ПЕРЕВОДА", "eyebrow"));
        body.append(&modes);
        let addr = entry("Адрес API, включая /v1", &c.base);
        let model = entry("Идентификатор модели", &c.model);
        let key = g::PasswordEntry::builder()
            .placeholder_text("Ключ API  ·  оставить пустым, чтобы сохранить текущий")
            .build();
        let external = col(7);
        external.append(&label("Адрес сервера и модель", "muted"));
        external.append(&addr);
        external.append(&model);
        external.append(&key);
        let u = self.clone();
        let a = addr.clone();
        external.append(&btn(
            "Удалить ключ этого сервера",
            "",
            move || {
                let base = a.text().to_string();
                let x = u.clone();
                background(
                    move || ai::set_key(&base, ""),
                    move |r| x.say(r.as_ref().err().map_or("Ключ удалён", String::as_str)),
                )
            },
        ));
        let info = wrap(
            if platform::sandbox() {
                "Для загрузки модели выполните flatpak run --command=takt-model io.github.dreamw0rk.Takt. Модель работает до закрытия окна."
            } else {
                "Модель запускается при первом обращении и выгружается через 30 минут."
            },
            "muted",
            74,
        );
        body.append(&info);
        body.append(&external);
        let r = remote.clone();
        let ext = external.clone();
        let desc = info.clone();
        remote.connect_toggled(move|b|{let on=b.is_active();ext.set_visible(on);desc.set_text(if on{"Текст и контекст текущего диалога будут отправлены выбранному серверу. Ключ хранится в системной связке ключей."}else{"Модель работает на этом компьютере. При первом обращении ей нужно несколько секунд на запуск."})});
        external.set_visible(c.remote);
        remote.set_active(c.remote);
        local.set_active(!c.remote);
        let layout = line(12);
        let side = col(3);
        side.add_css_class("side");
        side.set_size_request(216, -1);
        let query = entry("Поиск настроек", "");
        query.set_width_chars(14);
        side.append(&query);
        layout.append(&side);
        let stack = g::Stack::new();
        stack.set_hexpand(true);
        stack.set_vexpand(true);
        layout.set_vexpand(true);
        layout.append(&stack);
        let general = col(12);
        let bind = col(7);
        let clipboard = col(10);
        let calendar = col(10);
        let widgets = col(8);
        let party = col(10);
        let links = col(9);
        let tools = col(9);
        let notes = col(9);
        let symbols = col(10);
        symbols.append(&label("Оттенок кожи", "title"));
        let tone = g::DropDown::from_strings(&symbols::TONES);
        tone.set_selected(c.skin_tone.min(5) as u32);
        tone.set_halign(Align::Start);
        symbols.append(&tone);
        symbols.append(&wrap("Этот оттенок будет применяться к совместимым эмодзи. Ctrl и стрелки влево или вправо переключают группы. Page Up и Page Down листают страницы.","muted",74));
        let forget = g::CheckButton::with_label("Очистить недавние при сохранении");
        forget.set_sensitive(!c.recent.is_empty());
        symbols.append(&forget);
        symbols.append(&self.action("Открыть символы", "emoji", ""));

        let windows = col(9);
        if platform::sandbox() {
            general.append(&label(
                if platform::host() {
                    "FLATPAK · ИНТЕГРАЦИЯ"
                } else {
                    "FLATPAK · ОГРАНИЧЕННЫЙ РЕЖИМ"
                },
                "eyebrow",
            ));
            general.append(&wrap(if platform::host() {
                "Вы разрешили команды хоста на этот запуск. Буфер и виджет работают до конца сеанса или ручного отключения."
            } else {
                "Приложения, окна, события Niti и фоновые службы требуют доступа к командам хоста. Для разового включения закройте Такт и запустите команду ниже. Разрешение даёт полный доступ к командам пользователя."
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
        general.append(&label("ВНЕШНИЙ ВИД", "eyebrow"));
        general.append(&label("Тема системы", "title"));
        general.append(&wrap("Палитра и акцент обновляются вслед за Niti. Смена темы доступна в разделе «Оформление» системных настроек.","muted",72));
        if !platform::limited() {
            general.append(&self.action(
                "Открыть настройки системы ↗",
                "app:org.plafon.NitiSettings",
                "",
            ));
        }
        general.append(&g::Separator::new(H));
        general.append(&label("КЛАВИШИ И ЗАПУСК", "eyebrow"));
        for (k, t) in [
            (
                if platform::sandbox() {
                    "Меню приложений"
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
            ("Ctrl ,", "Настройки"),
            ("Ctrl K", "Действия"),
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
        body.append(&label("ИСТОРИЯ", "eyebrow"));
        let hist = toggle(&body, "Сохранять диалоги на этом компьютере", c.history);
        body.append(&wrap("У каждой модели свой список диалогов. В приватном режиме сообщения не записываются на диск.","muted",70));
        body.append(&label("Переводчик", "title"));
        body.append(&wrap("Словарные варианты для русских и английских слов доступны локально. Перевод через выбранную модель запускается по Enter. В меню «Ещё языки» можно выбрать два дополнительных перевода.","muted",70));
        let clip = toggle(
            &clipboard,
            "Хранить последние 150 копирований на этом компьютере",
            c.clipboard,
        );
        clipboard.append(&wrap("При включении wl-paste и cliphist сохраняют содержимое буфера, включая чувствительные данные. Выключение останавливает запись и сохраняет старые элементы.","muted",72));
        clipboard.append(&self.action("Открыть буфер", "clipboard", ""));
        let hide = toggle(&calendar, "Скрывать названия событий", c.hide);
        calendar.append(&label("Календари Niti  ·  Evolution Data Server", "muted"));
        calendar.append(&self.action("Открыть расписание", "calendar", ""));
        let burst = salute::editor(&party, &c);
        let dashboard = summary::editor(&widgets, &c);
        if platform::limited() {
            clip.set_sensitive(false);
            dashboard.enabled.set_sensitive(false);
            for page in [&clipboard, &widgets, &windows, &calendar] {
                page.prepend(&wrap(platform::LIMITED, "muted", 70));
            }
        }
        links.append(&self.action("Добавить ссылку", "link", ""));
        links.append(&self.action("Все ссылки", "links", ""));
        for (i, link) in c.links.iter().enumerate() {
            links.append(&self.action(&link.name, &format!("link:{i}"), ""))
        }
        for item in tools::micros() {
            tools.append(&self.action(&item.name, &item.action, ""))
        }
        notes.append(&label("Автосохранение в локальный файл", "title"));
        notes.append(&wrap(&cfg("scratchpad.md").to_string_lossy(), "micro", 65));
        notes.append(&wrap("Изменения в другом редакторе появятся в черновике автоматически. Ctrl + F открывает поиск, Ctrl + плюс и Ctrl + минус меняют размер текста.", "muted",68));
        notes.append(&self.action("Открыть черновик", "notes", ""));
        windows.append(&self.action("Переключение окон", "windows", ""));
        windows.append(&self.action("Размеры и раскладки окон", "layout", ""));
        let available = apps();
        let rows = preferences::bindings(&available, &c, &bind);
        let parent = self.stack.borrow().last().cloned().unwrap_or_default();
        preferences::sidebar(
            &side,
            &stack,
            &query,
            &[
                ("general", "takt-sliders-symbolic", "Основные", &general),
                ("home", "takt-keys-symbolic", "Назначения", &bind),
                ("links", "takt-link-symbolic", "Быстрые ссылки", &links),
                ("windows", "takt-windows-symbolic", "Окна", &windows),
                (
                    "calendar",
                    "takt-calendar-symbolic",
                    "Расписание",
                    &calendar,
                ),
                ("clipboard", "takt-clipboard-symbolic", "Буфер", &clipboard),
                ("emoji", "takt-smile-symbolic", "Символы", &symbols),
                ("chat", "takt-chat-symbolic", "Беседа и переводчик", &body),
                ("notes", "takt-notes-symbolic", "Черновик", &notes),
                ("micro", "takt-terminal-symbolic", "Мини-приложения", &tools),
                ("salute", "takt-salute-symbolic", "Салют", &party),
                ("widgets", "takt-widgets-symbolic", "Сводка", &widgets),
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
        let save = btn("Сохранить", "primary", move || {
            let is_remote = r.is_active();
            let mut c = u.config.borrow().clone();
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
                u.say("Укажите идентификатор модели");
                return;
            }
            c.model = name.trim().to_owned();
            c.remote = is_remote;
            c.widget = dashboard.enabled.is_active();
            c.summary = dashboard.layout();
            c.salute = burst.borrow().clone();
            if c.widget && !c.summary.any_enabled() {
                u.say("Для сводки выберите хотя бы один блок");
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
                    u.say("Назначьте каждой команде отдельную латинскую букву или цифру");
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
                u.say("Доступно до 16 назначений");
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
                u.say("Сохраняю ключ в связке ключей…")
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
                    if changed {
                        x.chat.replace(ai::Chat::new(&c));
                        x.draft.borrow_mut().clear();
                    }
                    if old_clip != c.clipboard && !platform::service(c.clipboard, "clipboard") {
                        x.update(|config| config.clipboard = old_clip);
                        x.say("Проверьте службу takt-clipboard");
                        return;
                    }
                    if old_widget != c.widget && !platform::service(c.widget, "widget") {
                        x.update(|cfg| {
                            cfg.widget = old_widget;
                            cfg.summary = previous_layout;
                        });
                        x.say("Не удалось изменить службу сводки. Проверьте takt-widget.service.");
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
        let title = label("ТАКТ  ·  НАСТРОЙКИ", "brand");
        title.set_hexpand(true);
        controls.append(&title);
        let x = self.clone();
        controls.append(&btn("Отмена", "", move || x.back()));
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
            let edit = entry("Название", &c.title);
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
        self.head.set_text("ТАКТ   /   БЫСТРАЯ ССЫЛКА");
        let saved = idx
            .and_then(|i| self.config.borrow().links.get(i).cloned())
            .unwrap_or_default();
        let n = entry("Название", &saved.name);
        let url = entry("Адрес сайта или путь к файлу", &saved.url);
        let alias = entry("Короткое имя", &saved.alias);
        for e in [&n, &url, &alias] {
            self.body.append(e)
        }
        n.grab_focus();
        let u = self.clone();
        self.body.append(&btn("Сохранить", "primary", move || {
            if n.text().trim().is_empty() || open_url(&url.text()).is_none() {
                u.say("Укажите название и корректный адрес");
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
        }));
        self.footer.set_text("Tab  Следующее поле");
    }
}
