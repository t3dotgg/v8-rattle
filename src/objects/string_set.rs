// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-set-inl.h, src/objects/string-set.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::name::Name;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;

impl StringSetShape {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn IsMatch(key: internal_Tagged_c3d49<String_, Tagged_HeapObject>, value: Tagged_Object) -> bool {
        String_::Equals(
            key.op_arrow(),
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(value, SourceLocation::CurrentIfDebug()),
        )
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> u32 {
        Name::EnsureHash(key.op_arrow() as *mut Name)
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, object: Tagged_Object) -> u32 {
        Name::EnsureHash(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(object, SourceLocation::CurrentIfDebug())
                .op_arrow() as *mut Name,
        )
    }
}

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSetShape {
    pub _empty: u8,
}

impl StringSetShape {
    pub const kPrefixSize: i32 = 0;

    pub const kEntrySize: i32 = 1;

    pub const kMatchNeedsHoleCheck: bool = true;

    pub const kDoHashSpreading: bool = false;

    pub const kHashBits: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSet {
    pub base: HashTable<StringSet, StringSetShape>,
}
