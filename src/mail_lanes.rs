//! Lanes layout for the fork's redesigned mail view: one lane per account,
//! cards on a log time track, and a route through what waits, oldest first.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use slint::{Model, ModelExt, ModelRc, SharedString, VecModel};

use slint::ComponentHandle;

use crate::{AccountProblem, AppWindow, EmailRow, LaneAccount, LaneCard, LaneLayout, MailLanes, SidebarRow, SidebarRowKind};

/// Row height and card width must match `ui/views/mail-lanes-pane.slint`.
const ROW_HEIGHT: f32 = 88.0;
const CARD_WIDTH: f32 = 0.17;
const LANE_PAD: f32 = 10.0;
const TRACK_MAX: f32 = 0.83;
const VIEWBOX_WIDTH: f32 = 1000.0;

thread_local! {
    // Message dates by list id, filled where list rows are built, so the
    // layout can place rows that carry only a display time string.
    static DATES: RefCell<HashMap<i32, i64>> = RefCell::new(HashMap::new());
    // Conversation of each list id, for the unsent-draft rule.
    static THREADS: RefCell<HashMap<i32, i64>> = RefCell::new(HashMap::new());
    // Stops passed this session; the trail behind you on the route.
    static WALKED: RefCell<HashSet<i32>> = RefCell::new(HashSet::new());
    // A filter chip's matches: message ids and their conversations.
    static NARROW: RefCell<Option<(HashSet<i64>, HashSet<i64>)>> = const { RefCell::new(None) };
}

/// A filter chip: -1 shows every mail again; a rule id asks the rules
/// engine which Inbox mail the rule matches now.
pub(crate) fn narrow(app: &slint::Weak<AppWindow>, rule_id: i32) {
    if rule_id < 0 {
        NARROW.with(|narrow| *narrow.borrow_mut() = None);
        if let Some(app) = app.upgrade() {
            let lanes = app.global::<MailLanes>();
            lanes.set_narrow_rule(-1);
            lanes.set_narrow_unknown(0);
            lanes.set_narrow_revision(lanes.get_narrow_revision() + 1);
        }
        return;
    }
    crate::mail_rules::lane_matches(i64::from(rule_id));
}

/// The rule's matches have come back from the rules engine.
pub(crate) fn set_narrow(app: &AppWindow, rule_id: i64, found: flectar_mail_core::rules::InboxMatches) {
    NARROW.with(|narrow| {
        *narrow.borrow_mut() =
            Some((found.message_ids.into_iter().collect(), found.thread_ids.into_iter().collect()));
    });
    let lanes = app.global::<MailLanes>();
    lanes.set_narrow_rule(i32::try_from(rule_id).unwrap_or(-1));
    lanes.set_narrow_unknown(i32::try_from(found.unknown).unwrap_or(i32::MAX));
    lanes.set_narrow_revision(lanes.get_narrow_revision() + 1);
}

/// In conversation view a row's id is its conversation's; in message view,
/// the message's, and THREADS holds its conversation.
fn narrowed_in(row: &EmailRow) -> bool {
    NARROW.with(|narrow| {
        narrow.borrow().as_ref().is_none_or(|(messages, threads)| {
            let id = i64::from(row.id);
            let thread = THREADS.with(|t| t.borrow().get(&row.id).copied());
            messages.contains(&id) || threads.contains(&id) || thread.is_some_and(|t| threads.contains(&t))
        })
    })
}

pub(crate) fn walk(id: i32) {
    WALKED.with(|walked| {
        walked.borrow_mut().insert(id);
    });
}

// Conversations that hold an unsent draft, set where pages load (off the UI thread).
static DRAFT_THREADS: std::sync::LazyLock<std::sync::Mutex<HashSet<i64>>> =
    std::sync::LazyLock::new(Default::default);

pub(crate) fn set_draft_threads(threads: impl Iterator<Item = i64>) {
    if let Ok(mut set) = DRAFT_THREADS.lock() {
        *set = threads.collect();
    }
}

/// The fork's one mail rule: mail whose conversation holds an unsent draft
/// still waits, so it stays in Unread until the draft is sent or discarded.
pub(crate) fn draft_waiting(thread_id: Option<i64>) -> bool {
    thread_id.is_some_and(|thread| DRAFT_THREADS.lock().is_ok_and(|set| set.contains(&thread)))
}

pub(crate) fn remember(id: i32, date_ms: i64, thread_id: Option<i64>) {
    DATES.with(|dates| {
        dates.borrow_mut().insert(id, date_ms);
    });
    if let Some(thread) = thread_id {
        THREADS.with(|threads| {
            threads.borrow_mut().insert(id, thread);
        });
    }
}

