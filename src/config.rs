//! Файл настроек `tray-remote-control.json`: машины, ключи, службы и туннели.
//!
//! Всё, что из настроек попадёт в командную строку `ssh`, оболочки или браузера, проверяется здесь по
//! строгим правилам. Непонятные и опасные записи не ломают загрузку: они пропускаются, а объяснение
//! попадает в `Config::problems` и показывается в начале меню.

use serde_json::{Map, Value};
use std::path::Path;

/// Проверять, что файлы из настроек (ключи, kubeconfig, редактор) есть на этом компьютере. Выключено
/// только в ядре Android-приложения: там пути - с компьютера, их нет, а ключи у телефона свои. Тогда же
/// пустой путь ключа и кластер без kubeconfig - не ошибка (так их отдаёт передача настроек на телефон).
pub const CHECK_FILES: bool = !cfg!(target_os = "android");

#[derive(PartialEq)]
pub struct Service {
    pub id: String,
    pub label: String,
    /// Служба systemd; пусто - состояние видно только по интерфейсу.
    pub unit: String,
    /// Сетевой интерфейс, который служба создаёт; пусто - состояние только по службе systemd.
    pub iface: String,
    /// Сценарии включения и выключения. «{SUDO}» заменяется на `sudo -n` или `sudo`.
    pub on: String,
    pub off: String,
    /// Демон включается своей командой: запущенная служба без интерфейса - это «выключено».
    pub idle: bool,
    /// Знак перед названием (из `ICONS`) или своя картинка (`image`, полный путь как у программ); пусто - нет.
    pub icon: String,
    pub image: String,
    /// Подменю внутри машины; пусто - прямо в меню машины. Общее для служб, туннелей и команд.
    pub group: String,
}

/// Своя команда: пункт меню открывает терминал на машине и сразу её выполняет.
#[derive(PartialEq)]
pub struct Cmd {
    pub id: String,
    pub label: String,
    pub run: String,
    /// Значок перед названием в меню (уже сам знак, не имя); пусто - без значка.
    pub icon: String,
    /// Своя картинка вместо знака: полный путь, как `icon` у программ.
    pub image: String,
    pub group: String,
}

/// Значки для команд: имя в настройках и знак в меню. Только знаки, которые есть в шрифтах меню
/// всех трёх систем.
pub const ICONS: &[(&str, &str)] = &[
    ("terminal", ">_"),
    ("edit", "✎"),
    ("gear", "⚙"),
    ("play", "▶"),
    ("stop", "■"),
    ("refresh", "↻"),
    ("star", "★"),
    ("bolt", "⚡"),
    ("check", "✔"),
    ("cross", "✖"),
    ("warn", "⚠"),
    ("list", "☰"),
    ("home", "⌂"),
    ("heart", "♥"),
    ("mail", "✉"),
    ("tools", "⚒"),
    ("keyboard", "⌨"),
    ("cloud", "☁"),
    ("flag", "⚑"),
    ("anchor", "⚓"),
    ("recycle", "♻"),
    ("skull", "☠"),
    ("radiation", "☢"),
    ("plus", "✚"),
    ("arrow", "➜"),
    ("up", "⬆"),
    ("down", "⬇"),
    ("clock", "⌚"),
    ("hourglass", "⌛"),
    ("scissors", "✂"),
    ("plane", "✈"),
    ("phone", "☎"),
    ("coffee", "☕"),
    ("sun", "☀"),
    ("snow", "❄"),
    ("music", "♫"),
    ("dot", "●"),
    ("diamond", "◆"),
    ("none", ""),
];

#[derive(PartialEq)]
pub struct Tunnel {
    pub id: String,
    pub label: String,
    pub socks: bool,
    pub port: u16,
    pub remote_host: String,
    pub remote_port: u16,
    pub url: String,
    pub profile: String,
    pub browser: String,
    pub requires: Vec<String>,
    pub group: String,
}

/// Программа этого компьютера в «Быстрых ссылках»: запускается по щелчку. `icon` - свой значок
/// (ico, png, svg); пусто - значок берётся из самой программы.
#[derive(PartialEq)]
pub struct Program {
    pub label: String,
    pub path: String,
    pub icon: String,
    /// Параметры запуска одной строкой, как в командной строке: `--d="Сервер"`.
    pub args: String,
}

/// Строка «Быстрых ссылок»: сайт через прокси (номер машины, номер её сайта) или программа.
#[derive(PartialEq)]
pub enum Quick {
    Site(usize, usize),
    Program(Program),
}

/// Ссылка и её группа: пусто - прямо в меню, иначе подменю с этим названием (как у машин).
#[derive(PartialEq)]
pub struct QuickLink {
    pub group: String,
    pub what: Quick,
}

#[derive(PartialEq)]
pub struct Machine {
    pub id: String,
    pub label: String,
    /// Группа в меню (подменю с этим названием); пусто - машина на верхнем уровне.
    pub group: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    /// Полный путь к файлу ключа; пусто - ssh выберет сам.
    pub identity: String,
    /// Имя машины, через которую идёт вход; пусто - напрямую.
    pub jump: String,
    pub docker: bool,
    /// Этот компьютер: команды выполняются прямо здесь, без ssh.
    pub local: bool,
    /// Контейнеры показываются, только если docker на этом компьютере есть (встроенная запись).
    pub docker_auto: bool,
    /// Боевая машина: опасные действия спрашиваются заметно, в меню - пометка.
    pub prod: bool,
    /// Порядок групп внутри машины (`group` служб, туннелей и команд); не названные - после, по первому появлению.
    pub groups: Vec<String>,
    pub services: Vec<Service>,
    pub commands: Vec<Cmd>,
    pub tunnels: Vec<Tunnel>,
    /// Что можно агентам через MCP.
    pub mcp: Access,
}

impl Machine {
    /// Имя записи в файле настроек ssh.
    pub fn alias(&self) -> String {
        format!("trc-{}", self.id)
    }
}

