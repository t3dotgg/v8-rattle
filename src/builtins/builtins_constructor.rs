// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-constructor.h

use crate::src::common::globals::{kMaxRegularHeapObjectSize, kTaggedSize};
use crate::src::flags::flags::v8_flags;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::js_array::JSArray;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltins {
    pub _empty: u8,
}

impl ConstructorBuiltins {
    #[inline]
    pub unsafe fn MaximumFunctionContextSlots() -> i32 {
        if (*v8_flags.p()).test_small_max_function_context_stub_size.to_bool() {
            Self::kSmallMaximumSlots
        } else {
            Self::kMaximumSlots
        }
    }

    /// Maximum number of elements in copied array (chosen so that even an array
    /// backed by a double backing store will fit into new-space).
    pub const kMaximumClonedShallowArrayElements: i32 = JSArray::kInitialMaxFastElementArray;

    /// Maximum number of properties in copied object so that the properties store
    /// will fit into new-space. This constant is based on the assumption that
    /// NameDictionaries are 50% over-allocated.
    pub const kMaximumClonedShallowObjectProperties: i32 =
        HashTable::<NameDictionary, NameDictionaryShape>::kMaxRegularCapacity / 3 * 2;

    pub const kMaximumSlots: i32 = (kMaxRegularHeapObjectSize - Context::kTodoHeaderSize) / kTaggedSize - 1;

    pub const kSmallMaximumSlots: i32 = 10;
}
