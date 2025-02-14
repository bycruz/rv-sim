use iced::{
	Color, Length, Padding,
	alignment::Vertical,
	widget::{button, column, container, horizontal_rule, row, text, text_editor},
};

#[derive(Default)]
struct Tab {
	name: String,
	path: Option<std::path::PathBuf>,
	save_hash: u64,
	content: iced::widget::text_editor::Content,
	emulator: Option<rv_sim::Emulator>,
}

struct App {
	current_page: Page,
	tabs: Vec<Tab>,
	active_tab: usize,
	console_content: iced::widget::text_editor::Content,
}

impl Default for App {
	fn default() -> Self {
		Self {
			current_page: Page::Editor,
			tabs: vec![Tab {
				name: "main.asm".to_string(),
				..Default::default()
			}],
			active_tab: 0,
			console_content: iced::widget::text_editor::Content::new(),
		}
	}
}

#[derive(Debug, Clone)]
enum Message {
	New,
	Open,
	Save,
	SaveAs,

	Assemble,
	Run,
	Step,

	SwitchTab(usize),
	EditorAction(iced::widget::text_editor::Action),

	ConsoleAction(iced::widget::text_editor::Action),
	ConsoleClear,
	ConsoleCopy,

	SwitchPage(Page),
}

#[derive(Debug, Clone, PartialEq)]
enum Page {
	Editor,
	Execute,
}

impl App {
	pub fn get_title(&self) -> String {
		// TODO: Could memoize this to avoid the allocation
		// But the cost isn't too bad.
		return format!("{} - rv-sim", self.tabs[self.active_tab].name);
	}

	pub fn write_to_console(&mut self, text: &str) {
		self.console_content = iced::widget::text_editor::Content::with_text(text);
	}

	pub fn append_to_console(&mut self, text: &str) {
		let mut current = self.console_content.text();
		if current == "\n" {
			self.write_to_console(text);
		} else {
			current.push_str(&text);
			self.write_to_console(&current);
		}
	}

	pub fn trap_handler(emu: &mut rv_sim::Emulator) {
		let mem = emu.memory();

		match emu.mcause_type() {
			rv_sim::MCauseType::Interrupt => {
				println!("Interrupt detected");
			}
			rv_sim::MCauseType::Exception => match emu.mcause_userdata() {
				8 | 9 | 11 => {
					let syscall = emu.read_register(17); /* a7 */

					match syscall {
						1 => {
							// print int
							println!("{}", emu.read_register(10));
						}

						2 => todo!("print float"),
						3 => todo!("print double"),

						4 => {
							// print string
							let addr = emu.read_register(10) as usize; /* a0 */

							let mut i = 0;
							while mem[addr + i] != 0 {
								print!("{}", mem[addr + i] as char);
								i += 1;
							}

							println!();
						}

						other => {
							println!("Unknown syscall: {other}");
						}
					}
				}
				other => {
					println!("Unknown exception: {:#x}", other);
				}
			},
		}
	}

