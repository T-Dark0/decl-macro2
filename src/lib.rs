mod arena;
mod common;
mod defmacro;
mod invoke;

use proc_macro::TokenStream as TokenStream1;

#[proc_macro]
pub fn defmacro(args: TokenStream1) -> TokenStream1 {
    todo!()
}

#[proc_macro]
pub fn invoke(args: TokenStream1) -> TokenStream1 {
    todo!()
}
