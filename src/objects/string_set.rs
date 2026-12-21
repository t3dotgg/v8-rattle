// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-set-inl.h, src/objects/string-set.h

use crate::src::objects::casting::cast;
use crate::src::objects::hash_table::{Hash, HashTable, IsMatch};
use crate::src::objects::objects::{HashForObject, Object};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSetShape {
    pub _empty: u8,
}

impl StringSetShape {
    pub const PREFIX_SIZE: i32 = 0;

    pub const ENTRY_SIZE: i32 = 1;

    pub const MATCH_NEEDS_HOLE_CHECK: bool = true;

    pub const DO_HASH_SPREADING: bool = false;

    pub const HASH_BITS: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSet {
    pub base: HashTable<StringSet, StringSetShape>,
}

rt::derives!(StringSet, base: HashTable<StringSet, StringSetShape>);

impl StringSetShape {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    // DCHECK(IsString(value));
    pub unsafe fn is_match(key: Tagged<String>, value: TaggedObject) -> bool {
        key.equals(cast::<String, Object, _, _>(value))
    }
}

rt::forward!(StringSetShape as IsMatch<Tagged<String>>: is_match(key: Tagged<String>, value: TaggedObject) -> bool = Self::is_match);

impl StringSetShape {
    #[inline]
    pub unsafe fn hash(roots: ReadOnlyRoots, key: Tagged<String>) -> u32 { key.ensure_hash() }
}

rt::forward!(StringSetShape as Hash<Tagged<String>>: hash(roots: ReadOnlyRoots, key: Tagged<String>) -> u32 = Self::hash);

impl StringSetShape {
    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, object: TaggedObject) -> u32 {
        cast::<String, Object, _, Tagged<String>>(object).ensure_hash()
    }
}

rt::forward!(StringSetShape as HashForObject: hash_for_object(roots: ReadOnlyRoots, object: TaggedObject) -> u32 = Self::hash_for_object);
