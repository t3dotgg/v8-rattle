// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-set-inl.h, src/objects/string-set.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::objects::casting::Cast_String__Object_Tagged;
use crate::src::objects::hash_table::HashTable_StringSet_StringSetShape;
use crate::src::objects::name::Name;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, Tagged_String_};
use crate::src::roots::roots::ReadOnlyRoots;

impl StringSetShape {
    #[inline]
    pub unsafe fn IsMatch(key: Tagged_String_, value: Tagged_Object) -> bool {
        String_::Equals(key.op_arrow(), Cast_String__Object_Tagged(value, SourceLocation::CurrentIfDebug()))
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: Tagged_String_) -> u32 {
        Name::EnsureHash(key.op_arrow() as *mut Name)
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, object: Tagged_Object) -> u32 {
        Name::EnsureHash(Cast_String__Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Name)
    }
}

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
    pub base: HashTable_StringSet_StringSetShape,
}