	pub fn update(&mut self, message: Message) {
		match message {
			Message::New => {
				self.tabs.push(Tab {
					name: format!("new_{}.asm", self.tabs.len() + 1),
					..Default::default()
				});
			}

			Message::Open => {
				let f = rfd::FileDialog::new().add_filter("Assembly", &["asm"]).pick_file();

				if let Some(p) = f {
					let name = p.file_name().unwrap().to_str().unwrap().to_string();
					let content = std::fs::read_to_string(&p).unwrap();

					self.tabs.push(Tab {
						name,
						path: Some(p),
						content: iced::widget::text_editor::Content::with_text(&content),
						..Default::default()
					});

					self.active_tab = self.tabs.len() - 1;
				}
			}

			Message::Save => {
				let active = &mut self.tabs[self.active_tab];

				if let Some(path) = &active.path {
					std::fs::write(path, active.content.text()).unwrap();
				} else {
					let f = rfd::FileDialog::new()
						.set_file_name(&active.name)
						.add_filter("Assembly", &["asm"])
						.save_file();

					if let Some(p) = f {
						std::fs::write(&p, active.content.text()).unwrap();
						active.path = Some(p);
					} else {
						return;
					}
				}

				use std::hash::{Hash, Hasher};

				let mut hasher = std::hash::DefaultHasher::new();
				active.content.text().hash(&mut hasher);

				active.save_hash = hasher.finish();
			}

			Message::SaveAs => {
				let active = &mut self.tabs[self.active_tab];

				let f = rfd::FileDialog::new()
					.set_file_name(&active.name)
					.add_filter("Assembly", &["asm"])
					.save_file();

				if let Some(p) = f {
					std::fs::write(&p, active.content.text()).unwrap();
					active.path = Some(p);
				} else {
					return;
				}

				use std::hash::{Hash, Hasher};

				let mut hasher = std::hash::DefaultHasher::new();
				active.content.text().hash(&mut hasher);

				active.save_hash = hasher.finish();
			}

			Message::Assemble => {
				let active = &mut self.tabs[self.active_tab];
				let asm = active.content.text();

				let now = std::time::Instant::now();

				match rv_sim_asm::tokenizer::tokenize(asm.as_bytes()) {
					Ok(tokens) => match rv_sim_asm::parser::parse(tokens) {
						Ok(ast) => match rv_sim_asm::assembler::assemble(&ast) {
							Ok(bytes) => {
								let mut emulator = rv_sim::Emulator::new();
								emulator.set_memory(bytes);
								emulator.set_trap_handler(Self::trap_handler);

								active.emulator = Some(emulator);

								self.append_to_console(&format!("Assembled in {}s\n", now.elapsed().as_secs_f32()));
							}
							Err(e) => self.append_to_console(&format!("Error: {e}\n")),
						},
						Err(e) => self.append_to_console(&format!("Error: {e}\n")),
					},
					Err(e) => self.append_to_console(&format!("Error: {e}\n")),
				}
			}

			Message::Run => {
				let active = &mut self.tabs[self.active_tab];

				let now = std::time::Instant::now();

				let emulator = active.emulator.as_mut().unwrap();
				if let Err(why) = emulator.run() {
					self.append_to_console(&format!("Error: {why}\n"));
				}

				self.append_to_console(&format!("Program finished in {}s\n", now.elapsed().as_secs_f32()));
			}

			Message::Step => {
				let active = &mut self.tabs[self.active_tab];

				let emulator = active.emulator.as_mut().unwrap();

				if let Err(why) = emulator.step() {
					self.append_to_console(&format!("Error: {why}\n"));
				}
			}

			Message::SwitchTab(i) => {
				self.active_tab = i;
			}

			Message::EditorAction(action) => {
				let active_editor = &mut self.tabs[self.active_tab].content;
				active_editor.perform(action);
			}

			Message::ConsoleAction(action) => match action {
				iced::widget::text_editor::Action::Edit(_) => (),
				_ => self.console_content.perform(action),
			},

			Message::ConsoleClear => {
				self.console_content = iced::widget::text_editor::Content::new();
			}

			Message::ConsoleCopy => {
				// TODO
			}

			Message::SwitchPage(to) => {
				self.current_page = to;
			}
		}
	}

	pub fn toolbar(&self) -> iced::Element<Message> {
		container(
			row![
				row![
					button("New").on_press(Message::New),
					button("Open").on_press(Message::Open),
					button("Save").on_press_maybe({
						use std::hash::{Hash, Hasher};

						let active = &self.tabs[self.active_tab];
						let mut hasher = std::hash::DefaultHasher::new();
						active.content.text().hash(&mut hasher);
						let current_hash = hasher.finish();

						if active.save_hash == current_hash {
							None
						} else {
							Some(Message::Save)
						}
					}),
					button("Save As").on_press(Message::SaveAs),
				]
				.spacing(2),
				row![
					button("Assemble").on_press(Message::Assemble),
					button("Run").on_press_maybe(if self.tabs[self.active_tab].emulator.is_some() {
						Some(Message::Run)
					} else {
						None
					}),
					button("Step").on_press_maybe(if self.tabs[self.active_tab].emulator.is_some() {
						Some(Message::Step)
					} else {
						None
					}),
				]
				.spacing(2)
			]
			.spacing(8)
			.align_y(Vertical::Center),
		)
		.padding(6)
		.width(Length::Fill)
		.height(Length::FillPortion(6))
		.into()
	}

	pub fn context_bar(&self) -> iced::Element<Message> {
		column![
			row([("Edit", Page::Editor), ("Execute", Page::Execute)]
				.into_iter()
				.map(|(name, page)| button(text(name).size(10))
					.on_press_maybe(if self.current_page == page {
						None
					} else {
						Some(Message::SwitchPage(page))
					})
					.into()))
			.clip(true),
			horizontal_rule(5)
		]
		.spacing(0)
		.into()
	}

	pub fn editor_tabs(&self) -> iced::Element<Message> {
		row(self.tabs.iter().enumerate().map(|(i, tab)| {
			let is_active = self.active_tab == i;

			button(text(&tab.name).size(10))
				.on_press_maybe(if is_active { None } else { Some(Message::SwitchTab(i)) })
				.padding(Padding::default().left(6).right(6).top(2).bottom(2))
				.into()
		}))
		.into()
	}

