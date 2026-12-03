//! Weaverail のデータ構造から DNA (静的スキーマ定義) と RNA (実行時フィールドアクセス)
//! を導出するプロシージャルマクロを提供するクレート。

extern crate proc_macro;
use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, Data, DeriveInput, Fields, LitStr, parse_macro_input};

#[derive(Default)]
struct DnaFieldAttr {
    read_only: bool,
    name: Option<String>,
    type_name: Option<String>,
    skip: bool,
}

fn parse_dna_attr(attrs: &[Attribute]) -> syn::Result<DnaFieldAttr> {
    let mut out = DnaFieldAttr::default();
    for attr in attrs {
        if !attr.path().is_ident("dna") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("read_only") {
                out.read_only = true;
                return Ok(());
            }
            if meta.path.is_ident("skip") {
                out.skip = true;
                return Ok(());
            }
            if meta.path.is_ident("name") {
                let value: LitStr = meta.value()?.parse()?;
                out.name = Some(value.value());
                return Ok(());
            }
            if meta.path.is_ident("type_name") {
                let value: LitStr = meta.value()?.parse()?;
                out.type_name = Some(value.value());
                return Ok(());
            }
            Err(meta.error("unsupported dna attribute"))
        })?;
    }
    Ok(out)
}

fn type_name_string(ty: &syn::Type) -> String {
    quote!(#ty).to_string().replace(' ', "")
}

fn derive_dna_impl(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let type_name = name.to_string();
    let type_id = type_name.clone();

    let field_exprs: Vec<proc_macro2::TokenStream> = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => {
                let mut exprs = Vec::new();
                for f in &fields.named {
                    let attr = parse_dna_attr(&f.attrs)?;
                    if attr.skip {
                        continue;
                    }
                    let field_ident = f.ident.as_ref().unwrap();
                    let field_id = field_ident.to_string();
                    let field_name = attr.name.unwrap_or_else(|| field_id.clone());
                    let field_type = attr
                        .type_name
                        .unwrap_or_else(|| type_name_string(&f.ty));
                    let read_only = attr.read_only;
                    let mut expr = quote! {
                        crate::dna::FieldDna::new(#field_id, #field_name, #field_type)
                    };
                    if read_only {
                        expr = quote! { #expr.read_only() };
                    }
                    exprs.push(expr);
                }
                exprs
            }
            Fields::Unnamed(fields) => {
                let mut exprs = Vec::new();
                for (i, f) in fields.unnamed.iter().enumerate() {
                    let attr = parse_dna_attr(&f.attrs)?;
                    if attr.skip {
                        continue;
                    }
                    let field_id = i.to_string();
                    let field_name = attr.name.unwrap_or_else(|| field_id.clone());
                    let field_type = attr
                        .type_name
                        .unwrap_or_else(|| type_name_string(&f.ty));
                    let read_only = attr.read_only;
                    let mut expr = quote! {
                        crate::dna::FieldDna::new(#field_id, #field_name, #field_type)
                    };
                    if read_only {
                        expr = quote! { #expr.read_only() };
                    }
                    exprs.push(expr);
                }
                exprs
            }
            Fields::Unit => Vec::new(),
        },
        Data::Enum(_) => Vec::new(),
        Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                name,
                "DnaObjectable cannot be derived for unions",
            ));
        }
    };

    Ok(quote! {
        impl crate::dna::DnaObject for #name {
            fn dna() -> &'static crate::dna::Dna {
                const FIELDS: &[crate::dna::FieldDna] = &[#(#field_exprs),*];
                const DNA: crate::dna::Dna = crate::dna::Dna::new(#type_id, #type_name, FIELDS);
                &DNA
            }
        }
    })
}

