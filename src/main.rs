#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod prefs;
use diskward::i18n::{self, logical, text, Language};
use diskward::{date, selectable, size, Candidate, Event};
use eframe::egui::{self, Color32, RichText};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};
struct App {
    roots: Vec<PathBuf>,
    manual: String,
    days: u64,
    rows: Vec<Candidate>,
    errors: Vec<String>,
    error_total: u64,
    rx: Option<mpsc::Receiver<Event>>,
    cancel: Arc<AtomicBool>,
    scanned: u64,
    found: u64,
    scanning: bool,
    info: String,
    search: String,
    category: String,
    sort: String,
    show_protected: bool,
    confirm: bool,
    cleaning: Option<mpsc::Receiver<(usize, Result<(), String>)>>,
    cleanup_done: usize,
    cleanup_total: usize,
    cleanup_bytes: u64,
    detail: Option<usize>,
    results_total: u64,
    preview: Option<egui::TextureHandle>,
    preview_text: String,
    preview_is_data: bool,
    visible: Vec<usize>,
    visible_key: String,
    settings: prefs::Settings,
    settings_open: bool,
    scope_open: bool,
    log_open: bool,
    log_text: String,
    settings_notice: String,
    clear_log_confirm: bool,
    logo: Option<egui::TextureHandle>,
    protection_help: Option<usize>,
    exception_request: Option<usize>,
    final_confirm: bool,
    total: Option<u64>,
    discovered: u64,
    skipped: u64,
    started: Option<Instant>,
    scan_phase: Option<Instant>,
    elapsed: Duration,
    cleanup_success: usize,
    cleanup_started: Option<Instant>,
}
impl Default for App {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            manual: String::new(),
            days: 180,
            rows: Vec::new(),
            errors: Vec::new(),
            error_total: 0,
            rx: None,
            cancel: Arc::new(AtomicBool::new(false)),
            scanned: 0,
            found: 0,
            scanning: false,
            info: "Выберите папки или диски для анализа. Файлы пока не изменяются.".into(),
            search: String::new(),
            category: "Все".into(),
            sort: "Сначала крупные".into(),
            show_protected: true,
            confirm: false,
            cleaning: None,
            cleanup_done: 0,
            cleanup_total: 0,
            cleanup_bytes: 0,
            detail: None,
            results_total: 0,
            preview: None,
            preview_text: String::new(),
            preview_is_data: false,
            visible: Vec::new(),
            visible_key: String::new(),
            settings: prefs::Settings::default(),
            settings_open: false,
            scope_open: true,
            log_open: false,
            log_text: String::new(),
            settings_notice: String::new(),
            clear_log_confirm: false,
            logo: None,
            protection_help: None,
            exception_request: None,
            final_confirm: false,
            total: None,
            discovered: 0,
            skipped: 0,
            started: None,
            scan_phase: None,
            elapsed: Duration::ZERO,
            cleanup_success: 0,
            cleanup_started: None,
        }
    }
}
impl App {
    fn add_root(&mut self, p: PathBuf) {
        if p.is_absolute() && p.is_dir() && !self.roots.contains(&p) {
            self.roots.push(p)
        } else {
            self.info = "Папка не найдена, уже добавлена или путь не абсолютный.".into()
        }
    }
    fn start(&mut self) {
        if self.roots.is_empty() {
            return;
        }
        self.rows.clear();
        self.errors.clear();
        self.error_total = 0;
        self.scanned = 0;
        self.found = 0;
        self.total = None;
        self.discovered = 0;
        self.skipped = 0;
        self.started = Some(Instant::now());
        self.scan_phase = None;
        self.elapsed = Duration::ZERO;
        self.results_total = 0;
        self.detail = None;
        self.protection_help = None;
        self.exception_request = None;
        self.preview = None;
        self.preview_text.clear();
        self.visible.clear();
        self.visible_key.clear();
        let (tx, rx) = mpsc::sync_channel(1024);
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let roots = self.roots.clone();
        let days = self.days;
        std::thread::spawn(move || diskward::scan(roots, days, &cancel, &tx));
        self.rx = Some(rx);
        self.scanning = true;
        self.info = "Подсчёт файлов. Только чтение.".into();
    }
    fn record_error(&mut self, s: String) {
        self.error_total += 1;
        if self.errors.len() < 1000 {
            self.errors.push(s)
        }
    }
    fn poll(&mut self) {
        if let Some(rx) = self.rx.take() {
            let mut done = false;
            for ev in rx.try_iter().take(4000) {
                match ev {
                    Event::File(c) => {
                        self.results_total = self.results_total.saturating_add(c.bytes);
                        self.rows.push(c)
                    }
                    Event::Progress(n, f, _) => {
                        self.scanned = n;
                        self.found = f
                    }
                    Event::Discover(n) => self.discovered = n,
                    Event::Total(n) => {
                        self.total = Some(n);
                        self.discovered = n;
                        self.scan_phase = Some(Instant::now());
                        self.info = "Анализ файлов. Только чтение.".into();
                    }
                    Event::Skipped(e) => {
                        self.skipped += 1;
                        if self.errors.len() < 1000 {
                            self.errors.push(e);
                        }
                    }
                    Event::Error(e) => self.record_error(e),
                    Event::Done(cancelled) => {
                        done = true;
                        self.scanning = false;
                        self.elapsed = self.started.map(|s| s.elapsed()).unwrap_or_default();
                        self.started = None;
                        self.info = if cancelled {
                            "Сканирование остановлено. Показаны частичные результаты."
                        } else {
                            "Анализ завершён. Выберите только файлы, которые точно не нужны."
                        }
                        .into();
                        if let Err(e) = prefs::log(
                            self.settings,
                            if cancelled { "scan_cancelled" } else { "scan" },
                            self.scanned,
                            self.found,
                            self.results_total,
                            self.error_total,
                            self.skipped,
                            self.rows.iter().filter(|r| r.blocked.is_some()).count() as u64,
                            self.elapsed.as_secs(),
                        ) {
                            self.record_error(format!("Сводка: {e}"))
                        }
                    }
                }
            }
            if !done {
                self.rx = Some(rx)
            }
        }
        if let Some(rx) = self.cleaning.take() {
            for (i, result) in rx.try_iter() {
                self.cleanup_done += 1;
                match result {
                    Ok(()) => {
                        self.cleanup_bytes += self.rows[i].bytes;
                        self.cleanup_success += 1;
                        self.rows[i].checked = false;
                        self.rows[i].blocked = Some("Перемещён в корзину".into())
                    }
                    Err(e) => {
                        self.rows[i].checked = false;
                        self.record_error(format!("{}: {}", self.rows[i].path.display(), e))
                    }
                }
            }
            if self.cleanup_done == self.cleanup_total {
                self.info = format!(
                    "Очистка завершена: {}/{} файлов, {} в корзине. Проверьте журнал.",
                    self.cleanup_success,
                    self.cleanup_total,
                    size(self.cleanup_bytes)
                );
                if let Err(e) = prefs::log(
                    self.settings,
                    "recycle",
                    self.scanned,
                    self.cleanup_success as u64,
                    self.cleanup_bytes,
                    self.error_total,
                    self.skipped,
                    self.rows.iter().filter(|r| r.blocked.is_some()).count() as u64,
                    self.cleanup_started
                        .take()
                        .map(|t| t.elapsed().as_secs())
                        .unwrap_or(0),
                ) {
                    self.record_error(format!("Сводка: {e}"))
                }
            } else {
                self.cleaning = Some(rx)
            }
        }
    }
    fn selected(&self) -> (usize, u64) {
        self.rows
            .iter()
            .filter(|r| r.checked && selectable(r))
            .fold((0, 0u64), |(n, b), r| (n + 1, b.saturating_add(r.bytes)))
    }
    fn clean(&mut self) {
        let confirmed = self.final_confirm;
        self.confirm = false;
        self.final_confirm = false;
        if !confirmed {
            return;
        }
        let jobs: Vec<_> = self
            .rows
            .iter()
            .cloned()
            .enumerate()
            .filter(|(_, r)| r.checked && selectable(r))
            .collect();
        self.cleanup_done = 0;
        self.cleanup_total = jobs.len();
        self.cleanup_bytes = 0;
        self.cleanup_success = 0;
        self.cleanup_started = Some(Instant::now());
        self.confirm = false;
        self.final_confirm = false;
        if jobs.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.cleaning = Some(rx);
        std::thread::spawn(move || {
            for (i, c) in jobs {
                let result = diskward::recycle(&c);
                if tx.send((i, result)).is_err() {
                    break;
                }
            }
        });
    }
}
impl eframe::App for App {
    fn ui(&mut self, root_ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.draw(root_ui);
    }
}
impl App {
    fn draw(&mut self, root_ui: &mut egui::Ui) {
        let context = root_ui.ctx().clone();
        let ctx = &context;
        i18n::set(self.settings.language);
        self.poll();
        if self.scanning || self.cleaning.is_some() {
            ctx.request_repaint_after(Duration::from_millis(70))
        }
        let busy = self.scanning
            || self.cleaning.is_some()
            || self.confirm
            || self.final_confirm
            || self.exception_request.is_some()
            || self.settings_open
            || self.log_open
            || self.clear_log_confirm;
        egui::Panel::top("brand").show(root_ui, |ui| {
            ui.add_space(8.0);
            localized_row(ui, false, |ui| {
                let logo = self.logo.get_or_insert_with(|| {
                    let icon = app_icon();
                    ctx.load_texture(
                        "brand",
                        egui::ColorImage::from_rgba_unmultiplied([64, 64], &icon.rgba),
                        Default::default(),
                    )
                });
                ui.add(egui::Image::new(&*logo).fit_to_exact_size(egui::vec2(44.0, 44.0)));
                ui.label(RichText::new("DiskWard").size(28.0).strong());
                ui.with_layout(
                    if i18n::rtl() {
                        egui::Layout::left_to_right(egui::Align::Center)
                    } else {
                        egui::Layout::right_to_left(egui::Align::Center)
                    },
                    |ui| {
                        if ui
                            .add_enabled(!busy, egui::Button::new(text("Настройки")))
                            .clicked()
                        {
                            self.settings_open = true;
                        }
                    },
                );
            });
            ui.add_space(5.0);
            localized_row(ui, true, |ui| {
                ui.add_space(6.0);
                if ui
                    .add_enabled(
                        !self.confirm
                            && !self.final_confirm
                            && !self.settings_open
                            && !self.log_open,
                        egui::Button::new(text("Область анализа")).selected(self.scope_open),
                    )
                    .clicked()
                {
                    self.scope_open = true;
                }
                if ui
                    .add_enabled(
                        !self.confirm
                            && !self.final_confirm
                            && !self.settings_open
                            && !self.log_open,
                        egui::Button::new(text("Результаты")).selected(!self.scope_open),
                    )
                    .clicked()
                {
                    self.scope_open = false;
                }
                if ui
                    .add_enabled(!busy, egui::Button::new(text("Журнал")))
                    .clicked()
                {
                    match prefs::view() {
                        Ok(s) => {
                            self.log_text = s;
                            self.log_open = true;
                        }
                        Err(e) => {
                            self.info = e;
                        }
                    }
                }
            });
            ui.add_space(8.0);
        });
        if self.scope_open || self.scanning {
            (if i18n::rtl(){egui::Panel::right("settings")}else{egui::Panel::left("settings")}).default_size(295.0).min_size(265.0).resizable(true).show(root_ui,|ui|{ egui::ScrollArea::vertical().id_salt("scope_scroll").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui,|ui|{
   ui.add_space(4.0);  ui.heading(text("Область анализа"));ui.label(text("Добавьте одну или несколько папок / дисков."));
   ui.add_enabled_ui(!busy,|ui|{
    if ui.button(text("+ Выбрать папку")).clicked(){if let Some(paths)=rfd::FileDialog::new().pick_folders(){for p in paths{self.add_root(p)}}}
    ui.add(egui::TextEdit::singleline(&mut self.manual).hint_text(text("C:\\ или \\\\server\\share")));
    if ui.button(text("Добавить путь")).clicked(){let p=PathBuf::from(self.manual.trim());self.add_root(p);}
    let mut remove=None;for(i,p)in self.roots.iter().enumerate(){localized_row(ui,true, |ui|{if ui.small_button("X").clicked(){remove=Some(i)}ui.label(p.display().to_string());});}if let Some(i)=remove{self.roots.remove(i);}
    ui.separator();ui.label(text("Давность файла (дней)"));ui.add(egui::DragValue::new(&mut self.days).range(1..=3650).speed(1));
    ui.small(text("Учитываются даты изменения и последнего доступа, если доступны. Возраст сам по себе не означает, что файл не нужен."));
    ui.add_space(8.0);if ui.add_enabled(!self.roots.is_empty(),egui::Button::new(RichText::new(text("Начать анализ")).color(Color32::WHITE)).fill(Color32::from_rgb(45,99,188)).min_size(egui::vec2(210.0,36.0))).clicked(){self.start()}
   });
   if self.scanning&&ui.button(text("Отменить сканирование")).clicked(){self.cancel.store(true,Ordering::Relaxed);self.info="Остановка...".into()}
   ui.separator();ui.heading(text("Безопасность"));ui.label(text("Никаких автоматических удалений. Системные, неизвестные и облачные файлы защищены. Сеть и съёмные диски анализируются без удаления."));
   ui.small(text("Журнал локальный; срок хранения и отключение в настройках. Данные не отправляются."));
  }); });
        }
        egui::Panel::bottom("bottom").show(root_ui, |ui| {
            localized_row(ui, false, |ui| {
                let (n, b) = self.selected();
                ui.label(
                    RichText::new(text(format!("Выбрано: {n} файлов  |  {}", size(b)))).strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !busy && n > 0,
                            egui::Button::new(
                                RichText::new(text("Проверить перед очисткой"))
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(45, 99, 188))
                            .min_size(egui::vec2(235.0, 34.0)),
                        )
                        .clicked()
                    {
                        self.confirm = true
                    }
                    if ui
                        .add_enabled(!busy && n > 0, egui::Button::new(text("Снять выбор")))
                        .clicked()
                    {
                        for r in &mut self.rows {
                            r.checked = false
                        }
                    }
                });
            });
        });
        egui::CentralPanel::default().show(root_ui, |ui| {
            ui.add_space(4.0);

            ui.heading(text("Результаты анализа"));
            ui.label(text(&self.info));
            ui.columns(3, |cols| {
                metric_card(
                    &mut cols[0],
                    "Проверено",
                    self.scanned.max(self.rows.len() as u64).to_string(),
                    "файлов",
                );
                metric_card(
                    &mut cols[1],
                    "Кандидаты",
                    self.rows.len().to_string(),
                    &size(self.results_total),
                );
                metric_card(
                    &mut cols[2],
                    "Исключено",
                    self.scanned.saturating_sub(self.found).to_string(),
                    "по условиям анализа",
                );
            });
            localized_row(ui, true, |ui| {
                ui.small(text(format!(
                    "Пропуски: {}   |   Ошибки: {}",
                    self.skipped, self.error_total
                )));
                if !self.scope_open
                    && !self.scanning
                    && !busy
                    && ui.button(text("Изменить область анализа")).clicked()
                {
                    self.scope_open = true;
                }
            });
            if self.scanning {
                let elapsed = self.started.map(|t| t.elapsed()).unwrap_or_default();
                if let Some(total) = self.total {
                    let fraction = if total == 0 {
                        0.0
                    } else {
                        (self.scanned as f32 / total as f32).clamp(0.0, 0.99)
                    };
                    ui.add(egui::ProgressBar::new(fraction).text(text(format!(
                        "{} / {} файлов (примерно)",
                        self.scanned, total
                    ))));
                    let eta = self.scan_phase.and_then(|t| {
                        if self.scanned < 5
                            || t.elapsed().as_secs_f64() < 1.0
                            || self.scanned >= total
                        {
                            return None;
                        }
                        Some(Duration::from_secs_f64(
                            ((total - self.scanned) as f64 * t.elapsed().as_secs_f64()
                                / self.scanned as f64)
                                .min(86400.0 * 365.0),
                        ))
                    });
                    ui.label(text(format!(
                        "Прошло {} | Осталось: {}",
                        duration_label(elapsed),
                        eta.map(duration_label)
                            .unwrap_or_else(|| "расчёт...".into())
                    )));
                } else {
                    ui.spinner();
                    ui.label(text(format!(
                        "Подсчёт: {} файлов | Прошло {} | Расчёт времени...",
                        self.discovered,
                        duration_label(elapsed)
                    )));
                }
            } else if self.elapsed > Duration::ZERO {
                ui.small(text(format!(
                    "Длительность анализа: {}",
                    duration_label(self.elapsed)
                )));
            }
            if self.cleanup_success > 0 && self.cleaning.is_none() {
                if ui.button(text("Открыть корзину")).clicked() {
                    let _ = std::process::Command::new("explorer.exe")
                        .arg("shell:RecycleBinFolder")
                        .spawn();
                }
            }
            if self.cleaning.is_some() {
                ui.add(
                    egui::ProgressBar::new(
                        self.cleanup_done as f32 / self.cleanup_total.max(1) as f32,
                    )
                    .text(format!("{}/{}", self.cleanup_done, self.cleanup_total)),
                );
            }
            ui.separator();
            localized_row(ui, true, |ui| {
                ui.vertical(|ui| {
                    ui.small(text("Поиск по имени"));
                    ui.add_sized(
                        [185.0, 30.0],
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text(text("Введите имя...")),
                    );
                });
                ui.vertical(|ui| {
                    ui.small(text("Тип файла"));
                    egui::ComboBox::from_id_salt("category")
                        .width(132.0)
                        .selected_text(text(&self.category))
                        .show_ui(ui, |ui| {
                            for k in [
                                "Все",
                                "Фото",
                                "Видео",
                                "Аудио",
                                "Документы",
                                "Архивы",
                                "Временные",
                                "Компоненты",
                                "Прочее",
                            ] {
                                ui.selectable_value(&mut self.category, k.to_string(), text(k));
                            }
                        });
                });
                ui.vertical(|ui| {
                    ui.small(text("Сортировка"));
                    egui::ComboBox::from_id_salt("sort")
                        .width(172.0)
                        .selected_text(text(&self.sort))
                        .show_ui(ui, |ui| {
                            for k in [
                                "Сначала крупные",
                                "Сначала мелкие",
                                "Сначала старые",
                                "По пути",
                            ] {
                                ui.selectable_value(&mut self.sort, k.to_string(), text(k));
                            }
                        });
                });
                ui.vertical(|ui| {
                    ui.small(text("Защита"));
                    ui.checkbox(&mut self.show_protected, text("Показывать"));
                });
            });
            egui::CollapsingHeader::new(text(format!(
                "Подробности: ошибки и пропуски ({}; первые 1000)",
                self.error_total + self.skipped
            )))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("errors")
                    .max_height(130.0)
                    .show(ui, |ui| {
                        for e in &self.errors {
                            ui.small(text(e));
                        }
                    });
            });
            let key = format!(
                "{}|{}|{}|{}|{}|{}|{}",
                self.rows.len(),
                self.scanning,
                self.category,
                self.sort,
                self.search,
                self.show_protected,
                self.cleanup_done
            );
            if self.visible_key != key {
                let q = self.search.to_lowercase();
                let mut indices: Vec<usize> = self
                    .rows
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| {
                        (self.category == "Все" || r.kind == self.category)
                            && (self.show_protected || r.blocked.is_none())
                            && (q.is_empty()
                                || r.path.to_string_lossy().to_lowercase().contains(&q))
                    })
                    .map(|(i, _)| i)
                    .collect();
                if !self.scanning {
                    match self.sort.as_str() {
                        "Сначала крупные" => {
                            indices.sort_unstable_by_key(|&i| std::cmp::Reverse(self.rows[i].bytes))
                        }
                        "Сначала мелкие" => {
                            indices.sort_unstable_by_key(|&i| self.rows[i].bytes)
                        }
                        "Сначала старые" => {
                            indices.sort_unstable_by_key(|&i| self.rows[i].modified)
                        }
                        _ => indices
                            .sort_unstable_by(|&a, &b| self.rows[a].path.cmp(&self.rows[b].path)),
                    }
                }
                self.visible = indices;
                self.visible_key = key;
            }
            let indices = &self.visible;
            ui.label(text(format!(
                "Показано: {} файлов. Нажмите имя для подробностей.",
                indices.len()
            )));
            if self.scanning {
                ui.small(text("Полная сортировка после окончания анализа."));
            }
            if indices.is_empty() {
                ui.add_space(40.0);
                ui.centered_and_justified(|ui| {
                    ui.label(text(if self.scanning {
                        "Идёт анализ".to_string()
                    } else if self.scanned > 0 && self.rows.is_empty() {
                        format!(
                            "Кандидатов нет. Свежие обычные файлы не отображаются: порог {} дней.",
                            self.days
                        )
                    } else if !self.rows.is_empty() {
                        "Нет результатов для текущих фильтров.".into()
                    } else {
                        "Здесь появятся результаты анализа".to_string()
                    }));
                });
            } else {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_rows(
                        ui,
                        118.0 + (self.settings.text_size.saturating_sub(16) as f32) * 5.0,
                        indices.len(),
                        |ui, range| {
                            for k in range {
                                let i = indices[k];
                                let r = &mut self.rows[i];
                                localized_row(ui, false, |ui| {
                                    ui.add_enabled(
                                        !busy && selectable(r),
                                        egui::Checkbox::without_text(&mut r.checked),
                                    );
                                    ui.vertical(|ui| {
                                        let name = r
                                            .path
                                            .file_name()
                                            .unwrap_or_default()
                                            .to_string_lossy();
                                        if ui
                                            .selectable_label(false, RichText::new(name).strong())
                                            .clicked()
                                        {
                                            self.detail = Some(i);
                                            self.preview = None;
                                            self.preview_text.clear()
                                        }
                                        ui.small(i18n::visual(format!(
                                            "{} | {} | {}",
                                            logical(r.kind),
                                            logical(size(r.bytes)),
                                            date(r.modified)
                                        )));
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(r.path.display().to_string()).small(),
                                            )
                                            .selectable(true)
                                            .truncate(),
                                        );
                                        if let Some(b) = &r.blocked {
                                            localized_row(ui, true, |ui| {
                                                let color = if self.settings.dark {
                                                    Color32::from_rgb(240, 190, 115)
                                                } else {
                                                    Color32::from_rgb(125, 82, 20)
                                                };
                                                ui.label(
                                                    RichText::new(text(if r.exception {
                                                        "Исключение разрешено"
                                                    } else {
                                                        b
                                                    }))
                                                    .small()
                                                    .color(color),
                                                );
                                                if question_icon(ui)
                                                    .on_hover_text(text(
                                                        diskward::explain_protection(b),
                                                    ))
                                                    .clicked()
                                                {
                                                    self.protection_help = Some(i);
                                                }
                                                if self.settings.exceptions
                                                    && diskward::is_soft(b)
                                                    && !r.exception
                                                    && ui
                                                        .add_enabled(
                                                            !busy,
                                                            egui::Button::new(text("Разрешить...")),
                                                        )
                                                        .clicked()
                                                {
                                                    self.exception_request = Some(i);
                                                }
                                            });
                                        } else {
                                            ui.small(text(r.reason));
                                        }
                                    });
                                });
                                ui.separator();
                            }
                        },
                    );
            }
        });
        if let Some(i) = self.detail {
            if i < self.rows.len() {
                let mut open = true;
                let r = &self.rows[i];
                egui::Window::new(text("Сведения о файле")).open(&mut open).default_width(510.0).show(ctx,|ui|{
    ui.label(RichText::new(r.path.display().to_string()).strong());ui.label(text(format!("Размер: {} ({} байт)",size(r.bytes),r.bytes)));
    ui.label(text(format!("Тип: {}",r.kind)));ui.label(text(format!("Изменён: {}",date(r.modified))));ui.label(text(format!("Создан: {}",date(r.created))));ui.label(text(format!("Последний доступ: {}",date(r.accessed))));ui.label(text(format!("Причина: {}",r.reason)));if let Some(b)=&r.blocked{ui.label(text(b));}
    if ui.add_enabled(!busy && r.blocked.is_none() && r.bytes<=20*1024*1024,egui::Button::new(text("Предпросмотр"))).clicked(){
     self.preview=None;self.preview_text.clear();self.preview_is_data=false;
     if !diskward::previewable(r){self.preview_text="Предпросмотр недоступен: файл изменился или защищён.".into()}
     else if r.kind=="Фото"{
      let preview=(|| -> Result<egui::ColorImage,String>{
       let mut reader=image::ImageReader::open(&r.path).map_err(|e|e.to_string())?.with_guessed_format().map_err(|e|e.to_string())?;
       let mut limits=image::Limits::default();limits.max_image_width=Some(4096);limits.max_image_height=Some(4096);limits.max_alloc=Some(64*1024*1024);reader.limits(limits);
       let img=reader.decode().map_err(|e|e.to_string())?.thumbnail(700,500).to_rgba8();
       Ok(egui::ColorImage::from_rgba_unmultiplied([img.width() as usize,img.height() as usize],img.as_raw()))
      })();match preview{Ok(img)=>self.preview=Some(ctx.load_texture("preview",img,egui::TextureOptions::LINEAR)),Err(e)=>self.preview_text=format!("Просмотр недоступен: {e}")}
     }else if matches!(r.path.extension().and_then(|v|v.to_str()).unwrap_or("").to_ascii_lowercase().as_str(),"txt"|"csv"|"log"){
      use std::io::Read;let mut data=Vec::new();match std::fs::File::open(&r.path).and_then(|f|f.take(8192).read_to_end(&mut data)){Ok(_)=>{self.preview_text=String::from_utf8_lossy(&data).into_owned();self.preview_is_data=true;},Err(e)=>self.preview_text=e.to_string()}
     }else{self.preview_text="Встроенный просмотр этого формата не поддерживается. Откройте расположение файла в Проводнике.".into()}
    }
    if let Some(texture)=&self.preview{ui.add(egui::Image::new(texture).max_width(500.0).max_height(280.0));}
    if !self.preview_text.is_empty(){egui::ScrollArea::vertical().max_height(230.0).show(ui,|ui|{ui.label(if self.preview_is_data{self.preview_text.clone()}else{text(&self.preview_text)});});}
    if ui.button(text("Показать в Проводнике")).clicked(){if let Some(parent)=r.path.parent(){let _=std::process::Command::new("explorer.exe").arg(parent).spawn();}}
   });
                if !open {
                    self.detail = None
                }
            }
        }
        if self.confirm {
            let (n, bytes) = self.selected();
            let mut back = false;
            let mut proceed = false;
            let mut folders: std::collections::BTreeMap<PathBuf, Vec<&Candidate>> =
                Default::default();
            for r in self.rows.iter().filter(|r| r.checked && selectable(r)) {
                if let Some(p) = r.path.parent() {
                    folders.entry(p.to_path_buf()).or_default().push(r);
                }
            }
            egui::Window::new(text("Шаг 1 из 2 | Расположение файлов")).collapsible(false).resizable(true).default_width(680.0).show(ctx,|ui|{
                ui.heading(text(format!("{n} файлов | {} | {} папок", size(bytes),folders.len())));
                ui.label(text("Проверьте папки, из которых будут перемещены файлы. Ничего ещё не удалено."));
                egui::ScrollArea::vertical().max_height(350.0).show(ui,|ui|{
                    for (path,rows) in folders{
                        let total=rows.iter().fold(0u64,|sum,r|sum.saturating_add(r.bytes));
                        ui.push_id(&path,|ui|{
                            ui.add(egui::Label::new(path.display().to_string()).selectable(true));
                            egui::CollapsingHeader::new(text(format!("{} файлов | {}",rows.len(),size(total)))).show(ui,|ui|{
                                for r in rows {localized_row(ui,true, |ui|{
                                    ui.label(r.path.file_name().unwrap_or_default().to_string_lossy());ui.label(text(size(r.bytes)));
                                    if r.exception{ui.label(text("Исключение"));}
                                });}
                            });ui.separator();
                        });
                    }
                });
                localized_row(ui,false, |ui|{
                    if ui.button(text("Назад к выбору")).clicked(){back=true}
                    if ui.add_enabled(n>0,egui::Button::new(text("Продолжить")).fill(Color32::from_rgb(50,99,172))).clicked(){proceed=true}
                });
            });
            if back {
                self.confirm = false
            }
            if proceed {
                self.confirm = false;
                self.final_confirm = true;
            }
        }
        if self.final_confirm {
            let (n, b) = self.selected();
            let mut back = false;
            let mut go = false;
            egui::Window::new(text("Шаг 2 из 2 | Подтверждение")).collapsible(false).default_width(600.0).show(ctx,|ui|{
                ui.heading(text(format!("Отправить в корзину {n} файлов ({})?",size(b))));
                ui.label(text("Проверьте полный список. Системные файлы проверяются повторно и не удаляются. Необратимое удаление не предусмотрено."));
                egui::ScrollArea::vertical().max_height(260.0).show(ui,|ui|{
                    for r in self.rows.iter().filter(|r|r.checked&&selectable(r)){
                        ui.add(egui::Label::new(r.path.display().to_string()).selectable(true));
                        ui.small(i18n::visual(format!("{}{}",logical(size(r.bytes)),if r.exception{logical(" | индивидуальное исключение")}else{String::new()})));ui.separator();
                    }
                });
                localized_row(ui,false, |ui|{
                    if ui.button(text("Назад")).clicked(){back=true}
                    if ui.add_enabled(n>0,egui::Button::new(RichText::new(text("Подтверждаю: в корзину")).color(Color32::WHITE)).fill(Color32::from_rgb(50,99,172))).clicked(){go=true}
                });
            });
            if back {
                self.final_confirm = false;
                self.confirm = true;
            }
            if go {
                self.clean();
            }
        }
        if let Some(i) = self.protection_help {
            let mut open = true;
            if let Some(r) = self.rows.get(i) {
                if let Some(b) = &r.blocked {
                    egui::Window::new(text("Почему файл защищён?"))
                        .open(&mut open)
                        .default_width(410.0)
                        .show(ctx, |ui| {
                            ui.heading(text(b));
                            ui.label(text(diskward::explain_protection(b)));
                        });
                }
            } else {
                open = false
            }
            if !open {
                self.protection_help = None;
            }
        }
        if let Some(i) = self.exception_request {
            let mut allow = false;
            let mut cancel = false;
            if let Some(r) = self.rows.get(i) {
                egui::Window::new(text("Индивидуальное исключение")).collapsible(false).default_width(460.0).show(ctx,|ui|{
                    ui.heading(text("Разрешить выбор этого файла?"));
                    ui.add(egui::Label::new(r.path.display().to_string()).selectable(true));
                    ui.label(text("Неизвестный или скрытый файл может быть важным. Разрешение только на этот файл и только до нового сканирования. Очистка потребует ещё двух проверок."));
                    localized_row(ui,false, |ui|{
                        if ui.button(text("Отмена")).clicked(){cancel=true}
                        if ui.button(text("Разрешить выбор")).clicked(){allow=true}
                    });
                });
            } else {
                cancel = true;
            }
            if allow {
                if let Some(r) = self.rows.get_mut(i) {
                    if self.settings.exceptions
                        && r.blocked.as_deref().is_some_and(diskward::is_soft)
                    {
                        r.exception = true;
                        r.checked = false;
                        if let Err(e) = prefs::log(
                            self.settings,
                            "exception",
                            self.scanned,
                            1,
                            r.bytes,
                            0,
                            0,
                            1,
                            0,
                        ) {
                            self.settings_notice = e;
                        }
                    }
                }
                self.exception_request = None;
            }
            if cancel {
                self.exception_request = None;
            }
        }
        if self.settings_open {
            let old = self.settings;
            let mut open = true;
            egui::Window::new(text("Настройки DiskWard")).open(&mut open).default_width(460.0).resizable(true).show(ctx,|ui|{
                ui.heading(text("Язык")); egui::ComboBox::from_id_salt("language").selected_text(self.settings.language.name()).show_ui(ui,|ui| { for lang in Language::ALL {ui.selectable_value(&mut self.settings.language,lang,lang.name());} }); ui.separator(); ui.heading(text("Оформление"));
                localized_row(ui,false, |ui|{ui.selectable_value(&mut self.settings.dark,false,text("Светлая"));ui.selectable_value(&mut self.settings.dark,true,text("Тёмная"));});
                ui.add(egui::Slider::new(&mut self.settings.text_size,14..=22).text(text("Размер текста")));
                ui.separator();ui.heading(text("Безопасность"));
                ui.checkbox(&mut self.settings.exceptions,text("Разрешать отдельные исключения"));
                ui.small(text("Только обычные скрытые файлы и неизвестные форматы. Системные файлы, приложения, облачные папки и ссылки всегда защищены."));
                ui.separator();ui.heading(text("Локальный журнал"));
                egui::ComboBox::from_id_salt("retention").selected_text(text(if self.settings.log_days==0{"Отключён".to_string()}else{format!("{} дней",self.settings.log_days)})).show_ui(ui,|ui|{
                    for (n,label) in [(0,"Отключён"),(7,"7 дней"),(30,"30 дней"),(90,"90 дней")]{ui.selectable_value(&mut self.settings.log_days,n,text(label));}
                });
                ui.small(text("Только общие данные об операциях. Журнал не отправляется в сеть."));
                localized_row(ui,true, |ui|{
                    if ui.button(text("Просмотреть")).clicked(){match prefs::view(){Ok(s)=>{self.log_text=s;self.log_open=true},Err(e)=>self.settings_notice=e}}
                    if ui.button(text("Экспортировать")).clicked(){if let Some(p)=rfd::FileDialog::new().set_file_name("DiskWard-log.txt").save_file(){self.settings_notice=match prefs::export(&p){Ok(())=>"Журнал экспортирован".into(),Err(e)=>format!("Экспорт: {e}")};}}
                    if ui.button(text("Очистить журнал")).clicked(){self.clear_log_confirm=true;}
                });
                if !self.settings_notice.is_empty(){ui.label(text(&self.settings_notice));} ui.separator(); ui.collapsing(text("О программе"), |ui| { ui.label("DiskWard 0.4"); ui.label("Copyright © 2026 Abel Blanc"); ui.label(text("Лицензия MIT")); });
            });
            self.settings_open = open;
            if old != self.settings {
                if old.exceptions && !self.settings.exceptions {
                    for r in &mut self.rows {
                        if r.exception {
                            r.exception = false;
                            r.checked = false;
                        }
                    }
                }
                i18n::set(self.settings.language);
                if old.language != self.settings.language && self.log_open {
                    if let Ok(s) = prefs::view() {
                        self.log_text = s;
                    }
                }
                apply_style(ctx, self.settings);
                if let Err(e) = prefs::save(self.settings) {
                    self.settings_notice = format!("Настройки не сохранены: {e}");
                }
                if old.log_days != self.settings.log_days && self.settings.log_days != 0 {
                    if let Err(e) = prefs::log(self.settings, "startup", 0, 0, 0, 0, 0, 0, 0) {
                        self.settings_notice = e;
                    }
                }
            }
        }
        if self.log_open {
            let mut open = true;
            egui::Window::new(text("Локальный журнал"))
                .open(&mut open)
                .default_width(680.0)
                .default_height(420.0)
                .resizable(true)
                .show(ctx, |ui| {
                    if !self.log_text.is_empty()
                        && ui.button(text("Копировать весь журнал")).clicked()
                    {
                        ui.ctx().copy_text(self.log_text.clone());
                    }
                    ui.separator();
                    if self.log_text.is_empty() {
                        ui.label(text("Журнал пуст"));
                    } else {
                        egui::ScrollArea::vertical()
                            .id_salt("journal_text")
                            .scroll_bar_visibility(
                                egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                            )
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(i18n::visual(&self.log_text))
                                        .selectable(!i18n::rtl())
                                        .wrap(),
                                );
                            });
                    }
                });
            self.log_open = open;
        }
        if self.clear_log_confirm {
            let mut done = false;
            egui::Window::new(text("Очистить локальный журнал?"))
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label(text(
                        "Будут удалены только собственные записи журнала DiskWard.",
                    ));
                    localized_row(ui, false, |ui| {
                        if ui.button(text("Отмена")).clicked() {
                            done = true
                        }
                        if ui.button(text("Очистить")).clicked() {
                            match prefs::clear() {
                                Ok(()) => {
                                    self.log_text.clear();
                                    self.settings_notice = "Журнал очищен".into()
                                }
                                Err(e) => self.settings_notice = e,
                            };
                            done = true
                        }
                    });
                });
            if done {
                self.clear_log_confirm = false;
            }
        }
    }
}
fn localized_row<R>(
    ui: &mut egui::Ui,
    wrap: bool,
    f: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    if !i18n::rtl() {
        return if wrap {
            ui.horizontal_wrapped(f)
        } else {
            ui.horizontal(f)
        };
    }
    let size = egui::vec2(
        ui.available_size_before_wrap().x,
        ui.spacing().interact_size.y,
    );
    ui.allocate_ui_with_layout(
        size,
        egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(wrap),
        f,
    )
}
fn duration_label(d: Duration) -> String {
    let t = d.as_secs();
    if t >= 3600 {
        format!("{} ч {} мин", t / 3600, t % 3600 / 60)
    } else {
        format!("{} мин {} сек", t / 60, t % 60)
    }
}
fn question_icon(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
    let c = ui.visuals().text_color();
    ui.painter()
        .circle_stroke(rect.center(), 8.5, egui::Stroke::new(1.0_f32, c));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "?",
        egui::FontId::proportional(14.0),
        c,
    );
    response
}
fn metric_card(ui: &mut egui::Ui, title: &str, value: String, subtitle: &str) {
    let visuals = ui.visuals();
    let fill = visuals.window_fill();
    let stroke = egui::Stroke::new(1.0_f32, visuals.widgets.noninteractive.bg_stroke.color);
    let shadow_color = if visuals.dark_mode {
        Color32::from_black_alpha(65)
    } else {
        Color32::from_black_alpha(18)
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(12)
        .inner_margin(12)
        .shadow(egui::epaint::Shadow {
            offset: [0, 2],
            blur: 5,
            spread: 0,
            color: shadow_color,
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(text(title))
                    .small()
                    .color(ui.visuals().weak_text_color()),
            );
            ui.label(RichText::new(value).size(27.0).strong());
            ui.label(
                RichText::new(text(subtitle))
                    .small()
                    .color(ui.visuals().weak_text_color()),
            );
        });
}

