//! Ergonomic wrapper over Pumpkin's flattened `nbt-tree`.
//!
//! Build with [`Nbt`], convert with `NbtTree::from(&nbt)`, read back with
//! `Nbt::try_from(&tree)`.

use std::{collections::BTreeMap, error::Error, fmt};

pub use pumpkin_plugin_api_v0_2::common::{NbtEntry, NbtTag, NbtTree};

/// Maximum nesting accepted when reading; also guards against cycles.
const MAX_DEPTH: usize = 32;

#[derive(Debug, Clone, PartialEq)]
pub enum Nbt {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<i8>),
    String(String),
    List(Vec<Nbt>),
    Compound(BTreeMap<String, Nbt>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

impl Nbt {
    #[must_use]
    pub fn compound() -> Self {
        Self::Compound(BTreeMap::new())
    }

    #[must_use]
    pub fn with(mut self, key: impl Into<String>, value: impl Into<Self>) -> Self {
        if let Self::Compound(map) = &mut self {
            map.insert(key.into(), value.into());
        }
        self
    }

    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Compound(map) => map.get(key),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }
}

/// The tree was malformed: bad index, cycle, or nested too deeply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidTree;

impl fmt::Display for InvalidTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid nbt tree")
    }
}

impl Error for InvalidTree {}

impl From<&Nbt> for NbtTree {
    fn from(nbt: &Nbt) -> Self {
        let mut tags = Vec::new();
        let root = flatten(nbt, &mut tags);
        Self { root, tags }
    }
}

fn flatten(nbt: &Nbt, tags: &mut Vec<NbtTag>) -> u32 {
    let tag = match nbt {
        Nbt::Byte(v) => NbtTag::Byte(*v),
        Nbt::Short(v) => NbtTag::Short(*v),
        Nbt::Int(v) => NbtTag::Int(*v),
        Nbt::Long(v) => NbtTag::Long(*v),
        Nbt::Float(v) => NbtTag::Float(*v),
        Nbt::Double(v) => NbtTag::Double(*v),
        Nbt::ByteArray(v) => NbtTag::ByteArray(v.clone()),
        Nbt::String(v) => NbtTag::StringTag(v.clone()),
        Nbt::IntArray(v) => NbtTag::IntArray(v.clone()),
        Nbt::LongArray(v) => NbtTag::LongArray(v.clone()),
        Nbt::List(items) => NbtTag::ListTag(items.iter().map(|i| flatten(i, tags)).collect()),
        Nbt::Compound(map) => NbtTag::Compound(
            map.iter()
                .map(|(key, value)| NbtEntry {
                    key: key.clone(),
                    value: flatten(value, tags),
                })
                .collect(),
        ),
    };
    let index = u32::try_from(tags.len()).expect("nbt tree exceeds u32::MAX tags");
    tags.push(tag);
    index
}

impl TryFrom<&NbtTree> for Nbt {
    type Error = InvalidTree;

    fn try_from(tree: &NbtTree) -> Result<Self, Self::Error> {
        read(tree, tree.root, 0)
    }
}

fn read(tree: &NbtTree, index: u32, depth: usize) -> Result<Nbt, InvalidTree> {
    if depth > MAX_DEPTH {
        return Err(InvalidTree);
    }
    let tag = tree.tags.get(index as usize).ok_or(InvalidTree)?;
    let child = |index| read(tree, index, depth + 1);

    Ok(match tag {
        NbtTag::Byte(v) => Nbt::Byte(*v),
        NbtTag::Short(v) => Nbt::Short(*v),
        NbtTag::Int(v) => Nbt::Int(*v),
        NbtTag::Long(v) => Nbt::Long(*v),
        NbtTag::Float(v) => Nbt::Float(*v),
        NbtTag::Double(v) => Nbt::Double(*v),
        NbtTag::ByteArray(v) => Nbt::ByteArray(v.clone()),
        NbtTag::StringTag(v) => Nbt::String(v.clone()),
        NbtTag::IntArray(v) => Nbt::IntArray(v.clone()),
        NbtTag::LongArray(v) => Nbt::LongArray(v.clone()),
        NbtTag::ListTag(children) => Nbt::List(
            children
                .iter()
                .map(|&i| child(i))
                .collect::<Result<_, _>>()?,
        ),
        NbtTag::Compound(entries) => Nbt::Compound(
            entries
                .iter()
                .map(|e| Ok((e.key.clone(), child(e.value)?)))
                .collect::<Result<BTreeMap<_, _>, InvalidTree>>()?,
        ),
    })
}

macro_rules! impl_from {
    ($($ty:ty => $variant:ident),* $(,)?) => {
        $(impl From<$ty> for Nbt {
            fn from(value: $ty) -> Self {
                Self::$variant(value.into())
            }
        })*
    };
}

impl_from! {
    i8 => Byte,
    i16 => Short,
    i32 => Int,
    i64 => Long,
    f32 => Float,
    f64 => Double,
    bool => Byte,
    &str => String,
    String => String,
    Vec<Nbt> => List,
}
