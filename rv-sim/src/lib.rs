pub struct Emulator<'emu, T = i32> {
	pc: usize,

	/// Stores actions that will revert the most recently executed action.
	reversals: Vec<Action>,

	registers: [T; 32],
	memory: Vec<u8>,

	trap_handler: Option<Box<dyn for<'r> FnMut(&'r mut Self) + 'emu>>,

	mcause: u64,
}

pub enum Instruction {
	// U Type
	Lui { rd: u8, imm: i32 },
	Auipc { rd: u8, imm: i32 },

	// Jmp
	Jal { rd: u8, imm: i32 },
	Jalr { rd: u8, rs1: u8, imm: i16 },

	// Branch
	Beq { rs1: u8, rs2: u8, imm: i16 },
	Bne { rs1: u8, rs2: u8, imm: i16 },
	Blt { rs1: u8, rs2: u8, imm: i16 },
	Bge { rs1: u8, rs2: u8, imm: i16 },
	Bltu { rs1: u8, rs2: u8, imm: i16 },
	Bgeu { rs1: u8, rs2: u8, imm: i16 },

	// Load
	Lb { rd: u8, rs1: u8, imm: i32 },
	Lh { rd: u8, rs1: u8, imm: i32 },
	Lw { rd: u8, rs1: u8, imm: i32 },
	Lbu { rd: u8, rs1: u8, imm: i32 },
	Lhu { rd: u8, rs1: u8, imm: i32 },

	// Store
	Sb { rs1: u8, rs2: u8, imm: i32 },
	Sh { rs1: u8, rs2: u8, imm: i32 },
	Sw { rs1: u8, rs2: u8, imm: i32 },

	// Arithmetic/Logic instructions (R-type)
	Add { rd: u8, rs1: u8, rs2: u8 },
	Sub { rd: u8, rs1: u8, rs2: u8 },
	Sll { rd: u8, rs1: u8, rs2: u8 },
	Slt { rd: u8, rs1: u8, rs2: u8 },
	Sltu { rd: u8, rs1: u8, rs2: u8 },
	Xor { rd: u8, rs1: u8, rs2: u8 },
	Srl { rd: u8, rs1: u8, rs2: u8 },
	Sra { rd: u8, rs1: u8, rs2: u8 },
	Or { rd: u8, rs1: u8, rs2: u8 },
	And { rd: u8, rs1: u8, rs2: u8 },

	// Immediate arithmetic/logic instructions
	Addi { rd: u8, rs1: u8, imm: i32 },
	Slti { rd: u8, rs1: u8, imm: i32 },
	Sltiu { rd: u8, rs1: u8, imm: i32 },
	Xori { rd: u8, rs1: u8, imm: i32 },
	Ori { rd: u8, rs1: u8, imm: i32 },
	Andi { rd: u8, rs1: u8, imm: i32 },
	Slli { rd: u8, rs1: u8, imm: i32 },
	Srli { rd: u8, rs1: u8, imm: i32 },
	Srai { rd: u8, rs1: u8, imm: i32 },

	// Misc
	Ecall,
	Ebreak,
}

#[derive(Debug, Clone)]
pub enum Condition {
	Eq(u8, u8),
	Ne(u8, u8),
	Lt(u8, u8),
	Ltu(u8, u8),
	Gt(u8, u8),
	Gtu(u8, u8),
}

#[derive(Debug, Clone)]
pub enum Action {
	Branch { cond: Condition, to: i16 },
	Multiple(Vec<Action>),

	SetMCause { value: u64 },
	SetMCauseAndTrap { value: u64 },

	WriteToPC { value: usize },

	WriteToReg { rd: u8, value: i32 },
	WriteUpperToReg { rd: u8, value: i32 },

	LoadToReg { rd: u8, addr: i32, size: u8 },
	LoadUnsignedToReg { rd: u8, addr: i32, size: u8 },

	StoreToMem { value: i32, addr: i32, size: u8 },

	Nothing,
}

macro_rules! bits {
	($start:literal .. $end:literal, $num:expr) => {
		($num >> $start) & ((1 << ($end - $start)) - 1)
	};

	($start:literal ..= $end:literal, $num:expr) => {
		($num >> $start) & ((1 << ($end - $start + 1)) - 1)
	};

	($bit:literal, $num:expr) => {
		($num >> $bit) & 1
	};
}