/// Доступ агентов (MCP) к машине или кластеру: по умолчанию нет никакого.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Access {
    #[default]
    None,
    /// Смотреть: состояние, журналы, файлы, поды.
    Read,
    /// Смотреть и действовать: команды, запись файлов, перезапуски.
    Act,
}

/// Значение ключа `mcp`; `None` - недопустимое.
fn access(v: &str) -> Option<Access> {
    match v {
        "" | "off" | "none" => Some(Access::None),
        "read" => Some(Access::Read),
        "act" => Some(Access::Act),
        _ => None,
    }
}

/// Кластер Kubernetes: kubectl из поставки программы с файлом kubeconfig пользователя.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Cluster {
    pub id: String,
    pub label: String,
    /// Полный путь к файлу kubeconfig; программа его только читает.
    pub kubeconfig: String,
    /// Контекст из kubeconfig; пусто - тот, что выбран в самом файле.
    pub context: String,
    /// Машина, через которую идёт вход в кластер (прокси SOCKS по ssh); пусто - напрямую.
    pub via: String,
    /// Какие поды показывать: `None` - все; иначе пространства имён и фильтры имён подов в каждом
    /// (пустой список фильтров - все поды пространства имён).
    pub only: Option<Vec<(String, Vec<String>)>>,
    /// Что можно агентам через MCP.
    pub mcp: Access,
}

/// Название программы: в подсказке значка, шапке меню, заголовках вопросов и уведомлений.
pub const APP: &str = "Tray Remote Control";

pub struct Config {
    pub refresh: u64,
    pub browser: String,
    /// Программа, которой открывается файл настроек для правки руками; пусто - редактор системы.
    pub editor: String,
    /// Программа-терминал для окон ssh, команд и консоли пода; пусто - терминал системы.
    pub terminal: String,
    /// Аргументы терминала, `{command}` - место команды, `{title}` - заголовок; пусто - известные
    /// аргументы по имени программы.
    pub terminal_args: Vec<String>,
    /// Вкладки терминала: `machine` - окно на машину (по умолчанию), `one` - всё в одном окне, `off` - каждое в своём окне.
    pub terminal_tabs: String,
    pub machines: Vec<Machine>,
    pub clusters: Vec<Cluster>,
    /// «Быстрые ссылки» наверху меню, по порядку: сайты через прокси и программы вперемешку.
    pub quick: Vec<QuickLink>,
    /// Раз в день проверять, нет ли новой версии (запрос к GitHub).
    pub updates: bool,
    /// `"updates": "nightly"`: брать ночные сборки (выпуск `nightly`) вместо выпусков.
    pub nightly: bool,
    pub problems: Vec<String>,
    /// Файл не прочитан или не разобран: машин в нём не видно вовсе (а не «их нет»).
    pub unreadable: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config { refresh: 30, browser: String::new(), editor: String::new(), terminal: String::new(), terminal_args: Vec::new(), terminal_tabs: "machine".into(), machines: Vec::new(), clusters: Vec::new(), quick: Vec::new(), updates: true, nightly: false, problems: Vec::new(), unreadable: false }
    }
}

fn alnum(c: char) -> bool {
    c.is_ascii_alphanumeric()
}

/// Первый знак - латинская буква или цифра, дальше - они же и знаки из `extra`; длина не больше `max`.
fn word(s: &str, extra: &str, max: usize) -> bool {
    let mut it = s.chars();
    match it.next() {
        Some(c) if alnum(c) => {}
        _ => return false,
    }
    s.len() <= max && it.all(|c| alnum(c) || extra.contains(c))
}

pub fn safe_name(s: &str) -> bool {
    word(s, "._-", 63)
}
fn safe_host(s: &str) -> bool {
    word(s, ".-", 253)
}
fn safe_user(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && (alnum(s.chars().next().unwrap()) || s.starts_with('_')) && s.chars().all(|c| alnum(c) || "._-".contains(c))
}
pub fn safe_unit(s: &str) -> bool {
    word(s, "@_.-", 64)
}
pub fn safe_iface(s: &str) -> bool {
    word(s, "_.-", 15)
}
/// Имя контейнера приходит от машины и идёт в командную строку - только по этому правилу.
pub fn safe_container(s: &str) -> bool {
    word(s, "_.-", 128)
}

/// Обычный адрес http(s) без пробелов, кавычек и прочего, что опасно в командной строке.
pub fn safe_url(s: &str) -> bool {
    let rest = match s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")) {
        Some(r) => r,
        None => return false,
    };
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let (host, port) = match authority.rfind(':') {
        Some(i) => (&authority[..i], &authority[i + 1..]),
        None => (authority, ""),
    };
    safe_host(host)
        && (port.is_empty() && !authority.ends_with(':') || (!port.is_empty() && port.len() <= 5 && port.chars().all(|c| c.is_ascii_digit())))
        && path.chars().all(|c| alnum(c) || "._~/?=&%+-".contains(c))
}

fn safe_path_part(s: &str) -> bool {
    s.starts_with('/') && s.chars().all(|c| alnum(c) || "._~/?=&%+-".contains(c))
}

/// Команда из настроек уходит в оболочку машины внутри кавычек - поэтому без кавычек и процентов.
fn command_ok(s: &str) -> bool {
    s.len() <= 300 && !s.chars().any(|c| "\"'%`".contains(c) || c.is_control())
}

/// Путь к файлу на этом компьютере: `~` раскрывается, кавычки и управляющие знаки не допускаются.
fn local_path(v: &str) -> Option<String> {
    let mut p = v.trim().to_string();
    if let Some(rest) = p.strip_prefix('~') {
        let home = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default();
        p = format!("{home}{rest}");
    }
    if cfg!(windows) {
        p = p.replace('/', "\\");
    }
    if p.is_empty() || p.chars().any(|c| c == '"' || c == '%' || c.is_control()) || p.ends_with('\\') {
        None
    } else {
        Some(p)
    }
}

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(max).collect()
}

