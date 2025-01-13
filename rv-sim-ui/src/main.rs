#[derive(Default)]
struct App {

}

#[derive(Debug)]
enum Message {

}

impl App {
	pub fn update(&mut self, _message: Message) {

	}

	pub fn view(&self) -> iced::Element<Message> {
		iced::widget::column![
			"Test"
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