/// Weaverail DNA (静的スキーマ定義) を導出するプロシージャルマクロ。
#[proc_macro_derive(DnaObjectable, attributes(dna))]
pub fn derive_dna_objectable(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    match derive_dna_impl(input) {
        Ok(ts) => TokenStream::from(ts),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Weaverail DNA (静的スキーマ定義) を導出するプロシージャルマクロ (エイリアス)。
#[proc_macro_derive(WeaverailDNA, attributes(dna))]
pub fn derive_weaverail_dna(item: TokenStream) -> TokenStream {
    derive_dna_objectable(item)
}

/// Weaverail RNA (実行時フィールドアクセス) を導出するプロシージャルマクロ。
#[proc_macro_derive(RnaObjectable)]
pub fn derive_weaverail_rna(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let name = &input.ident;

    let expanded = match &input.data {
        // ==========================================
        // 1. Struct (構造体 & タプル構造体) の場合
        // ==========================================
        Data::Struct(data) => {
            let mut get_arms = Vec::new();
            let mut get_mut_arms = Vec::new();
            let mut set_arms = Vec::new();
            let mut to_heddle = Vec::new();
            let mut stack_count_arms = Vec::new();
            let mut heap_count_arms = Vec::new();

            match &data.fields {
                // ① 名前付きフィールド構造体: struct Station { id: String, name: String }
                Fields::Named(fields) => {
                    for f in &fields.named {
                        let field_name = f.ident.as_ref().unwrap();
                        let field_str = field_name.to_string();

                        get_arms.push(quote! {
                            #field_str => Some(&self.#field_name as &dyn crate::model::RnaObject),
                        });

                        get_mut_arms.push(quote! {
                            #field_str => Some(&mut self.#field_name as &mut dyn crate::model::RnaObject),
                        });

                        set_arms.push(quote! {
                            #field_str => {
                                self.#field_name = value.try_into().map_err(|_| crate::model::RnaError::TypeMismatch)?;
                                Ok(())
                            }
                        });

                        to_heddle.push(quote! {
                            obj.insert(crate::path::Heddle::String(stringify!(#field_name).to_string()), self.#field_name.to_heddle()?);
                        });

                        stack_count_arms.push(quote! {
                            + self.#field_name.get_stack_memory_size()
                        });
                        heap_count_arms.push(quote! {
                            + self.#field_name.get_heap_memory_size()
                        });
                    }
                }

                // ② タプル構造体: struct StationId(pub String) や struct GeoPoint(f64, f64)
                Fields::Unnamed(fields) => {
                    for (i, _) in fields.unnamed.iter().enumerate() {
                        let index = syn::Index::from(i); // self.0, self.1 用のインデックス表現
                        let idx_str = i.to_string(); // "0", "1" 用の文字列

                        get_arms.push(quote! {
                            #idx_str => Some(&self.#index as &dyn crate::model::RnaObject),
                        });

                        get_mut_arms.push(quote! {
                            #idx_str => Some(&mut self.#index as &mut dyn crate::model::RnaObject),
                        });

                        set_arms.push(quote! {
                            #idx_str => {
                                self.#index = value.try_into().map_err(|_| crate::model::RnaError::TypeMismatch)?;
                                Ok(())
                            }
                        });

                        to_heddle.push(quote! {
                            obj.insert(crate::path::Heddle::String(#idx_str.to_string()), self.#index.to_heddle()?);
                        });
                    }
                }

                // ③ ユニット構造体: struct EmptyMarker;
                Fields::Unit => {}
            }

            quote! {
                impl crate::model::RnaObject for #name {
                    fn rna_get(&self, key: &str) -> Option<&dyn crate::model::RnaObject> {
                        match key {
                            #(#get_arms)*
                            _ => None,
                        }
                    }

                    fn rna_get_mut(&mut self, key: &str) -> Option<&mut dyn crate::model::RnaObject> {
                        match key {
                            #(#get_mut_arms)*
                            _ => None,
                        }
                    }

                    fn rna_set(&mut self, key: &str, value: crate::path::Heddle) -> Result<(), crate::model::RnaError> {
                        match key {
                            #(#set_arms)*
                            _ => Err(crate::model::RnaError::FieldNotFound(key.to_string())),
                        }
                    }

                    fn as_any(&self) -> &dyn std::any::Any {
                        self
                    }

                    fn to_heddle(&self) -> Option<crate::path::Heddle> {
                        let mut obj = ::indexmap::IndexMap::new();
                        #(#to_heddle)*

                        Some(crate::path::Heddle::Compound(obj))
                    }
                }

                impl TryFrom<crate::path::Heddle> for #name {
                    type Error = crate::model::RnaError;

                    fn try_from(value: crate::path::Heddle) -> Result<Self, Self::Error> {
                        value.try_into().map_err(|_| crate::model::RnaError::TypeMismatch)
                    }
                }

                impl crate::primitives::TotalSizable<#name> for #name {
                    fn get_stack_memory_size(&self) -> usize {
                        0 #(#stack_count_arms)*
                    }
                    fn get_heap_memory_size(&self) -> usize {
                        0 #(#heap_count_arms)*
                    }
                }
            }
        }

        // ==========================================
        // 2. Enum (内部フィールド深掘り対応) の場合
        // ==========================================
        Data::Enum(data) => {
            let mut get_arms = Vec::new();
            let mut get_mut_arms = Vec::new();
            let mut set_arms = Vec::new();
            let mut stack_count_arms = Vec::new();
            let mut heap_count_arms = Vec::new();

            for variant in &data.variants {
                let v_ident = &variant.ident;

                match &variant.fields {
                    // ① 名前付きフィールドバリアント: Branch { target_station_id, switch_speed_limit }
                    Fields::Named(fields) => {
                        let mut inner_get = Vec::new();
                        let mut inner_get_mut = Vec::new();
                        let mut inner_set = Vec::new();
                        let mut inner_stack_count_arms = Vec::new();
                        let mut inner_heap_count_arms = Vec::new();

                        let field_names: Vec<_> = fields
                            .named
                            .iter()
                            .map(|f| f.ident.as_ref().unwrap())
                            .collect();

                        for field_name in &field_names {
                            let field_str = field_name.to_string();

                            inner_get.push(quote! {
                                #field_str => Some(#field_name as &dyn crate::model::RnaObject),
                            });
                            inner_get_mut.push(quote! {
                                #field_str => Some(#field_name as &mut dyn crate::model::RnaObject),
                            });
                            inner_set.push(quote! {
                                #field_str => {
                                    *#field_name = value.try_into().map_err(|_| crate::model::RnaError::TypeMismatch)?;
                                    Ok(())
                                }
                            });
                            inner_stack_count_arms.push(quote! {
                                + #field_name.get_stack_memory_size()
                            });
                            inner_heap_count_arms.push(quote! {
                                + #field_name.get_heap_memory_size()
                            });
                        }

                        get_arms.push(quote! {
                            Self::#v_ident { #(#field_names),* } => match key {
                                #(#inner_get)*
                                _ => None,
                            },
                        });
                        get_mut_arms.push(quote! {
                            Self::#v_ident { #(#field_names),* } => match key {
                                #(#inner_get_mut)*
                                _ => None,
                            },
                        });
                        set_arms.push(quote! {
                            Self::#v_ident { #(#field_names),* } => match key {
                                #(#inner_set)*
                                _ => Err(crate::model::RnaError::FieldNotFound(key.to_string())),
                            },
                        });
                        stack_count_arms.push(quote! {
                            Self::#v_ident { #(#field_names),* } => 0 #(#inner_stack_count_arms)*,
                        });
                        heap_count_arms.push(quote! {
                            Self::#v_ident { #(#field_names),* } => 0 #(#inner_heap_count_arms)*,
                        });
                    }

                    // ② タプル型バリアント: Sub(u32, String) -> インデックス "0", "1" でアクセス
                    Fields::Unnamed(fields) => {
                        let bindings: Vec<_> = (0..fields.unnamed.len())
                            .map(|i| quote::format_ident!("f{}", i))
                            .collect();

                        let mut inner_get = Vec::new();
                        let mut inner_get_mut = Vec::new();
                        let mut inner_set = Vec::new();
                        let mut inner_stack_count_arms = Vec::new();
                        let mut inner_heap_count_arms = Vec::new();

                        for (i, binding) in bindings.iter().enumerate() {
                            let idx_str = i.to_string();

                            inner_get.push(quote! {
                                #idx_str => Some(#binding as &dyn crate::model::RnaObject),
                            });
                            inner_get_mut.push(quote! {
                                #idx_str => Some(#binding as &mut dyn crate::model::RnaObject),
                            });
                            inner_set.push(quote! {
                                #idx_str => {
                                    *#binding = value.try_into().map_err(|_| crate::model::RnaError::TypeMismatch)?;
                                    Ok(())
                                }
                            });
                            inner_stack_count_arms.push(quote! {
                                + #binding.get_stack_memory_size()
                            });
                            inner_heap_count_arms.push(quote! {
                                + #binding.get_heap_memory_size()
                            });
                        }

                        get_arms.push(quote! {
                            Self::#v_ident(#(#bindings),*) => match key {
                                #(#inner_get)*
                                _ => None,
                            },
                        });
                        get_mut_arms.push(quote! {
                            Self::#v_ident(#(#bindings),*) => match key {
                                #(#inner_get_mut)*
                                _ => None,
                            },
                        });
                        set_arms.push(quote! {
                            Self::#v_ident(#(#bindings),*) => match key {
                                #(#inner_set)*
                                _ => Err(crate::model::RnaError::FieldNotFound(key.to_string())),
                            },
                        });
                        stack_count_arms.push(quote! {
                            Self::#v_ident ( #(#bindings),* ) => 0 #(#inner_stack_count_arms)*,
                        });
                        heap_count_arms.push(quote! {
                            Self::#v_ident ( #(#bindings),* ) => 0 #(#inner_heap_count_arms)*,
                        });
                    }

                    // ③ ユニットバリアント: Main
                    Fields::Unit => {
                        get_arms.push(quote! {
                            Self::#v_ident => None,
                        });
                        get_mut_arms.push(quote! {
                            Self::#v_ident => None,
                        });
                        set_arms.push(quote! {
                            Self::#v_ident => Err(crate::model::RnaError::FieldNotFound(key.to_string())),
                        });
                        stack_count_arms.push(quote! {
                            Self::#v_ident => 0,
                        });
                        heap_count_arms.push(quote! {
                            Self::#v_ident => 0,
                        });
                    }
                }
            }

            quote! {
                impl crate::model::RnaObject for #name {
                    fn rna_get(&self, key: &str) -> Option<&dyn crate::model::RnaObject> {
                        match self {
                            #(#get_arms)*
                        }
                    }

                    fn rna_get_mut(&mut self, key: &str) -> Option<&mut dyn crate::model::RnaObject> {
                        match self {
                            #(#get_mut_arms)*
                        }
                    }

                    fn rna_set(&mut self, key: &str, value: crate::path::Heddle) -> Result<(), crate::model::RnaError> {
                        match self {
                            #(#set_arms)*
                        }
                    }

                    fn as_any(&self) -> &dyn std::any::Any {
                        self
                    }
                }

                impl TryFrom<crate::path::Heddle> for #name {
                    type Error = crate::model::RnaError;

                    fn try_from(value: crate::path::Heddle) -> Result<Self, Self::Error> {
                        value.try_into().map_err(|_| crate::model::RnaError::TypeMismatch)
                    }
                }

                impl crate::primitives::TotalSizable<#name> for #name {
                    fn get_stack_memory_size(&self) -> usize {
                        match self {
                            #(#stack_count_arms)*
                        }
                    }
                    fn get_heap_memory_size(&self) -> usize {
                        match self {
                            #(#heap_count_arms)*
                        }
                    }
                }
            }
        }

        _ => panic!("RnaObjectable can only be derived for structs and enums"),
    };

    TokenStream::from(expanded)
}