/// Значение JSON как текст: строка или число; всё остальное - пусто.
fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn port_of(v: &Value) -> Option<u16> {
    text(v).parse::<u16>().ok().filter(|p| *p > 0)
}

// ---------------------------------------------------------------- готовые описания служб

/// Короткая запись службы (`"type"` или строка вместо объекта): `unit:ИМЯ` / `unit:ИМЯ:ИНТЕРФЕЙС`.
/// Готовых описаний под конкретные VPN нет: у каждого свои имена и команды, их пишут в полях.
fn preset(kind: &str) -> Option<(String, String, String, String, bool)> {
    let mut parts = kind.strip_prefix("unit:")?.splitn(2, ':');
    let unit = parts.next().unwrap_or("");
    let iface = parts.next().unwrap_or("");
    if !safe_unit(unit) || (!iface.is_empty() && !safe_iface(iface)) {
        return None;
    }
    Some((unit.into(), iface.into(), String::new(), String::new(), false))
}

// ---------------------------------------------------------------- разбор

/// Убирает строки-комментарии (начинаются с `//`), сохраняя номера остальных строк.
pub fn strip_comments(text: &str) -> String {
    text.lines().map(|l| if l.trim_start().starts_with("//") { "" } else { l }).collect::<Vec<_>>().join("\n")
}