fn row_draft(id: i32) -> bool {
    draft_waiting(THREADS.with(|threads| threads.borrow().get(&id).copied()))
}

/// Where a message of this age sits on the track, as a fraction.
fn track_x(age_hours: f32) -> f32 {
    ((1.0 + age_hours.max(0.0)).ln() / 241f32.ln() * TRACK_MAX).min(TRACK_MAX)
}

/// Dashes along a polyline, in viewbox units, for the way ahead.
fn dashed(points: &[(f32, f32)]) -> String {
    const DASH: f32 = 7.0;
    const GAP: f32 = 6.0;
    let mut out = String::new();
    for pair in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        let length = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        if length == 0.0 {
            continue;
        }
        let mut at = 0.0;
        while at < length {
            let end = (at + DASH).min(length);
            let (ax, ay) = (x0 + (x1 - x0) * at / length, y0 + (y1 - y0) * at / length);
            let (bx, by) = (x0 + (x1 - x0) * end / length, y0 + (y1 - y0) * end / length);
            out.push_str(&format!("M {ax:.1} {ay:.1} L {bx:.1} {by:.1} "));
            at += DASH + GAP;
        }
    }
    out
}

fn solid(points: &[(f32, f32)]) -> String {
    points
        .iter()
        .enumerate()
        .map(|(i, (x, y))| format!("{} {x:.1} {y:.1}", if i == 0 { "M" } else { "L" }))
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn layout(emails: ModelRc<EmailRow>, sidebar: ModelRc<SidebarRow>, _revision: i32) -> LaneLayout {
    let now_ms = chrono::Utc::now().timestamp_millis();
    let walked: HashSet<i32> = WALKED.with(|walked| walked.borrow().clone());
    // Tracked reads, so the layout reruns when a row (selection, unread) changes.
    emails.model_tracker().track_row_count_changes();
    let rows: Vec<EmailRow> =
        (0..emails.row_count()).filter_map(|i| emails.row_data_tracked(i)).filter(narrowed_in).collect();
    let age_of = |row: &EmailRow| -> f32 {
        let date = DATES.with(|dates| dates.borrow().get(&row.id).copied()).unwrap_or(now_ms);
        ((now_ms - date).max(0) as f32) / 3_600_000.0
    };

    // Every account the sidebar lists, in its order, even with no mail here;
    // then any account the list shows that the sidebar does not.
    sidebar.model_tracker().track_row_count_changes();
    let mut accounts: Vec<(i32, SharedString, AccountProblem, SharedString)> = (0..sidebar.row_count())
        .filter_map(|i| sidebar.row_data_tracked(i))
        .filter(|row| row.kind == SidebarRowKind::Account)
        .map(|row| {
            let status = &row.mailbox.status;
            let problem = if status.marked { status.problem } else { AccountProblem::None };
            (row.mailbox.account_id, row.mailbox.label.clone(), problem, status.reason.clone())
        })
        .collect();
    for row in &rows {
        if !accounts.iter().any(|(id, ..)| *id == row.account_id) {
            accounts.push((row.account_id, row.account.clone(), AccountProblem::None, SharedString::new()));
        }
    }

    // Route: unread mail and replies that are due, oldest first.
    let is_stop =
        |row: &EmailRow| row.unread || row.reply_due || row_draft(row.id) || walked.contains(&row.id);
    let mut stops: Vec<(i32, f32)> = rows.iter().filter(|r| is_stop(r)).map(|r| (r.id, age_of(r))).collect();
    stops.sort_by(|a, b| b.1.total_cmp(&a.1));
    let stop_of: HashMap<i32, usize> = stops.iter().enumerate().map(|(i, (id, _))| (*id, i + 1)).collect();

    let mut cards = Vec::new();
    let mut lanes = Vec::new();
    let mut points: HashMap<i32, (f32, f32)> = HashMap::new();
    let mut top = 0.0;
    let mut order_rest: Vec<i32> = Vec::new();
    for (index, (account_id, name, problem, reason)) in accounts.iter().enumerate() {
        let mut mine: Vec<(&EmailRow, f32)> =
            rows.iter().filter(|r| r.account_id == *account_id).map(|r| (r, age_of(r))).collect();
        mine.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut row_ends: Vec<f32> = Vec::new();
        let lane_top = top + 1.0;
        for (row, age) in &mine {
            let x = track_x(*age);
            let slot = row_ends.iter().position(|end| *end <= x).unwrap_or_else(|| {
                row_ends.push(0.0);
                row_ends.len() - 1
            });
            row_ends[slot] = x + CARD_WIDTH + 0.006;
            let card_top = lane_top + 6.0 + slot as f32 * ROW_HEIGHT;
            let stop = stop_of.get(&row.id).copied().unwrap_or(0);
            if stop > 0 {
                points.insert(row.id, (x * VIEWBOX_WIDTH, card_top + 32.0));
            }
            if stop == 0 {
                order_rest.push(row.id);
            }
            cards.push(LaneCard {
                email: (*row).clone(),
                x,
                top: card_top,
                stop: i32::try_from(stop).unwrap_or(0),
                visited: walked.contains(&row.id),
                draft: row_draft(row.id),
                minutes: (age * 60.0).round().clamp(0.0, i32::MAX as f32) as i32,
            });
        }
        let unread = mine.iter().filter(|(r, _)| r.unread).count();
        let height = row_ends.len().max(1) as f32 * ROW_HEIGHT + LANE_PAD;
        lanes.push(LaneAccount {
            account_id: *account_id,
            name: name.clone(),
            letter: char::from(b'A' + (index % 26) as u8).to_string().into(),
            unread: i32::try_from(unread).unwrap_or(i32::MAX),
            problem: *problem,
            reason: reason.clone(),
            top: lane_top,
            height,
        });
        top = lane_top + height;
    }

    let selected = rows.iter().find(|r| r.selected).map(|r| r.id);
    let here = selected.filter(|id| stop_of.contains_key(id));
    let visited = |id: &i32| walked.contains(id);
    let behind: Vec<(f32, f32)> = stops
        .iter()
        .filter(|(id, _)| visited(id) || Some(*id) == here)
        .filter_map(|(id, _)| points.get(id).copied())
        .collect();
    let mut ahead: Vec<(f32, f32)> = behind.last().copied().into_iter().collect();
    ahead.extend(
        stops
            .iter()
            .filter(|(id, _)| !visited(id) && Some(*id) != here)
            .filter_map(|(id, _)| points.get(id).copied()),
    );

    let current = here.and_then(|id| stop_of.get(&id).copied()).unwrap_or(0);
    let next = stops
        .iter()
        .skip(current)
        .chain(stops.iter())
        .find(|(id, _)| !visited(id) && Some(*id) != here)
        .map(|(id, _)| *id);
    let cleared = stops.iter().filter(|(id, _)| visited(id)).count();
    let order: Vec<i32> = stops.iter().map(|(id, _)| *id).chain(order_rest).collect();
    let at = selected.and_then(|id| order.iter().position(|o| *o == id));

    LaneLayout {
        cards: ModelRc::new(VecModel::from(cards)),
        lanes: ModelRc::new(VecModel::from(lanes)),
        height: top,
        behind: solid(&behind).into(),
        ahead: dashed(&ahead).into(),
        current_id: selected.unwrap_or(-1),
        next_id: next.unwrap_or(-1),
        next_stop: next.and_then(|id| stop_of.get(&id)).map_or(0, |n| i32::try_from(*n).unwrap_or(0)),
        next_sender: next
            .and_then(|id| rows.iter().find(|r| r.id == id))
            .map(|r| r.sender.clone())
            .unwrap_or_default(),
        current_stop: i32::try_from(current).unwrap_or(0),
        stops: i32::try_from(stops.len()).unwrap_or(0),
        cleared: i32::try_from(cleared).unwrap_or(0),
        waiting: i32::try_from(stops.len() - cleared).unwrap_or(0),
        step_previous: at.and_then(|p| p.checked_sub(1)).and_then(|p| order.get(p)).copied().unwrap_or(-1),
        step_next: at.map_or(order.first(), |p| order.get(p + 1)).copied().unwrap_or(-1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_mail_sits_further_along_the_track() {
        assert_eq!(track_x(0.0), 0.0);
        assert!(track_x(1.0) < track_x(24.0));
        assert!((track_x(10_000.0) - TRACK_MAX).abs() < f32::EPSILON);
    }

    #[test]
    fn mail_with_an_unsent_draft_still_waits() {
        set_draft_threads([7_000_001].into_iter());
        assert!(draft_waiting(Some(7_000_001)));
        assert!(!draft_waiting(Some(7_000_002)));
        assert!(!draft_waiting(None));
        set_draft_threads(std::iter::empty());
        assert!(!draft_waiting(Some(7_000_001)));
    }

    #[test]
    fn dashes_cover_a_line_with_gaps() {
        let path = dashed(&[(0.0, 0.0), (26.0, 0.0)]);
        assert_eq!(path.matches('M').count(), 2);
        assert!(dashed(&[(0.0, 0.0)]).is_empty());
    }
}
