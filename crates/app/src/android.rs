//! On Android: the app's start, the shell's hooks (reminders, notification buttons, widgets, the today door, the
//! family door, background jobs) and the phone's side of [`todo_logic::phone::Phone`] and [`crate::AppPhone`], all
//! through Plenty Core's shell.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use plenty_shell::phone::Phone as ShellPhone;
use plenty_shell::remind::Reminder;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};
use todo_logic::phone::{Note, Phone};

use crate::kept;
use crate::TodoWindow;

/// The app is on the screen now.
static OPEN: AtomicBool = AtomicBool::new(false);
/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();

fn now() -> i64 {
    crate::now_ms()
}

/// The client: its details in a plenty-store in the app's own folder (`connect`), signing with the Keystore key
/// 0.20.4 made (`plenty-connect-todo`), the same install and phone group as 0.20.4, so a joined phone stays joined.
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            // 0.20.4's join details come across once (the takeover read them)
            let k = kept::kept(Some(&files), now());
            {
                let mut t = kept::lock(&k);
                if !t.old_connect.is_empty() {
                    let old = std::mem::take(&mut t.old_connect);
                    let n = plenty_sync::client::take_over(store.as_ref(), &old).unwrap_or(0);
                    p.log(&format!("connect: took over {n} details"));
                }
            }
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(todo_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: todo_logic::APP.into(),
                version: todo_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

macro_rules! shell_phone {
    ($t:ty) => {
        impl Phone for $t {
            fn now(&self) -> i64 {
                now()
            }
            fn zone(&self) -> String {
                plenty_shell::zone::PhoneZone::new(self.0).id()
            }
            fn files(&self) -> Option<PathBuf> {
                self.0.files()
            }
            fn plan_reminders(&self, list: &[Reminder]) -> Result<(), String> {
                plenty_shell::remind::plan(self.0, list)
            }
            fn make_channel(&self, id: &str, name: &str, loud: bool) {
                let _ = plenty_shell::notify::channel(self.0, id, name, loud);
            }
            fn notify(&self, n: &Note) {
                let _ = plenty_shell::notify::show(
                    self.0,
                    &plenty_shell::notify::Note {
                        id: n.id,
                        channel: n.channel.clone(),
                        title: n.title.clone(),
                        text: n.text.clone(),
                        actions: n.actions.clone(),
                    },
                );
            }
            fn cancel_note(&self, id: i32) {
                let _ = plenty_shell::notify::cancel(self.0, id);
            }
            fn notifications_allowed(&self) -> bool {
                plenty_shell::notify::allowed(self.0)
            }
            fn exact_allowed(&self) -> bool {
                plenty_shell::remind::exact_allowed(self.0)
            }
            fn widgets_changed(&self) {
                let _ = plenty_shell::widget::refresh(self.0);
            }
            fn set_shortcuts(&self, list: &[(String, String, String, String)]) {
                let l: Vec<(&str, &str, &str, &str)> = list
                    .iter()
                    .map(|(a, b, c, d)| (a.as_str(), b.as_str(), c.as_str(), d.as_str()))
                    .collect();
                let _ = plenty_shell::widget::set_shortcuts(self.0, &l);
            }
            fn run_job(&self, job: &str, network: bool) {
                let _ = plenty_shell::background::schedule(
                    self.0,
                    job,
                    plenty_shell::background::When::Once(0),
                    network,
                );
            }
            fn every(&self, job: &str, minutes: i64) {
                if minutes > 0 {
                    let _ = plenty_shell::background::schedule(
                        self.0,
                        &format!("{job}_every"),
                        plenty_shell::background::When::Every(minutes.max(15)),
                        true,
                    );
                }
            }
            fn app_open(&self) -> bool {
                OPEN.load(Ordering::Relaxed)
            }
            fn log(&self, line: &str) {
                self.0.log(line);
            }
        }
    };
}

/// The shell's phone, as To Do's screens and hooks ask of it (a hook's is handed to it; the app may not be open).
struct Android<'a>(&'a ShellPhone);
shell_phone!(Android<'_>);
use Android as Hook;

fn backup_into(
    p: &ShellPhone,
    tree: &str,
    bytes: &[u8],
    name: &str,
    local: &str,
    keep: usize,
) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let password = plenty_shell::secret::backup_password(p);
    plenty_backup::schedule::run(
        bytes,
        "to-do",
        name,
        local,
        password.as_deref(),
        keep,
        |n| folder.write(None, n),
        || {
            folder
                .list(None)
                .map(|l| l.into_iter().map(|f| f.name).collect())
        },
        |n| folder.remove(None, n),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

impl crate::AppPhone for Android<'static> {
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn can_notice_screenshots(&self) -> bool {
        plenty_shell::files::can_notice_screenshots(self.0)
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn phone_24(&self) -> Option<bool> {
        Some(plenty_shell::phone::uses_24_hour(self.0))
    }
    fn android(&self) -> String {
        format!("API {}", plenty_shell::phone::sdk(self.0))
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty To Do", text);
    }
    fn share_text(&self, title: &str, words: &str) {
        let _ = plenty_shell::files::share_text(self.0, title, words);
    }
    fn share_file(&self, name: &str, mime: &str, bytes: &[u8]) -> Result<(), String> {
        let path = plenty_shell::files::shared_file(self.0, name)
            .ok_or_else(|| todo_logic::w("plenty_move_failed"))?;
        std::fs::write(&path, bytes).map_err(|_| todo_logic::w("plenty_move_failed"))?;
        plenty_shell::files::share_file(self.0, &path, mime, "Plenty To Do")
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p = self.0;
        let pick = plenty_shell::files::Pick::Create(mime.into(), name.into());
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            then(
                got.is_some_and(|address| plenty_shell::files::write(p, &address, &bytes).is_ok()),
            );
        });
    }
    fn open_file(&self, then: crate::GotFile) {
        let p = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open("*/*".into()),
            move |got| {
                then(got.and_then(|address| plenty_shell::files::read(p, &address).ok()));
            },
        );
    }
    fn pick_folder(&self, then: crate::GotText) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, then);
    }
    fn scan_code(&self, prompt: &str, then: crate::GotText) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
    }
    fn ask(&self, permission: &str) {
        let p = match permission {
            "notifications" => plenty_shell::permission::NOTIFICATIONS,
            "camera" => plenty_shell::permission::CAMERA,
            _ => return,
        };
        let _ = plenty_shell::permission::ask(self.0, &[p]);
    }
    fn camera_allowed(&self) -> bool {
        plenty_shell::permission::has(self.0, plenty_shell::permission::CAMERA)
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::has_backup_password(self.0)
    }
    fn set_backup_password(&self, password: Option<&str>) -> Result<(), String> {
        plenty_shell::secret::set_backup_password(self.0, password)
    }
    fn backup_into(
        &self,
        tree: &str,
        bytes: &[u8],
        name: &str,
        local: &str,
        keep: usize,
    ) -> Result<(), String> {
        backup_into(self.0, tree, bytes, name, local, keep)
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        plenty_shell::family::joined_here(self.0)
    }
    fn code_from(&self, package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        let answer = plenty_shell::family::ask(self.0, package, "code", None, None);
        plenty_sync::family::code_from(answer.as_ref())
    }
}

