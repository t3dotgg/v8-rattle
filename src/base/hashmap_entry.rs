// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap-entry.h

use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_31, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::hashmap::{Exists, Hash, NewWithKey};
use crate::src::handles::handles::Handle;
use crate::src::objects::union::UnionContextCell;
use rt::{Place as _, Ptr, Text as _};

/// Marker type for hashmaps without a value (i.e. hashsets). These won't
/// allocate space for the value in the entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoHashMapValue {
    pub _empty: u8,
}

/// HashMap entries are (key, value, hash) triplets, with a boolean indicating if
/// they are an empty entry. Some clients may not need to use the value slot
/// (e.g. implementers of sets, where the key is the value), in which case they
/// should use NoHashMapValue.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry<Key, Value> {
    pub key: Key,
    pub value: Value,
    pub hash_and_exists: u32,
}

impl<Key: Copy, T: Copy> TemplateHashMapEntry<Key, Ptr<T>> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().key = other.key;
        self.m().value = other.value;
        self.m().hash_and_exists = other.hash_and_exists;
        self.p()
    }

    #[inline]
    pub unsafe fn hash(&self) -> u32 {
        BitField::<u32, 0, 31, u32>::decode::<{ BitField::<u32, 0, 31, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
            self.hash_and_exists,
        )
    }

    #[inline]
    pub unsafe fn exists_2(&self) -> bool {
        <BitField<bool, 31, 1>>::decode::<{ <BitField<bool, 31, 1>>::MASK_BOOL }>(self.hash_and_exists)
    }

    #[inline]
    pub unsafe fn clear(&self) {
        self.m().hash_and_exists = <BitField<bool, 31, 1>>::update::<
            { <BitField<bool, 31, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_31 },
        >(self.hash_and_exists, false);
    }
}

pub type TemplateHashMapEntryMap = TemplateHashMapEntry<Handle<UnionContextCell>, Flags<u32, u32, u32>>;

impl<Key: Copy, Value: Copy> TemplateHashMapEntry<Key, Value> {
    #[inline]
    pub unsafe fn new(key: Key, value: Value, hash: u32) -> Self {
        Self {
            key,
            value,
            hash_and_exists: BitField::<u32, 0, 31, u32>::encode::<
                { BitField::<u32, 0, 31, u32>::MAX },
                { BIT_FIELD_SHIFT_0 },
            >(hash)
                | <BitField<bool, 31, 1>>::encode::<{ BIT_FIELD_SHIFT_31 }>(true),
        }
    }

    #[inline]
    pub unsafe fn hash_2(self) -> u32 {
        BitField::<u32, 0, 31, u32>::decode::<{ BitField::<u32, 0, 31, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
            self.hash_and_exists,
        )
    }

    #[inline]
    pub unsafe fn exists(self) -> bool {
        <BitField<bool, 31, 1>>::decode::<{ <BitField<bool, 31, 1>>::MASK_BOOL }>(self.hash_and_exists)
    }
}

pub const HASH_VALUE_MASK: u32 = BitField::<u32, 0, 31, u32>::MAX;

impl<Key: Copy, Value: Copy> NewWithKey<Key, Value> for TemplateHashMapEntry<Key, Value> {
    #[inline(always)]
    unsafe fn new(key: Key, value: Value, hash: u32) -> Self {
        TemplateHashMapEntry::<Key, Value>::new(key, value, hash)
    }
}

impl<T: Copy> Hash for TemplateHashMapEntry<T, u32> {
    #[inline(always)]
    unsafe fn hash(&self) -> u32 { TemplateHashMapEntry::<T, u32>::hash_2(*self) }
}

impl<T: Copy> Hash for TemplateHashMapEntry<T, i32> {
    #[inline(always)]
    unsafe fn hash(&self) -> u32 { TemplateHashMapEntry::<T, i32>::hash_2(*self) }
}

rt::forward!(TemplateHashMapEntryMap as Hash: hash(self) -> u32 = Self::hash_2);

impl<Key: Copy, T: Copy> Hash for TemplateHashMapEntry<Key, Ptr<T>> {
    #[inline(always)]
    unsafe fn hash(&self) -> u32 { TemplateHashMapEntry::<Key, Ptr<T>>::hash(self) }
}

impl<T: Copy> Exists for TemplateHashMapEntry<T, u32> {
    #[inline(always)]
    unsafe fn exists(&self) -> bool { TemplateHashMapEntry::<T, u32>::exists(*self) }
}

impl<T: Copy> Exists for TemplateHashMapEntry<T, i32> {
    #[inline(always)]
    unsafe fn exists(&self) -> bool { TemplateHashMapEntry::<T, i32>::exists(*self) }
}

rt::forward!(TemplateHashMapEntryMap as Exists: exists(self) -> bool = Self::exists);

impl<Key: Copy, T: Copy> Exists for TemplateHashMapEntry<Key, Ptr<T>> {
    #[inline(always)]
    unsafe fn exists(&self) -> bool { TemplateHashMapEntry::<Key, Ptr<T>>::exists_2(self) }
}

/// Specialization for no value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntryAstRawString {
    pub key: Ptr<AstRawString>,
    pub hash_and_exists: u32,
}

impl TemplateHashMapEntryAstRawString {
    /// Value in union with key to not take up space.
    #[inline(always)]
    pub unsafe fn value(&self) -> Ptr<NoHashMapValue> { Ptr::new(&raw const self.key as *mut NoHashMapValue) }
}

impl TemplateHashMapEntryAstRawString {
    #[inline]
    pub unsafe fn new(key: Ptr<AstRawString>, value: NoHashMapValue, hash: u32) -> Self {
        Self {
            key,
            hash_and_exists: BitField::<u32, 0, 31, u32>::encode::<
                { BitField::<u32, 0, 31, u32>::MAX },
                { BIT_FIELD_SHIFT_0 },
            >(hash)
                | <BitField<bool, 31, 1>>::encode::<{ BIT_FIELD_SHIFT_31 }>(true),
        }
    }

    pub const HASH_VALUE_MASK: u32 = BitField::<u32, 0, 31, u32>::MAX;

    #[inline]
    pub unsafe fn hash(self) -> u32 {
        BitField::<u32, 0, 31, u32>::decode::<{ BitField::<u32, 0, 31, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
            self.hash_and_exists,
        )
    }

    #[inline]
    pub unsafe fn exists(self) -> bool {
        <BitField<bool, 31, 1>>::decode::<{ <BitField<bool, 31, 1>>::MASK_BOOL }>(self.hash_and_exists)
    }
}

rt::forward!(TemplateHashMapEntryAstRawString as NewWithKey<Ptr<AstRawString>, NoHashMapValue>: new(key: Ptr<AstRawString>, value: NoHashMapValue, hash: u32) -> Self = Self::new);