fn apply_style(ctx: &egui::Context, s: prefs::Settings) {
    let mut style = egui::Style::default();
    let mut v = if s.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let (panel, window, bg, hover, active, line) = if s.dark {
        (
            Color32::from_rgb(22, 27, 35),
            Color32::from_rgb(35, 39, 47),
            Color32::from_rgb(46, 51, 60),
            Color32::from_rgb(57, 65, 77),
            Color32::from_rgb(69, 81, 98),
            Color32::from_rgb(87, 96, 110),
        )
    } else {
        (
            Color32::from_rgb(241, 245, 249),
            Color32::WHITE,
            Color32::from_rgb(250, 251, 253),
            Color32::from_rgb(235, 240, 247),
            Color32::from_rgb(220, 230, 244),
            Color32::from_rgb(194, 204, 217),
        )
    };
    v.panel_fill = panel;
    v.window_corner_radius = egui::CornerRadius::same(12);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(if s.dark { 100 } else { 30 }),
    };
    v.window_fill = window;
    v.extreme_bg_color = window;
    for (w, fill) in [
        (&mut v.widgets.inactive, bg),
        (&mut v.widgets.hovered, hover),
        (&mut v.widgets.active, active),
        (&mut v.widgets.open, active),
    ] {
        w.corner_radius = egui::CornerRadius::same(7);
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = egui::Stroke::new(1.0_f32, line);
    }
    v.selection.bg_fill = if s.dark {
        Color32::from_rgb(45, 82, 130)
    } else {
        Color32::from_rgb(210, 227, 251)
    };
    style.visuals = v;
    style.interaction.selectable_labels = false;
    style.interaction.multi_widget_text_select = false;
    style.interaction.tooltip_delay = 1.2;
    style.spacing.item_spacing = egui::vec2(10.0, 9.0);
    style.spacing.button_padding = egui::vec2(8.0, 6.0);
    style.spacing.interact_size.y = 30.0;
    let sz = s.text_size as f32;
    for (key, n) in [
        (egui::TextStyle::Small, sz - 2.0),
        (egui::TextStyle::Body, sz),
        (egui::TextStyle::Button, sz),
        (egui::TextStyle::Heading, sz + 6.0),
        (egui::TextStyle::Monospace, sz),
    ] {
        style.text_styles.insert(key, egui::FontId::proportional(n));
    }
    let theme = if s.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(theme);
    ctx.set_style_of(theme, style);
}

