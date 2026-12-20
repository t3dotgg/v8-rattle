// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

//! The instance types. Those of classes are in `instance_types_of_classes.rs`, which metagen writes. In C++ all are in `src/objects/instance-type.h`.
use crate::src::objects::instance_type::{
    kConsStringTag, kExternalStringTag, kInternalizedTag, kNotInternalizedTag, kOneByteStringTag, kSeqStringTag,
    kSharedStringTag, kSlicedStringTag, kThinStringTag, kTwoByteStringTag, kUncachedExternalStringTag,
};

pub use crate::instance_types_of_classes::*;

// Strings have a bit for each of their properties.
macro_rules! string_types {
    ($($name:ident = $first:ident $(| $more:ident)*;)*) => { $(pub const $name: u16 = $first as u16 $(| $more as u16)*;)* };
}

string_types! {
    INTERNALIZED_TWO_BYTE_STRING_TYPE = kTwoByteStringTag | kSeqStringTag | kInternalizedTag;
    INTERNALIZED_ONE_BYTE_STRING_TYPE = kOneByteStringTag | kSeqStringTag | kInternalizedTag;
    EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE = kTwoByteStringTag | kExternalStringTag | kInternalizedTag;
    EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE = kOneByteStringTag | kExternalStringTag | kInternalizedTag;
    UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE = EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE | kUncachedExternalStringTag | kInternalizedTag;
    UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE = EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE | kUncachedExternalStringTag | kInternalizedTag;
    SEQ_TWO_BYTE_STRING_TYPE = INTERNALIZED_TWO_BYTE_STRING_TYPE | kNotInternalizedTag;
    SEQ_ONE_BYTE_STRING_TYPE = INTERNALIZED_ONE_BYTE_STRING_TYPE | kNotInternalizedTag;
    CONS_TWO_BYTE_STRING_TYPE = kTwoByteStringTag | kConsStringTag | kNotInternalizedTag;
    CONS_ONE_BYTE_STRING_TYPE = kOneByteStringTag | kConsStringTag | kNotInternalizedTag;
    SLICED_TWO_BYTE_STRING_TYPE = kTwoByteStringTag | kSlicedStringTag | kNotInternalizedTag;
    SLICED_ONE_BYTE_STRING_TYPE = kOneByteStringTag | kSlicedStringTag | kNotInternalizedTag;
    EXTERNAL_TWO_BYTE_STRING_TYPE = EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE | kNotInternalizedTag;
    EXTERNAL_ONE_BYTE_STRING_TYPE = EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE | kNotInternalizedTag;
    UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE = UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE | kNotInternalizedTag;
    UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE = UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE | kNotInternalizedTag;
    THIN_TWO_BYTE_STRING_TYPE = kTwoByteStringTag | kThinStringTag | kNotInternalizedTag;
    THIN_ONE_BYTE_STRING_TYPE = kOneByteStringTag | kThinStringTag | kNotInternalizedTag;
    SHARED_SEQ_TWO_BYTE_STRING_TYPE = SEQ_TWO_BYTE_STRING_TYPE | kSharedStringTag;
    SHARED_SEQ_ONE_BYTE_STRING_TYPE = SEQ_ONE_BYTE_STRING_TYPE | kSharedStringTag;
    SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE = EXTERNAL_TWO_BYTE_STRING_TYPE | kSharedStringTag;
    SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE = EXTERNAL_ONE_BYTE_STRING_TYPE | kSharedStringTag;
    SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE = UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE | kSharedStringTag;
    SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE = UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE | kSharedStringTag;
}

// Pseudo-types.
pub const FIRST_UNIQUE_NAME_TYPE: u16 = INTERNALIZED_TWO_BYTE_STRING_TYPE;
pub const LAST_UNIQUE_NAME_TYPE: u16 = SYMBOL_TYPE;
pub const FIRST_NONSTRING_TYPE: u16 = SYMBOL_TYPE;
// This is a convenience alias to minimize the code churn from splitting
// JSFunction into JSFunctionWithoutPrototype and JSFunctionWithPrototype.
// Prefer using it instead of JS_FUNCTION_WITH_PROTOTYPE_TYPE.
pub const JS_FUNCTION_TYPE: u16 = JS_FUNCTION_WITH_PROTOTYPE_TYPE;
// Callable JS Functions are all JS Functions except class constructors.
pub const FIRST_CALLABLE_JS_FUNCTION_TYPE: u16 = FIRST_JS_FUNCTION_TYPE;
pub const LAST_CALLABLE_JS_FUNCTION_TYPE: u16 = JS_CLASS_CONSTRUCTOR_TYPE - 1;
// Boundary for testing JSReceivers that need special property lookup handling
pub const LAST_SPECIAL_RECEIVER_TYPE: u16 = LAST_JS_SPECIAL_OBJECT_TYPE;
// Boundary case for testing JSReceivers that may have elements while having
// an empty fixed array as elements backing store. This is true for string
// wrappers.
pub const LAST_CUSTOM_ELEMENTS_RECEIVER: u16 = LAST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE;

// Convenient names for things where the generated name is awkward:
pub const FIRST_TYPE: u16 = FIRST_HEAP_OBJECT_TYPE;
pub const LAST_TYPE: u16 = LAST_HEAP_OBJECT_TYPE;
pub const BIGINT_TYPE: u16 = BIG_INT_BASE_TYPE;

// TODO(ishell): define a dedicated instance type for DependentCode to
// simplify CodeSerializer.
pub const DEPENDENT_CODE_TYPE: u16 = WEAK_ARRAY_LIST_TYPE;

/// The numbers that V8's API has. An embedder sees them, so metagen's table fixes the values of these types.
pub mod api {
    pub const kFirstNonstringType: i32 = super::FIRST_NONSTRING_TYPE as i32;
    pub const kOddballType: i32 = super::ODDBALL_TYPE as i32;
    pub const kForeignType: i32 = super::FOREIGN_TYPE as i32;
    pub const kJSSpecialApiObjectType: i32 = super::JS_SPECIAL_API_OBJECT_TYPE as i32;
    pub const kJSObjectType: i32 = super::JS_OBJECT_TYPE as i32;
    pub const kFirstJSApiObjectType: i32 = super::FIRST_JS_API_OBJECT_TYPE as i32;
    pub const kLastJSApiObjectType: i32 = super::LAST_JS_API_OBJECT_TYPE as i32;
}
