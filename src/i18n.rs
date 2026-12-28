//! Localized presentation strings; internal cleanup decisions use stable canonical labels.
use std::cell::Cell;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(usize)]
pub enum Language {
    #[default]
    En,
    Ru,
    De,
    Fr,
    It,
    Ar,
}
impl Language {
    pub const ALL: [Self; 6] = [Self::En, Self::Ru, Self::De, Self::Fr, Self::It, Self::Ar];
    pub fn from_code(code: &str) -> Self {
        match code {
            "ru" => Self::Ru,
            "de" => Self::De,
            "fr" => Self::Fr,
            "it" => Self::It,
            "ar" => Self::Ar,
            _ => Self::En,
        }
    }
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
            Self::De => "de",
            Self::Fr => "fr",
            Self::It => "it",
            Self::Ar => "ar",
        }
    }
    pub fn name(self) -> String {
        match self {
            Self::En => "English".into(),
            Self::Ru => "Русский".into(),
            Self::De => "Deutsch".into(),
            Self::Fr => "Français".into(),
            Self::It => "Italiano".into(),
            Self::Ar => arabic_visual("العربية", 80),
        }
    }
}
thread_local! { static CURRENT: Cell<Language> = const { Cell::new(Language::En) }; }
pub fn set(lang: Language) {
    CURRENT.with(|c| c.set(lang));
}
pub fn current() -> Language {
    CURRENT.with(Cell::get)
}
pub fn rtl() -> bool {
    current() == Language::Ar
}
const TABLE: &[[&str;6]] = &[
    ["The file has multiple hard links or protected attributes", "Файл имеет несколько жёстких ссылок или защищённые атрибуты", "Die Datei hat mehrere Hardlinks oder geschützte Attribute", "Le fichier possède plusieurs liens physiques ou des attributs protégés", "Il file ha più collegamenti fisici o attributi protetti", "يحتوي الملف على روابط صلبة متعددة أو سمات محمية"],
    ["Could not determine the file ID", "Не удалось определить идентификатор файла", "Datei-ID konnte nicht ermittelt werden", "Impossible de déterminer l’identifiant du fichier", "Impossibile determinare l'identificatore del file", "تعذّر تحديد معرّف الملف"],
    ["Photos", "Фото", "Fotos", "Photos", "Foto", "صور"],
    ["Videos", "Видео", "Videos", "Vidéos", "Video", "فيديو"],
    ["Audio", "Аудио", "Audio", "Audio", "Audio", "صوتيات"],
    ["Documents", "Документы", "Dokumente", "Documents", "Documenti", "مستندات"],
    ["Archives", "Архивы", "Archive", "Archives", "Archivi", "ملفات مضغوطة"],
    ["Temporary", "Временные", "Temporäre Dateien", "Temporaires", "Temporanei", "ملفات مؤقتة"],
    ["Components", "Компоненты", "Komponenten", "Composants", "Componenti", "مكوّنات"],
    ["Other", "Прочее", "Sonstiges", "Autres", "Altro", "أخرى"],
    ["Unknown file type", "Неизвестный тип файла", "Unbekannter Dateityp", "Type de fichier inconnu", "Tipo di file sconosciuto", "نوع الملف غير معروف"],
    ["Hidden user file", "Скрытый пользовательский файл", "Versteckte Benutzerdatei", "Fichier utilisateur masqué", "File utente nascosto", "ملف مستخدم مخفي"],
    ["System, read-only, linked, or cloud file", "Системный, только для чтения, ссылочный или облачный файл", "Systemdatei, schreibgeschützte Datei, Verknüpfung oder Cloud-Datei", "Fichier système, en lecture seule, lié ou dans le cloud", "File di sistema, di sola lettura, collegamento o file nel cloud", "ملف نظام أو ملف للقراءة فقط أو رابط أو ملف سحابي"],
    ["Unusual file or drive root", "Необычный файл или корень диска", "Ungewöhnliche Datei oder Laufwerksstammverzeichnis", "Fichier inhabituel ou racine du disque", "File particolare o radice del disco", "ملف غير اعتيادي أو جذر محرك الأقراص"],
    ["Protected folder: {c}", "Защищённая папка: {c}", "Geschützter Ordner: {c}", "Dossier protégé : {c}", "Cartella protetta: {c}", "مجلد محمي: {c}"],
    ["Protected folder ({v})", "Защищённая папка ({v})", "Geschützter Ordner ({v})", "Dossier protégé ({v})", "Cartella protetta ({v})", "مجلد محمي ({v})"],
    ["Application or system file type", "Программный или системный тип файла", "Programm- oder Systemdateityp", "Type de fichier système ou logiciel", "Tipo di file di programma o di sistema", "نوع ملف خاص بالبرامج أو النظام"],
    ["Network or removable drive: scan only", "Сетевой или съёмный диск: только анализ", "Netzwerk- oder Wechsellaufwerk: nur Analyse", "Lecteur réseau ou amovible : analyse uniquement", "Unità di rete o rimovibile: solo analisi", "محرك شبكة أو محرك قابل للإزالة: تحليل فقط"],
    ["This is a regular hidden file or a file with an unknown format. In advanced settings, you can allow an individual file only after reviewing a warning.", "Это обычный скрытый файл или неизвестный формат. В расширенных настройках можно разрешить только конкретный файл после предупреждения.", "Dies ist eine gewöhnliche versteckte Datei oder ein unbekanntes Dateiformat. In den erweiterten Einstellungen kann nach einer Warnung nur eine bestimmte Datei freigegeben werden.", "Il s’agit d’un fichier masqué ordinaire ou d’un format inconnu. Dans les paramètres avancés, vous pouvez autoriser uniquement ce fichier après avoir lu l’avertissement.", "È un normale file nascosto o in un formato sconosciuto. Nelle impostazioni avanzate puoi autorizzare solo questo file dopo un avviso.", "هذا ملف مخفي عادي أو ذو تنسيق غير معروف. في الإعدادات المتقدمة يمكن السماح لهذا الملف وحده بعد ظهور تحذير."],
    ["Deletion is blocked: the path, type, or attributes may indicate system, application, synced, or unsafe data. No exceptions are available for this protection.", "Удаление запрещено: этот путь, тип или атрибуты могут означать системные, программные, синхронизируемые или небезопасные данные. Исключения для такой защиты недоступны.", "Löschen gesperrt: Dieser Pfad, Dateityp oder diese Attribute können auf System-, Programm-, synchronisierte oder unsichere Daten hinweisen. Für diesen Schutz sind keine Ausnahmen zulässig.", "Suppression interdite : ce chemin, ce type ou ces attributs peuvent correspondre à des données système, logicielles, synchronisées ou sensibles. Aucune exception n’est possible pour cette protection.", "Eliminazione vietata: il percorso, il tipo o gli attributi possono indicare dati di sistema, di programmi, sincronizzati o non sicuri. Non sono previste eccezioni a questa protezione.", "الحذف محظور: قد يشير هذا المسار أو النوع أو السمات إلى بيانات النظام أو البرامج أو بيانات متزامنة أو غير آمنة. لا تتوفر استثناءات لهذه الحماية."],
    ["Cache / temporary file", "Кэш / временный тип", "Cache / temporärer Dateityp", "Cache / type temporaire", "Cache / tipo temporaneo", "ذاكرة تخزين مؤقت / نوع ملف مؤقت"],
    ["Old timestamps — check whether the file is needed", "Старые даты — проверить необходимость", "Alte Datumsangaben – Bedarf prüfen", "Dates anciennes : vérifier si le fichier est encore utile", "Date non recenti: verifica se il file è ancora necessario", "تواريخ قديمة — تحقّق من ضرورة الملف"],
    ["Cannot safely verify the file, or hard links are present", "Невозможно безопасно проверить файл или есть жёсткие ссылки", "Datei kann nicht sicher geprüft werden oder hat Hardlinks", "Impossible de vérifier le fichier en toute sécurité ou présence de liens physiques", "Impossibile verificare il file in sicurezza o sono presenti collegamenti fisici", "تعذّر التحقق من الملف بأمان أو يحتوي على روابط صلبة"],
    ["{}: link or cloud location", "{}: ссылка или облачная точка", "{}: Verknüpfung oder Cloud-Reparsepunkt", "{} : lien ou point de montage cloud", "{}: collegamento o punto di accesso al cloud", "{}: رابط أو نقطة اتصال سحابية"],
    ["{}: protected folder", "{}: защищённая папка", "{}: geschützter Ordner", "{} : dossier protégé", "{}: cartella protetta", "{}: مجلد محمي"],
    ["B", "Б", "B", "o", "B", "بايت"],
    ["KB", "КБ", "KB", "Ko", "KB", "ك.ب"],
    ["MB", "МБ", "MB", "Mo", "MB", "م.ب"],
    ["GB", "ГБ", "GB", "Go", "GB", "غ.ب"],
    ["TB", "ТБ", "TB", "To", "TB", "ت.ب"],
    ["Application folder not found", "Не найдена папка приложения", "Anwendungsordner nicht gefunden", "Dossier de l’application introuvable", "Cartella dell'applicazione non trovata", "تعذّر العثور على مجلد التطبيق"],
    ["Invalid settings file", "Некорректный файл настроек", "Ungültige Einstellungsdatei", "Fichier de paramètres non valide", "File delle impostazioni non valido", "ملف إعدادات غير صالح"],
    ["Invalid summary file", "Некорректный файл сводки", "Ungültige Zusammenfassungsdatei", "Fichier de synthèse non valide", "File di riepilogo non valido", "ملف ملخّص غير صالح"],
    ["File not permitted for cleanup", "Файл не разрешён к очистке", "Datei nicht zur Bereinigung freigegeben", "Ce fichier ne peut pas être nettoyé", "File non autorizzato per la pulizia", "لا يُسمح بتنظيف هذا الملف"],
    ["Could not verify the file's identity", "Не удалось проверить идентичность файла", "Dateiidentität konnte nicht geprüft werden", "Impossible de vérifier l’identité du fichier", "Impossibile verificare l'identità del file", "تعذّر التحقق من هوية الملف"],
    ["The file or its path has changed since the scan", "Файл или его путь изменился после анализа", "Datei oder Dateipfad wurde seit der Analyse geändert", "Le fichier ou son chemin a changé depuis l’analyse", "Il file o il suo percorso è cambiato dopo l'analisi", "تغيّر الملف أو مساره بعد التحليل"],
    ["The file has changed since the scan", "Файл изменился после анализа", "Datei wurde seit der Analyse geändert", "Le fichier a changé depuis l’analyse", "Il file è cambiato dopo l'analisi", "تغيّر الملف بعد التحليل"],
    ["The original path contains a link or cloud location", "Исходный путь содержит ссылку или облачную точку", "Der ursprüngliche Pfad enthält eine Verknüpfung oder einen Cloud-Reparsepunkt", "Le chemin d’origine contient un lien ou un point de montage cloud", "Il percorso originale contiene un collegamento o un punto di accesso al cloud", "يتضمن المسار الأصلي رابطًا أو نقطة اتصال سحابية"],
    ["Could not verify the local path", "Не удалось проверить локальный путь", "Lokaler Pfad konnte nicht geprüft werden", "Impossible de vérifier le chemin local", "Impossibile verificare il percorso locale", "تعذّر التحقق من المسار المحلي"],
    ["Network or special path", "Сетевой или специальный путь", "Netzwerkpfad oder Sonderpfad", "Chemin réseau ou spécial", "Percorso di rete o speciale", "مسار شبكة أو مسار خاص"],
    ["No parent folder", "Нет родителя", "Kein übergeordneter Ordner", "Dossier parent introuvable", "Cartella padre assente", "لا يوجد مجلد أصل"],
    ["The path has changed", "Изменился путь", "Pfad wurde geändert", "Le chemin a changé", "Il percorso è cambiato", "تغيّر المسار"],
    ["The path contains a link or cloud location", "Путь содержит ссылку или облачную точку", "Der Pfad enthält eine Verknüpfung oder einen Cloud-Reparsepunkt", "Le chemin contient un lien ou un point de montage cloud", "Il percorso contiene un collegamento o un punto di accesso al cloud", "يتضمن المسار رابطًا أو نقطة اتصال سحابية"],
    ["The Recycle Bin is available only on a fixed local drive", "Корзина разрешена только на локальном фиксированном диске", "Der Papierkorb ist nur auf lokalen Festplatten zulässig", "La corbeille est autorisée uniquement sur un disque fixe local", "Il Cestino è consentito solo su un'unità locale fissa", "يُسمح بالإرسال إلى سلة المحذوفات فقط على محرك أقراص محلي ثابت"],
    ["The file has changed or contains a hard link", "Файл изменился или содержит жёсткую ссылку", "Datei wurde geändert oder hat einen Hardlink", "Le fichier a changé ou possède un lien physique", "Il file è cambiato o contiene un collegamento fisico", "تغيّر الملف أو يحتوي على رابط صلب"],
    ["Windows did not confirm the file was moved", "Windows не подтвердила перемещение файла", "Windows hat das Verschieben der Datei nicht bestätigt", "Windows n’a pas confirmé le déplacement du fichier", "Windows non ha confermato lo spostamento del file", "لم يؤكد Windows نقل الملف"],
    ["Protected folder", "Защищённая папка", "Geschützter Ordner", "Dossier protégé", "Cartella protetta", "مجلد محمي"],
    ["1.0 KB", "1.0 КБ", "1.0 KB", "1.0 Ko", "1,0 KB", "1.0 ك.ب"],
    ["Select folders or drives to scan. No files are modified yet.", "Выберите папки или диски для анализа. Файлы пока не изменяются.", "Wählen Sie Ordner oder Laufwerke zur Analyse aus. Dateien werden noch nicht geändert.", "Sélectionnez les dossiers ou les disques à analyser. Aucun fichier n’est modifié à ce stade.", "Seleziona le cartelle o le unità da analizzare. I file non verranno ancora modificati.", "اختر المجلدات أو محركات الأقراص للتحليل. لن تُعدّل الملفات في هذه المرحلة."],
    ["All", "Все", "Alle", "Tous", "Tutti", "الكل"],
    ["Largest first", "Сначала крупные", "Größte zuerst", "Les plus volumineux d’abord", "Prima i più grandi", "الأكبر أولًا"],
    ["Folder not found, already added, or path is not absolute.", "Папка не найдена, уже добавлена или путь не абсолютный.", "Ordner nicht gefunden, bereits hinzugefügt oder Pfad nicht absolut.", "Dossier introuvable, déjà ajouté ou chemin non absolu.", "Cartella non trovata, già aggiunta o percorso non assoluto.", "المجلد غير موجود أو مضاف بالفعل، أو المسار ليس مطلقًا."],
    ["Counting files. Read-only.", "Подсчёт файлов. Только чтение.", "Dateien werden gezählt. Nur Lesezugriff.", "Comptage des fichiers. Lecture seule.", "Conteggio dei file. Sola lettura.", "جارٍ عدّ الملفات. قراءة فقط."],
    ["Scanning files. Read-only.", "Анализ файлов. Только чтение.", "Dateien werden analysiert. Nur Lesezugriff.", "Analyse des fichiers. Lecture seule.", "Analisi dei file. Sola lettura.", "جارٍ تحليل الملفات. قراءة فقط."],
    ["Scan stopped. Partial results are shown.", "Сканирование остановлено. Показаны частичные результаты.", "Scan abgebrochen. Teilergebnisse werden angezeigt.", "Analyse interrompue. Résultats partiels affichés.", "Scansione interrotta. Vengono mostrati i risultati parziali.", "توقف الفحص. تُعرض نتائج جزئية."],
    ["Scan complete. Select only files you know you no longer need.", "Анализ завершён. Выберите только файлы, которые точно не нужны.", "Analyse abgeschlossen. Wählen Sie nur Dateien aus, die Sie sicher nicht mehr benötigen.", "Analyse terminée. Ne sélectionnez que les fichiers dont vous n’avez plus besoin.", "Analisi completata. Seleziona solo i file di cui sei sicuro di non avere bisogno.", "اكتمل التحليل. اختر فقط الملفات التي أنت متأكد من عدم حاجتك إليها."],
    ["Summary: {e}", "Сводка: {e}", "Zusammenfassung: {e}", "Synthèse : {e}", "Riepilogo: {e}", "الملخّص: {e}"],
    ["Moved to the Recycle Bin", "Перемещён в корзину", "In den Papierkorb verschoben", "Déplacé vers la corbeille", "Spostato nel Cestino", "نُقل إلى سلة المحذوفات"],
    ["Cleanup complete: {}/{} files, {} in the Recycle Bin. Check the log.", "Очистка завершена: {}/{} файлов, {} в корзине. Проверьте журнал.", "Bereinigung abgeschlossen: {}/{} Dateien, {} im Papierkorb. Prüfen Sie das Protokoll.", "Nettoyage terminé : {}/{} fichiers, {} dans la corbeille. Consultez le journal.", "Pulizia completata: {}/{} file, {} nel Cestino. Controlla il registro.", "اكتمل التنظيف: {}/{} ملف، {} في سلة المحذوفات. راجع السجل."],
    ["Settings", "Настройки", "Einstellungen", "Paramètres", "Impostazioni", "الإعدادات"],
    ["Scan scope", "Область анализа", "Analysebereich", "Périmètre d’analyse", "Area di analisi", "نطاق التحليل"],
    ["Results", "Результаты", "Ergebnisse", "Résultats", "Risultati", "النتائج"],
    ["Log", "Журнал", "Protokoll", "Journal", "Registro", "السجل"],
    ["Add one or more folders or drives.", "Добавьте одну или несколько папок / дисков.", "Fügen Sie einen oder mehrere Ordner bzw. Laufwerke hinzu.", "Ajoutez un ou plusieurs dossiers ou disques.", "Aggiungi una o più cartelle o unità.", "أضف مجلدًا أو محرك أقراص واحدًا أو أكثر."],
    ["+ Select folder", "+ Выбрать папку", "+ Ordner auswählen", "+ Choisir un dossier", "+ Seleziona cartella", "+ اختيار مجلد"],
    ["C:\\ or \\\\server\\share", "C:\\ или \\\\server\\share", "C:\\ oder \\\\server\\share", "C:\\ ou \\\\server\\share", "C:\\ oppure \\\\server\\share", "C:\\ أو \\\\server\\share"],
    ["Add path", "Добавить путь", "Pfad hinzufügen", "Ajouter un chemin", "Aggiungi percorso", "إضافة مسار"],
    ["File age (days)", "Давность файла (дней)", "Dateialter (Tage)", "Ancienneté du fichier (jours)", "Età dei file (giorni)", "عمر الملف (بالأيام)"],
    ["Last modified and last accessed dates are considered when available. Age alone does not mean a file is no longer needed.", "Учитываются даты изменения и последнего доступа, если доступны. Возраст сам по себе не означает, что файл не нужен.", "Änderungsdatum und letzter Zugriff werden berücksichtigt, sofern verfügbar. Das Dateialter allein sagt nichts darüber aus, ob eine Datei noch benötigt wird.", "Les dates de modification et de dernier accès sont prises en compte si elles sont disponibles. L’ancienneté ne signifie pas à elle seule qu’un fichier est inutile.", "Vengono considerate le date di modifica e dell'ultimo accesso, se disponibili. L'età di un file non significa necessariamente che non sia più utile.", "تُراعى تواريخ التعديل وآخر وصول عند توفرها. لا يعني عمر الملف وحده عدم الحاجة إليه."],
    ["Start scan", "Начать анализ", "Analyse starten", "Démarrer l’analyse", "Avvia analisi", "بدء التحليل"],
    ["Cancel scan", "Отменить сканирование", "Scan abbrechen", "Annuler l’analyse", "Annulla scansione", "إلغاء الفحص"],
    ["Stopping...", "Остановка...", "Wird abgebrochen...", "Arrêt en cours...", "Interruzione in corso...", "جارٍ الإيقاف..."],
    ["Safety", "Безопасность", "Sicherheit", "Sécurité", "Sicurezza", "الأمان"],
    ["No automatic deletion. System, unknown, and cloud files are protected. Network and removable drives are scanned without deleting files.", "Никаких автоматических удалений. Системные, неизвестные и облачные файлы защищены. Сеть и съёмные диски анализируются без удаления.", "Keine automatischen Löschvorgänge. Systemdateien, unbekannte und Cloud-Dateien sind geschützt. Netzwerk- und Wechsellaufwerke werden ohne Löschen analysiert.", "Aucune suppression automatique. Les fichiers système, inconnus et cloud sont protégés. Les lecteurs réseau et amovibles sont analysés sans suppression.", "Nessuna eliminazione automatica. I file di sistema, sconosciuti e nel cloud sono protetti. Le unità di rete e rimovibili vengono analizzate senza eliminare file.", "لا يُحذف أي ملف تلقائيًا. ملفات النظام والملفات غير المعروفة والسحابية محمية. يُحلَّل محرك الشبكة ومحرك الأقراص القابل للإزالة دون حذف."],
    ["The log is stored locally. Retention and disabling are available in Settings. No data is sent.", "Журнал локальный; срок хранения и отключение в настройках. Данные не отправляются.", "Das Protokoll bleibt lokal. Aufbewahrungsdauer und Deaktivierung können in den Einstellungen festgelegt werden. Es werden keine Daten übertragen.", "Le journal reste local. Sa durée de conservation et sa désactivation sont réglables dans les paramètres. Aucune donnée n’est transmise.", "Il registro è locale; la conservazione e la disattivazione sono configurabili nelle impostazioni. Nessun dato viene inviato.", "السجل محلي؛ يمكن ضبط مدة الاحتفاظ به وتعطيله من الإعدادات. لا تُرسل البيانات."],
    ["Selected: {n} files  |  {}", "Выбрано: {n} файлов  |  {}", "Ausgewählt: {n} Dateien  |  {}", "Sélection : {n} fichiers  |  {}", "Selezionati: {n} file  |  {}", "المحدد: {n} ملف  |  {}"],
    ["Review before cleanup", "Проверить перед очисткой", "Vor Bereinigung prüfen", "Vérifier avant le nettoyage", "Controlla prima della pulizia", "مراجعة قبل التنظيف"],
    ["Clear selection", "Снять выбор", "Auswahl aufheben", "Désélectionner", "Deseleziona", "إلغاء التحديد"],
    ["Scan results", "Результаты анализа", "Analyseergebnisse", "Résultats de l’analyse", "Risultati dell'analisi", "نتائج التحليل"],
    ["Scanned", "Проверено", "Geprüft", "Vérifiés", "Analizzati", "تم الفحص"],
    ["files", "файлов", "Dateien", "fichiers", "file", "ملف"],
    ["Candidates", "Кандидаты", "Kandidaten", "Candidats", "Candidati", "الملفات المرشّحة"],
    ["Excluded", "Исключено", "Ausgeschlossen", "Exclus", "Esclusi", "المستبعدة"],
    ["by scan criteria", "по условиям анализа", "nach Analysekriterien", "selon les critères d’analyse", "in base ai criteri di analisi", "وفق شروط التحليل"],
    ["Skipped: {}   |   Errors: {}", "Пропуски: {}   |   Ошибки: {}", "Übersprungen: {}   |   Fehler: {}", "Ignorés : {}   |   Erreurs : {}", "Ignorati: {}   |   Errori: {}", "تم التخطي: {}   |   الأخطاء: {}"],
    ["Change scan scope", "Изменить область анализа", "Analysebereich ändern", "Modifier le périmètre d’analyse", "Modifica area di analisi", "تغيير نطاق التحليل"],
    ["{} / {} files (approx.)", "{} / {} файлов (примерно)", "{} / {} Dateien (ungefähr)", "{} / {} fichiers (estimation)", "{} / {} file (circa)", "{} / {} ملف (تقريبًا)"],
    ["Elapsed {} | Remaining: {}", "Прошло {} | Осталось: {}", "Vergangen: {} | Verbleibend: {}", "Temps écoulé : {} | Temps restant : {}", "Trascorso: {} | Rimanente: {}", "الوقت المنقضي {} | المتبقي: {}"],
    ["calculating...", "расчёт...", "Berechnung...", "calcul en cours...", "calcolo in corso...", "جارٍ الحساب..."],
    ["Counting: {} files | Elapsed {} | Estimating time...", "Подсчёт: {} файлов | Прошло {} | Расчёт времени...", "Zählung: {} Dateien | Vergangen: {} | Zeit wird berechnet...", "Comptage : {} fichiers | Temps écoulé : {} | Estimation du temps...", "Conteggio: {} file | Trascorso: {} | Calcolo del tempo...", "جارٍ عدّ {} ملف | المنقضي {} | جارٍ حساب الوقت..."],
    ["Scan duration: {}", "Длительность анализа: {}", "Analysedauer: {}", "Durée de l’analyse : {}", "Durata dell'analisi: {}", "مدة التحليل: {}"],
    ["Open Recycle Bin", "Открыть корзину", "Papierkorb öffnen", "Ouvrir la corbeille", "Apri Cestino", "فتح سلة المحذوفات"],
    ["Search by name", "Поиск по имени", "Namenssuche", "Rechercher par nom", "Cerca per nome", "البحث بالاسم"],
    ["Enter a name...", "Введите имя...", "Namen eingeben...", "Saisir un nom...", "Inserisci il nome...", "أدخل الاسم..."],
    ["File type", "Тип файла", "Dateityp", "Type de fichier", "Tipo di file", "نوع الملف"],
    ["Sort by", "Сортировка", "Sortierung", "Tri", "Ordinamento", "الترتيب"],
    ["Smallest first", "Сначала мелкие", "Kleinste zuerst", "Les plus petits d’abord", "Prima i più piccoli", "الأصغر أولًا"],
    ["Oldest first", "Сначала старые", "Älteste zuerst", "Les plus anciens d’abord", "Prima i più vecchi", "الأقدم أولًا"],
    ["By path", "По пути", "Nach Pfad", "Par chemin", "Per percorso", "حسب المسار"],
    ["Protection", "Защита", "Schutz", "Protection", "Protezione", "الحماية"],
    ["Show", "Показывать", "Anzeigen", "Afficher", "Mostra", "عرض"],
    ["Details: errors and skipped items ({}; first 1000)", "Подробности: ошибки и пропуски ({}; первые 1000)", "Details: Fehler und übersprungene Dateien ({}; erste 1000)", "Détails : erreurs et fichiers ignorés ({} ; les 1 000 premiers)", "Dettagli: errori e file ignorati ({}; primi 1000)", "التفاصيل: الأخطاء والملفات المتخطاة ({}؛ أول 1000)"],
    ["Showing {} files. Click a name for details.", "Показано: {} файлов. Нажмите имя для подробностей.", "Angezeigt: {} Dateien. Klicken Sie auf einen Namen, um Details zu sehen.", "{} fichiers affichés. Cliquez sur un nom pour afficher les détails.", "Visualizzati: {} file. Seleziona il nome per i dettagli.", "المعروض: {} ملف. انقر على الاسم للتفاصيل."],
    ["Full sorting is available after the scan completes.", "Полная сортировка после окончания анализа.", "Vollständige Sortierung nach Abschluss der Analyse.", "Tri complet à la fin de l’analyse.", "L'ordinamento completo sarà disponibile al termine dell'analisi.", "يتوفر الترتيب الكامل بعد انتهاء التحليل."],
    ["Scanning", "Идёт анализ", "Analyse läuft", "Analyse en cours", "Analisi in corso", "جارٍ التحليل"],
    ["No candidates. Recent regular files are hidden: threshold {} days.", "Кандидатов нет. Свежие обычные файлы не отображаются: порог {} дней.", "Keine Kandidaten. Neuere gewöhnliche Dateien werden nicht angezeigt: Grenzwert {} Tage.", "Aucun candidat. Les fichiers ordinaires récents ne sont pas affichés : seuil de {} jours.", "Nessun candidato. I file normali recenti non sono visualizzati: soglia di {} giorni.", "لا توجد ملفات مرشّحة. لا تُعرض الملفات العادية الأحدث: الحد {} يومًا."],
    ["No results match the current filters.", "Нет результатов для текущих фильтров.", "Keine Ergebnisse für die aktuellen Filter.", "Aucun résultat pour les filtres actuels.", "Nessun risultato corrisponde ai filtri attuali.", "لا توجد نتائج لعوامل التصفية الحالية."],
    ["Scan results will appear here", "Здесь появятся результаты анализа", "Hier werden die Analyseergebnisse angezeigt", "Les résultats de l’analyse apparaîtront ici", "I risultati dell'analisi appariranno qui", "ستظهر نتائج التحليل هنا"],
    ["Exception allowed", "Исключение разрешено", "Ausnahme zugelassen", "Exception autorisée", "Eccezione autorizzata", "الاستثناء مسموح"],
    ["Allow...", "Разрешить...", "Zulassen...", "Autoriser...", "Autorizza...", "السماح..."],
    ["File details", "Сведения о файле", "Dateiinformationen", "Informations sur le fichier", "Informazioni sul file", "معلومات الملف"],
    ["Size: {} ({} bytes)", "Размер: {} ({} байт)", "Größe: {} ({} Byte)", "Taille : {} ({} octets)", "Dimensione: {} ({} byte)", "الحجم: {} ({} بايت)"],
    ["Type: {}", "Тип: {}", "Typ: {}", "Type : {}", "Tipo: {}", "النوع: {}"],
    ["Modified: {}", "Изменён: {}", "Geändert: {}", "Modifié : {}", "Modificato: {}", "آخر تعديل: {}"],
    ["Created: {}", "Создан: {}", "Erstellt: {}", "Créé : {}", "Creato: {}", "تاريخ الإنشاء: {}"],
    ["Last accessed: {}", "Последний доступ: {}", "Letzter Zugriff: {}", "Dernier accès : {}", "Ultimo accesso: {}", "آخر وصول: {}"],
    ["Reason: {}", "Причина: {}", "Grund: {}", "Motif : {}", "Motivo: {}", "السبب: {}"],
    ["Preview", "Предпросмотр", "Vorschau", "Aperçu", "Anteprima", "المعاينة"],
    ["Preview unavailable: the file has changed or is protected.", "Предпросмотр недоступен: файл изменился или защищён.", "Vorschau nicht verfügbar: Datei wurde geändert oder ist geschützt.", "Aperçu indisponible : le fichier a changé ou est protégé.", "Anteprima non disponibile: il file è cambiato o è protetto.", "المعاينة غير متاحة: تغيّر الملف أو أنه محمي."],
    ["View unavailable: {e}", "Просмотр недоступен: {e}", "Vorschau nicht verfügbar: {e}", "Affichage indisponible : {e}", "Visualizzazione non disponibile: {e}", "المعاينة غير متاحة: {e}"],
    ["Built-in preview is not supported for this format. Open the file location in File Explorer.", "Встроенный просмотр этого формата не поддерживается. Откройте расположение файла в Проводнике.", "Eine integrierte Vorschau für dieses Format wird nicht unterstützt. Öffnen Sie den Dateispeicherort im Explorer.", "L’aperçu intégré n’est pas pris en charge pour ce format. Ouvrez l’emplacement du fichier dans l’Explorateur.", "L'anteprima integrata non supporta questo formato. Apri la posizione del file in Esplora file.", "المعاينة المضمّنة لهذا التنسيق غير مدعومة. افتح موقع الملف في مستكشف الملفات."],
    ["Show in File Explorer", "Показать в Проводнике", "Im Explorer anzeigen", "Afficher dans l’Explorateur", "Mostra in Esplora file", "إظهار في مستكشف الملفات"],
    ["Step 1 of 2 | File locations", "Шаг 1 из 2 | Расположение файлов", "Schritt 1 von 2 | Dateispeicherorte", "Étape 1 sur 2 | Emplacement des fichiers", "Passaggio 1 di 2 | Posizione dei file", "الخطوة 1 من 2 | مواقع الملفات"],
    ["{n} files | {} | {} folders", "{n} файлов | {} | {} папок", "{n} Dateien | {} | {} Ordner", "{n} fichiers | {} | {} dossiers", "{n} file | {} | {} cartelle", "{n} ملف | {} | {} مجلد"],
    ["Review the folders from which files will be moved. Nothing has been deleted yet.", "Проверьте папки, из которых будут перемещены файлы. Ничего ещё не удалено.", "Prüfen Sie die Ordner, aus denen Dateien verschoben werden. Es wurde noch nichts gelöscht.", "Vérifiez les dossiers d’où proviendront les fichiers déplacés. Rien n’a encore été supprimé.", "Controlla le cartelle da cui verranno spostati i file. Non è stato ancora eliminato nulla.", "راجع المجلدات التي ستُنقل الملفات منها. لم يُحذف أي شيء بعد."],
    ["{} files | {}", "{} файлов | {}", "{} Dateien | {}", "{} fichiers | {}", "{} file | {}", "{} ملف | {}"],
    ["Exception", "Исключение", "Ausnahme", "Exception", "Eccezione", "استثناء"],
    ["Back to selection", "Назад к выбору", "Zurück zur Auswahl", "Retour à la sélection", "Torna alla selezione", "العودة إلى التحديد"],
    ["Continue", "Продолжить", "Weiter", "Continuer", "Continua", "متابعة"],
    ["Step 2 of 2 | Confirmation", "Шаг 2 из 2 | Подтверждение", "Schritt 2 von 2 | Bestätigung", "Étape 2 sur 2 | Confirmation", "Passaggio 2 di 2 | Conferma", "الخطوة 2 من 2 | التأكيد"],
    ["Move {n} files to the Recycle Bin ({})?", "Отправить в корзину {n} файлов ({})?", "{n} Dateien ({}) in den Papierkorb verschieben?", "Déplacer {n} fichiers vers la corbeille ({}) ?", "Spostare {n} file ({}) nel Cestino?", "هل تريد إرسال {n} ملف ({}) إلى سلة المحذوفات؟"],
    ["Review the complete list. System files are checked again and will not be deleted. Permanent deletion is not supported.", "Проверьте полный список. Системные файлы проверяются повторно и не удаляются. Необратимое удаление не предусмотрено.", "Prüfen Sie die vollständige Liste. Systemdateien werden erneut geprüft und nicht gelöscht. Endgültiges Löschen ist nicht vorgesehen.", "Vérifiez la liste complète. Les fichiers système sont vérifiés de nouveau et ne sont pas supprimés. Aucune suppression définitive n’est prévue.", "Controlla l'elenco completo. I file di sistema vengono verificati di nuovo e non vengono eliminati. Non è prevista l'eliminazione definitiva.", "راجع القائمة الكاملة. يُعاد التحقق من ملفات النظام ولا تُحذف. لا يتوفر حذف نهائي."],
    [" | individual exception", " | индивидуальное исключение", " | Einzelausnahme", " | exception individuelle", " | eccezione individuale", " | استثناء فردي"],
    ["Back", "Назад", "Zurück", "Retour", "Indietro", "رجوع"],
    ["Confirm: Move to Recycle Bin", "Подтверждаю: в корзину", "Bestätigen: In den Papierkorb", "Confirmer : mettre à la corbeille", "Confermo: sposta nel Cestino", "أؤكد الإرسال إلى سلة المحذوفات"],
    ["Why is this file protected?", "Почему файл защищён?", "Warum ist die Datei geschützt?", "Pourquoi le fichier est-il protégé ?", "Perché il file è protetto?", "لماذا هذا الملف محمي؟"],
    ["Individual exception", "Индивидуальное исключение", "Einzelausnahme", "Exception individuelle", "Eccezione individuale", "استثناء فردي"],
    ["Allow selection of this file?", "Разрешить выбор этого файла?", "Auswahl dieser Datei zulassen?", "Autoriser la sélection de ce fichier ?", "Autorizzare la selezione di questo file?", "هل تريد السماح بتحديد هذا الملف؟"],
    ["An unknown or hidden file may be important. This permission applies only to this file and only until the next scan. Cleanup requires two further confirmations.", "Неизвестный или скрытый файл может быть важным. Разрешение только на этот файл и только до нового сканирования. Очистка потребует ещё двух проверок.", "Eine unbekannte oder versteckte Datei kann wichtig sein. Die Ausnahme gilt nur für diese Datei und nur bis zum nächsten Scan. Die Bereinigung erfordert zwei weitere Prüfungen.", "Un fichier inconnu ou masqué peut être important. L’autorisation s’applique uniquement à ce fichier jusqu’à la prochaine analyse. Deux vérifications supplémentaires sont requises pour le nettoyage.", "Un file sconosciuto o nascosto potrebbe essere importante. L'autorizzazione vale solo per questo file e fino alla prossima scansione. La pulizia richiederà ancora due verifiche.", "قد يكون الملف المخفي أو غير المعروف مهمًا. ينطبق الإذن على هذا الملف وحده، وينتهي عند بدء فحص جديد. يتطلب التنظيف مراجعتين إضافيتين."],
    ["Cancel", "Отмена", "Abbrechen", "Annuler", "Annulla", "إلغاء"],
    ["Allow selection", "Разрешить выбор", "Auswahl zulassen", "Autoriser la sélection", "Autorizza selezione", "السماح بالتحديد"],
    ["DiskWard Settings", "Настройки DiskWard", "DiskWard-Einstellungen", "Paramètres de DiskWard", "Impostazioni DiskWard", "إعدادات DiskWard"],
    ["Appearance", "Оформление", "Darstellung", "Apparence", "Aspetto", "المظهر"],
    ["Light", "Светлая", "Hell", "Clair", "Chiaro", "فاتح"],
    ["Dark", "Тёмная", "Dunkel", "Sombre", "Scuro", "داكن"],
    ["Text size", "Размер текста", "Schriftgröße", "Taille du texte", "Dimensione del testo", "حجم النص"],
    ["Allow individual exceptions", "Разрешать отдельные исключения", "Einzelausnahmen zulassen", "Autoriser les exceptions individuelles", "Consenti eccezioni individuali", "السماح باستثناءات فردية"],
    ["Only regular hidden files and unknown formats. System files, applications, cloud folders, and links are always protected.", "Только обычные скрытые файлы и неизвестные форматы. Системные файлы, приложения, облачные папки и ссылки всегда защищены.", "Nur gewöhnliche versteckte Dateien und unbekannte Formate. Systemdateien, Anwendungen, Cloud-Ordner und Verknüpfungen bleiben immer geschützt.", "Uniquement les fichiers masqués ordinaires et les formats inconnus. Les fichiers système, les applications, les dossiers cloud et les liens restent toujours protégés.", "Solo i normali file nascosti e i formati sconosciuti. I file di sistema, le applicazioni, le cartelle nel cloud e i collegamenti sono sempre protetti.", "للملفات المخفية العادية والتنسيقات غير المعروفة فقط. ملفات النظام والتطبيقات والمجلدات السحابية والروابط محمية دائمًا."],
    ["Local log", "Локальный журнал", "Lokales Protokoll", "Journal local", "Registro locale", "السجل المحلي"],
    ["Disabled", "Отключён", "Deaktiviert", "Désactivé", "Disattivato", "معطّل"],
    ["{} days", "{} дней", "{} Tage", "{} jours", "{} giorni", "{} يومًا"],
    ["7 days", "7 дней", "7 Tage", "7 jours", "7 giorni", "7 أيام"],
    ["30 days", "30 дней", "30 Tage", "30 jours", "30 giorni", "30 يومًا"],
    ["90 days", "90 дней", "90 Tage", "90 jours", "90 giorni", "90 يومًا"],
    ["Only general information about operations. The log is not sent over the network.", "Только общие данные об операциях. Журнал не отправляется в сеть.", "Nur allgemeine Vorgangsdaten. Das Protokoll wird nicht über das Netzwerk übertragen.", "Seules les informations générales sur les opérations sont conservées. Le journal n’est pas transmis sur le réseau.", "Solo informazioni generali sulle operazioni. Il registro non viene inviato in rete.", "فقط معلومات عامة عن العمليات. لا يُرسل السجل عبر الشبكة."],
    ["View", "Просмотреть", "Anzeigen", "Afficher", "Visualizza", "عرض"],
    ["Export", "Экспортировать", "Exportieren", "Exporter", "Esporta", "تصدير"],
    ["Log exported", "Журнал экспортирован", "Protokoll exportiert", "Journal exporté", "Registro esportato", "تم تصدير السجل"],
    ["Export: {e}", "Экспорт: {e}", "Export: {e}", "Exportation : {e}", "Esportazione: {e}", "التصدير: {e}"],
    ["Clear log", "Очистить журнал", "Protokoll leeren", "Effacer le journal", "Svuota registro", "مسح السجل"],
    ["About", "О программе", "Über DiskWard", "À propos", "Informazioni sul programma", "حول التطبيق"],
    ["MIT License", "Лицензия MIT", "MIT-Lizenz", "Licence MIT", "Licenza MIT", "ترخيص MIT"],
    ["Settings not saved: {e}", "Настройки не сохранены: {e}", "Einstellungen nicht gespeichert: {e}", "Paramètres non enregistrés : {e}", "Impostazioni non salvate: {e}", "لم تُحفظ الإعدادات: {e}"],
    ["Copy entire log", "Копировать весь журнал", "Gesamtes Protokoll kopieren", "Copier tout le journal", "Copia l'intero registro", "نسخ السجل كاملًا"],
    ["Log is empty", "Журнал пуст", "Protokoll ist leer", "Le journal est vide", "Il registro è vuoto", "السجل فارغ"],
    ["Clear the local log?", "Очистить локальный журнал?", "Lokales Protokoll leeren?", "Effacer le journal local ?", "Svuotare il registro locale?", "هل تريد مسح السجل المحلي؟"],
    ["Only DiskWard's own log entries will be deleted.", "Будут удалены только собственные записи журнала DiskWard.", "Nur die eigenen Protokolleinträge von DiskWard werden gelöscht.", "Seules les entrées du propre journal de DiskWard seront supprimées.", "Verranno eliminate solo le voci del registro di DiskWard.", "ستُحذف فقط إدخالات سجل DiskWard الخاصة به."],
    ["Clear", "Очистить", "Leeren", "Effacer", "Svuota", "مسح"],
    ["Log cleared", "Журнал очищен", "Protokoll geleert", "Journal effacé", "Registro svuotato", "تم مسح السجل"],
    ["{} h {} min", "{} ч {} мин", "{} Std. {} Min.", "{} h {} min", "{} h {} min", "{} س {} د"],
    ["{} min {} sec", "{} мин {} сек", "{} Min. {} Sek.", "{} min {} s", "{} min {} s", "{} د {} ث"],
    ["Test", "Тест", "Test", "Test", "Test", "اختبار"],
    ["Protected", "Защищён", "Geschützt", "Protégé", "Protetto", "محمي"],
    ["Unsafe settings directory", "Небезопасный каталог настроек", "Unsicheres Einstellungsverzeichnis", "Dossier des paramètres non sécurisé", "Cartella delle impostazioni non sicura", "مجلد إعدادات غير آمن"],
    ["Local profile unavailable", "Недоступен локальный профиль", "Lokales Profil nicht verfügbar", "Profil local indisponible", "Profilo locale non disponibile", "ملف تعريف المستخدم المحلي غير متاح"],
    ["Invalid local profile", "Некорректный локальный профиль", "Ungültiges lokales Profil", "Profil local non valide", "Profilo locale non valido", "ملف تعريف المستخدم المحلي غير صالح"],
    ["Invalid settings directory", "Некорректный каталог настроек", "Ungültiges Einstellungsverzeichnis", "Dossier des paramètres non valide", "Cartella delle impostazioni non valida", "مجلد إعدادات غير صالح"],
    ["Unsafe or oversized data file", "Небезопасный или слишком большой файл данных", "Unsichere oder zu große Datendatei", "Fichier de données non sécurisé ou trop volumineux", "File di dati non sicuro o troppo grande", "ملف البيانات غير آمن أو كبير جدًا"],
    ["Directory unavailable", "Недоступен каталог", "Verzeichnis nicht verfügbar", "Dossier indisponible", "Cartella non disponibile", "المجلد غير متاح"],
    ["Unknown log event", "Неизвестное событие журнала", "Unbekanntes Protokollereignis", "Événement du journal inconnu", "Evento del registro sconosciuto", "حدث غير معروف في السجل"],
    ["Scan", "Анализ", "Analyse", "Analyse", "Analisi", "تحليل"],
    ["Scan canceled", "Анализ отменён", "Analyse abgebrochen", "Analyse annulée", "Analisi annullata", "أُلغي التحليل"],
    ["Moved to the Recycle Bin", "Перемещение в корзину", "In den Papierkorb verschoben", "Déplacement vers la corbeille", "Spostamento nel Cestino", "النقل إلى سلة المحذوفات"],
    ["Exception allowed", "Разрешено исключение", "Ausnahme zugelassen", "Exception autorisée", "Eccezione autorizzata", "تم السماح باستثناء"],
    ["{at} | {event}: scanned {}, candidates/operations {}, bytes {}, errors {}, skipped {}, protected {}, seconds {}\n", "{at} | {event}: проверено {}, кандидаты/операции {}, байт {}, ошибки {}, пропуски {}, защищено {}, секунд {}\n", "{at} | {event}: geprüft {}, Kandidaten/Vorgänge {}, Byte {}, Fehler {}, übersprungen {}, geschützt {}, Sekunden {}\n", "{at} | {event} : vérifiés {}, candidats/opérations {}, octets {}, erreurs {}, ignorés {}, protégés {}, secondes {}\n", "{at} | {event}: analizzati {}, candidati/operazioni {}, byte {}, errori {}, ignorati {}, protetti {}, secondi {}\n", "{at} | {event}: تم فحص {}، مرشّحات/عمليات {}، بايت {}، أخطاء {}، تم تخطي {}، محمي {}، ثوانٍ {}\n"],
    ["DiskWard Setup", "Установка DiskWard", "DiskWard-Installation", "Installation de DiskWard", "Installazione di DiskWard", "تثبيت DiskWard"],
    ["Unsafe installation path", "Небезопасный путь установки", "Unsicherer Installationspfad", "Chemin d’installation non sécurisé", "Percorso di installazione non sicuro", "مسار تثبيت غير آمن"],
    ["Unsafe installation file", "Небезопасный файл установки", "Unsichere Installationsdatei", "Fichier d’installation non sécurisé", "File di installazione non sicuro", "ملف تثبيت غير آمن"],
    ["A DiskWard shortcut already exists. Replace it with a new one?", "Ярлык DiskWard уже есть. Заменить его новым ярлыком?", "Eine DiskWard-Verknüpfung ist bereits vorhanden. Durch eine neue Verknüpfung ersetzen?", "Un raccourci DiskWard existe déjà. Le remplacer par un nouveau raccourci ?", "Esiste già un collegamento a DiskWard. Sostituirlo con quello nuovo?", "يوجد اختصار DiskWard بالفعل. هل تريد استبداله باختصار جديد؟"],
    ["DiskWard — safe file scanning", "DiskWard — безопасный анализ файлов", "DiskWard – sichere Dateianalyse", "DiskWard – analyse sécurisée des fichiers", "DiskWard — analisi sicura dei file", "DiskWard — تحليل آمن للملفات"],
    ["Windows profile folder not found", "Не найдена папка профиля Windows", "Windows-Profilordner nicht gefunden", "Dossier du profil Windows introuvable", "Cartella del profilo Windows non trovata", "تعذّر العثور على مجلد ملف تعريف Windows"],
    ["Install DiskWard 0.4 in {}?\nInstallation does not start cleanup or require administrator privileges.", "Установить DiskWard 0.4 в {}?\nУстановка не запускает очистку и не требует прав администратора.", "DiskWard 0.4 in {} installieren?\nDie Installation startet keine Bereinigung und erfordert keine Administratorrechte.", "Installer DiskWard 0.4 dans {} ?\nL’installation ne lance pas de nettoyage et ne nécessite pas de droits d’administrateur.", "Installare DiskWard 0.4 in {}?\nL'installazione non avvia la pulizia e non richiede privilegi di amministratore.", "هل تريد تثبيت DiskWard 0.4 في {}؟\nلا يبدأ التثبيت عملية التنظيف ولا يتطلب صلاحيات المسؤول."],
    ["The installation folder already contains other files. Select another location manually.", "Папка установки уже занята другим содержимым. Выберите другое расположение вручную.", "Der Installationsordner enthält bereits andere Dateien. Wählen Sie einen anderen Speicherort manuell aus.", "Le dossier d’installation contient déjà d’autres éléments. Choisissez manuellement un autre emplacement.", "La cartella di installazione contiene già altri elementi. Seleziona manualmente un'altra posizione.", "مجلد التثبيت يحتوي بالفعل على بيانات أخرى. اختر موقعًا مختلفًا يدويًا."],
    ["DiskWard is already installed. Replace the application with the new version?", "DiskWard уже установлен. Заменить приложение новой версией?", "DiskWard ist bereits installiert. Anwendung durch die neue Version ersetzen?", "DiskWard est déjà installé. Remplacer l’application par la nouvelle version ?", "DiskWard è già installato. Sostituire l'applicazione con la nuova versione?", "DiskWard مثبت بالفعل. هل تريد استبدال التطبيق بالإصدار الجديد؟"],
    ["Create a desktop shortcut?", "Создать ярлык на рабочем столе?", "Desktopverknüpfung erstellen?", "Créer un raccourci sur le Bureau ?", "Creare un collegamento sul desktop?", "هل تريد إنشاء اختصار على سطح المكتب؟"],
    ["DiskWard installed.\n{}", "DiskWard установлен.\n{}", "DiskWard wurde installiert.\n{}", "DiskWard est installé.\n{}", "DiskWard installato.\n{}", "تم تثبيت DiskWard.\n{}"],
    ["Could not install DiskWard: {e}", "Не удалось установить DiskWard: {e}", "DiskWard konnte nicht installiert werden: {e}", "Impossible d’installer DiskWard : {e}", "Impossibile installare DiskWard: {e}", "تعذّر تثبيت DiskWard: {e}"],
    ["Language", "Язык", "Sprache", "Langue", "Lingua", "اللغة"],
    ["English", "Английский", "Englisch", "Anglais", "Inglese", "الإنجليزية"],
    ["Russian", "Русский", "Russisch", "Russe", "Russo", "الروسية"],
    ["German", "Немецкий", "Deutsch", "Allemand", "Tedesco", "الألمانية"],
    ["French", "Французский", "Französisch", "Français", "Francese", "الفرنسية"],
    ["Italian", "Итальянский", "Italienisch", "Italien", "Italiano", "الإيطالية"],
    ["Arabic", "Арабский", "Arabisch", "Arabe", "Arabo", "العربية"],
];
fn exact(s: &str, lang: Language) -> Option<&'static str> {
    TABLE.iter().find(|r| r[1] == s).map(|r| r[lang as usize])
}
fn parts(template: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut remaining = template;
    while let Some(i) = remaining.find('{') {
        let Some(j) = remaining[i..].find('}') else {
            break;
        };
        out.push(&remaining[..i]);
        remaining = &remaining[i + j + 1..];
    }
    out.push(remaining);
    out
}
fn capture<'a>(pattern: &str, value: &'a str) -> Option<Vec<&'a str>> {
    let chunks = parts(pattern);
    if chunks.len() < 2 {
        return None;
    }
    let mut rest = value.strip_prefix(chunks[0])?;
    let mut captures = Vec::new();
    for (i, chunk) in chunks[1..].iter().enumerate() {
        if i + 2 == chunks.len() {
            captures.push(rest.strip_suffix(chunk)?);
            break;
        }
        if chunk.is_empty() {
            return None;
        }
        let j = rest.find(chunk)?;
        captures.push(&rest[..j]);
        rest = &rest[j + chunk.len()..];
    }
    Some(captures)
}
fn translate_depth(s: &str, lang: Language, depth: usize) -> String {
    if lang == Language::Ru || depth > 3 {
        return s.to_owned();
    }
    if let Some(t) = exact(s, lang) {
        return t.to_owned();
    }
    // File sizes contain fixed canonical unit labels; keep numeric and path data intact.
    if let Some((n, u)) = s.rsplit_once(' ') {
        if n.parse::<f64>().is_ok() {
            if let Some(t) = exact(u, lang) {
                return format!("{n} {t}");
            }
        }
    }
    if !s.chars().any(|c| matches!(c, '\u{0400}'..='\u{04ff}')) {
        return s.to_owned();
    }
    for row in TABLE {
        if !row[1].contains('{') {
            continue;
        }
        if let Some(values) = capture(row[1], s) {
            let t = parts(row[lang as usize]);
            if t.len() != values.len() + 1 {
                continue;
            }
            let mut out = String::new();
            for (i, v) in values.iter().enumerate() {
                out.push_str(t[i]);
                out.push_str(&translate_depth(v, lang, depth + 1));
            }
            out.push_str(t[t.len() - 1]);
            return out;
        }
    }
    s.to_owned()
}
pub fn logical(s: impl AsRef<str>) -> String {
    translate_depth(s.as_ref(), current(), 0)
}
// egui does not provide complete bidi layout. Reshape the Arabic runs and apply UAX9 per
// logical line before drawing. Native Win32 dialogs receive logical text instead.
fn arabic_visual(s: &str, max_chars: usize) -> String {
    use unicode_bidi::{BidiInfo, Level};
    if !s.chars().any(
        |c| matches!(c,'\u{0600}'..='\u{06ff}'|'\u{0750}'..='\u{077f}'|'\u{08a0}'..='\u{08ff}'),
    ) {
        return s.to_owned();
    }
    let mut out = Vec::new();
    for line in s.split('\n') {
        let mut lines = vec![String::new()];
        for word in line.split(' ') {
            let last = lines.last_mut().unwrap();
            if !last.is_empty() && last.chars().count() + 1 + word.chars().count() > max_chars {
                lines.push(word.to_owned());
            } else {
                if !last.is_empty() {
                    last.push(' ');
                }
                last.push_str(word);
            }
        }
        for line in lines {
            let shaped = arabic_reshaper::arabic_reshape(&line);
            let info = BidiInfo::new(&shaped, Some(Level::rtl()));
            let displayed = info
                .paragraphs
                .first()
                .map(|p| info.reorder_line(p, p.range.clone()).into_owned())
                .unwrap_or_default();
            out.push(displayed);
        }
    }
    out.join("\n")
}
pub fn visual(s: impl AsRef<str>) -> String {
    let s = s.as_ref();
    if rtl() {
        arabic_visual(s, 44)
    } else {
        s.to_owned()
    }
}
pub fn text(s: impl AsRef<str>) -> String {
    visual(logical(s))
}
pub fn install_fonts(ctx: &eframe::egui::Context) {
    let mut fonts = eframe::egui::FontDefinitions::default();
    let system = std::env::var_os("WINDIR").map(std::path::PathBuf::from);
    if let Some(system) = system {
        for (key, file) in [
            ("system-arabic", "arial.ttf"),
            ("system-segoe", "segoeui.ttf"),
        ] {
            if let Ok(data) = std::fs::read(system.join("Fonts").join(file)) {
                fonts.font_data.insert(
                    key.to_owned(),
                    eframe::egui::FontData::from_owned(data).into(),
                );
                for family in [
                    eframe::egui::FontFamily::Proportional,
                    eframe::egui::FontFamily::Monospace,
                ] {
                    fonts
                        .families
                        .entry(family)
                        .or_default()
                        .push(key.to_owned());
                }
            }
        }
    }
    ctx.set_fonts(fonts);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arabic_visual_labels_have_glyphs_on_windows() {
        let ctx = eframe::egui::Context::default();
        install_fonts(&ctx);
        set(Language::Ar);
        let sample = text("Подтверждаю: в корзину");
        let _ = ctx.run_ui(Default::default(), |ui| {
            assert!(
                ui.fonts_mut(|f| f.has_glyphs(&eframe::egui::FontId::proportional(17.0), &sample))
            );
            ui.label(sample.clone());
        });
    }
    #[test]
    fn complete_translations() {
        assert_eq!(TABLE.len(), 204);
        for row in TABLE {
            for item in row {
                assert!(!item.is_empty());
                assert_eq!(parts(row[1]).len(), parts(item).len());
            }
        }
    }
    #[test]
    fn defaults_and_formatting() {
        assert_eq!(Language::default(), Language::En);
        for lang in Language::ALL {
            set(lang);
            assert_eq!(Language::from_code(lang.code()), lang);
            assert!(logical("Пропуски: 19   |   Ошибки: 37").contains("19"));
            assert!(logical("Пропуски: 19   |   Ошибки: 37").contains("37"));
        }
        set(Language::En);
        assert_eq!(logical("Фото"), "Photos");
        set(Language::Ar);
        assert!(visual("العربية")
            .chars()
            .any(|c| matches!(c,'\u{fb50}'..='\u{fdff}'|'\u{fe70}'..='\u{feff}')));
    }
}