impl Config {
    /// Настройки из текста файла (само чтение файла - дело приложения). Никогда не падает.
    pub fn from_text(raw: &str) -> Config {
        let mut c = Config::default();
        let parsed: Result<Value, _> = serde_json::from_str(&strip_comments(raw.trim_start_matches('\u{feff}')));
        // язык выбирается первым: замечания к настройкам пишутся уже на нём
        crate::lang::set(parsed.as_ref().ok().and_then(|v| v.get("language")).and_then(Value::as_str).unwrap_or("auto"));
        let root: Map<String, Value> = match parsed {
            Ok(Value::Object(m)) => m,
            Ok(_) => {
                c.problems.push(crate::lang::t("config.curly_braces_with_the_settings").into());
                c.unreadable = true;
                return c;
            }
            Err(e) => {
                c.problems.push(tr!("config.syntax_error_check_the_commas", v1 = e.line(), v2 = e.column()));
                c.unreadable = true;
                return c;
            }
        };

        let mut keys: Vec<(String, String)> = Vec::new();
        let mut show_local = true;
        let mut quick: Vec<Value> = Vec::new();
        let mut programs: Vec<Value> = Vec::new();
        for (k, v) in &root {
            match k.as_str() {
                "refresh" => match text(v).parse::<u64>() {
                    Ok(n) if n > 0 => c.refresh = n.clamp(10, 600),
                    _ => c.problems.push(crate::lang::t("config.refresh_must_be_a_number").into()),
                },
                "title" => {} // раньше так задавалось название в подсказке значка; теперь оно всегда одно
                "browser" => match local_path(&text(v)) {
                    _ if text(v).is_empty() => {}
                    Some(p) => c.browser = p,
                    None => c.problems.push(crate::lang::t("config.browser_the_full_path_to").into()),
                },
                "editor" => match local_path(&text(v)) {
                    _ if text(v).is_empty() => {}
                    Some(p) => {
                        if CHECK_FILES && !Path::new(&p).exists() {
                            c.problems.push(tr!("config.editor_program_not_found_p", p = p));
                        }
                        c.editor = p;
                    }
                    None => c.problems.push(crate::lang::t("config.editor_the_full_path_to").into()),
                },
                "terminal" => match local_path(&text(v)) {
                    _ if text(v).is_empty() => {}
                    Some(p) => {
                        // имя без пути (wt.exe) ищется в PATH при запуске
                        if CHECK_FILES && p.contains(['/', '\\']) && !Path::new(&p).exists() {
                            c.problems.push(tr!("config.terminal_program_not_found_p", p = p));
                        }
                        c.terminal = p;
                    }
                    None => c.problems.push(crate::lang::t("config.terminal_the_full_path_to").into()),
                },
                "terminal_args" => {
                    // аргументы уходят в командную строку терминала (на Windows - одной строкой в кавычках)
                    let args: Option<Vec<String>> = v.as_array().and_then(|a| a.iter().map(|x| x.as_str().map(String::from)).collect());
                    match args {
                        // {command} или {command_line} - не больше одного: с ним набор свой целиком, без него - дополнение к известному
                        Some(a) if a.len() <= 20
                            && a.iter().filter(|x| x.as_str() == "{command}" || x.as_str() == "{command_line}").count() <= 1
                            && a.iter().all(|x| !x.is_empty() && x.len() <= 200 && !x.chars().any(|ch| ch == '"' || ch == '%' || ch.is_control())) =>
                        {
                            c.terminal_args = a
                        }
                        Some(a) if a.is_empty() => {}
                        _ => c.problems.push(crate::lang::t("config.terminal_args_list").into()),
                    }
                }
                "terminal_tabs" => match text(v).as_str() {
                    t @ ("machine" | "one" | "off") => c.terminal_tabs = t.into(),
                    _ => c.problems.push(crate::lang::t("config.terminal_tabs_machine_one_off").into()),
                },
                "keys" => match v {
                    Value::Object(m) => {
                        for (name, pv) in m {
                            match local_path(&text(pv)) {
                                _ if !safe_name(name) => c.problems.push(tr!("config.keys_invalid_key_name_v1", v1 = clean(name, 20))),
                                None if !CHECK_FILES && text(pv).is_empty() => keys.push((name.clone(), String::new())),
                                None => c.problems.push(tr!("config.keys_name_invalid_path_to", name = name)),
                                Some(p) => {
                                    if CHECK_FILES && !Path::new(&p).is_file() {
                                        c.problems.push(tr!("config.keys_name_key_file_not", name = name, p = p));
                                    }
                                    keys.push((name.clone(), p));
                                }
                            }
                        }
                    }
                    _ => c.problems.push(crate::lang::t("config.keys_curly_braces_with_the").into()),
                },
                "machines" | "clusters" => {}
                "quick" => match v {
                    Value::Array(a) => quick = a.clone(),
                    _ => c.problems.push(crate::lang::t("config.quick_a_list_of_sites").into()),
                },
                "programs" => match v {
                    // прежняя запись: программы отдельным списком, в меню - после остальных ссылок
                    Value::Array(a) => programs = a.clone(),
                    _ => c.problems.push(crate::lang::t("config.programs_a_list").into()),
                },
                "local" => show_local = v.as_bool().unwrap_or(true),
                "updates" => match v {
                    Value::Bool(b) => c.updates = *b,
                    Value::String(s) if s == "nightly" => c.nightly = true,
                    _ => c.problems.push(crate::lang::t("config.updates_use_true_false_or").into()),
                },
                "language" => {
                    let wanted = text(v).to_ascii_lowercase();
                    if !matches!(wanted.as_str(), "auto" | "") && !crate::lang::available().contains(&wanted) {
                        c.problems.push(tr!("config.language_use_auto_ru_or"));
                    }
                }
                other => c.problems.push(tr!("config.unknown_key_v1", v1 = clean(other, 20))),
            }
        }

        match root.get("machines") {
            Some(Value::Object(ms)) => {
                for (id, v) in ms {
                    let pre = format!("[{}] ", clean(id, 20));
                    let Value::Object(d) = v else {
                        c.problems.push(tr!("config.precurly_braces_with_the_machine", pre = pre));
                        continue;
                    };
                    if !safe_name(id) {
                        c.problems.push(tr!("config.preinvalid_machine_name", pre = pre));
                        continue;
                    }
                    if c.machines.iter().any(|m| m.id.eq_ignore_ascii_case(id)) {
                        c.problems.push(tr!("config.preduplicate_machine", pre = pre));
                        continue;
                    }
                    let m = parse_machine(id, d, &keys, &pre, &mut c.problems);
                    if m.host.is_empty() || m.user.is_empty() {
                        c.problems.push(tr!("config.prehost_or_user_is_not", pre = pre));
                        continue;
                    }
                    c.machines.push(m);
                }
            }
            Some(_) => c.problems.push(crate::lang::t("config.machines_curly_braces_with_the").into()),
            None => {}
        }

        // Этот компьютер есть в меню всегда, даже если в настройках о нём ни слова: контейнеры покажутся,
        // если на нём есть docker. Своя запись с "local": true заменяет встроенную, "local": false в корне
        // настроек её убирает.
        if show_local && !c.machines.iter().any(|m| m.local) {
            let id = if c.machines.iter().any(|m| m.id.eq_ignore_ascii_case("local")) { "this-computer" } else { "local" };
            let mut me = parse_machine(id, &Map::new(), &keys, "", &mut c.problems);
            me.label = crate::lang::t("config.this_computer").into();
            me.local = true;
            me.docker = true;
            me.docker_auto = true;
            me.host = "localhost".into();
            me.user = "local".into();
            c.machines.insert(0, me);
        }
        // "local": false в корне выключает этот компьютер совсем, в том числе его запись в machines
        if !show_local {
            c.machines.retain(|m| !m.local);
        }

        match root.get("clusters") {
            Some(Value::Object(cs)) => {
                for (id, v) in cs {
                    let pre = format!("[{}] ", clean(id, 20));
                    let Value::Object(d) = v else {
                        c.problems.push(tr!("config.precurly_braces_with_the_cluster", pre = pre));
                        continue;
                    };
                    if !safe_name(id) {
                        c.problems.push(tr!("config.preinvalid_cluster_name", pre = pre));
                        continue;
                    }
                    if c.clusters.iter().any(|k| k.id.eq_ignore_ascii_case(id)) {
                        c.problems.push(tr!("config.preduplicate_cluster", pre = pre));
                        continue;
                    }
                    if let Some(k) = parse_cluster(id, d, &c.machines, &pre, &mut c.problems) {
                        c.clusters.push(k);
                    }
                }
            }
            Some(_) => c.problems.push(crate::lang::t("config.clusters_curly_braces_with_the").into()),
            None => {}
        }

        // вход «через»: такая машина должна быть, и сама она должна быть доступна напрямую
        let direct: Vec<(String, bool)> = c.machines.iter().map(|m| (m.id.clone(), m.jump.is_empty() && !m.local)).collect();
        for m in &mut c.machines {
            if m.jump.is_empty() {
                continue;
            }
            match direct.iter().find(|(id, _)| id.eq_ignore_ascii_case(&m.jump)) {
                Some((id, true)) if *id != m.id => m.jump = id.clone(),
                _ => {
                    c.problems.push(tr!("config.id_jump_jump_there_is", id = m.id, jump = m.jump));
                    m.jump.clear();
                }
            }
        }
        // быстрые ссылки: "машина/сайт" (сайт через прокси), {"site": "машина/сайт", "group": ...}
        // или программа {label, path, icon, group}
        for v in quick.into_iter().chain(programs) {
            let group = clean(&v.get("group").map(text).unwrap_or_default(), 40);
            if v.is_object() && v.get("site").is_none() {
                if let Some(p) = parse_program(&v, &mut c.problems) {
                    c.quick.push(QuickLink { group, what: Quick::Program(p) });
                }
                continue;
            }
            if let Some(k) = v.as_object().and_then(|o| o.keys().find(|k| !["site", "group"].contains(&k.as_str()))) {
                c.problems.push(tr!("config.programs_unknown_key_v1", v1 = clean(k, 20)));
            }
            let q = text(v.get("site").unwrap_or(&v));
            let found = q.split_once('/').and_then(|(mid, tid)| {
                let i = c.machines.iter().position(|m| m.id.eq_ignore_ascii_case(mid))?;
                let t = c.machines[i].tunnels.iter().position(|t| t.socks && t.id.eq_ignore_ascii_case(tid))?;
                Some(Quick::Site(i, t))
            });
            match found {
                Some(x) if !c.quick.iter().any(|l| l.what == x) => c.quick.push(QuickLink { group, what: x }),
                Some(_) => {}
                None => c.problems.push(tr!("config.quick_no_such_site_v1", v1 = clean(&q, 60))),
            }
        }
        c
    }
}

