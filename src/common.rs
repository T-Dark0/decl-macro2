use {proc_macro2::TokenStream, std::sync::Mutex};

pub type Macro = Box<dyn Fn(TokenStream) -> TokenStream + Send + Sync>;
pub static DEFINITIONS: Mutex<Vec<Macro>> = Mutex::new(Vec::new());
