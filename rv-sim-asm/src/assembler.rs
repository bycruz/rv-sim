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

pub fn assemble<'a>(nodes: &'a [Node<'a>]) -> Result<Vec<u8>, AssemblyError<'a>> {
	let mut text: Vec<u8> = vec![];
	let mut data: Vec<u8> = vec![];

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
			Node::Asciz(s) => data.extend(*s),

			Node::Ascii(_) if section == Section::Text => return Err(AssemblyError::NoAsciiInText),
			Node::Ascii(s) => data.extend(*s),

			Node::Byte(_) if section == Section::Text => return Err(AssemblyError::NoByteInText),
			Node::Byte(b) => data.extend(b),

			Node::Half(_) if section == Section::Text => return Err(AssemblyError::NoHalfInText),
			Node::Half(h) => data.extend(h.iter().flat_map(|x| x.to_le_bytes())),

			Node::Word(_) if section == Section::Text => return Err(AssemblyError::NoWordInText),
			Node::Word(w) => data.extend(w.iter().flat_map(|x| x.to_le_bytes())),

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
			| Node::Jalr { label, .. } => {
				// TODO: Not quite right, also something needs to be done in dasm.
				let current = (text.len() / 4) as i32;
				let absolute = *labels.get(label).ok_or(AssemblyError::MissingLabel(*label))? as i32;
				let offset = current - absolute;

				let instr = match node {
					Node::Bne { rs1, rs2, .. } => dasm::tier::raw::rv32::bne(*rs1, *rs2, offset as _),
					Node::Bnez { rs1, .. } => dasm::tier::raw::rv32::bne(*rs1, 0, offset as _),

					Node::Bgez { rs1, .. } => dasm::tier::raw::rv32::bge(*rs1, 0, offset as _),
					Node::Bgeu { rs1, rs2, .. } => dasm::tier::raw::rv32::bgeu(*rs1, *rs2, offset as _),
					Node::Bge { rs1, rs2, .. } => dasm::tier::raw::rv32::bge(*rs1, *rs2, offset as _),

					Node::Beqz { rs1, .. } => dasm::tier::raw::rv32::beq(*rs1, 0, offset as _),
					Node::Beq { rs1, rs2, .. } => dasm::tier::raw::rv32::beq(*rs1, *rs2, offset as _),

					Node::Blt { rs1, rs2, .. } => dasm::tier::raw::rv32::blt(*rs1, *rs2, offset as _),
					Node::Bltz { rs1, .. } => dasm::tier::raw::rv32::blt(*rs1, 0, offset as _),
					Node::Bltu { rs1, rs2, .. } => dasm::tier::raw::rv32::bltu(*rs1, *rs2, offset as _),

					Node::Jal { rd, .. } => dasm::tier::raw::rv32::jal(*rd, offset as _),
					Node::Jalr { rd, rs1, .. } => dasm::tier::raw::rv32::jalr(*rd, *rs1, offset as _),

					_ => unreachable!(),
				};

				text.extend(instr.to_le_bytes());
			}

			Node::Lb { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::lb(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Lh { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::lh(*rd, *rs1, *imm as _).to_le_bytes()),
			Node::Lw { rd, rs1, imm } => text.extend(dasm::tier::raw::rv32::lw(*rd, *rs1, *imm as _).to_le_bytes()),

			Node::Sb { rs1, rs2, imm } => text.extend(dasm::tier::raw::rv32::sb(*rs1, *rs2, *imm as _).to_le_bytes()),
			Node::Sh { rs1, rs2, imm } => text.extend(dasm::tier::raw::rv32::sh(*rs1, *rs2, *imm as _).to_le_bytes()),
			Node::Sw { rs1, rs2, imm } => text.extend(dasm::tier::raw::rv32::sw(*rs1, *rs2, *imm as _).to_le_bytes()),

			// Pseudo instructions
			Node::Li { reg, imm } => {
				if *imm > 2i32.pow(12) {
					// TODO: Check this
					text.extend(dasm::tier::raw::rv32::lui(*reg, (*imm >> 12) as _).to_le_bytes());
					text.extend(dasm::tier::raw::rv32::addi(*reg, *reg, (*imm & 0xFFF) as _).to_le_bytes());
				} else {
					text.extend(dasm::tier::raw::rv32::addi(*reg, 0, *imm as _).to_le_bytes());
				}
			} // other => todo!("{other:#?}"),
		}
	}

	text.extend(data);
	Ok(text)
}