/// Откуда можно взять значок программы: картинки и файлы, в которых значки хранит система.
pub const ICON_FILES: [&str; 11] = [".ico", ".png", ".svg", ".exe", ".dll", ".icl", ".cpl", ".lnk", ".mun", ".icns", ".app"];

/// Значок как пишет его Windows: `файл,номер` (`shell32.dll,4`; отрицательный номер - id ресурса).
/// Возвращает файл и номер, если он есть.
pub fn icon_source(icon: &str) -> (&str, Option<i32>) {
    match icon.rsplit_once(',') {
        Some((file, n)) => match n.trim().parse::<i32>() {
            Ok(n) => (file.trim_end(), Some(n)),
            Err(_) => (icon, None),
        },
        None => (icon, None),
    }
}

/// `icon` службы или команды: имя знака из `ICONS` -> (знак, ""), путь к картинке -> ("", путь);
/// неверный - замечание и `None`.
fn icon_of(want: &str, name: &str, problems: &mut Vec<String>) -> Option<(String, String)> {
    if want.is_empty() {
        return Some(Default::default());
    }
    if let Some((_, sign)) = ICONS.iter().find(|(n, _)| *n == want) {
        return Some((sign.to_string(), String::new()));
    }
    match local_path(want) {
        Some(p) if ICON_FILES.iter().any(|e| icon_source(&p).0.to_ascii_lowercase().ends_with(e)) => {
            if CHECK_FILES && !Path::new(icon_source(&p).0).exists() {
                problems.push(tr!("config.nameicon_not_found_p", name = name, p = p));
            }
            Some((String::new(), p))
        }
        _ => {
            let names: Vec<&str> = ICONS.iter().map(|(n, _)| *n).collect();
            problems.push(tr!("config.nameno_icon_v1_available_v2", name = name, v1 = clean(want, 60), v2 = names.join(", ")));
            None
        }
    }
}

fn parse_program(v: &Value, problems: &mut Vec<String>) -> Option<Program> {
    let Some(o) = v.as_object() else {
        problems.push(crate::lang::t("config.programs_a_list").into());
        return None;
    };
    if let Some(k) = o.keys().find(|k| !["label", "path", "icon", "group", "args"].contains(&k.as_str())) {
        problems.push(tr!("config.programs_unknown_key_v1", v1 = clean(k, 20)));
    }
    let raw = o.get("path").map(text).unwrap_or_default();
    let Some(path) = local_path(&raw) else {
        // частая ошибка: путь в кавычках и параметры прямо в поле программы
        let v1 = clean(&raw, 60);
        problems.push(if raw.starts_with('"') { tr!("config.programs_v1_args_apart", v1 = v1) } else { tr!("config.programs_v1_the_full_path", v1 = v1) });
        return None;
    };
    if CHECK_FILES && !Path::new(&path).exists() {
        problems.push(tr!("config.programs_not_found_p", p = path));
    }
    let label = clean(&o.get("label").map(text).unwrap_or_default(), 60);
    // без подписи - имя файла без расширения (у .app на macOS путь кончается папкой)
    let label = if label.is_empty() {
        Path::new(path.trim_end_matches(['/', '\\'])).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| path.clone())
    } else {
        label
    };
    let raw_icon = o.get("icon").map(text).unwrap_or_default();
    let icon = match local_path(&raw_icon) {
        _ if raw_icon.is_empty() => String::new(),
        Some(p) if ICON_FILES.iter().any(|e| icon_source(&p).0.to_ascii_lowercase().ends_with(e)) => {
            if CHECK_FILES && !Path::new(icon_source(&p).0).exists() {
                problems.push(tr!("config.programs_icon_not_found_p", p = p));
            }
            p
        }
        _ => {
            problems.push(tr!("config.programs_icon_bad_v1", v1 = clean(&raw_icon, 60)));
            String::new()
        }
    };
    let args = clean(&o.get("args").map(text).unwrap_or_default(), 500);
    Some(Program { label, path, icon, args })
}

