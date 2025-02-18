use crate::tokenizer::Token;

#[derive(Debug, PartialEq)]
pub enum Node<'a> {
	Data,
	Text,
	Asciz(&'a [u8]),
	Ascii(&'a [u8]),
	Word(Vec<i64>),
	Byte(Vec<u8>),
	Half(Vec<u16>),
	Global(&'a [u8]),
	Label(&'a [u8]),
	ClearLocalLabels,

	// Load/Store
	Lb { rd: u8, rs1: u8, imm: i32 },
	Lh { rd: u8, rs1: u8, imm: i32 },
	Lw { rd: u8, rs1: u8, imm: i32 },
	Sb { rs1: u8, rs2: u8, imm: i32 },
	Sh { rs1: u8, rs2: u8, imm: i32 },
	Sw { rs1: u8, rs2: u8, imm: i32 },

	// Arithmetic
	Li { rd: u8, imm: i32 },
	La { rd: u8, label: &'a [u8] },
	Add { rd: u8, rs1: u8, rs2: u8 },
	Sub { rd: u8, rs1: u8, rs2: u8 },
	Addi { rd: u8, rs1: u8, imm: i32 },

	// Logical
	And { rd: u8, rs1: u8, rs2: u8 },
	Or { rd: u8, rs1: u8, rs2: u8 },
	Xor { rd: u8, rs1: u8, rs2: u8 },
	Andi { rd: u8, rs1: u8, imm: i32 },
	Ori { rd: u8, rs1: u8, imm: i32 },
	Xori { rd: u8, rs1: u8, imm: i32 },

	// Shifts
	Sll { rd: u8, rs1: u8, rs2: u8 },
	Srl { rd: u8, rs1: u8, rs2: u8 },
	Sra { rd: u8, rs1: u8, rs2: u8 },
	Slli { rd: u8, rs1: u8, imm: u32 },
	Srli { rd: u8, rs1: u8, imm: u32 },
	Srai { rd: u8, rs1: u8, imm: u32 },

	// Compare
	Slt { rd: u8, rs1: u8, rs2: u8 },
	Sltu { rd: u8, rs1: u8, rs2: u8 },
	Slti { rd: u8, rs1: u8, imm: i32 },
	Sltiu { rd: u8, rs1: u8, imm: i32 },

	// Branches
	Beq { rs1: u8, rs2: u8, label: &'a [u8] },
	Beqz { rs1: u8, label: &'a [u8] },
	Bne { rs1: u8, rs2: u8, label: &'a [u8] },
	Bnez { rs1: u8, label: &'a [u8] },
	Blt { rs1: u8, rs2: u8, label: &'a [u8] },
	Bltz { rs1: u8, label: &'a [u8] },
	Bge { rs1: u8, rs2: u8, label: &'a [u8] },
	Bgez { rs1: u8, label: &'a [u8] },
	Bltu { rs1: u8, rs2: u8, label: &'a [u8] },
	Bgeu { rs1: u8, rs2: u8, label: &'a [u8] },

	// Jump
	Jal { rd: u8, label: &'a [u8] },
	Jalr { rd: u8, rs1: u8, label: &'a [u8] },

	// Misc
	Ecall,
	Ebreak,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError<'a> {
	#[error("Unexpected token at {0}")]
	Unexpected(usize),

	#[error("Unknown directive: {}", String::from_utf8_lossy(.0))]
	UnknownDirective(&'a [u8]),

	#[error("Unknown instruction: {}", String::from_utf8_lossy(.0))]
	UnknownInstruction(&'a [u8]),

	#[error("Expected register at {0}")]
	ExpectedRegister(usize),

	#[error("Expected immediate at {0}")]
	ExpectedImmediate(usize),

	#[error("Expected comma at {0}")]
	ExpectedComma(usize),

	#[error("Expected string at {0}")]
	ExpectedString(usize),

	#[error("Expected identifier at {0}")]
	ExpectedIdent(usize),

	#[error("Expected left parenthesis at {0}")]
	ExpectedLParen(usize),

	#[error("Expected right parenthesis at {0}")]
	ExpectedRParen(usize),

	#[error("Data must fit in a byte at {0}")]
	ExpectedByte(usize),

	#[error("Data must fit in a half at {0}")]
	ExpectedHalf(usize),
}

#[rustfmt::skip]
const REGISTERS: &[(&[u8], u8)] = &[
	(b"x0", 0),
	(b"x1", 1),
	(b"x2", 2),
	(b"x3", 3),
	(b"x4", 4),
	(b"x5", 5), (b"t0", 5),
	(b"x6", 6), (b"t1", 6),
	(b"x7", 7), (b"t2", 7),
	(b"x8", 8),
	(b"x9", 9), (b"s1", 9),
	(b"x10", 10), (b"a0", 10),
	(b"x11", 11), (b"a1", 11),
	(b"x12", 12), (b"a2", 12),
	(b"x13", 13), (b"a3", 13),
	(b"x14", 14), (b"a4", 14),
	(b"x15", 15), (b"a5", 15),
	(b"x16", 16), (b"a6", 16),
	(b"x17", 17), (b"a7", 17),
	(b"x18", 18), (b"s2", 18),
	(b"x19", 19), (b"s3", 19),
	(b"x20", 20), (b"s4", 20),
	(b"x21", 21), (b"s5", 21),
	(b"x22", 22), (b"s6", 22),
	(b"x23", 23), (b"s7", 23),
	(b"x24", 24), (b"s8", 24),
	(b"x25", 25), (b"s9", 25),
	(b"x26", 26), (b"s10", 26),
	(b"x27", 27), (b"s11", 27),
	(b"x28", 28), (b"t3", 28),
	(b"x29", 29), (b"t4", 29),
	(b"x30", 30), (b"t5", 30),
	(b"x31", 31), (b"t6", 31),
];

pub fn parse<'a>(tokens: &'a [Token]) -> Result<Vec<Node<'a>>, ParseError<'a>> {
	let len = tokens.len();

	let mut ptr = 0;
	let mut out = vec![];

	let ident = |ptr: &mut usize| match tokens.get(*ptr) {
		Some(Token::Ident(i)) => {
			*ptr += 1;
			Some(*i)
		}
		_ => None,
	};

	let number = |ptr: &mut usize| match tokens.get(*ptr) {
		Some(Token::Number(n)) => {
			*ptr += 1;
			Some(*n)
		}
		_ => None,
	};

	let string = |ptr: &mut usize| match tokens.get(*ptr) {
		Some(Token::String(s)) => {
			*ptr += 1;
			Some(*s)
		}
		_ => None,
	};

	let directive = |ptr: &mut usize| match tokens.get(*ptr) {
		Some(Token::Directive(d)) => {
			*ptr += 1;
			Some(*d)
		}
		_ => None,
	};

	let label = |ptr: &mut usize| match tokens.get(*ptr) {
		Some(Token::Label(l)) => {
			*ptr += 1;
			Some(*l)
		}
		_ => None,
	};

	let register = |ptr: &mut usize| match tokens.get(*ptr) {
		Some(Token::Ident(i)) => {
			if let Some((_, reg_num)) = REGISTERS.iter().find(|(name, _)| *name == *i) {
				*ptr += 1;
				Some(*reg_num)
			} else {
				None
			}
		}
		_ => None,
	};

	let comma = |ptr: &mut usize| match &tokens.get(*ptr) {
		Some(Token::Comma) => {
			*ptr += 1;
			Some(())
		}
		_ => None,
	};

	let lparen = |ptr: &mut usize| match &tokens.get(*ptr) {
		Some(Token::LParen) => {
			*ptr += 1;
			Some(())
		}
		_ => None,
	};

	let rparen = |ptr: &mut usize| match &tokens.get(*ptr) {
		Some(Token::RParen) => {
			*ptr += 1;
			Some(())
		}
		_ => None,
	};

	let mut labels = vec![];

	while ptr < len {
		if let Some(d) = directive(&mut ptr) {
			let node = match d {
				b"data" => Node::Data,
				b"text" => Node::Text,
				b"asciz" => Node::Asciz(string(&mut ptr).ok_or(ParseError::ExpectedString(ptr))?),
				b"ascii" => Node::Ascii(string(&mut ptr).ok_or(ParseError::ExpectedString(ptr))?),

				b"word" => {
					let mut words = vec![];

					while ptr < len {
						if let Some(n) = number(&mut ptr) {
							words.push(n as i64);
						} else {
							break;
						}
					}

					Node::Word(words)
				}

				b"byte" => {
					let mut bytes = vec![];

					while ptr < len {
						if let Some(Token::Number(n)) = tokens.get(ptr) {
							bytes.push((*n).try_into().map_err(|_| ParseError::ExpectedByte(ptr))?);
							ptr += 1;
						} else {
							break;
						}
					}

					Node::Byte(bytes)
				}

				b"half" => {
					let mut halfs = vec![];

					while ptr < len {
						if let Some(Token::Number(n)) = tokens.get(ptr) {
							halfs.push((*n).try_into().map_err(|_| ParseError::ExpectedHalf(ptr))?);
							ptr += 1;
						} else {
							break;
						}
					}

					Node::Half(halfs)
				}

				b"global" | b"globl" => {
					let Some(i) = ident(&mut ptr) else {
						return Err(ParseError::ExpectedIdent(ptr));
					};

					Node::Global(i)
				}

				b"rvsim_clear_local_labels" => Node::ClearLocalLabels,

				_ => return Err(ParseError::UnknownDirective(d)),
			};

			out.push(node);
			continue;
		}

		if let Some(i) = label(&mut ptr) {
			labels.push((i, out.len()));
			out.push(Node::Label(i));
			continue;
		}

		if let Some(id) = ident(&mut ptr) {
			let instr = match id {
				b"li" => {
					let Some(rd) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(imm) = number(&mut ptr) else {
						return Err(ParseError::ExpectedImmediate(ptr));
					};

					Node::Li { rd, imm: imm as _ }
				}

				b"la" => {
					let Some(rd) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(label) = ident(&mut ptr) else {
						return Err(ParseError::ExpectedIdent(ptr));
					};

					Node::La { rd, label }
				}

				b"mv" => {
					let Some(rd) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(rs1) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};

					Node::Add { rd, rs1, rs2: 0 }
				}

				#[rustfmt::skip]
				b"sb" | b"sh" | b"sw" => {
					let Some(rs1) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(rs2) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(imm) = number(&mut ptr) else {
						return Err(ParseError::ExpectedImmediate(ptr));
					};

					match id {
						b"sb" => Node::Sb { rs1, rs2, imm: imm as _ },
						b"sh" => Node::Sh { rs1, rs2, imm: imm as _ },
						b"sw" => Node::Sw { rs1, rs2, imm: imm as _ },
						_ => unreachable!(),
					}
				}

				#[rustfmt::skip]
				b"lb" | b"lh" | b"lw" => {
					let Some(rd) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(imm) = number(&mut ptr) else {
						return Err(ParseError::ExpectedImmediate(ptr));
					};
					let Some(_) = lparen(&mut ptr) else {
						return Err(ParseError::ExpectedLParen(ptr));
					};
					let Some(rs1) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = rparen(&mut ptr) else {
						return Err(ParseError::ExpectedRParen(ptr));
					};

					match id {
						b"lb" => Node::Lb { rd, rs1, imm: imm as _ },
						b"lh" => Node::Lh { rd, rs1, imm: imm as _ },
						b"lw" => Node::Lw { rd, rs1, imm: imm as _ },
						_ => unreachable!(),
					}
				}

				#[rustfmt::skip]
				b"add" | b"sub" | b"and" | b"or" | b"xor" | b"sll" | b"srl" | b"sra" | b"slt" | b"sltu" => {
					let Some(rd) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(rs1) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(rs2) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};

					match id {
						b"add" => Node::Add { rd, rs1, rs2 },
						b"sub" => Node::Sub { rd, rs1, rs2 },
						b"and" => Node::And { rd, rs1, rs2 },
						b"or" => Node::Or { rd, rs1, rs2 },
						b"xor" => Node::Xor { rd, rs1, rs2 },
						b"sll" => Node::Sll { rd, rs1, rs2 },
						b"srl" => Node::Srl { rd, rs1, rs2 },
						b"sra" => Node::Sra { rd, rs1, rs2 },
						b"slt" => Node::Slt { rd, rs1, rs2 },
						b"sltu" => Node::Sltu { rd, rs1, rs2 },
						_ => unreachable!(),
					}
				}

				#[rustfmt::skip]
				b"addi" | b"andi" | b"ori" | b"xori" | b"slli" | b"srli" | b"srai" | b"slti" | b"sltiu" => {
					let Some(rd) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(rs1) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(imm) = number(&mut ptr) else {
						return Err(ParseError::ExpectedImmediate(ptr));
					};

					match id {
						b"addi" => Node::Addi { rd, rs1, imm: imm as _ },
						b"andi" => Node::Andi { rd, rs1, imm: imm as _ },
						b"ori" => Node::Ori { rd, rs1, imm: imm as _ },
						b"xori" => Node::Xori { rd, rs1, imm: imm as _ },
						b"slli" => Node::Slli { rd, rs1, imm: imm as u32 },
						b"srli" => Node::Srli { rd, rs1, imm: imm as u32 },
						b"srai" => Node::Srai { rd, rs1, imm: imm as u32 },
						b"slti" => Node::Slti { rd, rs1, imm: imm as _ },
						b"sltiu" => Node::Sltiu { rd, rs1, imm: imm as _ },
						_ => unreachable!(),
					}
				}

				#[rustfmt::skip]
				b"beqz" | b"bnez" | b"bltz" | b"bgez" => {
					let Some(rs1) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(label) = ident(&mut ptr) else {
						return Err(ParseError::ExpectedIdent(ptr));
					};

					match id {
						b"beqz" => Node::Beqz { rs1, label },
						b"bnez" => Node::Bnez { rs1, label },
						b"bltz" => Node::Bltz { rs1, label },
						b"bgez" => Node::Bgez { rs1, label },
						_ => unreachable!(),
					}
				}

				#[rustfmt::skip]
				b"beq" | b"bne" | b"blt" | b"bge" | b"bltu" | b"bgeu" => {
					let Some(rs1) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(rs2) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(label) = ident(&mut ptr) else {
						return Err(ParseError::ExpectedIdent(ptr));
					};

					match id {
						b"beq" => Node::Beq { rs1, rs2, label },
						b"bne" => Node::Bne { rs1, rs2, label },
						b"blt" => Node::Blt { rs1, rs2, label },
						b"bge" => Node::Bge { rs1, rs2, label },
						b"bltu" => Node::Bltu { rs1, rs2, label },
						b"bgeu" => Node::Bgeu { rs1, rs2, label },
						_ => unreachable!(),
					}
				}

				b"j" => {
					let Some(label) = ident(&mut ptr) else {
						return Err(ParseError::ExpectedIdent(ptr));
					};

					Node::Jal { rd: 0, label }
				}

				b"jal" => {
					let Some(rd) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(label) = ident(&mut ptr) else {
						return Err(ParseError::ExpectedIdent(ptr));
					};

					Node::Jal { rd, label }
				}

				b"jalr" => {
					let Some(rd) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(rs1) = register(&mut ptr) else {
						return Err(ParseError::ExpectedRegister(ptr));
					};
					let Some(_) = comma(&mut ptr) else {
						return Err(ParseError::ExpectedComma(ptr));
					};
					let Some(label) = ident(&mut ptr) else {
						return Err(ParseError::ExpectedIdent(ptr));
					};

					Node::Jalr { rd, rs1, label }
				}

				b"nop" => Node::Addi { rd: 0, rs1: 0, imm: 0 },

				b"ecall" => Node::Ecall,

				b"ebreak" => Node::Ebreak,

				_ => return Err(ParseError::UnknownInstruction(id)),
			};

			out.push(instr);
			continue;
		}

		return Err(ParseError::Unexpected(ptr));
	}

	Ok(out)
}
