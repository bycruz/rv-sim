use iced::{widget::{button, column, row, text_editor}, Length};

#[derive(Default)]
struct Tab {
	name: String,
	path: Option<std::path::PathBuf>,
	content: iced::widget::text_editor::Content
}

struct App {
	tabs: Vec<Tab>,
	active_tab: usize
}

impl Default for App {
	fn default() -> Self {
		Self {
			tabs: vec![
				Tab {
					name: "main.asm".to_string(),
					path: None,
					content: iced::widget::text_editor::Content::new()
				}
			],
			active_tab: 0
		}
	}
}



#[derive(Debug, Clone)]
enum Message {

}

impl App {
	pub fn update(&mut self, _message: Message) {

	}

	pub fn toolbar(&self) -> iced::Element<Message> {
		row![
			row![
				button("New"),
				button("Open")
			],
			row![
				button("Assemble"),
				button("Run"),
				button("Step")
			]
		].into()
	}

	pub fn editor_context_bar(&self) -> iced::Element<Message> {
		row![
			button("Edit"),
			button("Execute")
		].into()
	}

	pub fn editor_tabs(&self) -> iced::Element<Message> {
		row![
			button("tab1"),
			button("tab2"),
		].into()
	}

	pub fn editor_text_area(&self) -> iced::Element<Message> {
		text_editor(&self.tabs[self.active_tab].content).into()
	}

	pub fn editor_main(&self) -> iced::Element<Message> {
		column![
			self.editor_tabs(),
			self.editor_text_area()
		].height(Length::FillPortion(2)).into()
	}

	pub fn editor(&self) -> iced::Element<Message> {
		column![
			self.editor_context_bar(),
			self.editor_main()
		].into()
	}

	pub fn bottom_left_panel(&self) -> iced::Element<Message> {
		column![
			"Console here..."
		].into()
	}

	pub fn left_panel(&self) -> iced::Element<Message> {
		column![
			self.editor(),
			self.bottom_left_panel()
		].into()
	}

	pub fn right_panel(&self) -> iced::Element<Message> {
		column![
			"Registers here...",
			"Memory here..."
		].into()
	}

	pub fn body(&self) -> iced::Element<Message> {
		row![
			self.left_panel(),
			self.right_panel()
		].into()
	}

	pub fn view(&self) -> iced::Element<Message> {
		column![
			self.toolbar(),
			self.body()
		].into()
	}
}

fn main() {
	let t0 = 5;

	let mut mem = vec![];
	mem.extend(dasm::tier::raw::rv32::addi(t0, t0, 10).to_le_bytes());
	mem.extend(dasm::tier::raw::rv32::add(t0, t0, t0).to_le_bytes());
	mem.extend(dasm::tier::raw::rv32::addi(t0, t0, 10).to_le_bytes());
	mem.extend(dasm::tier::raw::rv32::addi(t0, t0, 10).to_le_bytes());

	let mut emu = rv_sim::Emulator::new();
	emu.memory = mem;
	emu.step();
	emu.step();
	emu.step();
	emu.undo();
	emu.undo();
	emu.step();
	emu.step();
	emu.step();

	println!("{}", emu.registers[t0 as usize]);

	iced::run("rv-sim", App::update, App::view).unwrap();
}