/// The sync folder's round, through Android's folder.
fn folder_round(p: &ShellPhone, k: &Arc<std::sync::Mutex<todo_logic::keep::Todo>>, joined: bool) {
    let Some(tree) = kept::lock(k).own.sync_folder.clone() else {
        return;
    };
    let folder = plenty_shell::files::TreeFolder::new(p, &tree);
    let me = plenty_shell::phone::install(p);
    let me: String = me
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(40)
        .collect();
    let me = if me.len() < 8 {
        format!("todo-{me:0>8}")
    } else {
        me
    };
    let r = todo_logic::devices::folder_round(
        k,
        &folder,
        &me,
        &plenty_shell::phone::device_name(p),
        joined,
        now(),
    );
    let mut t = kept::lock(k);
    match r {
        Ok(_) => {
            t.own.folder_last = now();
            t.own.folder_problem = None;
        }
        Err(e) => t.own.folder_problem = Some(e),
    }
    t.save();
}

/// To Do's background jobs: a sync (Plenty Connect, then the sync folder), and a backup when one is due.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    let files = p.files();
    let k = kept::kept(files.as_deref(), now());
    let phone = Hook(p);
    if job.starts_with(todo_logic::act::SYNC_JOB) {
        let c = client(p);
        let joined = c.as_ref().is_some_and(|c| c.is_joined());
        if let Some(c) = c.filter(|c| c.is_joined()) {
            kept::sync(&phone, &c, &k);
        }
        folder_round(p, &k, joined);
        let due = todo_logic::data::due(&kept::lock(&k), joined, now());
        if due {
            let _ = crate::back_up(
                &phone,
                client(p),
                &|t, b, n, l, keep| backup_into(p, t, b, n, l, keep),
                &k,
            );
        }
        kept::refresh_ui();
    }
    true
}

/// A button on a notification: Mark done on a reminder (`done:<id>`).
fn notification_hook(action: &str, _note: i32, p: &ShellPhone) {
    let files = p.files();
    let k = kept::kept(files.as_deref(), now());
    if let Some(id) = action.strip_prefix("done:") {
        let phone = Hook(p);
        let mut t = kept::lock(&k);
        todo_logic::remind::mark_done(&phone, &mut t, id);
        todo_logic::act::changed(&phone, &mut t);
    }
    kept::refresh_ui();
}

