fn digit_to_number(digit: u8) -> u8 {
	digit - b'0'
}

fn hexdigit_to_number(digit: u8) -> u8 {
	match digit {
		b'0'..=b'9' => digit - b'0',
		b'a'..=b'f' => digit - b'a' + 10,
		b'A'..=b'F' => digit - b'A' + 10,
		_ => unreachable!(),
	}
}

fn bindigit_to_number(digit: u8) -> u8 {
	match digit {
		b'0' => 0,
		b'1' => 1,
		_ => unreachable!(),
	}
}

#[derive(Debug)]
pub enum Token<'a> {
	Number(i64),
	Label(&'a [u8]),
	Ident(&'a [u8]),
	String(&'a [u8]),
	Directive(&'a [u8]),
	Comma,
	LParen,
	RParen,
}

pub type Span = (usize, usize);

#[derive(Debug, thiserror::Error)]
pub enum TokenizeError {
	#[error("Unexpected character {0} at {1:?}")]
	Unexpected(u8, Span),

	#[error("Expected number at {0}")]
	ExpectedNumber(usize),

	#[error("Unfinished comment at {0}")]
	UnfinishedComment(usize),
}

pub fn tokenize(src: &[u8]) -> Result<Vec<Token>, TokenizeError> {
	let len = src.len();
	let mut ptr = 0;

	let mut out = vec![];

	while ptr < len {
		if src[ptr].is_ascii_whitespace() {
			ptr += 1;
			continue;
		}

		if src[ptr] == b'/' {
			if ptr + 1 < len && src[ptr + 1] == b'/' {
				ptr += 2;
				while ptr < len && src[ptr] != b'\n' {
					ptr += 1;
				}
				continue;
			} else if ptr + 1 < len && src[ptr + 1] == b'*' {
				ptr += 2;
				while ptr + 1 < len && !(src[ptr] == b'*' && src[ptr + 1] == b'/') {
					ptr += 1;
				}
				if ptr + 1 == len {
					return Err(TokenizeError::UnfinishedComment(ptr));
				}
				ptr += 2;
				continue;
			}
		}

		if src[ptr] == b'#' || src[ptr] == b';' {
			ptr += 1;
			while ptr < len && src[ptr] != b'\n' {
				ptr += 1;
			}
			continue;
		}

		if src[ptr] == b',' {
			out.push(Token::Comma);
			ptr += 1;
			continue;
		}

		if src[ptr] == b'.' {
			ptr += 1;

			let start = ptr;
			while ptr < len && (src[ptr].is_ascii_alphabetic() || src[ptr] == b'_') {
				ptr += 1;
			}

			out.push(Token::Directive(&src[start..ptr]));
			continue;
		}

		if src[ptr] == b'"' {
			let start = ptr;
			ptr += 1;

			while ptr < len && src[ptr] != b'"' {
				ptr += 1;
			}

			if ptr == len {
				return Err(TokenizeError::Unexpected(b'"', (start, start + 1)));
			}

			out.push(Token::String(&src[start + 1..ptr]));
			ptr += 1;
			continue;
		}

		if ptr + 1 < len && &src[ptr..=ptr + 1] == b"0x" {
			ptr += 2;

			let mut num: u64 = 0;
			while ptr < len && src[ptr].is_ascii_hexdigit() {
				num = num * 16 + hexdigit_to_number(src[ptr]) as u64;
				ptr += 1;
			}

			out.push(Token::Number(num as _));
			continue;
		}

		if ptr + 1 < len && &src[ptr..=ptr + 1] == b"0b" {
			ptr += 2;

			let mut num: u64 = 0;
			while ptr < len && (src[ptr] == b'0' || src[ptr] == b'1') {
				num = num * 2 + bindigit_to_number(src[ptr]) as u64;
				ptr += 1;
			}

			out.push(Token::Number(num as _));
			continue;
		}

		let mut is_negative = false;
		if src[ptr] == b'-' {
			is_negative = true;
			ptr += 1;
		}

		if src[ptr] == b'(' {
			ptr += 1;
			out.push(Token::LParen);
			continue;
		}

		if src[ptr] == b')' {
			ptr += 1;
			out.push(Token::RParen);
			continue;
		}

		if src[ptr].is_ascii_digit() {
			let mut num: i64 = digit_to_number(src[ptr]) as _;
			ptr += 1;

			while ptr < len && src[ptr].is_ascii_digit() {
				num = num * 10 + digit_to_number(src[ptr]) as i64;
				ptr += 1;
			}

			out.push(Token::Number(if is_negative { -num } else { num }));
			continue;
		} else if is_negative {
			return Err(TokenizeError::ExpectedNumber(ptr));
		}

		if src[ptr].is_ascii_alphabetic() {
			let start = ptr;
			ptr += 1;

			while ptr < len && (src[ptr].is_ascii_alphanumeric() || src[ptr] == b'_') {
				ptr += 1;
			}

			if ptr != len && src[ptr] == b':' {
				out.push(Token::Label(&src[start..ptr]));
				ptr += 1;
				continue;
			}

			out.push(Token::Ident(&src[start..ptr]));
			continue;
		}

		return Err(TokenizeError::Unexpected(src[ptr], (ptr, ptr + 1)));
	}

	Ok(out)
}
