use qtbridge::qobject;

/// Program guide model for a single channel.
///
/// The model exposes the channel's full schedule as a `QListModel` for the
/// guide page, plus the current/next summary used by the player screen.
/// Network work runs on the blocking pool and results are applied back on the
/// Qt thread.
#[qobject(Base = QListModel, ConvertToCamelCase)]
pub mod program_list {
    use crate::core::context;
    use crate::guide::program_item::{ProgramItem, build_items, refresh_items};
    use chrono::Utc;
    use libcore::domain::Programs;
    use qtbridge::{QListModel, QListModelBase, QmlObject};

    pub struct ProgramList {
        /// Items currently exposed to Qt views.
        items: Vec<ProgramItem>,
        /// Staging buffer for `reset_unnotified`.
        pending: Vec<ProgramItem>,
        channel_id: String,
        loading: bool,
        loaded: bool,
        has_guide: bool,
        error: String,
        program_count: i32,
        current_index: i32,
        next_index: i32,
        current_title: String,
        current_description: String,
        current_progress: f64,
        next_title: String,
        next_start_label: String,
        request_id: u64,
    }

    impl Default for ProgramList {
        fn default() -> Self {
            Self {
                items: Vec::new(),
                pending: Vec::new(),
                channel_id: String::new(),
                loading: false,
                loaded: false,
                has_guide: false,
                error: String::new(),
                program_count: 0,
                current_index: -1,
                next_index: -1,
                current_title: String::new(),
                current_description: String::new(),
                current_progress: 0.0,
                next_title: String::new(),
                next_start_label: String::new(),
                request_id: 0,
            }
        }
    }

    impl QListModel for ProgramList {
        type Item = ProgramItem;

        fn len(&self) -> usize {
            self.items.len()
        }

        fn get(&self, index: usize) -> Option<&ProgramItem> {
            self.items.get(index)
        }

        fn set_unnotified(&mut self, index: usize, value: ProgramItem) -> bool {
            match self.items.get_mut(index) {
                Some(item) => {
                    *item = value;
                    true
                }
                None => false,
            }
        }

        fn push_unnotified(&mut self, value: ProgramItem) {
            self.items.push(value);
        }

        fn remove_unnotified(&mut self, index: usize) -> ProgramItem {
            self.items.remove(index)
        }

        fn reset_unnotified(&mut self) {
            self.items = std::mem::take(&mut self.pending);
        }
    }

    impl ProgramList {
        qproperty!("channelId", Read = channel_id, Notify = channel_id_changed);
        qproperty!("loading", Read = loading, Notify = loading_changed);
        qproperty!("hasGuide", Read = has_guide, Notify = has_guide_changed);
        qproperty!("error", Read = error, Notify = error_changed);
        qproperty!(
            "programCount",
            Read = program_count,
            Notify = program_count_changed
        );
        qproperty!(
            "currentIndex",
            Read = current_index,
            Notify = current_index_changed
        );
        qproperty!("nextIndex", Read = next_index, Notify = next_index_changed);
        qproperty!(
            "currentTitle",
            Read = current_title,
            Notify = current_title_changed
        );
        qproperty!(
            "currentDescription",
            Read = current_description,
            Notify = current_description_changed
        );
        qproperty!(
            "currentProgress",
            Read = current_progress,
            Notify = current_progress_changed
        );
        qproperty!("nextTitle", Read = next_title, Notify = next_title_changed);
        qproperty!(
            "nextStartLabel",
            Read = next_start_label,
            Notify = next_start_label_changed
        );

        pub fn channel_id(&self) -> String {
            self.channel_id.clone()
        }
        pub fn loading(&self) -> bool {
            self.loading
        }
        pub fn has_guide(&self) -> bool {
            self.has_guide
        }
        pub fn error(&self) -> String {
            self.error.clone()
        }
        pub fn program_count(&self) -> i32 {
            self.program_count
        }
        pub fn current_index(&self) -> i32 {
            self.current_index
        }
        pub fn next_index(&self) -> i32 {
            self.next_index
        }
        pub fn current_title(&self) -> String {
            self.current_title.clone()
        }
        pub fn current_description(&self) -> String {
            self.current_description.clone()
        }
        pub fn current_progress(&self) -> f64 {
            self.current_progress
        }
        pub fn next_title(&self) -> String {
            self.next_title.clone()
        }
        pub fn next_start_label(&self) -> String {
            self.next_start_label.clone()
        }

        #[qsignal]
        fn channel_id_changed(&mut self);
        #[qsignal]
        fn loading_changed(&mut self);
        #[qsignal]
        fn has_guide_changed(&mut self);
        #[qsignal]
        fn error_changed(&mut self);
        #[qsignal]
        fn program_count_changed(&mut self);
        #[qsignal]
        fn current_index_changed(&mut self);
        #[qsignal]
        fn next_index_changed(&mut self);
        #[qsignal]
        fn current_title_changed(&mut self);
        #[qsignal]
        fn current_description_changed(&mut self);
        #[qsignal]
        fn current_progress_changed(&mut self);
        #[qsignal]
        fn next_title_changed(&mut self);
        #[qsignal]
        fn next_start_label_changed(&mut self);

