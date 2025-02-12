use rv_sim_asm::tokenizer::{Token, tokenize};

#[test]
fn test_integer() {
	let tokens = tokenize(b"123").unwrap();

	match tokens[0] {
		Token::Number(num) => assert_eq!(num, 123),
		_ => panic!("Expected number token"),
	}
}

#[test]
fn test_negative_integer() {
	let tokens = tokenize(b"-123").unwrap();

	match tokens[0] {
		Token::Number(num) => assert_eq!(num, -123),
		_ => panic!("Expected number token"),
	}
}

#[test]
fn test_hex() {
	let tokens = tokenize(b"0x123").unwrap();

	match tokens[0] {
		Token::Number(num) => assert_eq!(num, 0x123),
		_ => panic!("Expected number token"),
	}
}

#[test]
fn test_bin() {
	let tokens = tokenize(b"0b110101").unwrap();

	match tokens[0] {
		Token::Number(num) => assert_eq!(num, 0b110101),
		_ => panic!("Expected number token"),
	}
}

#[test]
fn test_ident() {
	let tokens = tokenize(b"hello_world").unwrap();

	match tokens[0] {
		Token::Ident(ident) => assert_eq!(ident, b"hello_world"),
		_ => panic!("Expected ident token"),
	}
}

#[test]
fn test_skips_whitespace() {
	let tokens = tokenize(b"  \t\n123").unwrap();

	match tokens[0] {
		Token::Number(num) => assert_eq!(num, 123),
		_ => panic!("Expected number token"),
	}
}

#[test]
fn test_label() {
	let tokens = tokenize(b"loop:").unwrap();

	match tokens[0] {
		Token::Label(label) => assert_eq!(label, b"loop"),
		_ => panic!("Expected label token"),
	}
}

#[test]
fn test_directive() {
	let tokens = tokenize(b".data").unwrap();

	match tokens[0] {
		Token::Directive(directive) => assert_eq!(directive, b"data"),
		_ => panic!("Expected directive token"),
	}
}

#[test]
fn test_string() {
	let tokens = tokenize(b"\"hello world\"").unwrap();

	match tokens[0] {
		Token::String(string) => assert_eq!(string, b"hello world"),
		_ => panic!("Expected string token"),
	}
}
