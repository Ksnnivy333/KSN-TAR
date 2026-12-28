//! The pill's main panel: music, timer, things kept, the day.
use super::bar::{greeting, music_color};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::date::{clock, countdown, minutes};
use smooth_core::i18n::{capital, long_date, tr, weekday_short};
use smooth_core::stash::StashKind;
use smooth_core::{rect, Rect};

const W: f32 = 456.0;
const PAD: f32 = 18.0;
const LIST: f32 = 186.0;

fn tabs(st: &State) -> Vec<Tab> {
    let h = &st.cfg.home;
    [(h.stash, Tab::Stash), (h.todo, Tab::Todo), (h.notifications, Tab::Notes)].into_iter().filter(|t| t.0).map(|t| t.1).collect()
}
/// The tab on show; the chosen one may have been switched off.
fn tab(st: &State) -> Option<Tab> {
    let t = tabs(st);
    t.iter().copied().find(|x| *x == st.tab).or(t.first().copied())
}
fn weeks(st: &State) -> usize {
    if !st.month {
        return 1;
    }
    let first = smooth_core::date::Date::new(st.day.y, st.day.m, 1);
    let start = first.week_start(st.cfg.general.week_starts_monday);
    ((first.days() - start.days()) as usize + first.month_len() as usize).div_ceil(7)
}
fn agenda_height(st: &State) -> f32 {
    let n = st.agenda(st.day).len();
    if n == 0 {
        40.0
    } else {
        n.min(4) as f32 * 40.0
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let h = &st.cfg.home;
    let mut y = PAD + 50.0 + 12.0;
    if h.media && st.track.is_some() {
        y += 116.0 + 10.0;
    }
    if h.timer {
        y += 52.0 + 10.0;
    }
    if tab(st).is_some() {
        y += 36.0 + 10.0 + LIST + 10.0;
    }
    if h.calendar {
        y += 34.0 + 22.0 + weeks(st) as f32 * 40.0 + 8.0 + agenda_height(st) + 8.0 + 40.0 + PAD - 4.0;
    }
    (W, y.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let h = &st.cfg.home;
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(50.0);
    a.cut_top(12.0);
    let set = head.cut_right(36.0);
    ui.icon_button(set.center(34.0, 34.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General)));
    if let Some(r) = st.update.newer() {
        let b = head.cut_right(36.0).center(30.0, 30.0);
        ui.p.fill(b, 15.0, c.accent.alpha(0.18));
        ui.p.icon(g::DOWNLOAD, b, 14.0, c.accent);
        ui.spot(b, &tr("Update to {}").replace("{}", &r.version.to_string()), 15.0, Act::Open(What::Update));
        head.cut_right(8.0);
    }
    let time = st.clock(minutes(st.now));
    let w = ui.p.measure(&time, 30.0, 600) + 6.0;
    ui.right(&time, head.cut_right(w), 30.0, 600, c.text);
    head.cut_right(10.0);
    ui.text(&greeting(st), rect(head.x, head.y + 2.0, head.w, 26.0), 19.0, 600, c.text);
    ui.text(&capital(&long_date(st.today())), rect(head.x, head.y + 28.0, head.w, 18.0), 12.5, 400, c.dim);

    if h.media && st.track.is_some() {
        media(ui, a.cut_top(116.0), true);
        a.cut_top(10.0);
    }
    if h.timer {
        timer(ui, a.cut_top(52.0));
        a.cut_top(10.0);
    }
    if let Some(on) = tab(st) {
        let items: Vec<_> = tabs(st)
            .into_iter()
            .map(|t| {
                let (name, n) = match t {
                    Tab::Stash => (tr("Stash"), 0),
                    Tab::Todo => (tr("To do"), st.todos.iter().filter(|t| !t.done).count()),
                    Tab::Notes => (tr("Notifications"), st.unread()),
                };
                (if n > 0 { format!("{name}  {n}") } else { name.to_string() }, t == on, Act::Tab(t))
            })
            .collect();
        ui.segments(a.cut_top(36.0), &items);
        a.cut_top(10.0);
        let mut list = a.cut_top(LIST);
        a.cut_top(10.0);
        if on == Tab::Todo {
            ui.field(list.cut_bottom(36.0), Field::Todo, tr("Add a to-do"), Some(g::ADD), 13.0);
            list.cut_bottom(6.0);
        }
        let rows = rows(st, on);
        if rows == 0 {
            match on {
                Tab::Stash => ui.empty(list, g::STASH, tr("Nothing here yet"), tr("What you copy waits here for you")),
                Tab::Todo => ui.empty(list, g::TODO, tr("All done"), tr("Write down what you must not forget")),
                Tab::Notes if st.notes_denied => {
                    ui.empty(rect(list.x, list.y, list.w, list.h - 40.0), g::BELL, tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"));
                    let b = rect(list.cx() - 80.0, list.bottom() - 44.0, 160.0, 32.0);
                    ui.button(b, None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
                }
                Tab::Notes => ui.empty(list, g::BELL, tr("No notifications"), tr("Enjoy the quiet")),
            }
        } else {
            let extra = if on == Tab::Todo { 0.0 } else { 34.0 };
            ui.out.body = Some((list, rows as f32 * row_height(on) + extra));
        }
    }
    if h.calendar {
        calendar(ui, a);
    }
}

fn player_target(st: &State, source: &str) -> Option<Act> {
    if source.is_empty() {
        return None;
    }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    if let Some(id) = smooth_core::tasks::media_owner(source, windows) {
        return Some(Act::App(id.to_owned()));
    }
    let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
    let idx = smooth_core::tasks::match_app(source, source, &apps)?;
    Some(Act::Launch(st.apps[idx].id.clone()))
}

fn media(ui: &mut Ui, r: Rect, compact: bool) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st);
    let open = player_target(st, &t.app);
    ui.p.fill_gradient(r, 18.0, &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(0.07))], true);
    let mut a = r.inset(12.0, 12.0);
    let cover = a.cut_left(92.0);
    match &st.cover {
        Some(k) => ui.p.image(&k.1, cover, 13.0, 1.0),
        None => {
            ui.p.fill(cover, 13.0, c.track);
            ui.picture(&IconRef::App(t.app.clone()), cover.center(44.0, 44.0));
        }
    }
    if let Some(act) = &open {
        let s = ui.spot(cover, tr("Open"), 13.0, act.clone());
        s.detail = t.title.clone();
    }
    a.cut_left(14.0);
    let mut top = a.cut_top(40.0);
    if t.sources > 1 {
        let b = top.cut_right(30.0);
        ui.icon_button(rect(b.x, b.y, 28.0, 28.0), g::CAST, tr("Another player"), Act::Media(smooth_platform::media::Cmd::Other));
    }
    let artist = if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist };
    ui.text(&t.title, rect(top.x, top.y, top.w, 21.0), 14.5, 600, c.text);
    ui.text(artist, rect(top.x, top.y + 20.0, top.w, 18.0), 12.5, 400, c.dim);
    if let Some(act) = open {
        let tw = ui.p.measure(&t.title, 14.5, 600).max(ui.p.measure(artist, 12.5, 400));
        let hit = rect(top.x - 4.0, top.y, (tw + 8.0).min(top.w + 4.0), top.h);
        let s = ui.spot(hit, tr("Open"), 8.0, act);
        s.detail = t.title.clone();
    }
    let mut keys = a.cut_bottom(32.0);
    let now = t.now();
    if t.duration > 0.0 {
        let line = rect(a.x, a.y + 3.0, a.w, 14.0);
        let bar = rect(line.x, line.cy() - 2.0, line.w, 4.0);
        let v = (now / t.duration) as f32;
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), 2.0, tint);
        if t.can_seek {
            ui.p.circle(bar.x + bar.w * v, bar.cy(), 5.0, tint.mix(c.text, 0.3));
            let s = ui.spot(line, tr("Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
        let w = 56.0;
        ui.text(&countdown(now as i64), keys.cut_left(w), 11.5, 400, c.dim);
        ui.right(&countdown(t.duration as i64), keys.cut_right(w), 11.5, 400, c.dim);
    }
    use smooth_platform::media::Cmd;
    if compact {
        transport_keys(ui, keys, t.playing, t.can_prev.then_some(Cmd::Prev), t.can_toggle.then_some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
    }
}

pub(super) fn transport_keys(
    ui: &mut Ui,
    keys: Rect,
    playing: bool,
    prev: Option<smooth_platform::media::Cmd>,
    toggle: Option<smooth_platform::media::Cmd>,
    next: Option<smooth_platform::media::Cmd>,
) {
    let c = ui.c;
    let m = keys.center(128.0, 32.0);
    let [p, k, n] = [0.0, 48.0, 96.0].map(|x| rect(m.x + x, m.y, 32.0, 32.0));
    if let Some(cmd) = prev {
        ui.icon_button(p, g::PREV, tr("Previous"), Act::Media(cmd));
    }
    if let Some(cmd) = toggle {
        ui.p.circle(k.cx(), k.cy(), 16.0, c.text);
        let ink = if c.dark { smooth_core::color::rgb(0x111114) } else { smooth_core::color::Color::WHITE };
        ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, k, 14.0, ink);
        ui.spot(k, if playing { tr("Pause") } else { tr("Play") }, 16.0, Act::Media(cmd));
    }
    if let Some(cmd) = next {
        ui.icon_button(n, g::NEXT, tr("Next"), Act::Media(cmd));
    }
}

fn timer(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(10.0, 9.0);
    if let Some(t) = &st.timer {
        let left = t.left().as_secs_f32();
        let ring = a.cut_left(34.0);
        ui.p.ring(ring.cx(), ring.cy(), 13.0, 3.2, left / t.total.max(1) as f32, c.accent, c.track);
        a.cut_left(10.0);
        ui.text(&countdown(left.ceil() as i64), a.cut_left(86.0), 20.0, 600, c.text);
        ui.icon_button(a.cut_right(34.0), g::CLOSE, tr("End"), Act::TimerStop);
        a.cut_right(4.0);
        let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
        ui.icon_button(a.cut_right(34.0), gl, l, Act::TimerPause);
        ui.text(if t.focus { tr("Focus: alerts are quiet") } else { tr("Timer") }, a, 12.5, 400, c.dim);
        return;
    }
    let focus = a.cut_right(118.0);
    let m = st.cfg.home.focus_minutes;
    ui.button(focus, Some(g::FOCUS), &format!("{} {m}", tr("Focus")), Kind::Primary, Act::Focus);
    a.cut_right(8.0);
    for n in [15, 5] {
        ui.button(a.cut_right(if n > 9 { 62.0 } else { 55.0 }), None, &format!("{n} {}", tr("min")), Kind::Normal, Act::Timer(n * 60)).label = format!("{} {n} {}", tr("Timer"), tr("min"));
        a.cut_right(6.0);
    }
    ui.spot(a, tr("Set a timer"), 10.0, Act::Field(Field::Timer)).role = Role::Field;
    ui.p.icon(g::TIMER, a.cut_left(20.0), 15.0, c.dim);
    a.cut_left(6.0);
    ui.edit(a, Field::Timer, tr("Timer: 1h 30…"), 13.0);
}

fn rows(st: &State, t: Tab) -> usize {
    match t {
        Tab::Stash => st.stash.items.len(),
        Tab::Todo => st.todos.len(),
        Tab::Notes => st.notes.len(),
    }
}
fn row_height(t: Tab) -> f32 {
    match t {
        Tab::Stash => 46.0,
        Tab::Todo => 36.0,
        Tab::Notes => 62.0,
    }
}
pub fn ago(st: &State, utc: i64) -> String {
    let s = (super::bar::utc(st) - utc).max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => format!("{} {}", s / 60, tr("min")),
        3600..=86399 => format!("{} {}", s / 3600, tr("h")),
        _ => smooth_core::i18n::plural((s / 86400) as u64, "day", "days"),
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = tab(st) else { return };
    let mut a = ui.p.area();
    let h = row_height(t);
    match t {
        Tab::Stash => {
            for i in &st.stash.items {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let title = super::clips::title(i);
                let sub = if matches!(i.kind, StashKind::Code { .. }) { super::clips::about(i) } else { String::new() };
                let s = ui.spot(hit, &format!("{}: {title}", tr("Copy")), 12.0, Act::StashCopy(i.id));
                s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
                s.take = Some(i.id);
                r.cut_left(6.0);
                super::clips::tile(ui, i, r.cut_left(34.0).center(34.0, 34.0), 9.0);
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Delete"), Act::StashDelete(i.id));
                if i.pinned {
                    ui.p.icon(g::PIN, r.cut_right(20.0), 12.0, c.accent);
                }
                ui.right(&ago(st, i.at), r.cut_right(58.0), 11.5, 400, c.faint);
                r.cut_right(8.0);
                if sub.is_empty() {
                    ui.text(&title, r, 13.0, 400, c.text);
                } else {
                    ui.text(&title, rect(r.x, r.y + 5.0, r.w, 20.0), 14.0, 600, c.text);
                    ui.text(&sub, rect(r.x, r.y + 24.0, r.w, 16.0), 11.5, 400, c.dim);
                }
            }
            let [more, clear] = a.center(a.w.min(340.0), 28.0).columns(2, 8.0)[..] else { return };
            ui.button(more, None, tr("Show everything"), Kind::Quiet, Act::Open(What::Clips));
            ui.button(clear, None, tr("Clear everything"), Kind::Quiet, Act::StashClear);
        }
        Tab::Todo => {
            for (i, t) in st.todos.iter().enumerate() {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let s = ui.spot(hit, &t.text, 10.0, Act::TodoDone(i));
                s.role = Role::Toggle(t.done);
                r.cut_left(8.0);
                let b = r.cut_left(20.0).center(18.0, 18.0);
                if t.done {
                    ui.p.fill(b, 6.0, c.accent);
                    ui.p.icon(g::CHECK, b, 11.0, c.on_accent);
                } else {
                    ui.p.stroke(b, 6.0, 1.6, c.faint);
                }
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::TodoDelete(i));
                ui.text(&t.text, r, 13.0, 400, if t.done { c.faint } else { c.text });
            }
        }
        Tab::Notes => {
            for n in &st.notes {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                ui.spot(hit, &format!("{}: {}. {}", n.app, n.title, n.body), 12.0, Act::NoteOpen(n.id));
                r.cut_left(8.0);
                ui.sender(n, r.cut_left(34.0).center(32.0, 32.0));
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
                ui.right(&ago(st, n.at), rect(r.right() - 60.0, r.y + 8.0, 56.0, 16.0), 11.5, 400, c.faint);
                ui.text(&n.title, rect(r.x, r.y + 6.0, r.w - 64.0, 20.0), 13.0, 600, c.text);
                let body = if n.body.is_empty() { n.app.clone() } else { n.body.replace('\n', " ") };
                ui.p.text(&body, rect(r.x, r.y + 25.0, r.w, 32.0), smooth_compose::TextStyle { size: 12.0, weight: 400, align: Align::Left, color: c.dim, wrap: true });
            }
            ui.button(a.center(170.0, 28.0), None, tr("Clear everything"), Kind::Quiet, Act::NotesClear);
        }
    }
}

