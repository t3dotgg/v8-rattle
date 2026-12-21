// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-constructor.h

use crate::src::common::globals::{MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::js_array::JSArray;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltins {
    pub _empty: u8,
}
// FastNewFunctionContext can only allocate closures which fit in the
// new space.
const _: () = assert!(
    Context::ELEMENTS_OFFSET
        + (ConstructorBuiltins::MAXIMUM_SLOTS + ContextField::MIN_CONTEXT_SLOTS as i32) * TAGGED_SIZE
        < MAX_REGULAR_HEAP_OBJECT_SIZE
);

impl ConstructorBuiltins {
    #[inline]
    pub unsafe fn maximum_function_context_slots() -> i32 {
        if V8_FLAGS.test_small_max_function_context_stub_size.to_value() {
            Self::SMALL_MAXIMUM_SLOTS
        } else {
            Self::MAXIMUM_SLOTS
        }
    }

    /// Maximum number of elements in copied array (chosen so that even an array
    /// backed by a double backing store will fit into new-space).
    pub const MAXIMUM_CLONED_SHALLOW_ARRAY_ELEMENTS: i32 = JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY;

    /// Maximum number of properties in copied object so that the properties store
    /// will fit into new-space. This constant is based on the assumption that
    /// NameDictionaries are 50% over-allocated.
    pub const MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES: i32 =
        HashTable::<NameDictionary, NameDictionaryShape>::MAX_REGULAR_CAPACITY / 3 * 2;

    pub const MAXIMUM_SLOTS: i32 = (MAX_REGULAR_HEAP_OBJECT_SIZE - Context::TODO_HEADER_SIZE) / TAGGED_SIZE - 1;

    pub const SMALL_MAXIMUM_SLOTS: i32 = 10;
}