fn parse_cluster(id: &str, d: &Map<String, Value>, machines: &[Machine], pre: &str, problems: &mut Vec<String>) -> Option<Cluster> {
    let mut k = Cluster { id: id.into(), label: id.into(), ..Default::default() };
    for (key, v) in d {
        let t = text(v);
        match key.as_str() {
            "label" => {
                let l = clean(&t, 60);
                if !l.is_empty() {
                    k.label = l;
                }
            }
            "kubeconfig" => match local_path(&t).filter(|p| Path::new(p).is_absolute() && !p.starts_with("\\\\") && !p.starts_with("//")) {
                // только файл этого компьютера: сетевая папка выдала бы учётные данные Windows чужому
                // серверу, а чужой kubeconfig мог бы запускать свои программы при каждом опросе
                Some(p) => {
                    if CHECK_FILES && !Path::new(&p).is_file() {
                        problems.push(tr!("config.prekubeconfig_file_not_found_p", p = p, pre = pre));
                    }
                    k.kubeconfig = p;
                }
                None => problems.push(tr!("config.prekubeconfig_the_full_path_to", pre = pre)),
            },
            "context" => {
                if t.is_empty() {
                } else if crate::kube::context_ok(&t) {
                    k.context = t;
                } else {
                    problems.push(tr!("config.precontext_invalid_context_name", pre = pre));
                }
            }
            "via" => {
                if t.is_empty() {
                } else {
                    match machines.iter().find(|m| m.id.eq_ignore_ascii_case(&t)) {
                        Some(m) if !m.local => k.via = m.id.clone(),
                        _ => problems.push(tr!("config.previa_v1_there_is_no", pre = pre, v1 = clean(&t, 30))),
                    }
                }
            }
            "mcp" => match access(&t) {
                Some(a) => k.mcp = a,
                None => problems.push(tr!("config.premcp_use_read_or_act", pre = pre)),
            },
            "namespaces" => match v {
                Value::Object(map) => {
                    let mut list = Vec::new();
                    for (ns, pv) in map {
                        if !crate::kube::label_ok(ns) {
                            problems.push(tr!("config.preinvalid_namespace_v1", pre = pre, v1 = clean(ns, 40)));
                            continue;
                        }
                        let raw: Vec<String> = match pv {
                            Value::Array(a) => a.iter().map(text).collect(),
                            Value::String(x) => x.split([',', ' ']).map(|p| p.trim().to_string()).collect(),
                            _ => Vec::new(),
                        };
                        let mut pats = Vec::new();
                        for p in raw.into_iter().filter(|p| !p.is_empty()) {
                            if crate::kube::pattern_ok(&p) {
                                if !pats.contains(&p) {
                                    pats.push(p);
                                }
                            } else {
                                problems.push(tr!("config.prens_invalid_pod_filter_v1", ns = ns, pre = pre, v1 = clean(&p, 40)));
                            }
                        }
                        list.push((ns.clone(), pats));
                    }
                    k.only = Some(list);
                }
                _ => {
                    // фильтр задуман, но непонятен: лучше не показать ничего, чем показать всё
                    k.only = Some(Vec::new());
                    problems.push(tr!("config.prenamespaces_curly_braces_with_the", pre = pre));
                }
            },
            other => problems.push(tr!("config.preunknown_key_v1", pre = pre, v1 = clean(other, 20))),
        }
    }
    if k.kubeconfig.is_empty() && CHECK_FILES {
        problems.push(tr!("config.prethe_kubeconfig_file_is_not", pre = pre));
        return None;
    }
    Some(k)
}

fn parse_machine(id: &str, d: &Map<String, Value>, keys: &[(String, String)], pre: &str, problems: &mut Vec<String>) -> Machine {
    let mut m = Machine {
        id: id.into(),
        label: id.into(),
        group: String::new(),
        host: String::new(),
        port: 22,
        user: String::new(),
        identity: String::new(),
        jump: String::new(),
        docker: false,
        local: false,
        docker_auto: false,
        prod: false,
        groups: Vec::new(),
        services: Vec::new(),
        commands: Vec::new(),
        tunnels: Vec::new(),
        mcp: Access::None,
    };
    for (k, v) in d {
        let s = text(v);
        match k.as_str() {
            "label" => {
                if !clean(&s, 40).is_empty() {
                    m.label = clean(&s, 40);
                }
            }
            "group" => m.group = clean(&s, 40),
            "host" if safe_host(&s) => m.host = s,
            "host" => problems.push(tr!("config.preinvalid_host", pre = pre)),
            "port" => match port_of(v) {
                Some(p) => m.port = p,
                None => problems.push(tr!("config.preinvalid_port", pre = pre)),
            },
            "user" if safe_user(&s) => m.user = s,
            "user" => problems.push(tr!("config.preinvalid_user", pre = pre)),
            "jump" if s.is_empty() || safe_name(&s) => m.jump = s,
            "jump" => problems.push(tr!("config.preinvalid_jump", pre = pre)),
            "docker" => m.docker = v.as_bool().unwrap_or(false),
            "local" => m.local = v.as_bool().unwrap_or(false),
            "prod" => m.prod = v.as_bool().unwrap_or(false),
            "groups" => match v {
                Value::Array(a) => {
                    for g in a.iter().map(|x| clean(&text(x), 40)).filter(|g| !g.is_empty()) {
                        if !m.groups.contains(&g) {
                            m.groups.push(g);
                        }
                    }
                }
                _ => problems.push(tr!("config.pregroups_a_list", pre = pre)),
            },
            "mcp" => match access(&s) {
                Some(a) => m.mcp = a,
                None => problems.push(tr!("config.premcp_use_read_or_act", pre = pre)),
            },
            "vmctl" => problems.push(tr!("config.prevmctl_is_no_longer_used", pre = pre)),
            "identity" if s.is_empty() => {}
            "identity" => {
                if let Some((_, p)) = keys.iter().find(|(name, _)| *name == s) {
                    m.identity = p.clone();
                } else if !s.contains(['/', '\\', ':', '~']) {
                    problems.push(tr!("config.preidentity_there_is_no_key", pre = pre, v1 = clean(&s, 30)));
                } else {
                    match local_path(&s) {
                        Some(p) => {
                            if CHECK_FILES && !Path::new(&p).is_file() {
                                problems.push(tr!("config.preidentity_key_file_not_found", p = p, pre = pre));
                            }
                            m.identity = p;
                        }
                        None => problems.push(tr!("config.preinvalid_identity_path", pre = pre)),
                    }
                }
            }
            "services" => match v {
                Value::Object(map) => {
                    for (sid, sv) in map {
                        if let Some(svc) = parse_service(sid, sv, pre, problems) {
                            if m.services.iter().any(|x| x.id == svc.id) {
                                problems.push(tr!("config.preservice_sid_the_machine_already", pre = pre, sid = sid));
                            } else {
                                m.services.push(svc);
                            }
                        }
                    }
                }
                _ => problems.push(tr!("config.preservices_curly_braces_were_expect", pre = pre)),
            },
            "commands" => match v {
                Value::Object(map) => {
                    for (cid, cv) in map {
                        let name = tr!("config.precommand_v1", pre = pre, v1 = clean(cid, 20));
                        // короткая запись - просто строка с командой
                        let mut icon = ">_".to_string();
                        let mut group = String::new();
                        let mut image = String::new();
                        let (label, run) = match cv {
                            Value::String(run) => (String::new(), run.trim().to_string()),
                            Value::Object(o) => {
                                if let Some(k) = o.keys().find(|k| !["label", "run", "icon", "group"].contains(&k.as_str())) {
                                    problems.push(tr!("config.nameunknown_key_v1", name = name, v1 = clean(k, 20)));
                                    continue;
                                }
                                group = clean(&o.get("group").map(text).unwrap_or_default(), 40);
                                if let Some(want) = o.get("icon").map(text).filter(|x| !x.is_empty()) {
                                    // неверный значок - замечание, знак остаётся обычным
                                    if let Some(got) = icon_of(&want, &name, problems) {
                                        (icon, image) = got;
                                    }
                                }
                                (o.get("label").map(text).unwrap_or_default(), o.get("run").map(text).unwrap_or_default().trim().to_string())
                            }
                            _ => (String::new(), String::new()),
                        };
                        // «{SUDO}» из описаний служб здесь означает обычный sudo: пароль спросит терминал
                        let run = run.replace("{SUDO}", "sudo");
                        if !safe_name(cid) {
                            problems.push(tr!("config.nameinvalid_name", name = name));
                        } else if run.is_empty() {
                            problems.push(tr!("config.namethe_command_run_is_not", name = name));
                        } else if !command_ok(&run) || run.ends_with('\\') || run.contains('{') {
                            problems.push(tr!("config.namethe_command_must_not_contain", name = name));
                        } else {
                            let label = if label.is_empty() { run.clone() } else { clean(&label, 60) };
                            m.commands.push(Cmd { id: cid.clone(), label, run, icon, image, group });
                        }
                    }
                }
                _ => problems.push(tr!("config.precommands_curly_braces_were_expect", pre = pre)),
            },
            "tunnels" => match v {
                Value::Object(map) => {
                    for (tid, tv) in map {
                        if let Some(t) = parse_tunnel(tid, tv, pre, problems) {
                            m.tunnels.push(t);
                        }
                    }
                }
                _ => problems.push(tr!("config.pretunnels_curly_braces_were_expecte", pre = pre)),
            },
            other => problems.push(tr!("config.preunknown_key_v1", pre = pre, v1 = clean(other, 20))),
        }
    }
    for t in &m.tunnels {
        for r in &t.requires {
            if !m.services.iter().any(|s| s.id == *r) {
                problems.push(tr!("config.pretunnel_id_requires_the_service", id = t.id, pre = pre, r = r));
            }
        }
    }
    if m.local {
        // этот компьютер: ssh не участвует, поэтому адрес, вход «через» и туннели не имеют смысла
        if !m.tunnels.is_empty() {
            problems.push(tr!("config.prethis_computer_does_not_need", pre = pre));
            m.tunnels.clear();
        }
        if cfg!(windows) && !m.services.is_empty() {
            problems.push(tr!("config.preservices_on_this_computer_are", pre = pre));
            m.services.clear();
        }
        m.jump.clear();
        m.host = "localhost".into();
        // запись этого компьютера без "docker" ведёт себя как встроенная: контейнеры видны, если docker установлен
        if !d.contains_key("docker") {
            m.docker = true;
            m.docker_auto = true;
        }
        if m.user.is_empty() {
            m.user = "local".into();
        }
    }
    m
}

