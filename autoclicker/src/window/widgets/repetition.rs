use super::*;

pub fn click_repeat(window: &ApplicationWindow, config: Arc<Mutex<Config>>) -> gtk::Box {
	let container = gtk::Box::builder()
		.orientation(gtk::Orientation::Vertical)
		.spacing(12)
		.build();

	let title = gtk::Label::builder()
		.label("Repitition")
		.halign(gtk::Align::Start)
		.build();
	title.add_css_class("title-4");
	container.append(&title);

	{
		let grid = gtk::Grid::builder()
			.row_spacing(6)
			.column_spacing(6)
			.column_homogeneous(true)
			.row_homogeneous(true)
			.build();

		{
			let radio1 = gtk::CheckButton::with_label("Click until stopped");
			let radio2 = gtk::CheckButton::with_label("Click number of times: ");

			radio2.set_group(Some(&radio1));

			grid.attach(&radio1, 0, 0, 1, 1);
			grid.attach(&radio2, 0, 1, 1, 1);

			radio1.activate();

			let entry = gtk::Entry::new();
			grid.attach(&entry, 1, 1, 1, 1);

			entry.set_sensitive(false);
			entry.set_placeholder_text(Some("Amount"));
			{
				let lock = config.lock().unwrap();
				if lock.mouse.repeat != 0 {
					entry.set_text(lock.mouse.repeat.to_string().as_str());
				}
			}
			unfocus_on_enter!(window, entry);

			let config_clone = config.clone();
			let focus_controller = EventControllerFocus::new();
			focus_controller.connect_leave(clone!(
				#[weak]
				entry,
				#[weak]
				radio2,
				move |_| {
					only_allow_numbers!(entry);
					let num = entry.text();

					let mut config = config_clone.lock().unwrap();
					config.mouse.repeat = if !num.is_empty() {
						if radio2.is_active() {
							num.parse().unwrap()
						} else {
							0
						}
					} else {
						0
					};

					#[cfg(debug_assertions)]
					tracing::debug!(?config);
				}
			));
			entry.add_controller(focus_controller);

			let config_clone = config.clone();
			radio2.connect_toggled(clone!(
				#[weak]
				entry,
				move |btn| {
					let mut config = config_clone.lock().unwrap();
					if !btn.is_active() {
						config.mouse.repeat = 0;
					} else {
						let s = entry.text();
						if !s.is_empty() {
							config.mouse.repeat = s.parse().unwrap();
						}
					}

					#[cfg(debug_assertions)]
					tracing::debug!(?config);

					entry.set_sensitive(btn.is_active());
				}
			));
		}

		container.append(&grid);
	}

	return container;
}

pub fn key_sequence(window: &ApplicationWindow, config: Arc<Mutex<Config>>) -> gtk::Box {
	let container = gtk::Box::builder()
		.orientation(gtk::Orientation::Vertical)
		.spacing(12)
		.build();

	let title = gtk::Label::builder()
		.label("Press type")
		.halign(gtk::Align::Start)
		.build();
	title.add_css_class("title-4");
	container.append(&title);

	{
		let grid = gtk::Grid::builder()
			.row_spacing(6)
			.column_spacing(6)
			.column_homogeneous(true)
			.row_homogeneous(true)
			.build();

		{
			let label = gtk::Label::builder()
				.label("Key Sequence: ")
				.halign(gtk::Align::Start)
				.build();
			grid.attach(&label, 0, 0, 1, 1);

			let button = gtk::Button::with_label("Edit");
			let config_clone = config.clone();
			button.connect_clicked(clone!(
				#[weak]
				window,
				move |_| {
					dialogs::sequence_dialog(&window, config_clone.clone());
				}
			));
			grid.attach(&button, 1, 0, 1, 1);
		}

		{
			let button = gtk::CheckButton::with_label("Enter on every repetition");
			button.set_active(config.lock().unwrap().keyboard.enter_after);
			grid.attach(&button, 1, 1, 1, 1);

			let config_clone = config.clone();
			button.connect_toggled(move |btn| {
				let mut config = config_clone.lock().unwrap();
				config.keyboard.enter_after = btn.is_active();
			});
		}

		container.append(&grid);
	}

	return container;
}

