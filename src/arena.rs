use {
    proc_macro2::{Delimiter, Ident, Literal, Punct, Span, TokenStream, TokenTree},
    std::slice,
};

pub struct Arena {
    // Safety: The elements must be dropped forwards, which `Vec` does (see `arenize` for detailed safety information)
    tokens: Vec<ArenaTokenTree>,
}
pub enum ArenaTokenTree {
    Group(Group),
    Ident(Ident),
    Punct(Punct),
    Literal(Literal),
}
impl Arena {
    fn new() -> Self {
        Self { tokens: Vec::new() }
    }
}
pub fn arenize(tokens: TokenStream, arena: &mut Arena) -> &[ArenaTokenTree] {
    let mut delayed = Vec::new();
    arenize_recursive(tokens, arena, &mut delayed);
    let tokens = arena.tokens.as_mut_ptr();
    for delay in delayed {
        let ArenaTokenTree::Group(group) = &mut arena.tokens[delay.group] else {
            unreachable!()
        };
        // Safety:
        // This constructs a self-referential slice to the contents of `Arena`. This is fine because:
        // - `Arena` will never be mutated again (except insofar as how other `Group`s it contains will have their own self-ref slice created), meaning
        //   it will never reallocate, thus it will never invalidate the slice reference.
        //   - In particular, we also need to care about `Arena`'s `Drop` behaviour. Fortunately, `Vec` drops its elements forward, which means that a `Group` is
        //     always dropped before the elements of its self-referential slice are dropped, avoiding dangling references.
        // - `Group` stores a `'static` slice. This is fine as its alleged lifetime is never exposed outside of this API.
        // - `delay.group` always refers to a real `Group` token. This is true both because of how it's constructed (see `new_recursive`) and because
        //   if it wasn't, either the slice or the `unreachable!()` above would have panicked. The `+ 1` is itself fine: at most it will cause the result
        //   of the addition to be one-past-the-end of `tokens`.
        // - `delay.elem_count` is, by construction, an accurate count of the number of elements added to `Arena`. In particular, if the result of the `add` is
        //   one-past-the-end, then `delay.elem_count` will necessarily be zero, making the slice empty and thus trivially valid.
        group.contents = unsafe { slice::from_raw_parts(tokens.add(delay.group + 1), delay.elem_count) };
    }
    &arena.tokens
}
fn arenize_recursive(tokens: TokenStream, arena: &mut Arena, delayed: &mut Vec<DelayedGroupContents>) {
    for token in tokens {
        match token {
            TokenTree::Ident(ident) => arena.tokens.push(ArenaTokenTree::Ident(ident)),
            TokenTree::Punct(punct) => arena.tokens.push(ArenaTokenTree::Punct(punct)),
            TokenTree::Literal(literal) => arena.tokens.push(ArenaTokenTree::Literal(literal)),
            TokenTree::Group(group) => {
                // Safety: `header_index` and `elem_count` must be perfectly accurate. (see `ParseBuffer::new` for detailed safety information)
                let header_index = arena.tokens.len();
                arena.tokens.push(ArenaTokenTree::Group(Group {
                    span_full: group.span(),
                    span_open: group.span_open(),
                    span_close: group.span_close(),
                    delimiter: group.delimiter(),
                    contents: &[], // temporary placeholder
                }));
                arenize_recursive(group.stream(), arena, delayed);
                let elem_count = arena.tokens.len() - header_index;
                delayed.push(DelayedGroupContents { group: header_index, elem_count });
            }
        }
    }
}
struct DelayedGroupContents {
    group: usize,
    elem_count: usize,
}

// `proc_macro::Group` _does_ store all of this information, but keeping around the original group needlessly duplicates its contents (which are both stored in the arena
// and in its contained `TokenStream`). Thus, we don't do that. This means that we do need to store all the _other_ information normally found inside a `Group`.
//
// Safety:
// `Group` actually borrows from an `Arena` and just doesn't admit it. As such, it should never appear by value, and should always be seen in the form `&'arena Group`
pub struct Group {
    span_full: Span,
    span_open: Span,
    span_close: Span,
    delimiter: Delimiter,
    // actually a self-reference into the arena
    contents: &'static [ArenaTokenTree],
}
impl Group {
    fn span(&self) -> Span {
        self.span_full
    }
    fn span_open(&self) -> Span {
        self.span_open
    }
    fn span_close(&self) -> Span {
        self.span_close
    }
    fn delimiter(&self) -> Delimiter {
        self.delimiter
    }
    // Safety:
    // The lifetime being derived from that of `self` is load-bearing: a `Group` should only ever be accessed as a `&'arena Group`, and thus this lifetime leads to
    // `&'arena [ArenaTokenTree]`, which is correct since `self.contents` is a self-reference into the arena.
    fn contents(&self) -> &[ArenaTokenTree] {
        self.contents
    }
}