macro_rules! i16_from_i12 {
	($value:expr) => {{
		let val = $value as u16;
		if val & 0b100000000000 != 0 {
			(val | 0b1111000000000000) as i16
		} else {
			(val & 0b11111111111) as i16
		}
	}};
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum EmulatorError {
	#[error("Program counter out of bounds")]
	ProgramCounterOutOfBounds,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MCauseType {
	Interrupt,
	Exception,
}

pub type EmulatorResult<T> = Result<T, EmulatorError>;

impl<'emu> Emulator<'emu> {
	pub fn new() -> Self {
		Self {
			pc: 0,
			memory: vec![],
			registers: [0; 32],
			reversals: vec![],
			trap_handler: Some(Box::new(Self::default_trap_handler)),
			mcause: 0,
		}
	}

	pub fn set_mcause(&mut self, mcause: u64) {
		self.mcause = mcause;
	}

	pub fn mcause(&self) -> u64 {
		self.mcause
	}

	pub fn mcause_type(&self) -> MCauseType {
		if self.mcause & 0x8000000000000000 != 0 {
			MCauseType::Interrupt
		} else {
			MCauseType::Exception
		}
	}

	pub fn set_mcause_type(&mut self, mcause_type: MCauseType) {
		match mcause_type {
			MCauseType::Interrupt => self.mcause &= 0x7fffffffffffffff,
			MCauseType::Exception => self.mcause |= 0x8000000000000000,
		}
	}

	pub fn mcause_userdata(&self) -> u64 {
		self.mcause & 0x7fffffffffffffff
	}

	pub fn set_mcause_userdata(&mut self, mcause_userdata: u64) {
		self.mcause = (self.mcause & 0x8000000000000000) | (mcause_userdata & 0x7fffffffffffffff);
	}

	pub fn default_trap_handler(&mut self) {
		// Nothing
	}

	pub fn set_memory(&mut self, memory: Vec<u8>) {
		self.memory = memory;
	}

	pub fn memory(&self) -> &[u8] {
		&self.memory
	}

	pub fn set_trap_handler(&mut self, handler: impl for<'r> FnMut(&'r mut Self) + 'emu) {
		self.trap_handler = Some(Box::new(handler));
	}

	pub fn pc(&self) -> usize {
		self.pc
	}

	pub fn registers(&self) -> &[i32; 32] {
		&self.registers
	}

	pub fn read_register(&self, reg: u8) -> i32 {
		self.registers[reg as usize]
	}

	pub fn write_register(&mut self, reg: u8, value: i32) {
		if reg != 0 {
			self.registers[reg as usize] = value;
		}
	}

	pub fn fetch_step(&mut self) -> u32 {
		let instruction = u32::from_le_bytes([
			self.memory[self.pc + 0],
			self.memory[self.pc + 1],
			self.memory[self.pc + 2],
			self.memory[self.pc + 3],
		]);

		self.pc += 4;
		instruction
	}

	pub fn decode_step(&self, instr: u32) -> Instruction {
		let opcode = bits!(0..7, instr);
		let func3 = bits!(12..15, instr);
		let func7 = bits!(25..32, instr);

		match opcode {
			0b0110111 => Instruction::Lui {
				rd: bits!(7..=11, instr) as _,
				imm: (bits!(12..=31, instr) << 12) as i32,
			},

			0b0010111 => Instruction::Auipc {
				rd: bits!(7..=11, instr) as _,
				imm: (bits!(12..=31, instr) << 12) as i32,
			},

			0b1101111 => {
				let imm = ((bits!(31..=31, instr) << 20)
					| (bits!(12..=19, instr) << 12)
					| (bits!(20..=20, instr) << 11)
					| (bits!(21..=30, instr) << 1)) as i32;
				Instruction::Jal {
					rd: bits!(7..=11, instr) as _,
					imm,
				}
			}

			0b1100111 if func3 == 0b000 => Instruction::Jalr {
				rd: bits!(7..=11, instr) as _,
				rs1: bits!(15..=19, instr) as _,
				imm: bits!(20..=31, instr) as _, /*<< 20 >> 20*/
			},

			0b1100011 => {
				// The immediate is aligned so the first bit is always 0.
				let imm = ((bits!(31..=31, instr) << 12)
					| (bits!(7..=7, instr) << 11)
					| (bits!(25..=30, instr) << 5)
					| (bits!(8..=11, instr) << 1)) as u16;

				// Shift by 1 (multiply by 2) for alignment
				// TODO: Maybe shouldn't have this in the decoder and move it to the executor?
				let imm = i16_from_i12!(imm) << 1;

				let rs1 = bits!(15..=19, instr) as u8;
				let rs2 = bits!(20..=24, instr) as u8;
				match func3 {
					0b000 => Instruction::Beq { rs1, rs2, imm },
					0b001 => Instruction::Bne { rs1, rs2, imm },
					0b100 => Instruction::Blt { rs1, rs2, imm },
					0b101 => Instruction::Bge { rs1, rs2, imm },
					0b110 => Instruction::Bltu { rs1, rs2, imm },
					0b111 => Instruction::Bgeu { rs1, rs2, imm },
					_ => panic!("Invalid func3 for branch"),
				}
			}

			0b0000011 => {
				let rd = bits!(7..=11, instr) as u8;
				let rs1 = bits!(15..=19, instr) as u8;
				let imm = (bits!(20..=31, instr) as i32) << 20 >> 20;
				match func3 {
					0b000 => Instruction::Lb { rd, rs1, imm },
					0b001 => Instruction::Lh { rd, rs1, imm },
					0b010 => Instruction::Lw { rd, rs1, imm },
					0b100 => Instruction::Lbu { rd, rs1, imm },
					0b101 => Instruction::Lhu { rd, rs1, imm },
					_ => panic!("Invalid func3 for load"),
				}
			}

			0b0100011 => {
				let imm = ((bits!(25..=31, instr) << 5) | bits!(7..=11, instr)) as i32;
				let rs1 = bits!(15..=19, instr) as u8;
				let rs2 = bits!(20..=24, instr) as u8;
				match func3 {
					0b000 => Instruction::Sb { rs1, rs2, imm },
					0b001 => Instruction::Sh { rs1, rs2, imm },
					0b010 => Instruction::Sw { rs1, rs2, imm },
					_ => panic!("Invalid func3 for store"),
				}
			}

			0b0110011 => {
				let rd = bits!(7..=11, instr) as u8;
				let rs1 = bits!(15..=19, instr) as u8;
				let rs2 = bits!(20..=24, instr) as u8;
				match (func3, func7) {
					(0b000, 0b0000000) => Instruction::Add { rd, rs1, rs2 },
					(0b000, 0b0100000) => Instruction::Sub { rd, rs1, rs2 },
					(0b001, 0b0000000) => Instruction::Sll { rd, rs1, rs2 },
					(0b010, 0b0000000) => Instruction::Slt { rd, rs1, rs2 },
					(0b011, 0b0000000) => Instruction::Sltu { rd, rs1, rs2 },
					(0b100, 0b0000000) => Instruction::Xor { rd, rs1, rs2 },
					(0b101, 0b0000000) => Instruction::Srl { rd, rs1, rs2 },
					(0b101, 0b0100000) => Instruction::Sra { rd, rs1, rs2 },
					(0b110, 0b0000000) => Instruction::Or { rd, rs1, rs2 },
					(0b111, 0b0000000) => Instruction::And { rd, rs1, rs2 },
					_ => panic!("Invalid func3/func7 for R-type"),
				}
			}

			0b0010011 => {
				let rd = bits!(7..=11, instr) as u8;
				let rs1 = bits!(15..=19, instr) as u8;
				let imm = (bits!(20..=31, instr) as i32) << 20 >> 20;

				match func3 {
					0b000 => Instruction::Addi { rd, rs1, imm },
					0b010 => Instruction::Slti { rd, rs1, imm },
					0b011 => Instruction::Sltiu { rd, rs1, imm },
					0b100 => Instruction::Xori { rd, rs1, imm },
					0b110 => Instruction::Ori { rd, rs1, imm },
					0b111 => Instruction::Andi { rd, rs1, imm },

					0b001 => Instruction::Slli {
						rd,
						rs1,
						imm: bits!(20..=24, instr) as i32,
					},
					0b101 if func7 == 0b0000000 => Instruction::Srli {
						rd,
						rs1,
						imm: bits!(20..=24, instr) as i32,
					},

					0b101 if func7 == 0b0100000 => Instruction::Srai {
						rd,
						rs1,
						imm: bits!(20..=24, instr) as i32,
					},

					_ => panic!("Invalid func3 for I-type"),
				}
			}

			0b1110011 => {
				let imm = bits!(20..=31, instr);
				if imm == 0b000000000000 {
					Instruction::Ecall
				} else if imm == 0b000000000001 {
					Instruction::Ebreak
				} else {
					panic!("Invalid imm for system instruction")
				}
			}

			_ => panic!("Invalid opcode {opcode:07b}"),
		}
	}

	pub fn execute_step(&mut self, instr: Instruction) -> Action {
		let action = match instr {
			Instruction::Addi { rd, rs1, imm } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) + imm,
			},

			Instruction::Add { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) + self.read_register(rs2),
			},

			Instruction::And { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) & self.read_register(rs2),
			},

			Instruction::Andi { rd, rs1, imm } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) & imm,
			},

			Instruction::Or { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) | self.read_register(rs2),
			},

			Instruction::Ori { rd, rs1, imm } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) | imm,
			},

			Instruction::Sll { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) << self.read_register(rs2),
			},

			Instruction::Slli { rd, rs1, imm } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) << imm,
			},

			Instruction::Srl { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) >> self.read_register(rs2),
			},

			Instruction::Srli { rd, rs1, imm } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) >> imm,
			},

			Instruction::Sra { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) >> self.read_register(rs2),
			},

			Instruction::Srai { rd, rs1, imm } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) >> imm,
			},

			Instruction::Sub { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) - self.read_register(rs2),
			},

			Instruction::Xor { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) ^ self.read_register(rs2),
			},

			Instruction::Xori { rd, rs1, imm } => Action::WriteToReg {
				rd,
				value: self.read_register(rs1) ^ imm,
			},

			Instruction::Lui { rd, imm } => Action::WriteUpperToReg { rd, value: imm },

			Instruction::Auipc { rd, imm } => Action::WriteUpperToReg {
				rd,
				value: self.pc as i32 + imm,
			},

			Instruction::Jal { rd, imm } => Action::Multiple(vec![
				Action::WriteToReg {
					rd,
					value: self.pc as i32,
				},
				Action::WriteToPC {
					value: (self.pc as i32 + imm) as usize,
				},
			]),

			Instruction::Jalr { rd, rs1, imm } => Action::Multiple(vec![
				Action::WriteToReg {
					rd,
					value: self.pc as i32,
				},
				Action::WriteToPC {
					value: (self.read_register(rs1) + imm as i32) as usize,
				},
			]),

			Instruction::Lb { rd, rs1, imm } => Action::LoadToReg {
				rd,
				size: 1,
				addr: self.read_register(rs1) + imm,
			},

			Instruction::Lbu { rd, rs1, imm } => Action::LoadUnsignedToReg {
				rd,
				size: 1,
				addr: self.read_register(rs1) + imm,
			},

			Instruction::Lh { rd, rs1, imm } => Action::LoadToReg {
				rd,
				size: 2,
				addr: self.read_register(rs1) + imm,
			},

			Instruction::Lhu { rd, rs1, imm } => Action::LoadUnsignedToReg {
				rd,
				size: 2,
				addr: self.read_register(rs1) + imm,
			},

			Instruction::Lw { rd, rs1, imm } => Action::LoadToReg {
				rd,
				size: 4,
				addr: self.read_register(rs1) + imm,
			},

			Instruction::Sb { rs1, rs2, imm } => Action::StoreToMem {
				value: self.read_register(rs1),
				size: 1,
				addr: self.read_register(rs2) + imm,
			},

			Instruction::Sh { rs1, rs2, imm } => Action::StoreToMem {
				value: self.read_register(rs1),
				size: 2,
				addr: self.read_register(rs2) + imm,
			},

			Instruction::Sw { rs1, rs2, imm } => Action::StoreToMem {
				value: self.read_register(rs1),
				size: 4,
				addr: self.read_register(rs2) + imm,
			},

			Instruction::Slt { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: if self.read_register(rs1) < self.read_register(rs2) {
					1
				} else {
					0
				},
			},

			Instruction::Sltu { rd, rs1, rs2 } => Action::WriteToReg {
				rd,
				value: if (self.read_register(rs1) as u32) < (self.read_register(rs2) as u32) {
					1
				} else {
					0
				},
			},

			Instruction::Slti { rd, rs1, imm } => Action::WriteToReg {
				rd,
				value: if self.read_register(rs1) < imm { 1 } else { 0 },
			},

			Instruction::Sltiu { rd, rs1, imm } => Action::WriteToReg {
				rd,
				value: if (self.read_register(rs1) as u32) < (imm as u32) {
					1
				} else {
					0
				},
			},

			Instruction::Beq { rs1, rs2, imm } => Action::Branch {
				cond: Condition::Eq(rs1, rs2),
				to: imm,
			},

			Instruction::Bne { rs1, rs2, imm } => Action::Branch {
				cond: Condition::Ne(rs1, rs2),
				to: imm,
			},

			Instruction::Blt { rs1, rs2, imm } => Action::Branch {
				cond: Condition::Lt(rs1, rs2),
				to: imm,
			},

			Instruction::Bltu { rs1, rs2, imm } => Action::Branch {
				cond: Condition::Ltu(rs1, rs2),
				to: imm,
			},

			Instruction::Bge { rs1, rs2, imm } => Action::Branch {
				cond: Condition::Gt(rs1, rs2),
				to: imm,
			},

			Instruction::Bgeu { rs1, rs2, imm } => Action::Branch {
				cond: Condition::Gtu(rs1, rs2),
				to: imm,
			},

			Instruction::Ecall => Action::SetMCauseAndTrap { value: 11 },
			Instruction::Ebreak => Action::SetMCauseAndTrap { value: 3 },
		};

		self.reversals.push(self.prepare_undo(&action));

		match action {
			Action::WriteToPC { .. }
			| Action::Branch { .. }
			| Action::SetMCause { .. }
			| Action::SetMCauseAndTrap { .. } => self.act_upon(action),

			// Memory or writeback action
			other => other,
		}
	}

	pub fn prepare_undo(&self, outcome: &Action) -> Action {
		let out = match outcome {
			Action::WriteToPC { .. } => Action::WriteToPC { value: self.pc },
			Action::Multiple(actions) => {
				Action::Multiple(actions.into_iter().rev().map(|a| self.prepare_undo(a)).collect())
			}
			Action::Branch { .. } => Action::WriteToPC { value: self.pc as _ },

			Action::WriteToReg { rd, .. } | Action::WriteUpperToReg { rd, .. } => Action::WriteToReg {
				rd: *rd,
				value: self.read_register(*rd),
			},

			Action::LoadToReg { rd, addr, .. } | Action::LoadUnsignedToReg { rd, addr, .. } => Action::WriteToReg {
				rd: *rd,
				value: i32::from_le_bytes([
					self.memory[*addr as usize],
					self.memory[*addr as usize + 1],
					self.memory[*addr as usize + 2],
					self.memory[*addr as usize + 3],
				]),
			},

			Action::StoreToMem { addr, .. } => Action::StoreToMem {
				value: i32::from_le_bytes([
					self.memory[*addr as usize],
					self.memory[*addr as usize + 1],
					self.memory[*addr as usize + 2],
					self.memory[*addr as usize + 3],
				]),
				size: 4,
				addr: *addr,
			},

			Action::SetMCause { .. } | Action::SetMCauseAndTrap { .. } => Action::SetMCause { value: self.mcause },

			Action::Nothing => Action::Nothing,
		};

		out
	}

	fn act_upon(&mut self, action: Action) -> Action {
		match action {
			Action::WriteToPC { value } => {
				self.pc = value as usize;
				Action::Nothing
			}

			Action::Branch { cond, to } => {
				let cond = match cond {
					Condition::Eq(a, b) => self.read_register(a) == self.read_register(b),
					Condition::Ne(a, b) => self.read_register(a) != self.read_register(b),
					Condition::Lt(a, b) => self.read_register(a) < self.read_register(b),
					Condition::Ltu(a, b) => (self.read_register(a) as u32) < (self.read_register(b) as u32),
					Condition::Gt(a, b) => self.read_register(a) > self.read_register(b),
					Condition::Gtu(a, b) => (self.read_register(a) as u32) > (self.read_register(b) as u32),
				};

				if cond {
					self.pc = (self.pc as i32 + to as i32) as usize;
				}

				Action::Nothing
			}

			Action::Multiple(actions) => {
				for action in actions {
					self.act_upon(action);
				}

				Action::Nothing
			}

			Action::WriteToReg { rd, value } => {
				self.write_register(rd, value);

				Action::Nothing
			}

			Action::WriteUpperToReg { rd, value } => {
				let upper = value as u32 & 0xfffff000;
				let lower = self.read_register(rd) as u32 & 0x00000fff;

				self.write_register(rd, (upper | lower) as i32);

				Action::Nothing
			}

			Action::LoadToReg { rd, addr, size } => {
				let n = match size {
					1 => self.memory[addr as usize] as i32,
					2 => i16::from_le_bytes([self.memory[addr as usize], self.memory[addr as usize + 1]]) as i32,
					4 => i32::from_le_bytes([
						self.memory[addr as usize],
						self.memory[addr as usize + 1],
						self.memory[addr as usize + 2],
						self.memory[addr as usize + 3],
					]),
					_ => panic!("Invalid size for load"),
				};

				Action::WriteToReg { rd, value: n }
			}

			Action::LoadUnsignedToReg { rd, addr, size } => {
				let n = match size {
					1 => self.memory[addr as usize] as u32,
					2 => u16::from_le_bytes([self.memory[addr as usize], self.memory[addr as usize + 1]]) as u32,
					4 => u32::from_le_bytes([
						self.memory[addr as usize],
						self.memory[addr as usize + 1],
						self.memory[addr as usize + 2],
						self.memory[addr as usize + 3],
					]),
					_ => panic!("Invalid size for load"),
				};

				Action::WriteToReg { rd, value: n as i32 }
			}

			Action::StoreToMem { value, addr, size } => {
				let bytes = value.to_le_bytes();

				for i in 0..size {
					self.memory[addr as usize + i as usize] = bytes[i as usize];
				}

				Action::Nothing
			}

			Action::SetMCause { value } => {
				self.set_mcause(value);

				Action::Nothing
			}

			Action::SetMCauseAndTrap { value } => {
				self.set_mcause(value);

				if let Some(mut handler) = self.trap_handler.take() {
					handler(self);
					self.trap_handler = Some(handler);
				}

				Action::Nothing
			}

			Action::Nothing => Action::Nothing,
		}
	}

	fn memory_step(&mut self, action: Action) -> Action {
		self.reversals.push(self.prepare_undo(&action));

		match action {
			Action::LoadToReg { .. } | Action::LoadUnsignedToReg { .. } | Action::StoreToMem { .. } => {
				self.act_upon(action)
			}

			// Writeback-only action
			other => other,
		}
	}

	pub fn writeback_step(&mut self, action: Action) {
		self.reversals.push(self.prepare_undo(&action));

		match action {
			Action::WriteToReg { .. } | Action::WriteUpperToReg { .. } => {
				self.act_upon(action);
			}

			Action::Nothing => (),

			_ => panic!("Invalid action for writeback: {action:?}"),
		}
	}

	pub fn step(&mut self) -> EmulatorResult<()> {
		if self.pc + 4 > self.memory.len() {
			return Err(EmulatorError::ProgramCounterOutOfBounds);
		}

		let instr = self.fetch_step();
		let instr = self.decode_step(instr);
		let outcome = self.execute_step(instr);
		let outcome = self.memory_step(outcome);
		self.writeback_step(outcome);

		Ok(())
	}

	pub fn run(&mut self) -> EmulatorResult<()> {
		while self.pc < self.memory.len() {
			self.step()?;
		}

		Ok(())
	}

	pub fn undo(&mut self) -> Option<()> {
		let writeback_act = self.reversals.pop()?;
		self.act_upon(writeback_act);

		let memory_act = self.reversals.pop()?;
		self.act_upon(memory_act);

		self.pc -= 4;

		Some(())
	}
}