pub fn click_repeat_keyboard(window: &ApplicationWindow, config: Arc<Mutex<Config>>) -> gtk::Box {
	let container = gtk::Box::builder()
		.orientation(gtk::Orientation::Vertical)
		.spacing(12)
		.build();

	let title = gtk::Label::builder()
		.label("Repitition")
		.halign(gtk::Align::Start)
		.build();
	title.add_css_class("title-4");
	container.append(&title);

	{
		let grid = gtk::Grid::builder()
			.row_spacing(6)
			.column_spacing(6)
			.column_homogeneous(true)
			.row_homogeneous(true)
			.build();

		{
			let radio1 = gtk::CheckButton::with_label("Click until stopped");
			let radio2 = gtk::CheckButton::with_label("Click number of times: ");

			radio2.set_group(Some(&radio1));

			grid.attach(&radio1, 0, 0, 1, 1);
			grid.attach(&radio2, 0, 1, 1, 1);

			radio1.activate();

			let entry = gtk::Entry::new();
			grid.attach(&entry, 1, 1, 1, 1);

			entry.set_sensitive(false);
			entry.set_placeholder_text(Some("Amount"));
			{
				let lock = config.lock().unwrap();
				if lock.keyboard.repeat != 0 {
					entry.set_text(lock.keyboard.repeat.to_string().as_str());
				}
			}
			unfocus_on_enter!(window, entry);

			let config_clone = config.clone();
			let focus_controller = EventControllerFocus::new();
			focus_controller.connect_leave(clone!(
				#[weak]
				entry,
				#[weak]
				radio2,
				move |_| {
					only_allow_numbers!(entry);
					let num = entry.text();

					let mut config = config_clone.lock().unwrap();
					config.keyboard.repeat = if !num.is_empty() {
						if radio2.is_active() {
							num.parse().unwrap()
						} else {
							0
						}
					} else {
						0
					};

					#[cfg(debug_assertions)]
					tracing::debug!(?config);
				}
			));
			entry.add_controller(focus_controller);

			let config_clone = config.clone();
			radio2.connect_toggled(clone!(
				#[weak]
				entry,
				move |btn| {
					let mut config = config_clone.lock().unwrap();
					if !btn.is_active() {
						config.keyboard.repeat = 0;
					} else {
						let s = entry.text();
						if !s.is_empty() {
							config.keyboard.repeat = s.parse().unwrap();
						}
					}

					#[cfg(debug_assertions)]
					tracing::debug!(?config);

					entry.set_sensitive(btn.is_active());
				}
			));
		}

		container.append(&grid);
	}

	return container;
}

