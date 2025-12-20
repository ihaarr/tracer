use proc_macro::TokenStream;
use quote::quote;
use std::path::Path;
use syn::{ItemFn, parse_macro_input};

#[proc_macro_attribute]
pub fn trace(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let fn_name = &input.sig.ident;
    let fn_sig = &input.sig;
    let fn_body = &input.block;
    let name = fn_name.to_string();
    let output = quote! {
        #fn_sig {
            let __func__name__ = concat!(file!(), ":", #name,":", line!(),":", column!());
            let __trace__block__ = TraceBlock::new(__func__name__);
            #fn_body
        }
    };

    output.into()
}

#[proc_macro_attribute]
pub fn trace_main(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let fn_body = &input.block;
    let fn_sig = &input.sig;
    let output = quote! {
        #fn_sig {
            {
                GLOBAL_PROFILER.lock().unwrap().init();
            }
            #fn_body
            let mut __global__profiler__ = GLOBAL_PROFILER.lock().unwrap();
            __global__profiler__.records.sort_by(|a, b| {a.elapsed_itself.cmp(&b.elapsed_itself) });
            eprintln!("{}", __global__profiler__);
        }
    };

    output.into()
}