fn parse_service(id: &str, v: &Value, pre: &str, problems: &mut Vec<String>) -> Option<Service> {
    let name = tr!("config.preservice_v1", pre = pre, v1 = clean(id, 20));
    // замечания о значке: `fail` держит `problems` до конца разбора
    let mut later = Vec::new();
    let mut fail = |why: &str| {
        problems.push(format!("{name}{why}"));
        None
    };
    if !safe_name(id) {
        return fail(crate::lang::t("config.invalid_name"));
    }
    let mut s = Service { id: id.into(), label: id.into(), unit: String::new(), iface: String::new(), on: String::new(), off: String::new(), idle: false, icon: String::new(), image: String::new(), group: String::new() };
    let mut kind = String::new();
    let mut knobs = false;
    match v {
        Value::Object(d) => {
            for (k, val) in d {
                let t = text(val);
                match k.as_str() {
                    "label" => {
                        if !clean(&t, 40).is_empty() {
                            s.label = clean(&t, 40);
                        }
                    }
                    "type" => kind = t,
                    "group" => s.group = clean(&t, 40),
                    "icon" => (s.icon, s.image) = icon_of(&t, &name, &mut later).unwrap_or_default(),
                    "systemctl" if safe_unit(&t) => {
                        knobs = true;
                        s.unit = t;
                    }
                    "systemctl" => return fail(crate::lang::t("config.systemctl_invalid_service_name")),
                    "iface" if safe_iface(&t) => {
                        knobs = true;
                        s.iface = t;
                    }
                    "iface" => return fail(crate::lang::t("config.iface_invalid_interface_name")),
                    "toggle" => {
                        knobs = true;
                        let Value::Object(tg) = val else { return fail(crate::lang::t("config.toggle_curly_braces_with_on")) };
                        for (tk, tv) in tg {
                            let cmd = text(tv);
                            if tk != "on" && tk != "off" {
                                return fail(crate::lang::t("config.toggle_only_on_and_off"));
                            }
                            if !command_ok(&cmd) {
                                return fail(crate::lang::t("config.toggle_the_command_must_not"));
                            }
                            // sudo пишется как в терминале; программа сама решит, спрашивать ли пароль
                            let cmd = replace_sudo(&cmd);
                            if tk == "on" {
                                s.on = cmd
                            } else {
                                s.off = cmd
                            }
                        }
                    }
                    _ => return fail(crate::lang::t("config.unknown_key")),
                }
            }
        }
        other => kind = text(other), // короткая запись: "docker": "unit:docker"
    }
    if !kind.is_empty() {
        if knobs {
            return fail(crate::lang::t("config.specify_either_type_or_systemctl"));
        }
        let Some((unit, iface, on, off, idle)) = preset(&kind) else {
            return fail(crate::lang::t("config.type_can_only_be_unit"));
        };
        s.unit = unit;
        s.iface = iface;
        s.on = on;
        s.off = off;
        s.idle = idle;
    } else {
        if s.unit.is_empty() && s.iface.is_empty() {
            return fail(crate::lang::t("config.systemctl_or_iface_is_required"));
        }
        if s.unit.is_empty() && (s.on.is_empty() || s.off.is_empty()) {
            return fail(crate::lang::t("config.without_systemctl_both_toggle_comman"));
        }
        s.idle = !s.on.is_empty();
    }
    if s.on.is_empty() {
        s.on = format!("{{SUDO}} systemctl start {}", s.unit);
    }
    if s.off.is_empty() {
        s.off = format!("{{SUDO}} systemctl stop {}", s.unit);
    }
    problems.extend(later);
    Some(s)
}

