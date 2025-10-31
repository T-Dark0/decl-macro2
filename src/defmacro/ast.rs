use proc_macro2::{Ident, Literal, Punct};

pub struct MacroDefinition<'arena> {
    pub name: &'arena Ident,
    pub arms: Vec<Arm>,
}
pub struct Arm {
    pub matcher: Matcher,
    pub expansion: Expansion,
}
pub struct Matcher(pub Vec<MatcherPart>);
pub enum MatcherPart {
    Metavar(MatcherMetavar),
    Token(Token),
    Group(Matcher),
}
pub struct MatcherMetavar {
    pub name: Ident,
    pub fragment: Fragment,
}
pub enum Fragment {
    Atom(AtomFragment),
    Subtraction(AtomFragment, Token),
}
pub enum AtomFragment {
    Block,
    Expr,
    Expr2021,
    Ident,
    Item,
    Lifetime,
    Literal,
    Meta,
    Pat,
    PatParam,
    Stmt,
    Tt,
    Ty,
    Vis,
}
pub enum Token {
    Ident(Ident),
    Literal(Literal),
    Punct(Punct),
}
pub struct Expansion(pub Vec<ExpansionPart>);
pub enum ExpansionPart {
    Metavar(ExpansionMetavar),
    Token(Token),
    Group(Expansion),
}
pub struct ExpansionMetavar {
    pub name: Ident,
}