pub fn click_interval_keyboard(window: &ApplicationWindow, config: Arc<Mutex<Config>>) -> gtk::Box {
	let container = gtk::Box::builder()
		.orientation(gtk::Orientation::Vertical)
		.spacing(12)
		.build();

	let title = gtk::Label::builder()
		.label("Timing")
		.halign(gtk::Align::Start)
		.build();
	title.add_css_class("title-4");
	container.append(&title);

	{
		let grid = gtk::Grid::builder()
			.row_spacing(6)
			.column_spacing(6)
			.column_homogeneous(true)
			.row_homogeneous(true)
			.build();

		{
			let delay_label = gtk::Label::builder()
				.label("Delay before repeat: ")
				.halign(gtk::Align::Start)
				.build();
			grid.attach(&delay_label, 0, 1, 1, 1);

			let hbox = gtk::Box::builder()
				.orientation(gtk::Orientation::Horizontal)
				.spacing(12)
				.build();

			let entry = gtk::Entry::new();
			entry.set_hexpand(true);
			entry.set_placeholder_text(Some("Duration"));
			entry.set_text(
				config
					.lock()
					.unwrap()
					.keyboard
					.delay_before_repeat
					.to_string()
					.as_str(),
			);
			let config_clone = config.clone();
			let focus_controller = EventControllerFocus::new();
			focus_controller.connect_leave(clone!(
				#[weak]
				entry,
				move |_| {
					only_allow_numbers!(entry);
					let mut config = config_clone.lock().unwrap();
					let num = entry.text();
					if !num.is_empty() {
						config.keyboard.delay_before_repeat = num.parse().unwrap();
					}

					#[cfg(debug_assertions)]
					tracing::debug!(?config);
				}
			));
			entry.add_controller(focus_controller);
			unfocus_on_enter!(window, entry);
			hbox.append(&entry);

			let label = gtk::Label::new(Some("ms"));
			label.set_hexpand(false);
			label.set_halign(gtk::Align::End);
			hbox.append(&label);

			grid.attach(&hbox, 1, 1, 1, 1);
		}

		{
			let hold_label = gtk::Label::builder()
				.label("Hold duration: ")
				.halign(gtk::Align::Start)
				.build();
			grid.attach(&hold_label, 0, 2, 1, 1);

			let hbox = gtk::Box::builder()
				.orientation(gtk::Orientation::Horizontal)
				.spacing(12)
				.build();

			let entry = gtk::Entry::new();
			entry.set_hexpand(true);
			entry.set_placeholder_text(Some("Duration"));
			entry.set_text(
				config
					.lock()
					.unwrap()
					.keyboard
					.hold_duration
					.to_string()
					.as_str(),
			);
			let config_clone = config.clone();
			let focus_controller = EventControllerFocus::new();
			focus_controller.connect_leave(clone!(
				#[weak]
				entry,
				move |_| {
					only_allow_numbers!(entry);
					let mut config = config_clone.lock().unwrap();
					let num = entry.text();
					if !num.is_empty() {
						config.keyboard.hold_duration = num.parse().unwrap();
					}

					#[cfg(debug_assertions)]
					tracing::debug!(?config);
				}
			));
			entry.add_controller(focus_controller);
			unfocus_on_enter!(window, entry);
			hbox.append(&entry);

			let label = gtk::Label::new(Some("ms"));
			label.set_hexpand(false);
			label.set_halign(gtk::Align::End);
			hbox.append(&label);

			grid.attach(&hbox, 1, 2, 1, 1);
		}

		{
			let int_label = gtk::Label::builder()
				.label("Interval: ")
				.halign(gtk::Align::Start)
				.build();
			grid.attach(&int_label, 0, 3, 1, 1);

			let hbox = gtk::Box::builder()
				.orientation(gtk::Orientation::Horizontal)
				.spacing(12)
				.build();

			let entry = gtk::Entry::new();
			entry.set_hexpand(true);
			entry.set_placeholder_text(Some("Duration"));
			entry.set_text(
				config
					.lock()
					.unwrap()
					.keyboard
					.interval
					.to_string()
					.as_str(),
			);
			let config_clone = config.clone();
			let focus_controller = EventControllerFocus::new();
			focus_controller.connect_leave(clone!(
				#[weak]
				entry,
				move |_| {
					only_allow_numbers!(entry);
					let mut config = config_clone.lock().unwrap();
					let num = entry.text();
					if !num.is_empty() {
						config.keyboard.interval = num.parse().unwrap();
					}

					#[cfg(debug_assertions)]
					tracing::debug!(?config);
				}
			));
			entry.add_controller(focus_controller);
			unfocus_on_enter!(window, entry);
			hbox.append(&entry);

			let label = gtk::Label::new(Some("ms"));
			label.set_hexpand(false);
			label.set_halign(gtk::Align::End);
			hbox.append(&label);

			grid.attach(&hbox, 1, 3, 1, 1);
		}

		container.append(&grid);
	}

	return container;
}
