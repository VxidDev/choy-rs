use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemFn, parse_macro_input};

#[proc_macro_attribute]
pub fn harvest(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let parsed_function = parse_macro_input!(item as ItemFn);

    let vis = parsed_function.vis;
    let sig = parsed_function.sig;
    let block = parsed_function.block;

    let name = &sig.ident;

    quote! {
        #vis #sig {
            #block
        }

        inventory::submit! {
            choy::Task {
                name: stringify!(#name),
                function: #name
            }
        }
    }
    .into()
}
