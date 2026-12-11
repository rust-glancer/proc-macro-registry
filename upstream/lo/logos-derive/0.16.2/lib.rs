#[cfg(test)]
mod tests {
    use logos as lexer;
    use logos::Logos as DeriveLogos;

    #[derive(DeriveLogos, Debug, PartialEq)]
    #[logos(skip r"[ \t]+")]
    enum Token<'input> {
        #[regex("[a-z]+", word)]
        Word(&'input str),
        #[token("!", priority = 3)]
        Bang,
    }

    fn word<'input>(lexer: &mut logos::Lexer<'input, Token<'input>>) -> &'input str {
        lexer.slice()
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Failure;

    #[derive(DeriveLogos, Debug, PartialEq)]
    #[logos(crate = lexer, extras = State, error(Failure, callback = failed), utf8 = false)]
    enum Bytes {
        #[token(b"x", callback = saved)]
        X,
    }

    #[derive(Debug, Default, PartialEq)]
    struct State(u32);

    fn saved(lexer: &mut logos::Lexer<'_, Bytes>) {
        lexer.extras.0 += 1;
    }

    fn failed(_lexer: &mut logos::Lexer<'_, Bytes>) -> Failure {
        Failure
    }

    #[derive(DeriveLogos, Debug, PartialEq)]
    #[logos(lifetime = 'src, extras = &'state State)]
    enum Named<'src, 'state> {
        #[regex("x", named)]
        Word(&'src str),
        Metadata(&'state State),
    }

    fn named<'src, 'state>(lexer: &mut logos::Lexer<'src, Named<'src, 'state>>) -> &'src str {
        lexer.slice()
    }

    #[derive(DeriveLogos, Debug, PartialEq)]
    #[logos(skip(r"[ ]+", callback = skip_spaces, priority = 2), extras = usize)]
    enum Code {
        #[token("x")]
        X,
    }

    fn skip_spaces(lexer: &mut logos::Lexer<'_, Code>) {
        lexer.extras += lexer.slice().len();
    }

    #[test]
    fn skip_updates_state() {
        let mut lexer = Code::lexer("  x");
        assert_eq!(lexer.next(), Some(Ok(Code::X)));
        assert_eq!(lexer.extras, 2);
    }

    #[test]
    fn lexer_inputs_and_associated_state() {
        assert_eq!(
            Token::lexer("abc !").collect::<Vec<_>>(),
            [Ok(Token::Word("abc")), Ok(Token::Bang)]
        );

        let mut bytes = Bytes::lexer_with_extras(b"xy", State::default());
        assert_eq!(bytes.next(), Some(Ok(Bytes::X)));
        assert_eq!(bytes.extras.0, 1);
        assert_eq!(bytes.next(), Some(Err(Failure)));

        let state = State(3);
        let mut named = Named::lexer_with_extras("x", &state);
        assert_eq!(named.next(), Some(Ok(Named::Word("x"))));
        assert_eq!(named.extras, &state);
        let _ = Named::Metadata(&state);
    }
}