fn app_icon() -> egui::IconData {
    let n = 64usize;
    let mut rgba = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let x = x as f32;
            let y = y as f32;
            let dx = (x - 31.5).abs();
            let dy = (y - 31.5).abs();
            let bg = (dx - 24.0).max(0.0).powi(2) + (dy - 24.0).max(0.0).powi(2) <= 8.0f32.powi(2);
            let outer = ((x - 23.0) / 27.0).powi(2) + ((y - 32.0) / 22.0).powi(2) <= 1.0;
            let inner = ((x - 23.0) / 20.0).powi(2) + ((y - 32.0) / 15.0).powi(2) < 1.0;
            let mark = (x >= 16.0 && x <= 23.0 && y >= 10.0 && y <= 54.0)
                || (x >= 23.0 && outer && !inner)
                || (x >= 23.0 && x <= 39.0 && y >= 29.0 && y <= 35.0);
            rgba.extend(if !bg {
                [0, 0, 0, 0]
            } else if mark {
                [90, 111, 190, 255]
            } else {
                [239, 243, 255, 255]
            });
        }
    }
    egui::IconData {
        rgba,
        width: 64,
        height: 64,
    }
}
fn main() -> eframe::Result<()> {
    let settings = prefs::load().unwrap_or_default();
    i18n::set(settings.language);
    let _ = prefs::log(settings, "startup", 0, 0, 0, 0, 0, 0, 0);
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1160.0, 760.0])
            .with_min_inner_size([930.0, 610.0])
            .with_icon(app_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "DiskWard 0.4",
        opts,
        Box::new(|cc| {
            i18n::install_fonts(&cc.egui_ctx);
            apply_style(&cc.egui_ctx, settings);
            let mut app = App::default();
            app.settings = settings;
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod ui_state_tests {
    use super::*;
    fn row(name: &str, bytes: u64, checked: bool, protected: bool) -> Candidate {
        Candidate {
            identity: None,
            path: PathBuf::from(name),
            bytes,
            kind: "Документы",
            reason: "Тест",
            modified: None,
            accessed: None,
            created: None,
            blocked: protected.then(|| "Защищён".into()),
            checked,
            exception: false,
        }
    }
    #[test]
    fn cannot_start_without_final_confirmation() {
        let mut a = App::default();
        a.rows = vec![row("a.txt", 120, true, false)];
        a.confirm = true;
        a.clean();
        assert!(a.cleaning.is_none());
        assert_eq!(a.cleanup_total, 0);
    }
    #[test]
    fn renders_main_settings_and_two_confirmation_screens() {
        let ctx = egui::Context::default();
        let mut a = App::default();
        a.rows = vec![
            row("C:\\Synthetic\\a.txt", 120, true, false),
            row("C:\\Synthetic\\b.tmp", 99, false, true),
        ];
        a.scanned = 2;
        a.found = 2;
        i18n::install_fonts(&ctx);
        for lang in Language::ALL {
            a.settings.language = lang;
            for dark in [false, true] {
                a.settings.dark = dark;
                apply_style(&ctx, a.settings);
                for (settings, confirm, final_confirm) in [
                    (false, false, false),
                    (true, false, false),
                    (false, true, false),
                    (false, false, true),
                ] {
                    a.settings_open = settings;
                    a.confirm = confirm;
                    a.final_confirm = final_confirm;
                    let output = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(1160.0, 760.0),
                            )),
                            ..Default::default()
                        },
                        |ctx| a.draw(ctx),
                    );
                    assert!(!output.shapes.is_empty());
                }
            }
        }
        assert!(a.cleaning.is_none());
    }
    #[test]
    fn theme_and_accessible_labels() {
        let ctx = egui::Context::default();
        apply_style(&ctx, prefs::Settings::default());
        assert!(!ctx.style_of(ctx.theme()).interaction.selectable_labels);
        assert!(!ctx.style_of(ctx.theme()).visuals.dark_mode);
        assert_eq!(
            ctx.style_of(ctx.theme()).text_styles[&egui::TextStyle::Body].size,
            17.0
        );
        let mut prefs = prefs::Settings::default();
        prefs.dark = true;
        prefs.text_size = 22;
        apply_style(&ctx, prefs);
        assert!(ctx.style_of(ctx.theme()).visuals.dark_mode);
        assert_eq!(
            ctx.style_of(ctx.theme()).text_styles[&egui::TextStyle::Body].size,
            22.0
        );
    }
    #[test]
    fn navigation_does_not_change_selection() {
        let mut a = App::default();
        a.rows = vec![
            row("a.txt", 120, true, false),
            row("b.tmp", 99, false, true),
        ];
        let selected = a.selected();
        a.scope_open = false;
        assert_eq!(a.selected(), selected);
        a.scope_open = true;
        assert_eq!(a.selected(), selected);
        assert!(a.cleaning.is_none());
    }
    #[test]
    fn sort_labels_preserve_ordering() {
        let ctx = egui::Context::default();
        let mut a = App::default();
        a.rows = vec![
            row("b.txt", 120, false, false),
            row("a.txt", 90, false, false),
        ];
        a.rows[0].modified = Some(std::time::UNIX_EPOCH);
        a.rows[1].modified = Some(std::time::UNIX_EPOCH + Duration::from_secs(10));
        for (sort, expected) in [
            ("Сначала крупные", vec![0, 1]),
            ("Сначала мелкие", vec![1, 0]),
            ("Сначала старые", vec![0, 1]),
            ("По пути", vec![1, 0]),
        ] {
            a.sort = sort.to_string();
            let _ = ctx.run_ui(egui::RawInput::default(), |ctx| a.draw(ctx));
            assert_eq!(a.visible, expected, "{sort}");
        }
    }
    #[test]
    fn confirmation_counts_only_selected_unprotected() {
        let mut a = App::default();
        a.rows = vec![
            row("a.txt", 120, true, false),
            row("b.txt", 90, false, false),
            row("c.txt", 1000, true, true),
        ];
        assert_eq!(a.selected(), (1, 120));
    }
    #[test]
    fn empty_selection_never_starts_cleanup() {
        let mut a = App::default();
        a.rows = vec![
            row("a.txt", 120, false, false),
            row("c.txt", 1000, true, true),
        ];
        a.confirm = true;
        a.clean();
        assert!(a.cleaning.is_none());
        assert_eq!(a.cleanup_total, 0);
        assert!(!a.confirm);
    }
}
