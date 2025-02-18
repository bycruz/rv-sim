use rv_sim::Emulator;

#[test]
fn test_ebreak() {
	let mut text = vec![];
	text.extend(dasm::tier::raw::rv32::ebreak().to_le_bytes());

	let called = std::cell::RefCell::new(false);

	let mut e = Emulator::new();
	e.set_memory(text);
	e.set_trap_handler(|e| {
		assert_eq!(e.mcause_type(), rv_sim::MCauseType::Exception);
		assert_eq!(e.mcause_userdata(), 3);

		*called.borrow_mut() = true;
	});
	e.step().unwrap();

	assert!(*called.borrow());
}
