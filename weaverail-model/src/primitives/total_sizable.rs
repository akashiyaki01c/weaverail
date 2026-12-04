use std::{cell::Cell, collections::HashMap};

use indexmap::IndexMap;
use rustc_hash::FxHashMap;

use crate::model::{Time, id::WeaverailId};

/// ヒープとスタックのメモリ使用量を取得することができる型の特性
pub trait TotalSizable<T> {
    /// スタック上のメモリ使用量を取得する関数
    fn get_stack_memory_size(&self) -> usize {
        std::mem::size_of::<T>()
    }
    /// ヒープ上のメモリ使用量を取得する関数
    fn get_heap_memory_size(&self) -> usize;
    fn get_total_memory_size(&self) -> usize {
        self.get_stack_memory_size() + self.get_heap_memory_size()
    }
}

/// プリミティブ型に対してのボイラープレート
macro_rules! primitive_total_size {
    ($ty: ident) => {
        impl TotalSizable<$ty> for $ty {
            fn get_heap_memory_size(&self) -> usize {
                0
            }
        }
    };
}

primitive_total_size!(bool);
primitive_total_size!(u8);
primitive_total_size!(i8);
primitive_total_size!(u16);
primitive_total_size!(i16);
primitive_total_size!(u32);
primitive_total_size!(i32);
primitive_total_size!(u64);
primitive_total_size!(i64);
primitive_total_size!(u128);
primitive_total_size!(i128);
primitive_total_size!(f32);
primitive_total_size!(f64);
primitive_total_size!(char);
primitive_total_size!(WeaverailId);
primitive_total_size!(Time);

impl TotalSizable<String> for String {
    fn get_heap_memory_size(&self) -> usize {
        self.len()
    }
}

impl<T> TotalSizable<Vec<T>> for Vec<T>
where
    T: TotalSizable<T>,
{
    fn get_heap_memory_size(&self) -> usize {
        self.iter().fold(0, |b, c| b + c.get_total_memory_size())
    }
}

impl<K, V> TotalSizable<HashMap<K, V>> for HashMap<K, V>
where
    K: TotalSizable<K>,
    V: TotalSizable<V>,
{
    fn get_heap_memory_size(&self) -> usize {
        self.iter().fold(0, |b, (k, v)| {
            b + k.get_total_memory_size() + v.get_total_memory_size()
        })
    }
}

impl<K, V> TotalSizable<FxHashMap<K, V>> for FxHashMap<K, V>
where
    K: TotalSizable<K>,
    V: TotalSizable<V>,
{
    fn get_heap_memory_size(&self) -> usize {
        self.iter().fold(0, |b, (k, v)| {
            b + k.get_total_memory_size() + v.get_total_memory_size()
        })
    }
}

impl<K, V> TotalSizable<IndexMap<K, V>> for IndexMap<K, V>
where
    K: TotalSizable<K>,
    V: TotalSizable<V>,
{
    fn get_heap_memory_size(&self) -> usize {
        self.iter().fold(0, |b, (k, v)| {
            b + k.get_total_memory_size() + v.get_total_memory_size()
        })
    }
}

impl<T> TotalSizable<Option<T>> for Option<T>
where
    T: TotalSizable<T>,
{
    fn get_heap_memory_size(&self) -> usize {
        self.as_ref()
            .map_or(0, |value| value.get_heap_memory_size())
    }
}

impl<T> TotalSizable<Cell<T>> for Cell<T>
where
    T: TotalSizable<T> + Copy,
{
    fn get_heap_memory_size(&self) -> usize {
        self.get().get_heap_memory_size()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustc_hash::FxHashMap;

    #[test]
    fn primitives_have_only_stack_size() {
        let value = 42u32;
        assert_eq!(value.get_stack_memory_size(), std::mem::size_of::<u32>());
        assert_eq!(value.get_heap_memory_size(), 0);
        assert_eq!(
            value.get_total_memory_size(),
            std::mem::size_of::<u32>()
        );

        assert_eq!(true.get_heap_memory_size(), 0);
        assert_eq!(Time::new(1, 2, 3).get_heap_memory_size(), 0);
        assert_eq!(WeaverailId::new(1).get_heap_memory_size(), 0);
    }

    #[test]
    fn string_heap_size_is_length() {
        let value = String::from("hello");
        assert_eq!(value.get_heap_memory_size(), 5);
        assert_eq!(
            value.get_total_memory_size(),
            std::mem::size_of::<String>() + 5
        );
    }

    #[test]
    fn vec_sums_element_totals() {
        let values = vec![String::from("ab"), String::from("cde")];
        let expected =
            2 * std::mem::size_of::<String>() + 2 + 3;
        assert_eq!(values.get_heap_memory_size(), expected);
    }

    #[test]
    fn maps_sum_keys_and_values() {
        let mut hash_map = HashMap::new();
        hash_map.insert(String::from("ab"), 1u32);
        let expected =
            std::mem::size_of::<String>() + 2 + std::mem::size_of::<u32>();
        assert_eq!(hash_map.get_heap_memory_size(), expected);

        let mut fx_map = FxHashMap::default();
        fx_map.insert(String::from("ab"), 1u32);
        assert_eq!(fx_map.get_heap_memory_size(), expected);

        let mut index_map = IndexMap::new();
        index_map.insert(String::from("ab"), 1u32);
        assert_eq!(index_map.get_heap_memory_size(), expected);
    }

    #[test]
    fn option_and_cell_delegate_to_inner_value() {
        assert_eq!(None::<String>.get_heap_memory_size(), 0);
        assert_eq!(Some(String::from("abc")).get_heap_memory_size(), 3);

        let cell = Cell::new(7u32);
        assert_eq!(cell.get_heap_memory_size(), 0);
    }
}
