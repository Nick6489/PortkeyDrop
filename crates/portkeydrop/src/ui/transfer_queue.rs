//! Persistent queue pane. Only the UI timer and user commands touch its controls.

use std::cell::RefCell;

use quiet_list::{QuietList, Select};
use wxdragon::prelude::*;

use portkeydrop_core::transfer::{Status, TransferJob};

use crate::ui::format::queue_row;
use crate::ui::main_frame::MainFrame;
use crate::ui::prompts;

pub(crate) struct QueuePane {
    pub panel: Panel,
    pub list: QuietList<String>,
    buttons: [Button; 4],
    rows: RefCell<Vec<Status>>,
}

impl QueuePane {
    pub fn new(parent: &Panel) -> Self {
        let panel = Panel::builder(parent).build();
        let form = wx_utils::form::Form::new(panel);
        let list = form.labeled_above("Transfer queue:", true, |p| {
            QuietList::new(p, "Transfer queue")
        });
        list.set_name("Transfer queue");
        let bar = BoxSizer::builder(Orientation::Horizontal).build();
        let buttons = ["Cancel", "Retry", "Remove", "Clear Finished"].map(|label| {
            let button = Button::builder(&panel).with_label(label).build();
            button.set_name(label);
            button.enable(false);
            bar.add(&button, 0, SizerFlag::Right, 4);
            button
        });
        form.sizer().add_sizer(&bar, 0, SizerFlag::All, 2);
        panel.set_sizer(form.sizer(), true);
        Self {
            panel,
            list,
            buttons,
            rows: RefCell::default(),
        }
    }

    fn sync_actions(&self) {
        let rows = self.rows.borrow();
        let actions = self
            .list
            .selected_index()
            .and_then(|i| rows.get(i))
            .copied()
            .map(available_actions)
            .unwrap_or_default();
        for (button, action) in self.buttons.iter().zip(["cancel", "retry", "remove"]) {
            button.enable(actions.contains(&action));
        }
        self.buttons[3].enable(rows.iter().any(|r| r.is_finished()));
    }

    pub fn refresh(&self, jobs: &[TransferJob]) {
        *self.rows.borrow_mut() = jobs.iter().map(|job| job.status).collect();
        let rows = jobs
            .iter()
            .map(|job| (job.id.clone(), queue_row(job)))
            .collect();
        self.list.update_labelled(rows, Select::Keep);
        self.sync_actions();
    }

