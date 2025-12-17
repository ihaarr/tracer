use proc_macro::TokenStream;
use quote::{quote};
use syn::{parse_macro_input, ItemFn};
use std::path::Path;

#[proc_macro_attribute]
pub fn trace(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let fn_name = &input.sig.ident;
    let fn_sig = &input.sig;
    let fn_body = &input.block;
    let name = fn_name.to_string();
    let fn_ret = &input.sig.output;
    let output = quote! {
        #fn_sig {
            {
            let new_name = concat!(file!(), ":", #name,":", line!(),":", column!());
            let __trace__block__ = TraceBlock::new(new_name);
            #fn_body
                
            }
        }
    };

    output.into()
}

#[proc_macro_attribute]
pub fn trace_main(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let fn_name = &input.sig.ident;
    let fn_body = &input.block;
    let output = quote! {
        fn #fn_name() {
            {
                {
                    GLOBAL_PROFILER.lock().unwrap().init();
                }
            #fn_body
                
            }
        }
    };

    output.into()
}