/// The reminder hook: plan the next ones; 0.20.4's Done button ticks.
fn reminder_hook(event: &plenty_shell::remind::Event, p: &ShellPhone) {
    let files = p.files();
    let k = kept::kept(files.as_deref(), now());
    let phone = Hook(p);
    let mut t = kept::lock(&k);
    todo_logic::remind::event(&phone, &mut t, event);
    drop(t);
    kept::refresh_ui();
}

/// The two widgets.
fn widget_hook(
    widget: i32,
    tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let provider = plenty_shell::widget::provider(p, widget).unwrap_or_default();
    let files = p.files();
    let k = kept::kept(files.as_deref(), now());
    let phone = Hook(p);
    let h24 = plenty_shell::phone::uses_24_hour(p);
    let v = {
        let mut t = kept::lock(&k);
        todo_logic::widgets::view(&phone, &mut t, &provider, widget, tap, h24)
    };
    if tap.is_some() {
        kept::refresh_ui();
    }
    Some(v)
}

/// The today door Plenty Clock reads.
fn table_hook(path: &str, p: &ShellPhone) -> Option<plenty_shell::table::Table> {
    let files = p.files();
    let k = kept::kept(files.as_deref(), now());
    let zone = jiff::tz::TimeZone::get(&plenty_shell::zone::PhoneZone::new(p).id())
        .unwrap_or(jiff::tz::TimeZone::UTC);
    let t = kept::lock(&k);
    todo_logic::door::table(&t, path, now(), &zone)
}

/// To Do's family door: other Plenty apps here ask whether it's joined, ask it to sync, for a join code, to join
/// or leave.
struct TodoDoor<'a>(&'a ShellPhone);

impl plenty_sync::family::Door for TodoDoor<'_> {
    fn status(&self) -> plenty_sync::family::Status {
        let c = client(self.0);
        let k = kept::kept(self.0.files().as_deref(), now());
        let t = kept::lock(&k);
        plenty_sync::family::Status {
            joined: c.as_ref().is_some_and(|c| c.is_joined()),
            server: c.as_ref().and_then(|c| c.server_id()),
            house: c.as_ref().and_then(|c| c.server_name()),
            person: c.as_ref().and_then(|c| c.person_name()),
            device: c.as_ref().and_then(|c| c.device_name()),
            last_sync: t.own.last_sync,
            problem: t.own.last_problem.clone(),
            can: Vec::new(),
            group: plenty_shell::phone::group(self.0),
        }
    }
    fn can_sync_now(&self) -> bool {
        true
    }
    fn sync(&self, resync: bool) {
        if resync {
            let k = kept::kept(self.0.files().as_deref(), now());
            kept::lock(&k).store.since = 0;
        }
        Hook(self.0).run_job(todo_logic::act::SYNC_JOB, true);
    }
    fn code(&self, app: &str) -> Result<Option<String>, String> {
        let c = client(self.0).ok_or_else(|| "not joined".to_string())?;
        let codes = c.join_codes(&[app]).map_err(|e| e.message)?;
        Ok(codes.into_iter().find(|(a, _)| a == app).map(|(_, l)| l))
    }
    fn join(
        &self,
        link: &plenty_sync::link::JoinLink,
        device: &str,
        interval: Option<i32>,
    ) -> Result<(), String> {
        let c = client(self.0).ok_or_else(|| "no client".to_string())?;
        let name = if device.is_empty() {
            plenty_shell::phone::device_name(self.0)
        } else {
            device.to_string()
        };
        c.join(link, &name, None).map_err(|e| e.message)?;
        if let Some(m) = interval {
            self.interval(m);
        }
        Hook(self.0).run_job(todo_logic::act::SYNC_JOB, true);
        Ok(())
    }
    fn leave(&self) {
        if let Some(c) = client(self.0) {
            let _ = c.leave(false);
        }
        let k = kept::kept(self.0.files().as_deref(), now());
        let mut t = kept::lock(&k);
        todo_logic::connect::left(&mut t, now());
        t.save();
        kept::refresh_ui();
    }
    fn interval(&self, minutes: i32) {
        let k = kept::kept(self.0.files().as_deref(), now());
        let mut t = kept::lock(&k);
        t.own.sync_minutes = i64::from(minutes);
        t.save_app();
        Hook(self.0).every(todo_logic::act::SYNC_JOB, i64::from(minutes));
    }
}

fn door_hook(p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    Some(Box::new(TodoDoor(p)))
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => {
                OPEN.store(false, Ordering::Relaxed);
                crate::lifecycle(false)
            }
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                OPEN.store(true, Ordering::Relaxed);
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    // the process's phone, given this screen's handle (Android may start the screen again in the same process)
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    OPEN.store(true, Ordering::Relaxed);
    let files = phone.files();
    let opened = plenty_shell::widget::opened_at(phone, &[]);
    if let Ok(w) = TodoWindow::new() {
        crate::run(&w, files, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&w);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
    reminder: reminder_hook,
    table: table_hook,
}
