use crate::parser::Node;

#[derive(Debug, thiserror::Error)]
pub enum AssemblyError<'a> {
	#[error("No .asciz allowed in .text section")]
	NoAscizInText,
	#[error("No .ascii allowed in .text section")]
	NoAsciiInText,
	#[error("No .byte allowed in .text section")]
	NoByteInText,
	#[error("No .half allowed in .text section")]
	NoHalfInText,
	#[error("No .word allowed in .text section")]
	NoWordInText,
	#[error("Label {} not found", String::from_utf8_lossy(.0))]
	MissingLabel(&'a [u8]),
}

#[derive(Debug, PartialEq)]
enum Section {
	Text,
	Data,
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

fn align_to_4(data: &mut Vec<u8>) {
	while data.len() % 4 != 0 {
		data.push(0);
	}
}

pub fn assemble<'a>(nodes: &'a [Node<'a>]) -> Result<Vec<u8>, AssemblyError<'a>> {
	let mut mem = vec![0; 0x10000];

	// let mut text = &mut mem[0..0x1000];
	// let mut data = &mut mem[0x1000..];
	let mut text = vec![];
	let mut data = vec![];

	use std::io::Write;

	let (t, d) = mem.split_at_mut(0x1000);

	let mut text_cursor = std::io::Cursor::new(&mut mem[..0x1000]);
	text_cursor.set_position(0);

	let mut data_cursor = std::io::Cursor::new(&mut mem[0x1000..]);
	data_cursor.set_position(0x1000);

	text_cursor.write(b"hello");

	let mut section = Section::Text;

	// Store labels to resolve branches
	let mut labels = std::collections::HashMap::new();

	// Store labels that will be exposed to the linker
	let mut globals = std::collections::HashMap::new();

	for node in nodes {
		match node {
			Node::Data => section = Section::Data,
			Node::Text => section = Section::Text,
			Node::Label(name) => {
				labels.insert(*name, text.len() / 4);
			}

			Node::Global(name) => {
				globals.insert(*name, text.len() / 4);
			}

			Node::Asciz(_) if section == Section::Text => return Err(AssemblyError::NoAscizInText),
			Node::Asciz(s) => {
				data.extend(*s);
				align_to_4(&mut data);
			}

			Node::Ascii(_) if section == Section::Text => return Err(AssemblyError::NoAsciiInText),
			Node::Ascii(s) => {
				data.extend(*s);
				align_to_4(&mut data);
			}

			Node::Byte(_) if section == Section::Text => return Err(AssemblyError::NoByteInText),
			Node::Byte(b) => {
				data.extend(b);
				align_to_4(&mut data);
			}

			Node::Half(_) if section == Section::Text => return Err(AssemblyError::NoHalfInText),
			Node::Half(h) => {
				data.extend(h.iter().flat_map(|x| x.to_le_bytes()));
				align_to_4(&mut data);
			}

			Node::Word(_) if section == Section::Text => return Err(AssemblyError::NoWordInText),
			Node::Word(w) => {
				data.extend(w.iter().flat_map(|x| x.to_le_bytes()));
				align_to_4(&mut data);
			}

			Node::Addi { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::addi(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Add { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::add(*rd, *rs1, *rs2).to_le_bytes()),
			Node::Sub { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::sub(*rd, *rs1, *rs2).to_le_bytes()),
			Node::And { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::and(*rd, *rs1, *rs2).to_le_bytes()),
			Node::Or { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::or(*rd, *rs1, *rs2).to_le_bytes()),
			Node::Xor { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::xor(*rd, *rs1, *rs2).to_le_bytes()),
			Node::Sll { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::sll(*rd, *rs1, *rs2).to_le_bytes()),
			Node::Srl { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::srl(*rd, *rs1, *rs2).to_le_bytes()),
			Node::Sra { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::sra(*rd, *rs1, *rs2).to_le_bytes()),
			Node::Slt { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::slt(*rd, *rs1, *rs2).to_le_bytes()),
			Node::Sltu { rd, rs1, rs2 } => text.extend(dasm::tier::raw::rv32::sltu(*rd, *rs1, *rs2).to_le_bytes()),
			Node::Andi { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::andi(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Ori { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::ori(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Xori { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::xori(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Slli { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::slli(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Srli { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::srli(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Srai { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::srai(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Slti { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::slti(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Sltiu { rd, rs1, imm } => {
				text.extend(dasm::tier::raw::rv32::sltiu(*rd, *rs1, *imm as _).to_le_bytes())
			}

			Node::Bne { label, .. }
			| Node::Bnez { label, .. }
			| Node::Bgez { label, .. }
			| Node::Bgeu { label, .. }
			| Node::Bge { label, .. }
			| Node::Beqz { label, .. }
			| Node::Beq { label, .. }
			| Node::Blt { label, .. }
			| Node::Bltz { label, .. }
			| Node::Bltu { label, .. }
			| Node::Jal { label, .. }
			| Node::Jalr { label, .. }
			| Node::La { label, .. } => {
				// TODO: Not quite right, what if there's a data section?
				let section = if section == Section::Text { &text } else { &data };

				let current = (section.len() / 4) as i32;
				let absolute = *labels.get(label).ok_or(AssemblyError::MissingLabel(*label))? as i32;
				let offset = (absolute - current - 1) * 2;

				match node {
					Node::La { rd, .. } => {
						let absolute_bytes = absolute * 4;
						text.extend(dasm::tier::raw::rv32::lui(*rd, (absolute_bytes >> 12) as _).to_le_bytes());
						text.extend(dasm::tier::raw::rv32::addi(*rd, *rd, (absolute_bytes & 0xFFF) as _).to_le_bytes());
					}

					_ => {
						let instr = match node {
							Node::Bne { rs1, rs2, .. } => dasm::tier::raw::rv32::bne(*rs1, *rs2, i12!(offset)),
							Node::Bnez { rs1, .. } => dasm::tier::raw::rv32::bne(*rs1, 0, i12!(offset)),

							Node::Bgez { rs1, .. } => dasm::tier::raw::rv32::bge(*rs1, 0, i12!(offset)),
							Node::Bgeu { rs1, rs2, .. } => dasm::tier::raw::rv32::bgeu(*rs1, *rs2, i12!(offset)),
							Node::Bge { rs1, rs2, .. } => dasm::tier::raw::rv32::bge(*rs1, *rs2, i12!(offset)),

							Node::Beqz { rs1, .. } => dasm::tier::raw::rv32::beq(*rs1, 0, i12!(offset)),
							Node::Beq { rs1, rs2, .. } => dasm::tier::raw::rv32::beq(*rs1, *rs2, i12!(offset)),

							Node::Blt { rs1, rs2, .. } => dasm::tier::raw::rv32::blt(*rs1, *rs2, i12!(offset)),
							Node::Bltz { rs1, .. } => dasm::tier::raw::rv32::blt(*rs1, 0, i12!(offset)),
							Node::Bltu { rs1, rs2, .. } => dasm::tier::raw::rv32::bltu(*rs1, *rs2, i12!(offset)),

							Node::Jal { rd, .. } => dasm::tier::raw::rv32::jal(*rd, i20!(offset)),
							Node::Jalr { rd, rs1, .. } => dasm::tier::raw::rv32::jalr(*rd, *rs1, i12!(offset)),

							_ => unreachable!(),
						};

						text.extend(instr.to_le_bytes());
					}
				}
			}

			Node::Lb { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::lb(*rd, *rs1, i12!(*imm)).to_le_bytes()),
			Node::Lh { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::lh(*rd, *rs1, i12!(*imm)).to_le_bytes()),
			Node::Lw { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::lw(*rd, *rs1, i12!(*imm)).to_le_bytes()),

			Node::Sb { rs1, rs2, imm } => text.extend(dasm::tier::raw::rv32::sb(*rs1, *rs2, i12!(*imm)).to_le_bytes()),
			Node::Sh { rs1, rs2, imm } => text.extend(dasm::tier::raw::rv32::sh(*rs1, *rs2, i12!(*imm)).to_le_bytes()),
			Node::Sw { rs1, rs2, imm } => text.extend(dasm::tier::raw::rv32::sw(*rs1, *rs2, i12!(*imm)).to_le_bytes()),

			// Pseudo instructions
			Node::Li { rd, imm } => {
				if *imm > 2i32.pow(12) {
					// TODO: Check this
					text.extend(dasm::tier::raw::rv32::lui(*rd, (*imm >> 12) as _).to_le_bytes());
					text.extend(dasm::tier::raw::rv32::addi(*rd, *rd, (*imm & 0xFFF) as _).to_le_bytes());
				} else {
					text.extend(dasm::tier::raw::rv32::addi(*rd, 0, *imm as _).to_le_bytes());
				}
			}

			// Misc
			Node::Ecall => text.extend(dasm::tier::raw::rv32::ecall().to_le_bytes()),
		}
	}

	text.extend(data);
	Ok(text)
}
