//! Finds the functions marked `#[shitae_component::component]` in a crate's sources and
//! reads what an adapter needs: the path to call and each argument's name and type.

use std::path::{Path, PathBuf};

use syn::{FnArg, Item, Pat, Type};

/// An argument type a document value converts to (`shitae_render::ComponentArgument`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArgumentType {
    SharedString,
    String,
    Bool,
    Int,
}

impl ArgumentType {
    fn from_type(ty: &Type) -> Option<ArgumentType> {
        let Type::Path(path) = ty else {
            return None;
        };
        match path.path.segments.last()?.ident.to_string().as_str() {
            "SharedString" => Some(ArgumentType::SharedString),
            "String" => Some(ArgumentType::String),
            "bool" => Some(ArgumentType::Bool),
            "i64" => Some(ArgumentType::Int),
            _ => None,
        }
    }

    /// The document type the argument is filled from, as the generated launcher names it.
    pub fn document_type(self) -> &'static str {
        match self {
            ArgumentType::SharedString | ArgumentType::String => "shitae::PropType::Text",
            ArgumentType::Bool => "shitae::PropType::Bool",
            ArgumentType::Int => "shitae::PropType::Int",
        }
    }

    /// The type as the generated launcher names it.
    pub fn rust(self) -> &'static str {
        match self {
            ArgumentType::SharedString => "shitae::gpui::SharedString",
            ArgumentType::String => "String",
            ArgumentType::Bool => "bool",
            ArgumentType::Int => "i64",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FoundComponent {
    /// The function's name: the name a document gives in `Component(name: …)`.
    pub name: String,
    /// The modules from the crate root to the function (`["option_row"]`).
    pub module_path: Vec<String>,
    pub arguments: Vec<(String, ArgumentType)>,
    /// Where it was found, for messages.
    pub file: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("{0}: {1}")]
    Read(PathBuf, std::io::Error),
    #[error("{0}: not Rust syn can parse: {1}")]
    Parse(PathBuf, syn::Error),
    #[error("{file}: component `{name}`: {problem}")]
    Unsupported {
        file: PathBuf,
        name: String,
        problem: String,
    },
    #[error("component `{0}` is defined twice ({1} and {2}); a document names it by function name")]
    Duplicate(String, PathBuf, PathBuf),
}

/// Every component under `src_dir` (a crate's `src/`), sorted by name.
pub fn scan_crate(src_dir: &Path) -> Result<Vec<FoundComponent>, ScanError> {
    let mut files = Vec::new();
    collect_rust_files(src_dir, &mut files)?;
    files.sort();
    let mut found: Vec<FoundComponent> = Vec::new();
    for file in files {
        let text =
            std::fs::read_to_string(&file).map_err(|error| ScanError::Read(file.clone(), error))?;
        let parsed =
            syn::parse_file(&text).map_err(|error| ScanError::Parse(file.clone(), error))?;
        let module_path = module_path_of(src_dir, &file);
        scan_items(&parsed.items, &module_path, &file, &mut found)?;
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    for pair in found.windows(2) {
        if pair[0].name == pair[1].name {
            return Err(ScanError::Duplicate(
                pair[0].name.clone(),
                pair[0].file.clone(),
                pair[1].file.clone(),
            ));
        }
    }
    Ok(found)
}

fn collect_rust_files(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), ScanError> {
    let entries = std::fs::read_dir(dir).map_err(|error| ScanError::Read(dir.to_owned(), error))?;
    for entry in entries {
        let path = entry
            .map_err(|error| ScanError::Read(dir.to_owned(), error))?
            .path();
        if path.is_dir() {
            collect_rust_files(&path, files)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

/// `src/lib.rs` and `src/main.rs` are the root; `src/a/b.rs` and `src/a/b/mod.rs` are `a::b`.
pub fn module_path_of(src_dir: &Path, file: &Path) -> Vec<String> {
    let Ok(relative) = file.strip_prefix(src_dir) else {
        return Vec::new();
    };
    let mut parts: Vec<String> = relative
        .with_extension("")
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    if parts.last().is_some_and(|last| last == "mod") {
        parts.pop();
    }
    if parts.len() == 1 && (parts[0] == "lib" || parts[0] == "main") {
        parts.clear();
    }
    parts
}

fn is_component_attribute(attribute: &syn::Attribute) -> bool {
    let segments: Vec<String> = attribute
        .path()
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    segments == ["shitae_component", "component"]
}

fn scan_items(
    items: &[Item],
    module_path: &[String],
    file: &Path,
    found: &mut Vec<FoundComponent>,
) -> Result<(), ScanError> {
    for item in items {
        match item {
            Item::Fn(function) if function.attrs.iter().any(is_component_attribute) => {
                found.push(read_component(function, module_path, file)?);
            }
            Item::Mod(module) => {
                if let Some((_, inner)) = &module.content {
                    let mut path = module_path.to_vec();
                    path.push(module.ident.to_string());
                    scan_items(inner, &path, file, found)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn read_component(
    function: &syn::ItemFn,
    module_path: &[String],
    file: &Path,
) -> Result<FoundComponent, ScanError> {
    let name = function.sig.ident.to_string();
    let unsupported = |problem: String| ScanError::Unsupported {
        file: file.to_owned(),
        name: name.clone(),
        problem,
    };
    if !function.sig.generics.params.is_empty() {
        return Err(unsupported(
            "generic parameters cannot be filled from a document".into(),
        ));
    }
    let mut arguments = Vec::new();
    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            return Err(unsupported(
                "a method cannot be a component; use a free function".into(),
            ));
        };
        let Pat::Ident(pattern) = typed.pat.as_ref() else {
            return Err(unsupported("every argument needs a plain name".into()));
        };
        let argument = pattern.ident.to_string();
        let ty = ArgumentType::from_type(&typed.ty).ok_or_else(|| {
            unsupported(format!(
                "argument `{argument}`: only SharedString, String, bool and i64 come from a document"
            ))
        })?;
        arguments.push((argument, ty));
    }
    Ok(FoundComponent {
        name,
        module_path: module_path.to_vec(),
        arguments,
        file: file.to_owned(),
    })
}
