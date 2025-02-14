use rv_sim_asm::{assembler::assemble, parser::Node};

#[test]
fn test_assemble_li() {
	let nodes = vec![Node::Li { reg: 31, imm: 123 }];

	let bytes = assemble(&nodes).unwrap();
	assert_eq!(bytes, dasm::tier::raw::rv32::addi(31, 0, 123).to_le_bytes());
}

#[test]
fn test_assemble_unknown_label() {
	let nodes = vec![Node::Beqz { rs1: 31, label: b"foo" }];

	let err = assemble(&nodes);
	assert_eq!(err.unwrap_err().to_string(), "Label foo not found");
}

#[test]
fn test_assemble_data() {
	let data = vec![1, 2, 3];

	let nodes = vec![Node::Data, Node::Byte(data.clone())];

	let bytes = assemble(&nodes).unwrap();
	assert_eq!(bytes, data);
}

#[test]
fn test_assemble_data_and_text() {
	// .text section should be hoisted to the top of the binary despite ordering.
	let data = vec![1, 2, 3];

	let nodes = vec![Node::Data, Node::Byte(data.clone()), Node::Text, Node::Addi {
		rd: 31,
		rs1: 0,
		imm: 123,
	}];

	let bytes = assemble(&nodes).unwrap();
	assert_eq!(
		bytes,
		[dasm::tier::raw::rv32::addi(31, 0, 123).to_le_bytes().to_vec(), data].concat()
	);
}

macro_rules! i20 {
	($imm:expr) => {{
		let val = $imm as i32 as u32;
		(val & 0b01111111111111111111111111111111) | ((val & 0b10000000000000000000000000000000) >> 12)
	}};
}

macro_rules! i12 {
	($imm:expr) => {{
		let val = $imm as i16 as u16;
		(val & 0b011111111111) | ((val & 0b1000000000000000) >> 4)
	}};
}

#[test]
fn test_assemble_label() {
	let nodes = vec![
		Node::Label(b"foo"),
		Node::Addi { rd: 0, rs1: 0, imm: 0 },
		Node::Addi { rd: 0, rs1: 0, imm: 0 },
		Node::Beqz { rs1: 0, label: b"foo" },
	];

	let bytes = assemble(&nodes).unwrap();

	assert_eq!(
		bytes,
		[
			dasm::tier::raw::rv32::addi(0, 0, 0).to_le_bytes(),
			dasm::tier::raw::rv32::addi(0, 0, 0).to_le_bytes(),
			dasm::tier::raw::rv32::beq(0, 0, i12!(-6)).to_le_bytes()
		]
		.concat()
	);
}