	pub fn editor_text_area(&self) -> iced::Element<Message> {
		text_editor(&self.tabs[self.active_tab].content)
			.key_binding(|evt| match &evt.key {
				iced::keyboard::key::Key::Named(iced::keyboard::key::Named::Tab) => {
					Some(iced::widget::text_editor::Binding::Sequence(vec![
						iced::widget::text_editor::Binding::Insert(' '),
						iced::widget::text_editor::Binding::Insert(' '),
						iced::widget::text_editor::Binding::Insert(' '),
						iced::widget::text_editor::Binding::Insert(' '),
					]))
				}
				_ => iced::widget::text_editor::Binding::from_key_press(evt),
			})
			.on_action(Message::EditorAction)
			.height(Length::FillPortion(95))
			.highlight("javascript", iced::highlighter::Theme::Base16Mocha)
			.font(iced::Font::MONOSPACE)
			.placeholder("// Some assembly code")
			.into()
	}

	pub fn editor(&self) -> iced::Element<Message> {
		column![self.editor_tabs(), self.editor_text_area()]
			.width(Length::Fill)
			.height(Length::FillPortion(80))
			.into()
	}

	pub fn text_segment_view(&self) -> iced::Element<Message> {
		text("TODO: Text segment view").height(Length::Fill).into()
	}

	pub fn data_segment_view(&self) -> iced::Element<Message> {
		text("TODO: Data segment view").height(Length::Fill).into()
	}

	pub fn execute(&self) -> iced::Element<Message> {
		column![self.text_segment_view(), self.data_segment_view()]
			.width(Length::Fill)
			.height(Length::FillPortion(80))
			.spacing(8)
			.into()
	}

	pub fn console(&self) -> iced::Element<Message> {
		text_editor(&self.console_content)
			.height(Length::FillPortion(90))
			.padding(2)
			.on_action(Message::ConsoleAction)
			.into()
	}

	pub fn console_toolbar(&self) -> iced::Element<Message> {
		row![
			button(text("Clear").size(10).center())
				.padding(0)
				.width(40)
				.on_press(Message::ConsoleClear),
			button(text("Copy").size(10).center())
				.padding(0)
				.width(40)
				.on_press(Message::ConsoleCopy),
		]
		.spacing(4)
		.align_y(Vertical::Center)
		.height(Length::FillPortion(10))
		.into()
	}

	pub fn bottom_left_panel(&self) -> iced::Element<Message> {
		column![self.console_toolbar(), self.console()]
			.height(Length::FillPortion(16))
			.into()
	}

	pub fn left_panel(&self) -> iced::Element<Message> {
		let page = match self.current_page {
			Page::Editor => self.editor(),
			Page::Execute => self.execute(),
		};

		column![self.context_bar(), page, self.bottom_left_panel()]
			.spacing(4)
			.width(Length::FillPortion(80))
			.into()
	}

	pub fn registers_view(&self) -> iced::Element<Message> {
		let active = &self.tabs[self.active_tab];

		let mut registers = vec![];

		if let Some(emu) = &active.emulator {
			registers.extend(
				emu.registers()
					.iter()
					.enumerate()
					.map(|(i, val)| (format!("x{i}"), *val)),
			);

			registers.push(("PC".to_string(), emu.pc() as i32));
		}

		let reg_size = 14;
		let reg_count = 33;
		let padding = 4;

		container(
			column(registers.into_iter().map(|(name, val)| {
				row![
					text(name).size(13),
					text(val).width(Length::Fill).size(13).align_x(iced::Alignment::End),
				]
				.height(reg_size)
				.into()
			}))
			.padding(padding),
		)
		.width(Length::Fill)
		.height(reg_size * reg_count + padding * 2)
		.style(|_| {
			iced::widget::container::Style::default()
				.border(iced::border::color(Color::WHITE).rounded(2).width(1))
				.color(Color::WHITE)
		})
		.into()
	}

	pub fn right_panel(&self) -> iced::Element<Message> {
		column![self.registers_view()]
			.padding(4)
			.width(Length::FillPortion(20))
			.height(Length::Fill)
			.into()
	}

	pub fn body(&self) -> iced::Element<Message> {
		row![self.left_panel(), self.right_panel()]
			.height(Length::FillPortion(95))
			.padding(Padding::default().left(5).right(5).bottom(5))
			.spacing(8)
			.into()
	}

	pub fn view(&self) -> iced::Element<Message> {
		container(column![self.toolbar(), self.body()]).into()
	}
}

fn main() {
	iced::run(App::get_title, App::update, App::view).unwrap();
}