    pub fn bind(&self, frame: &MainFrame) {
        let queue = frame.queue.clone();
        self.list.on_selection_changed(move || queue.sync_actions());
        // QuietList intentionally leaves the focused accessible row alone.
        // Space reads the latest progress whenever the user asks for it.
        let this = frame.clone();
        self.list.on_space(move || {
            if let Some(label) = this.queue.list.selected_label() {
                this.announce(&label);
            }
        });
        let [cancel_job, retry_job, remove_job, clear_finished] = self.buttons;
        let queue = frame.queue.clone();
        let selected_job = move || queue.list.selected();
        let refresh = {
            let frame = frame.clone();
            move || {
                let jobs = frame.state.borrow().transfers.jobs();
                frame.queue.refresh(&jobs);
                {
                    let ids: std::collections::HashSet<_> =
                        jobs.iter().map(|job| &job.id).collect();
                    let mut state = frame.state.borrow_mut();
                    state.announced_progress.retain(|id, _| ids.contains(id));
                    if state
                        .last_failed_transfer
                        .as_ref()
                        .is_some_and(|id| !ids.contains(id))
                    {
                        state.last_failed_transfer = None;
                    }
                    state.save_queue();
                }
                frame.update_retry_menu();
                frame.queue.list.set_focus();
            }
        };
        {
            let frame = frame.clone();
            let selected_job = selected_job.clone();
            let refresh = refresh.clone();
            cancel_job.on_click(move |_| {
                if let Some(id) = selected_job() {
                    frame.state.borrow().transfers.cancel(&id);
                    refresh();
                }
            });
        }

        {
            let frame = frame.clone();
            let selected_job = selected_job.clone();
            let refresh = refresh.clone();
            retry_job.on_click(move |_| {
                let Some(id) = selected_job() else {
                    return;
                };
                let Some(client) = frame.state.borrow().client() else {
                    prompts::error(
                        &frame.frame,
                        "Not connected",
                        "Reconnect to the server before retrying a transfer.",
                    );
                    return;
                };
                if !frame.retry_transfer(&id, client) {
                    prompts::info(
                        &frame.frame,
                        "Cannot retry",
                        "This transfer is already queued or running.",
                    );
                }
                refresh();
            });
        }

        {
            let frame = frame.clone();
            let selected_job = selected_job.clone();
            let refresh = refresh.clone();
            remove_job.on_click(move |_| {
                let Some(id) = selected_job() else {
                    return;
                };
                if !frame.state.borrow().transfers.remove_job(&id) {
                    // A running transfer stays in the list; removing its row would
                    // hide work that is still happening.
                    prompts::info(
                        &frame.frame,
                        "Cannot remove",
                        "That transfer is still running. Cancel it first.",
                    );
                }
                refresh();
            });
        }

        {
            let frame = frame.clone();
            let refresh = refresh.clone();
            clear_finished.on_click(move |_| {
                let finished: Vec<String> = frame
                    .state
                    .borrow()
                    .transfers
                    .jobs()
                    .into_iter()
                    .filter(|job| job.status.is_finished())
                    .map(|job| job.id)
                    .collect();
                for id in finished {
                    frame.state.borrow().transfers.remove_job(&id);
                }
                refresh();
            });
        }
    }
}

/// Which buttons apply to a job in a given state.
///
/// Split out so the rules are testable without a window.
pub fn available_actions(status: Status) -> Vec<&'static str> {
    let mut actions = Vec::new();
    if !status.is_finished() {
        actions.push("cancel");
    }
    if matches!(status, Status::Failed | Status::Restored) {
        actions.push("retry");
    }
    if status.is_finished() || status == Status::Queued {
        actions.push("remove");
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    use portkeydrop_core::transfer::{Direction, TransferJob};

    fn job(status: Status) -> TransferJob {
        let mut job = TransferJob::new(Direction::Download, "/remote/a.txt", "/local/a.txt");
        job.status = status;
        job
    }

    #[test]
    fn a_running_transfer_can_be_cancelled_but_not_removed() {
        // Removing its row would hide work that is still happening.
        let actions = available_actions(Status::InProgress);
        assert!(actions.contains(&"cancel"));
        assert!(!actions.contains(&"remove"));
    }

    #[test]
    fn a_failed_transfer_can_be_retried_or_removed() {
        let actions = available_actions(Status::Failed);
        assert!(actions.contains(&"retry"));
        assert!(actions.contains(&"remove"));
        assert!(!actions.contains(&"cancel"));
    }

    #[test]
    fn a_restored_transfer_can_be_retried() {
        // This is the whole point of restoring: pick up where the last session
        // left off.
        assert!(available_actions(Status::Restored).contains(&"retry"));
    }

    #[test]
    fn a_completed_transfer_can_only_be_removed() {
        assert_eq!(available_actions(Status::Complete), vec!["remove"]);
    }

    #[test]
    fn a_cancelled_transfer_can_only_be_removed() {
        assert_eq!(available_actions(Status::Cancelled), vec!["remove"]);
    }

    #[test]
    fn a_pending_transfer_can_be_cancelled() {
        assert_eq!(available_actions(Status::Pending), vec!["cancel"]);
    }

    #[test]
    fn a_failed_row_includes_the_reason() {
        let mut job = job(Status::Failed);
        job.error = Some("Disk full".into());
        assert!(queue_row(&job).contains("failed: Disk full"));
    }
}
