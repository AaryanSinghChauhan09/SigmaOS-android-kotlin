#![forbid(unsafe_code)]
//! SigmaOS-android-kotlin: Android Kotlin model.
//!
//! Real implementation: classes, functions, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Class {
    pub id: String,
    pub name: String,
    pub package: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub id: String,
    pub class_id: String,
    pub signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AndroidKotlinError {
    EmptyClassName,
    DuplicateClass(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AndroidKotlinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyClassName => write!(f, "class name must not be empty"),
            Self::DuplicateClass(id) => write!(f, "duplicate class {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AndroidKotlinError {}

pub struct AndroidKotlin {
    pub name: String,
    classes: BTreeMap<String, Class>,
    functions: BTreeMap<String, Function>,
}

impl AndroidKotlin {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            classes: BTreeMap::new(),
            functions: BTreeMap::new(),
        }
    }

    pub fn add_class(&mut self, c: Class) -> Result<(), AndroidKotlinError> {
        if c.name.trim().is_empty() {
            return Err(AndroidKotlinError::EmptyClassName);
        }
        let id = c.id.clone();
        if self.classes.contains_key(&id) {
            return Err(AndroidKotlinError::DuplicateClass(id.clone()));
        }
        self.classes.insert(id, c);
        Ok(())
    }

    pub fn class_count(&self) -> usize {
        self.classes.len()
    }

    pub fn get_class(&self, id: &str) -> Option<&Class> {
        self.classes.get(id)
    }

    pub fn add_function(&mut self, f: Function) {
        self.functions.insert(f.id.clone(), f);
    }

    pub fn get_function(&self, id: &str) -> Option<&Function> {
        self.functions.get(id)
    }
    /// Iterate all class entries in id-sorted order.
    pub fn class_items(&self) -> impl Iterator<Item = &Class> {
        self.classes.values()
    }
    /// Iterate all function entries in id-sorted order.
    pub fn function_items(&self) -> impl Iterator<Item = &Function> {
        self.functions.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.classes.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.package)].join("\t")
            ));
        }
        for e in self.functions.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.class_id), flat(&e.signature)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AndroidKotlinError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AndroidKotlinError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AndroidKotlinError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_class(Class {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        package: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_function(Function {
                        id: v[0].to_string(),
                        class_id: v[1].to_string(),
                        signature: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = AndroidKotlin::new("AndroidKotlin");
        assert_eq!(a.name, "AndroidKotlin");
        assert_eq!(a.class_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = AndroidKotlin::new("AndroidKotlin");
        let class = Class {
            id: "c1".into(),
            name: "MainActivity".into(),
            package: "com.example".into(),
        };
        a.add_class(class).unwrap();
        assert_eq!(a.class_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = AndroidKotlin::new("AndroidKotlin");
        let class = Class {
            id: "x".into(),
            name: "".into(),
            package: "x".into(),
        };
        assert!(a.add_class(class).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = AndroidKotlin::new("AndroidKotlin");
        let class = Class {
            id: "x".into(),
            name: "X".into(),
            package: "x".into(),
        };
        a.add_class(class).unwrap();
        let class2 = Class {
            id: "x".into(),
            name: "X".into(),
            package: "x".into(),
        };
        assert!(a.add_class(class2).is_err());
    }
}
