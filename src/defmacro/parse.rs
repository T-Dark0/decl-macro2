use {
    super::ast::MacroDefinition,
    crate::arena::ArenaTokenTree as TokenTree,
    proc_macro2::{Ident, Punct, Spacing},
    std::slice,
};

fn macro_definition<'arena>(state: &mut ParserState<'arena, '_>) -> ParseResult<MacroDefinition<'arena>> {
    todo!()
}

fn ident<'arena>(state: &mut ParserState<'arena, '_>) -> ParseResult<&'arena Ident> {
    match state.peek()? {
        TokenTree::Ident(ident) => {
            state.consume();
            Ok(ident)
        }
        tt => state.error(Error::UnexpectedToken { expected: TokenKind::Ident, got: tt }),
    }
}
fn punct<'arena>(state: &mut ParserState<'arena, '_>, kind: PunctKind) -> ParseResult<()> {
    let Some(str) = kind.as_str() else {
        any_punct(state)?;
        return Ok(());
    };
    let mut chars = str.chars();
    let last_char = chars.next_back().ok_or(ParseHalt::End)?;
    for char in chars {
        match state.peek()? {
            TokenTree::Punct(p) if p.as_char() == char && p.spacing() == Spacing::Joint => state.consume(),
            tt => return state.error(Error::UnexpectedToken { expected: kind.into(), got: tt }),
        }
    }
    match state.peek()? {
        TokenTree::Punct(p) if p.as_char() == last_char && p.spacing() == Spacing::Alone => state.consume(),
        tt => return state.error(Error::UnexpectedToken { expected: kind.into(), got: tt }),
    }
    Ok(())
}
fn any_punct<'arena>(state: &mut ParserState<'arena, '_>) -> ParseResult<&'arena Punct> {
    match state.peek()? {
        TokenTree::Punct(punct) => {
            state.consume();
            Ok(punct)
        }
        tt => state.error(Error::UnexpectedToken { expected: PunctKind::Any.into(), got: tt }),
    }
}

// We have the `Try` trait at home
enum ParseHalt {
    End,
    Failure,
}
type ParseResult<T> = Result<T, ParseHalt>;

struct ParserState<'arena, 'errors> {
    tokens: slice::Iter<'arena, TokenTree>,
    errors: &'errors mut Vec<Error<'arena>>,
}
impl<'arena, 'errors> ParserState<'arena, 'errors> {
    fn next(&mut self) -> ParseResult<&'arena TokenTree> {
        self.tokens.next().ok_or(ParseHalt::End)
    }
    fn peek(&self) -> ParseResult<&'arena TokenTree> {
        self.tokens.clone().next().ok_or(ParseHalt::End)
    }
    fn consume(&mut self) {
        self.next();
    }

    fn error<T>(&mut self, error: Error<'arena>) -> ParseResult<T> {
        self.errors.push(error);
        Err(ParseHalt::Failure)
    }
}

enum Error<'arena> {
    UnexpectedToken {
        expected: TokenKind,
        got: &'arena TokenTree,
    },
    UnexpectedEof {
        expected: TokenKind,
    },
}

#[derive(Clone, Copy)]
enum TokenKind {
    Ident,
    Punct(PunctKind),
}
#[derive(Clone, Copy)]
enum PunctKind {
    Equals,
    Semicolon,
    FatArrow,
    Dollar,
    Any,
}
impl From<PunctKind> for TokenKind {
    fn from(punct: PunctKind) -> Self {
        Self::Punct(punct)
    }
}
impl PunctKind {
    fn as_str(&self) -> Option<&'static str> {
        Some(match self {
            Self::Equals => "=",
            Self::Semicolon => ";",
            Self::FatArrow => "=>",
            Self::Dollar => "$",
            Self::Any => return None,
        })
    }
}