fn calendar(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let monday = st.cfg.general.week_starts_monday;
    let today = st.today();
    let mut head = a.cut_top(34.0);
    let step = |n: i64| Act::Day(if st.month { st.day.add_months(n as i32) } else { st.day.add(n * 7) });
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    if st.day != today {
        ui.button(head.cut_right(68.0).inset(2.0, 3.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }
    let title = smooth_core::i18n::month_year(st.day);
    let w = ui.p.measure(&title, 14.0, 600) + 34.0;
    let mut t = head.cut_left(w);
    ui.spot(t.inset(-4.0, 3.0), tr("Whole month"), 9.0, Act::Month).role = Role::Toggle(st.month);
    ui.p.icon(g::DOWN, t.cut_right(20.0), 10.0, c.dim);
    ui.text(&title, t, 14.0, 600, c.text);

    let first = if st.month { smooth_core::date::Date::new(st.day.y, st.day.m, 1) } else { st.day }.week_start(monday);
    let names = a.cut_top(22.0).columns(7, 4.0);
    for (i, r) in names.into_iter().enumerate() {
        ui.center(weekday_short(first.add(i as i64).weekday()).trim_end_matches('.'), r, 11.5, 400, c.faint);
    }
    for week in 0..weeks(st) {
        for (i, r) in a.cut_top(40.0).inset(0.0, 1.0).columns(7, 4.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let on = d == st.day;
            let q = r.center(36.0, 36.0);
            if on {
                ui.p.fill(q, 12.0, c.accent);
            } else if d == today {
                ui.p.stroke(q, 12.0, 1.5, c.accent);
            }
            let col = if on {
                c.on_accent
            } else if st.month && d.m != st.day.m {
                c.faint
            } else {
                c.text
            };
            ui.center(&d.d.to_string(), rect(q.x, q.y - 1.0, q.w, q.h - 4.0), 13.5, 600, col);
            for k in 0..st.agenda(d).len().min(3) {
                let n = st.agenda(d).len().min(3) as f32;
                ui.p.circle(q.cx() + (k as f32 - (n - 1.0) / 2.0) * 5.0, q.bottom() - 6.5, 1.7, if on { c.on_accent } else { c.accent });
            }
            ui.spot(q, &long_date(d), 12.0, Act::Day(d)).role = Role::Radio(on);
        }
    }
    a.cut_top(8.0);
    let list = st.agenda(st.day);
    if list.is_empty() {
        ui.text(tr("Nothing planned"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.dim);
    }
    event_rows(ui, &mut a, 4);
    a.cut_top(8.0);
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(a.cut_top(40.0), Field::Agenda, hint, Some(g::ADD), 13.0);
}

fn event_rows(ui: &mut Ui, a: &mut Rect, limit: usize) {
    let (st, c) = (ui.st, ui.c);
    let list = st.agenda(st.day);
    let today = st.today();
    for (i, (start, end, title, place, own)) in list.iter().take(limit).enumerate() {
        let mut r = a.cut_top(40.0).inset(0.0, 2.0);
        ui.p.fill(r, 11.0, c.card);
        let all_day = end - start >= 86400 || minutes(*start) == 0 && (own.is_some() || end > start && minutes(*end) == 0);
        let past = if all_day { st.day < today } else { *end.max(start) < st.now };
        ui.p.fill(rect(r.x + 7.0, r.y + 8.0, 3.0, r.h - 16.0), 1.5, if past { c.faint } else { c.accent });
        r.cut_left(18.0);
        let when = if all_day { tr("All day").to_string() } else { clock(minutes(*start), st.h24()) };
        ui.text(&when, r.cut_left(62.0), 12.5, 600, c.dim);
        if let Some(k) = own {
            ui.icon_button(r.cut_right(32.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::EventDelete(*k));
        }
        if i == 3 && limit == 4 && list.len() > 4 {
            ui.right(&format!("+{}", list.len() - 4), r.cut_right(34.0).inset(6.0, 0.0), 12.0, 600, c.dim);
        }
        let w = ui.p.measure(title, 13.0, 400).min(r.w);
        ui.text(title, r, 13.0, 400, if past { c.dim } else { c.text });
        if !place.is_empty() && r.w - w > 60.0 {
            ui.text(place, rect(r.x + w + 10.0, r.y, r.w - w - 18.0, r.h), 12.0, 400, c.faint);
        }
    }
}

pub fn events(ui: &mut Ui) {
    let mut a = ui.p.area();
    event_rows(ui, &mut a, usize::MAX);
}

fn month_start(day: smooth_core::date::Date, monday: bool) -> smooth_core::date::Date {
    smooth_core::date::Date::new(day.y, day.m, 1).week_start(monday)
}

pub fn month_view(ui: &mut Ui) {
    let (st,c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(20.0, 17.0);
    let day = st.day;
    let today = st.today();
    let mut top = a.cut_top(44.0);
    ui.button(top.cut_right(74.0).inset(2.0, 5.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    for n in [12, 1, -1, -12] {
        let target = day.add_months(n);
        let b = top.cut_right(36.0).center(32.0,32.0);
        let label = smooth_core::i18n::month_year(target);
        if n.abs() == 12 {
            ui.center(if n > 0 { "»" } else { "«" }, b, 21.0, 600, c.dim);
            ui.spot(b, &label, 10.0, Act::Day(target));
        } else {
            ui.icon_button(b, if n > 0 {g::RIGHT} else {g::LEFT}, &label, Act::Day(target));
        }
    }
    ui.text(&capital(&smooth_core::i18n::month_year(day)), top, 21.0, 600, c.text);
    let first = month_start(day, st.cfg.general.week_starts_monday);
    for (i,r) in a.cut_top(30.0).columns(7, 4.0).into_iter().enumerate() {
        let wd = first.add(i as i64).weekday();
        ui.center(weekday_short(wd).trim_end_matches('.'), r, 13.0, 600, if wd >= 5 {c.accent} else {c.dim});
    }
    let input = a.cut_bottom(40.0);
    let height = ((a.h - 120.0) / 6.0).clamp(22.0, 52.0);
    for week in 0..6 {
        for (i,r) in a.cut_top(height).columns(7, 4.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let on = d == day;
            let q = r.inset(0.0, 2.0);
            let ink = if on {c.on_accent} else if d.m != day.m {c.faint} else {c.text};
            if on { ui.p.fill(q, 12.0, c.accent); }
            else if d == today { ui.p.stroke(q, 12.0, 1.6, c.accent); }
            else if d.weekday() >= 5 { ui.p.fill(q, 12.0, c.card); }
            ui.center(&d.d.to_string(), rect(q.x,q.y-2.0,q.w,q.h), (height*0.52).min(17.0), 600, ink);
            let dots = st.agenda(d).len().min(3);
            for k in 0..dots {
                ui.p.circle(q.cx() + (k as f32 - (dots as f32 - 1.0)*0.5)*6.0, q.bottom()-5.0, 1.8, if on {ink} else {c.accent});
            }
            ui.spot(q, &long_date(d), 12.0, Act::Day(d)).role = Role::Radio(on);
        }
    }
    a.cut_top(8.0);
    ui.text(&capital(&long_date(day)), a.cut_top(32.0), 15.0, 600, c.text);
    a.cut_bottom(8.0);
    let count = st.agenda(day).len();
    if count == 0 {
        ui.text(tr("Nothing planned"), a.cut_top(32.0), 13.0, 400, c.dim);
    } else {
        ui.out.body = Some((a, count as f32 * 40.0));
    }
    let hint = if day == today {tr("Add to today: lunch 13:00")} else {tr("Add to this day: lunch 13:00")};
    ui.field(input, Field::Agenda, hint, Some(g::ADD), 13.0);
}

// Bind to an executable, never to the default output or an unrelated loud app.
fn player_session<'a>(st: &'a State, source: &str) -> Option<&'a smooth_platform::audio::Session> {
    let source = source.trim();
    if source.is_empty() { return None; }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    let owner = smooth_core::tasks::media_owner(source, windows);
    let paths = st.wins.iter().filter(|w| w.aumid.eq_ignore_ascii_case(source)
        || owner.is_some_and(|id| st.owner.get(&w.hwnd).is_some_and(|task| task == id)));
    let sessions = st.sound.sessions.iter().filter(|s| !s.exe.is_empty());
    let mut exact = sessions.clone().filter(|s| source.eq_ignore_ascii_case(&s.exe)
        || paths.clone().any(|w| w.exe.eq_ignore_ascii_case(&s.exe)));
    if let Some(found) = exact.next() {
        return exact.next().is_none().then_some(found);
    }
    let key = source.to_ascii_lowercase();
    let name = match key.as_str() {
        s if s.starts_with("spotifyab.spotifymusic_") => "spotify",
        s if s.starts_with("operagx") || s.starts_with("opera gx") || s.starts_with("operastable") => "opera",
        s if s.starts_with("msedge.") => "msedge",
        s if s.starts_with("chrome.") => "chrome",
        s => s.strip_suffix(".exe").unwrap_or(s),
    };
    let mut by_name = sessions.filter(|s| std::path::Path::new(&s.exe).file_stem()
        .and_then(|s| s.to_str()).is_some_and(|stem| stem.eq_ignore_ascii_case(name)));
    let first = by_name.next()?;
    by_name.next().is_none().then_some(first)
}

#[test]
fn volume_targets_only_the_identified_player() {
    let look = smooth_platform::util::SystemLook { dark:true, transparency:true, animations:true, h24:true, language:"es", accent:None };
    let mut st = State::new(Default::default(), look);
    let session = |exe:&str| smooth_platform::audio::Session { exe:exe.into(), volume:0.4, muted:false, playing:true };
    st.sound.sessions = vec![session(""), session(r"C:\Games\game.exe"), session(r"C:\Opera GX\opera.exe"), session(r"C:\Music\Spotify.exe")];
    assert_eq!(player_session(&st, "Opera GXStable").unwrap().exe, r"C:\Opera GX\opera.exe");
    assert_eq!(player_session(&st, "SpotifyAB.SpotifyMusic_xyz!Spotify").unwrap().exe, r"C:\Music\Spotify.exe");
    assert!(player_session(&st, "").is_none());
    assert!(player_session(&st, "Unknown").is_none());
    st.sound.sessions.push(session(r"D:\Opera\opera.exe"));
    assert!(player_session(&st, "opera.exe").is_none());
    assert_eq!(player_session(&st, r"C:\Opera GX\opera.exe").unwrap().exe, r"C:\Opera GX\opera.exe");
}

fn music_controls(ui: &mut Ui, r: Rect) {
    use smooth_platform::media::{Cmd, Repeat};
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st).mix(c.text, 0.22);
    ui.p.fill(r, 18.0, c.card);
    let mut area = r.inset(12.0, 8.0);
    let controls = area.cut_top(56.0).columns(5, 2.0);
    let repeat = t.repeat == Some(Repeat::One);
    let buttons = [
        (if repeat { g::REPEAT_ONE } else { g::REPEAT }, tr("Repeat"), t.repeat.map(|_| Cmd::Repeat), repeat || t.repeat == Some(Repeat::All)),
        (g::PREV, tr("Previous"), t.can_prev.then_some(Cmd::Prev), false),
        (if t.playing { g::PAUSE } else { g::PLAY }, if t.playing { tr("Pause") } else { tr("Play") }, t.can_toggle.then_some(Cmd::Toggle), false),
        (g::NEXT, tr("Next"), t.can_next.then_some(Cmd::Next), false),
        (g::SHUFFLE, tr("Shuffle"), t.shuffle.map(|_| Cmd::Shuffle), t.shuffle == Some(true)),
    ];
    for (i, (glyph, name, cmd, active)) in buttons.into_iter().enumerate() {
        let main = i == 2 && cmd.is_some();
        let size = if main { 50.0 } else { 42.0 };
        let b = controls[i].center(size, size);
        let mut ink = if cmd.is_some() { c.text } else { c.faint.alpha(0.42) };
        if main {
            ui.p.fill(b, 25.0, c.text);
            ink = if c.dark { smooth_core::color::rgb(0x151519) } else { smooth_core::color::Color::WHITE };
        } else if active {
            ui.p.fill(b, 16.0, tint.alpha(0.20));
            ink = tint;
        }
        ui.p.icon(glyph, b, if main { 21.0 } else { 18.0 }, ink);
        if let Some(cmd) = cmd {
            let spot = ui.spot(b, name, size / 2.0, Act::Media(cmd));
            if i == 0 || i == 4 {
                spot.role = Role::Toggle(active);
                spot.detail = if repeat && i == 0 { "1" } else if active { tr("On") } else { tr("Off") }.into();
            }
        }
    }
    area.cut_top(8.0);
    let Some(session) = player_session(st, &t.app) else {
        ui.center(&format!("{} · {}", tr("Volume"), tr("Not available")), area, 13.0, 400, c.dim);
        return;
    };
    let (muted, volume, exe) = (session.muted, session.volume, &session.exe);
    let label = format!("{} · {}", tr("Volume"), smooth_platform::util::file_stem(exe));
    let mute = area.cut_left(36.0).center(32.0, 32.0);
    let glyph = if muted { g::MUTE } else { g::VOLUME[(volume * 3.0).ceil().clamp(0.0,3.0) as usize] };
    ui.icon_button(mute, glyph, if muted { tr("Unmute") } else { tr("Mute") }, Act::MuteApp(exe.clone(), !muted)).tip = Some(label.clone());
    let minus = area.cut_left(36.0).center(32.0, 32.0);
    let value = area.cut_right(51.0);
    let plus = area.cut_right(36.0).center(32.0, 32.0);
    for (b, label, step) in [(minus, "−", -5), (plus, "+", 5)] {
        ui.p.fill(b, 12.0, c.card);
        ui.center(label, b, 20.0, 500, c.text);
        ui.spot(b, &format!("{} {step:+}%", tr("Volume")), 12.0, Act::PlayerVolume(exe.clone(), step));
    }
    ui.slider(area.center(area.w - 20.0, 18.0), if muted { 0.0 } else { volume }, None, &label, Slide::App(exe.clone()));
    let percent = smooth_core::i18n::percent((volume * 100.0).round() as i32);
    ui.right(&percent, value, 13.0, 600, if muted { c.dim } else { c.text });
}

pub fn player_size(st: &State, ctx: Ctx) -> (f32,f32) {
    let music = st.cfg.home.media && st.track.is_some();
    let h = if music { 256.0 } else { 0.0 } + if st.cfg.home.stash { if st.stash.items.iter().any(|i| i.shot()) { 212.0 } else { 154.0 } } else { 0.0 };
    (W.min(ctx.w-24.0), (h+36.0_f32).max(162.0).min(ctx.h-84.0))
}

pub fn player(ui: &mut Ui) {
    let (st,c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD,PAD);
    let music = st.cfg.home.media && st.track.is_some();
    if music {
        media(ui, a.cut_top(116.0), false);
        a.cut_top(10.0);
        music_controls(ui, a.cut_top(120.0));
        a.cut_top(10.0);
    }
    if st.cfg.home.stash {
        let n = st.stash.items.iter().filter(|x| x.shot()).count();
        let mut head = a.cut_top(32.0);
        ui.icon_button(head.cut_right(30.0),g::SETTINGS,tr("Settings"),Act::Open(What::Settings(Page::Home)));
        ui.right(&n.to_string(),head.cut_right(44.0),13.0,600,c.dim);
        ui.text(tr("Screenshots"),head,14.0,600,c.text);
        if n == 0 {
            ui.empty(a,g::PICTURE,tr("Nothing here yet"),"Win + Shift + S");
        } else {
            ui.out.body = Some((a, n as f32*56.0));
        }
    } else if !music {
        ui.empty(a, g::PICTURE, tr("Nothing is playing"), "");
    }
}

pub fn screenshots(ui: &mut Ui) {
    let (st,c) = (ui.st,ui.c);
    let mut a = ui.p.area();
    for item in st.stash.items.iter().filter(|x| x.shot()) {
        let mut r = a.cut_top(56.0).inset(0.0,2.0);
        let s = ui.spot(r,tr("Copy"),12.0,Act::StashCopy(item.id));
        s.alt = Act::Open(What::Menu(Menu::Stash(item.id)));
        s.take = Some(item.id);
        super::clips::tile(ui,item,r.cut_left(64.0).center(58.0,44.0),9.0);
        r.cut_left(10.0);
        ui.icon_button(r.cut_right(34.0).center(28.0,28.0),g::CLOSE,tr("Delete"),Act::StashDelete(item.id));
        ui.right(&ago(st,item.at),r.cut_right(64.0),12.0,400,c.dim);
        ui.text(&super::clips::title(item),r,13.0,500,c.text);
    }
}

#[test]
fn calendar_grid_covers_leap_day_and_six_week_months() {
    use smooth_core::date::Date;
    for (y,m,last) in [(2024,2,29),(2026,3,31),(2026,12,31)] {
        for monday in [true,false] {
            let first = month_start(Date::new(y,m,15),monday);
            assert_eq!(first.weekday(),if monday {0} else {6});
            assert!(first <= Date::new(y,m,1) && first.add(41) >= Date::new(y,m,last));
        }
    }
}