/// Слово `sudo` (и `sudo -n`) в команде заменяется меткой «{SUDO}».
fn replace_sudo(cmd: &str) -> String {
    let mut out = Vec::new();
    let mut words = cmd.split(' ').peekable();
    while let Some(w) = words.next() {
        if w == "sudo" {
            out.push("{SUDO}");
            if words.peek() == Some(&"-n") {
                words.next();
            }
        } else {
            out.push(w);
        }
    }
    out.join(" ")
}

fn parse_tunnel(id: &str, v: &Value, pre: &str, problems: &mut Vec<String>) -> Option<Tunnel> {
    let name = tr!("config.pretunnel_v1", pre = pre, v1 = clean(id, 20));
    let mut fail = |why: &str| {
        problems.push(format!("{name}{why}"));
        None
    };
    let Value::Object(d) = v else { return fail(crate::lang::t("config.curly_braces_were_expected")) };
    if !safe_name(id) {
        return fail(crate::lang::t("config.invalid_name"));
    }
    let mut t = Tunnel {
        id: id.into(),
        label: id.into(),
        socks: false,
        port: 0,
        remote_host: String::new(),
        remote_port: 0,
        url: String::new(),
        profile: String::new(),
        browser: String::new(),
        requires: Vec::new(),
        group: String::new(),
    };
    let (mut kind, mut to, mut path, mut https, mut port_given) = (String::new(), String::new(), String::new(), false, false);
    for (k, val) in d {
        let s = text(val);
        match k.as_str() {
            "label" => {
                if !clean(&s, 40).is_empty() {
                    t.label = clean(&s, 40);
                }
            }
            "type" => kind = s,
            "group" => t.group = clean(&s, 40),
            "port" => {
                t.port = port_of(val).unwrap_or(0);
                port_given = true;
            }
            "to" => to = s,
            "url" => t.url = s,
            "path" => path = s,
            "https" => https = val.as_bool().unwrap_or(false),
            "profile" => t.profile = s,
            "browser" if s.is_empty() => {}
            "browser" => match local_path(&s) {
                Some(p) => t.browser = p,
                None => return fail(crate::lang::t("config.browser_the_full_path_to")),
            },
            "requires" => match val {
                Value::String(list) => t.requires = list.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
                Value::Array(a) => t.requires = a.iter().map(text).collect(),
                _ => {}
            },
            _ => return fail(crate::lang::t("config.unknown_key")),
        }
    }
    if kind.is_empty() {
        kind = if to.is_empty() { "socks".into() } else { "forward".into() };
    }
    t.socks = match kind.as_str() {
        "socks" => true,
        "forward" => false,
        _ => return fail(crate::lang::t("config.type_must_be_forward_or")),
    };
    // у прокси порт можно не задавать (0 - свободный порт выбирается сам)
    if t.port < 1024 && !(t.socks && t.port == 0 && !port_given) {
        return fail(crate::lang::t("config.port_local_must_be_from"));
    }
    if t.requires.iter().any(|r| !safe_name(r)) {
        return fail(crate::lang::t("config.invalid_name_in_requires"));
    }
    if t.socks {
        if !path.is_empty() || https {
            return fail(crate::lang::t("config.path_and_https_are_only"));
        }
        if !safe_url(&t.url) {
            return fail(crate::lang::t("config.the_link_must_be_a"));
        }
        if !t.profile.is_empty() && !safe_name(&t.profile) {
            return fail(crate::lang::t("config.invalid_profile_name"));
        }
    } else {
        match to.rsplit_once(':') {
            Some((h, p)) if safe_host(h) && p.parse::<u16>().map(|x| x > 0).unwrap_or(false) => {
                t.remote_host = h.into();
                t.remote_port = p.parse().unwrap();
            }
            _ => return fail(crate::lang::t("config.to_an_address_port_behind")),
        }
        if !t.url.is_empty() && !path.is_empty() {
            return fail(crate::lang::t("config.specify_either_path_or_url"));
        }
        if t.url.is_empty() {
            // ссылку на свой конец туннеля программа собирает сама
            if path.is_empty() {
                path = "/".into();
            }
            if !safe_path_part(&path) {
                return fail(crate::lang::t("config.path_must_start_with_and"));
            }
            t.url = format!("{}://localhost:{}{}", if https { "https" } else { "http" }, t.port, path);
        }
        // страница обязана вести на локальный конец этого же туннеля
        let local = ["http://localhost:", "https://localhost:", "http://127.0.0.1:", "https://127.0.0.1:"]
            .iter()
            .any(|p| t.url.strip_prefix(p).map(|r| r.starts_with(&format!("{}/", t.port))).unwrap_or(false));
        if !safe_url(&t.url) || !local {
            return fail(&tr!("config.the_link_must_point_to", port = t.port));
        }
    }
    Some(t)
}
