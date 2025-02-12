use rv_sim_asm::{
	parser::{Node, parse},
	tokenizer::Token,
};

#[test]
fn test_parse_directive() {
	let tokens = vec![Token::Directive(b"data"), Token::Directive(b"text")];

	let nodes = parse(tokens).unwrap();
	assert_eq!(nodes.len(), 2);
	assert_eq!(nodes[0], Node::Data);
	assert_eq!(nodes[1], Node::Text);
}

#[test]
fn test_parse_li() {
	let tokens = vec![
		Token::Ident(b"li"),
		Token::Ident(b"x31"),
		Token::Comma,
		Token::Number(123),
	];

	let nodes = parse(tokens).unwrap();
	assert_eq!(nodes.len(), 1);
	assert_eq!(nodes[0], Node::Li { reg: 31, imm: 123 });
}

#[test]
fn test_parse_li_fail() {
	let tokens = vec![
		Token::Ident(b"li"),
		Token::Ident(b"x31"),
		Token::Number(123),
	];

	let err = parse(tokens);
	assert!(err.is_err());
}

#[test]
fn test_parse_pseudo_reg() {
	let tokens = vec![
		Token::Ident(b"li"),
		Token::Ident(b"a0"),
		Token::Comma,
		Token::Number(123),
	];

	let nodes = parse(tokens).unwrap();
	assert_eq!(nodes.len(), 1);
	assert_eq!(nodes[0], Node::Li { reg: 10, imm: 123 });
}

#[test]
fn test_fail_parse_li() {
	let tokens = vec![Token::Ident(b"li"), Token::Number(123)];

	let err = parse(tokens);
	assert!(err.is_err());
}

#[test]
fn test_fail_parse_li_register() {
	let tokens = vec![
		Token::Ident(b"li"),
		Token::Ident(b"x32"),
		Token::Number(123),
	];

	let err = parse(tokens);
	assert!(err.is_err());
}