        /// Loads the schedule for `channel_id`, replacing any previous data.
        #[qslot]
        fn load(&mut self, channel_id: String) {
            if channel_id.is_empty() {
                return;
            }

            self.channel_id = channel_id.clone();
            self.channel_id_changed();

            self.request_id = self.request_id.wrapping_add(1);
            let request_id = self.request_id;

            self.loading = true;
            self.loaded = false;
            self.has_guide = false;
            self.error.clear();
            self.current_index = -1;
            self.next_index = -1;
            self.pending.clear();
            self.reset();

            self.loading_changed();
            self.has_guide_changed();
            self.error_changed();
            self.current_index_changed();
            self.next_index_changed();
            self.update_summary();

            let handle = self.get_thread_handle();
            let guide = context::get().guide();
            context::get().spawn_blocking(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    guide.get_programs(&channel_id)
                }))
                .unwrap_or_else(|_| Err(anyhow::anyhow!("guide load panicked")));
                handle.invoke_mut(move |state| state.apply_result(request_id, result));
            });
        }

        /// Loads only when the channel is not already loaded or loading.
        #[qslot]
        fn ensure_loaded(&mut self, channel_id: String) {
            if channel_id == self.channel_id && (self.loading || self.loaded) {
                return;
            }
            self.load(channel_id);
        }

        /// Re-fetches the current channel's schedule.
        #[qslot]
        fn refresh(&mut self) {
            if !self.channel_id.is_empty() {
                let channel_id = self.channel_id.clone();
                self.load(channel_id);
            }
        }

        /// Recomputes the current/next markers without hitting the network.
        #[qslot]
        fn tick(&mut self) {
            if self.items.is_empty() {
                return;
            }

            let before = self.items.clone();
            let (current_index, next_index) =
                refresh_items(&mut self.items, Utc::now().timestamp_millis());
            if before == self.items
                && current_index == self.current_index
                && next_index == self.next_index
            {
                return;
            }

            let updates: Vec<(usize, ProgramItem)> = self
                .items
                .iter()
                .enumerate()
                .filter(|(index, item)| before[*index] != **item)
                .map(|(index, item)| (index, item.clone()))
                .collect();
            for (index, item) in updates {
                self.set(index, item);
            }

            if current_index != self.current_index || next_index != self.next_index {
                self.current_index = current_index;
                self.next_index = next_index;
                self.current_index_changed();
                self.next_index_changed();
            }
            self.update_summary();
        }

        fn apply_result(&mut self, request_id: u64, result: anyhow::Result<Programs>) {
            if request_id != self.request_id {
                return;
            }

            self.loading = false;
            self.loaded = true;
            self.loading_changed();

            match result {
                Ok(programs) => {
                    log::info!(
                        "Loaded {} programmes for channel '{}'",
                        programs.len(),
                        self.channel_id
                    );
                    let (items, current_index, next_index) = build_items(programs, Utc::now());
                    self.pending = items;
                    self.reset();
                    self.current_index = current_index;
                    self.next_index = next_index;
                    self.has_guide = true;
                    self.error.clear();
                }
                Err(error) => {
                    log::warn!(
                        "Failed to load guide for channel '{}': {}",
                        self.channel_id,
                        error
                    );
                    self.pending.clear();
                    self.reset();
                    self.current_index = -1;
                    self.next_index = -1;
                    self.has_guide = false;
                    let message = error.to_string();
                    self.error = if is_no_guide_error(&message) {
                        String::new()
                    } else {
                        message
                    };
                }
            }

            self.has_guide_changed();
            self.error_changed();
            self.current_index_changed();
            self.next_index_changed();
            self.update_summary();
        }

        fn update_summary(&mut self) {
            let (current_title, current_description, current_progress) =
                match item_at(&self.items, self.current_index) {
                    Some(item) => (item.title.clone(), item.description.clone(), item.progress),
                    None => (String::new(), String::new(), 0.0),
                };
            let (next_title, next_start_label) = match item_at(&self.items, self.next_index) {
                Some(item) => {
                    let label = if item.date_label == "Today" {
                        item.start_label.clone()
                    } else {
                        format!("{} {}", item.date_label, item.start_label)
                    };
                    (item.title.clone(), label)
                }
                None => (String::new(), String::new()),
            };

            self.program_count = self.items.len() as i32;
            self.current_title = current_title;
            self.current_description = current_description;
            self.current_progress = current_progress;
            self.next_title = next_title;
            self.next_start_label = next_start_label;

            self.program_count_changed();
            self.current_title_changed();
            self.current_description_changed();
            self.current_progress_changed();
            self.next_title_changed();
            self.next_start_label_changed();
        }
    }

    fn item_at(items: &[ProgramItem], index: i32) -> Option<&ProgramItem> {
        if index < 0 {
            None
        } else {
            items.get(index as usize)
        }
    }

    fn is_no_guide_error(message: &str) -> bool {
        message.to_ascii_lowercase().contains("no guide found")
    }
}
