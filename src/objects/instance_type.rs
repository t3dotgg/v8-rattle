// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instance-type-inl.h, src/objects/instance-type.h

use crate::instance_types;
use crate::lib::array::array;
use crate::lib::optional::{
    OptionalCopyAssignBaseTrue, OptionalDestructBaseTrue, OptionalMoveAssignBaseTrue, OptionalMoveBaseTrue,
    OptionalMoveBaseU32Pair, __optional_copy_base, __optional_storage_base, optional, optional_2,
};
use crate::lib::utility::{PairInstanceType, pair};
use crate::src::base::bounds::{is_in_range_2, is_in_range_3};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::instance_type_checker::{STRING_MAP_LOWER_BOUND, STRING_MAP_UPPER_BOUND};
use crate::src::objects::map::Map;
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::RootIndex;

/// We use the full 16 bits of the instance_type field to encode heap object
/// instance types. All the high-order bits (bits 7-15) are cleared if the object
/// is a string, and contain set bits if it is not a string.
pub const IS_NOT_STRING_MASK: u32 = !(1u32 << 7).wrapping_sub(1);

pub const STRING_TAG: u32 = 0;

/// For strings, bits 0-2 indicate the representation of the string. In
/// particular, bit 0 indicates whether the string is direct or indirect.
pub const STRING_REPRESENTATION_MASK: u32 = (1 << 3) - 1;

pub type StringRepresentationTag = u32;
pub const kSeqStringTag: StringRepresentationTag = 0;
pub const kConsStringTag: StringRepresentationTag = 1;
pub const kExternalStringTag: StringRepresentationTag = 2;
pub const kSlicedStringTag: StringRepresentationTag = 3;
pub const kThinStringTag: StringRepresentationTag = 5;

pub const IS_INDIRECT_STRING_MASK: u32 = 1 << 0;

const _: () = assert!((kSeqStringTag & IS_INDIRECT_STRING_MASK) == 0);

const _: () = assert!((kExternalStringTag & IS_INDIRECT_STRING_MASK) == 0);

pub const THIN_STRING_TAG_BIT: u32 = 1 << 2;

// Assert that the THIN_STRING_TAG_BIT is only used in kThinStringTag.
const _: () = assert!((kSeqStringTag & THIN_STRING_TAG_BIT) == 0);

const _: () = assert!((kConsStringTag & THIN_STRING_TAG_BIT) == 0);

const _: () = assert!((kExternalStringTag & THIN_STRING_TAG_BIT) == 0);

const _: () = assert!((kSlicedStringTag & THIN_STRING_TAG_BIT) == 0);

const _: () = assert!((kThinStringTag & THIN_STRING_TAG_BIT) == THIN_STRING_TAG_BIT);

/// For strings, bit 3 indicates whether the string consists of two-byte
/// characters or one-byte characters.
pub const STRING_ENCODING_MASK: u32 = 1 << 3;

pub const kTwoByteStringTag: u32 = 0;

pub const kOneByteStringTag: u32 = 1 << 3;

/// Combined tags for convenience (add more if needed).
pub const STRING_REPRESENTATION_AND_ENCODING_MASK: u32 = STRING_REPRESENTATION_MASK | STRING_ENCODING_MASK;

pub const SEQ_ONE_BYTE_STRING_TAG: u32 = kSeqStringTag | kOneByteStringTag;

pub const SEQ_TWO_BYTE_STRING_TAG: u32 = kSeqStringTag | kTwoByteStringTag;

/// For strings, bit 4 indicates whether the data pointer of an external string
/// is cached. Note that the string representation is expected to be
/// kExternalStringTag.
pub const UNCACHED_EXTERNAL_STRING_MASK: u32 = 1 << 4;

pub const kUncachedExternalStringTag: u32 = 1 << 4;

/// For strings, bit 5 indicates that the string is accessible by more than one
/// thread. Note that a string that is allocated in the shared heap is not
/// accessible by more than one thread until it is explicitly shared (e.g. by
/// postMessage).
///
/// Runtime code that shares strings with other threads directly need to manually
/// set this bit.
///
/// TODO(v8:12007): External strings cannot be shared yet.
///
/// TODO(v8:12007): This bit is currently ignored on internalized strings, which
/// are either always shared or always not shared depending on
/// v8_flags.shared_string_table. This will be hardcoded once
/// v8_flags.shared_string_table is removed.
pub const SHARED_STRING_MASK: u32 = 1 << 5;

pub const kSharedStringTag: u32 = 1 << 5;

/// For strings, bit 6 indicates that the string is internalized (if not set) or
/// isn't (if set). It is the highest string bit so that it forms a contiguous
/// run with IS_NOT_STRING_MASK: the combined "is not an internalized string" mask
/// is then a logical immediate on arm64.
pub const IS_NOT_INTERNALIZED_MASK: u32 = 1 << 6;

pub const kNotInternalizedTag: u32 = 1 << 6;

pub const kInternalizedTag: u32 = 0;

const _: () = assert!((IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK) == !(IS_NOT_INTERNALIZED_MASK - 1));

/// A ConsString with an empty string as the right side is a candidate
/// for being shortcut by the garbage collector. We don't allocate any
/// non-flat internalized strings, so we do not shortcut them thereby
/// avoiding turning internalized strings into strings. The bit-masks
/// below contain the internalized bit as additional safety.
/// See heap.cc, mark-compact.cc and heap-visitor.cc.
pub const SHORTCUT_TYPE_MASK: u32 = IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK | STRING_REPRESENTATION_MASK;

pub const SHORTCUT_TYPE_TAG: u32 = kConsStringTag | kNotInternalizedTag;

#[inline]
pub unsafe fn is_shortcut_candidate(type_: i32) -> bool { (type_ as u32 & SHORTCUT_TYPE_MASK) == SHORTCUT_TYPE_TAG }

pub type InstanceType = u16;

// See the comment on the matching guard inside the enum above. Same
// rationale: file-scope references to symbols the harvest hasn't
// emitted yet are skipped during metagen's bootstrap parse.

/// This constant is defined outside of the InstanceType enum because the
/// string instance types are sparse and there's no such string instance type.
/// But it's still useful for range checks to have such a value.
pub const LAST_STRING_TYPE: InstanceType = instance_types::FIRST_NONSTRING_TYPE - 1;

const _: () = assert!((instance_types::FIRST_NONSTRING_TYPE as u32 & IS_NOT_STRING_MASK) != STRING_TAG);

const _: () = assert!(instance_types::JS_OBJECT_TYPE as i32 == crate::instance_types::api::kJSObjectType);

const _: () =
    assert!(instance_types::FIRST_JS_API_OBJECT_TYPE as i32 == crate::instance_types::api::kFirstJSApiObjectType);

const _: () =
    assert!(instance_types::LAST_JS_API_OBJECT_TYPE as i32 == crate::instance_types::api::kLastJSApiObjectType);

const _: () =
    assert!(instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == crate::instance_types::api::kJSSpecialApiObjectType);

const _: () = assert!((instance_types::CONS_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!((instance_types::CONS_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    (instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    (instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () =
    assert!((instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!((instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!((instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!((instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!((instance_types::SEQ_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!((instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    (instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    (instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () =
    assert!((instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!((instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    (instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32)
        < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    (instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32)
        < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () =
    assert!((instance_types::SLICED_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!((instance_types::SLICED_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!((instance_types::THIN_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!((instance_types::THIN_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    (instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32)
        < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    (instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32)
        < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    (instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    (instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32) < instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(instance_types::ACCESSOR_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ACCESSOR_PAIR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ACCESS_CHECK_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ALLOCATION_SITE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ARRAY_LIST_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ASYNC_RESUME_TASK_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ATOM_REG_EXP_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::AWAIT_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(instance_types::BIG_INT_BASE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::BLOCK_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::BREAK_POINT_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::BREAK_POINT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::BYTECODE_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::BYTECODE_WRAPPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::BYTE_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CALLABLE_TASK_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CALLBACK_TASK_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CALL_SITE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CATCH_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CELL_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CLASS_BOILERPLATE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CLASS_POSITIONS_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CODE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CODE_WRAPPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CONTEXT_CELL_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::COVERAGE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::CPP_GCMANAGED_BASE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::DEBUG_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::DESCRIPTOR_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::DOUBLE_STRING_CACHE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ENUM_CACHE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ERROR_STACK_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::EVAL_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::FEEDBACK_CELL_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::FEEDBACK_METADATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::FEEDBACK_VECTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::FILLER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::FOREIGN_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::FREE_SPACE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::FUNCTION_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::GLOBAL_DICTIONARY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::HASH_SEED_WRAPPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::HASH_TABLE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::HEAP_NUMBER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::HOLE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::INSTRUCTION_STREAM_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::INTERCEPTOR_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::INTERPRETER_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::IR_REG_EXP_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_API_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_ARRAY_BUFFER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_ARRAY_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_BOUND_FUNCTION_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_COLLATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_DATA_VIEW_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_DATE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_DISPLAY_NAMES_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_DURATION_FORMAT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_ERROR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_GENERATOR_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_GLOBAL_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_GLOBAL_PROXY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_LIST_FORMAT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_LOCALE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_MAP_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_MESSAGE_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_MODULE_NAMESPACE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_NUMBER_FORMAT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_PLURAL_RULES_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_PROMISE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_PROXY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_RAW_JSON_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_REG_EXP_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_SEGMENTER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_SEGMENTS_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_SET_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_SET_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_SHADOW_REALM_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_STRING_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_TEMPORAL_DURATION_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_TYPED_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_WEAK_MAP_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_WEAK_REF_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_WEAK_SET_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::LOAD_HANDLER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::MAP_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::MEGA_DOM_HANDLER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::MODULE_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::MODULE_REQUEST_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::NATIVE_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::NUMBER_DICTIONARY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ODDBALL_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(instance_types::ORDERED_HASH_MAP_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::ORDERED_HASH_SET_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::PREPARSE_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::PROMISE_CAPABILITY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(instance_types::PROMISE_REACTION_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(instance_types::PROPERTY_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::PROPERTY_CELL_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::PROTOTYPE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::REG_EXP_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::REG_EXP_MATCH_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SCOPE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SCRIPT_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SCRIPT_OR_MODULE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SCRIPT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SHARED_FUNCTION_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SORT_STATE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SOURCE_TEXT_MODULE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::STACK_FRAME_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::STACK_TRACE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::STORE_HANDLER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SYMBOL_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::SYNTHETIC_MODULE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::TRANSITION_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::TRUSTED_FOREIGN_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::TUPLE2_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () =
    assert!(instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(
    instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
        >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
        >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () = assert!(
    instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32
);

const _: () =
    assert!(instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_CUSTOM_MAP_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_DISPATCH_TABLE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_EXCEPTION_TAG_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_FUNCTION_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_FUNC_REF_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_IMPORT_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_MEMORY_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_MODULE_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_NULL_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_RESUME_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_STACK_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_STRUCT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_TABLE_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_TAG_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_TYPE_INFO_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WASM_VALUE_OBJECT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WEAK_ARRAY_LIST_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WEAK_CELL_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WEAK_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () =
    assert!(instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

const _: () = assert!(instance_types::WITH_CONTEXT_TYPE as i32 >= instance_types::FIRST_NONSTRING_TYPE as i32);

// classConstructor type has to be the last one in the JS Function type range.
const _: () = assert!(instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::LAST_JS_FUNCTION_TYPE as i32);

const _: () = assert!(
    (instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32) < instance_types::FIRST_CALLABLE_JS_FUNCTION_TYPE as i32
        || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 > instance_types::LAST_CALLABLE_JS_FUNCTION_TYPE as i32,
    "JS_CLASS_CONSTRUCTOR_TYPE must not be in the callable JS function type range"
);

const _: () = assert!(
    (instance_types::ACCESSOR_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ACCESSOR_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ACCESSOR_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ACCESSOR_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESSOR_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ACCESSOR_PAIR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ACCESSOR_PAIR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ACCESSOR_PAIR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ACCESSOR_PAIR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESSOR_PAIR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ACCESS_CHECK_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ACCESS_CHECK_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ACCESS_CHECK_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ACCESS_CHECK_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ACCESS_CHECK_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ALLOCATION_SITE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ALLOCATION_SITE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ALLOCATION_SITE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ALLOCATION_SITE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ALLOCATION_SITE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::ARRAY_LIST_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ARRAY_LIST_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::ARRAY_LIST_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ARRAY_LIST_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ARRAY_LIST_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::ARRAY_LIST_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ARRAY_LIST_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ASYNC_RESUME_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ASYNC_RESUME_TASK_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ASYNC_RESUME_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ASYNC_RESUME_TASK_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ASYNC_RESUME_TASK_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ATOM_REG_EXP_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ATOM_REG_EXP_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ATOM_REG_EXP_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ATOM_REG_EXP_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ATOM_REG_EXP_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::AWAIT_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::AWAIT_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::AWAIT_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::AWAIT_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::AWAIT_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::BIG_INT_BASE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BIG_INT_BASE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BIG_INT_BASE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BIG_INT_BASE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BIG_INT_BASE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BLOCK_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BLOCK_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BLOCK_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BLOCK_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BLOCK_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BREAK_POINT_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BREAK_POINT_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BREAK_POINT_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BREAK_POINT_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BREAK_POINT_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BREAK_POINT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BREAK_POINT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::BREAK_POINT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BREAK_POINT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BREAK_POINT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::BREAK_POINT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BREAK_POINT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BYTECODE_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BYTECODE_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BYTECODE_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BYTECODE_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTECODE_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BYTECODE_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BYTECODE_WRAPPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BYTECODE_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BYTECODE_WRAPPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTECODE_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BYTE_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BYTE_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::BYTE_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::BYTE_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::BYTE_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CALLABLE_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CALLABLE_TASK_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CALLABLE_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CALLABLE_TASK_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALLABLE_TASK_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CALLBACK_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CALLBACK_TASK_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CALLBACK_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CALLBACK_TASK_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALLBACK_TASK_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CALL_SITE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CALL_SITE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CALL_SITE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CALL_SITE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CALL_SITE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CATCH_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CATCH_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CATCH_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CATCH_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CATCH_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CELL_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CELL_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::CLASS_BOILERPLATE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CLASS_BOILERPLATE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CLASS_BOILERPLATE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CLASS_BOILERPLATE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLASS_BOILERPLATE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CLASS_POSITIONS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CLASS_POSITIONS_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CLASS_POSITIONS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CLASS_POSITIONS_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLASS_POSITIONS_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::CODE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CODE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::CODE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::CODE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CODE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::CODE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CODE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::CODE_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CODE_WRAPPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CODE_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CODE_WRAPPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CODE_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CONTEXT_CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CONTEXT_CELL_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CONTEXT_CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CONTEXT_CELL_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CONTEXT_CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::COVERAGE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::COVERAGE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::COVERAGE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::COVERAGE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::COVERAGE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CPP_GCMANAGED_BASE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CPP_GCMANAGED_BASE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CPP_GCMANAGED_BASE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CPP_GCMANAGED_BASE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CPP_GCMANAGED_BASE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DEBUG_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DEBUG_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::DEBUG_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DEBUG_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DEBUG_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::DEBUG_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DESCRIPTOR_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DESCRIPTOR_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DESCRIPTOR_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DESCRIPTOR_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DESCRIPTOR_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::DOUBLE_STRING_CACHE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DOUBLE_STRING_CACHE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::DOUBLE_STRING_CACHE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::DOUBLE_STRING_CACHE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::DOUBLE_STRING_CACHE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ENUM_CACHE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ENUM_CACHE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::ENUM_CACHE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ENUM_CACHE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ENUM_CACHE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::ENUM_CACHE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ENUM_CACHE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EPHEMERON_HASH_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ERROR_STACK_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ERROR_STACK_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ERROR_STACK_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ERROR_STACK_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ERROR_STACK_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::EVAL_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::EVAL_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::EVAL_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::EVAL_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::EVAL_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FEEDBACK_CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FEEDBACK_CELL_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FEEDBACK_CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FEEDBACK_CELL_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FEEDBACK_METADATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FEEDBACK_METADATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FEEDBACK_METADATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FEEDBACK_METADATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_METADATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FEEDBACK_VECTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FEEDBACK_VECTOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FEEDBACK_VECTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FEEDBACK_VECTOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FEEDBACK_VECTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FILLER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FILLER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::FILLER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FILLER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FILLER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::FILLER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FILLER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FIXED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::FOREIGN_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FOREIGN_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::FOREIGN_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FOREIGN_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FOREIGN_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::FOREIGN_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FOREIGN_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::FREE_SPACE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FREE_SPACE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::FREE_SPACE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FREE_SPACE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FREE_SPACE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::FREE_SPACE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FREE_SPACE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FUNCTION_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FUNCTION_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FUNCTION_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FUNCTION_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::GLOBAL_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::GLOBAL_DICTIONARY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::GLOBAL_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::GLOBAL_DICTIONARY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::GLOBAL_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::HASH_SEED_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::HASH_SEED_WRAPPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::HASH_SEED_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::HASH_SEED_WRAPPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HASH_SEED_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::HASH_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::HASH_TABLE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::HASH_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::HASH_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::HASH_TABLE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::HASH_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HASH_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::HEAP_NUMBER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::HEAP_NUMBER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::HEAP_NUMBER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::HEAP_NUMBER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HEAP_NUMBER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::HOLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::HOLE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::HOLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::HOLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::HOLE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::HOLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::HOLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::INSTRUCTION_STREAM_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INSTRUCTION_STREAM_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::INSTRUCTION_STREAM_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INSTRUCTION_STREAM_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INSTRUCTION_STREAM_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::INTERCEPTOR_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INTERCEPTOR_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::INTERCEPTOR_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INTERCEPTOR_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INTERCEPTOR_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::INTERPRETER_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INTERPRETER_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::INTERPRETER_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::INTERPRETER_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::INTERPRETER_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::IR_REG_EXP_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::IR_REG_EXP_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::IR_REG_EXP_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::IR_REG_EXP_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::IR_REG_EXP_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_API_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_API_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_API_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_API_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_API_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_BUFFER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_BUFFER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_BUFFER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_BUFFER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_BUFFER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_ITERATOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_BOUND_FUNCTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_BOUND_FUNCTION_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_BOUND_FUNCTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_BOUND_FUNCTION_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_BOUND_FUNCTION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_COLLATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_COLLATOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_COLLATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_COLLATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_COLLATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_COLLATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_COLLATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_DATA_VIEW_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DATA_VIEW_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DATA_VIEW_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DATA_VIEW_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATA_VIEW_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATE_TIME_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DATE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DATE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_DATE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DATE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DATE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_DATE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DATE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DISPLAY_NAMES_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DISPLAY_NAMES_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DISPLAY_NAMES_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DISPLAY_NAMES_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DISPLAY_NAMES_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_DURATION_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DURATION_FORMAT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_DURATION_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_DURATION_FORMAT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_DURATION_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ERROR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ERROR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ERROR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ERROR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ERROR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_ERROR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ERROR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_EXTERNAL_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_GENERATOR_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_GENERATOR_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_GENERATOR_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_GENERATOR_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GENERATOR_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_GLOBAL_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_GLOBAL_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_GLOBAL_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_GLOBAL_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_GLOBAL_PROXY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_GLOBAL_PROXY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_GLOBAL_PROXY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_GLOBAL_PROXY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_GLOBAL_PROXY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_LIST_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_LIST_FORMAT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_LIST_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_LIST_FORMAT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LIST_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_LOCALE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_LOCALE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_LOCALE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_LOCALE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_LOCALE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_LOCALE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_LOCALE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MESSAGE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MESSAGE_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MESSAGE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MESSAGE_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MESSAGE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MODULE_NAMESPACE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MODULE_NAMESPACE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_MODULE_NAMESPACE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_MODULE_NAMESPACE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_MODULE_NAMESPACE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_NUMBER_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_NUMBER_FORMAT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_NUMBER_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_NUMBER_FORMAT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_NUMBER_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_PLURAL_RULES_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PLURAL_RULES_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PLURAL_RULES_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PLURAL_RULES_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PLURAL_RULES_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PROMISE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PROMISE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_PROMISE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PROMISE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PROMISE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_PROMISE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROMISE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PROXY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PROXY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_PROXY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_PROXY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_PROXY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_PROXY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_PROXY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_RAW_JSON_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_RAW_JSON_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_RAW_JSON_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_RAW_JSON_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RAW_JSON_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_REG_EXP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_REG_EXP_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_REG_EXP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_REG_EXP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_REG_EXP_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_REG_EXP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_REG_EXP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SEGMENTER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SEGMENTER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SEGMENTER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SEGMENTER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENTER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SEGMENTS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SEGMENTS_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SEGMENTS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SEGMENTS_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENTS_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SEGMENT_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_SET_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_PROTOTYPE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SET_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_PROTOTYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SET_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_SET_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SET_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_SET_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SHADOW_REALM_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SHADOW_REALM_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SHADOW_REALM_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SHADOW_REALM_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SHADOW_REALM_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_STRING_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_STRING_ITERATOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_STRING_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_STRING_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_STRING_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_DURATION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_DURATION_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_DURATION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_DURATION_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_DURATION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_INSTANT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_TYPED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TYPED_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_TYPED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_TYPED_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_TYPED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::JS_WEAK_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_WEAK_MAP_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_WEAK_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_WEAK_MAP_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_WEAK_REF_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_WEAK_REF_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_WEAK_REF_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_WEAK_REF_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_REF_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_WEAK_SET_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_WEAK_SET_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_WEAK_SET_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_WEAK_SET_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WEAK_SET_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::JS_WRAPPED_FUNCTION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::LOAD_HANDLER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::LOAD_HANDLER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::LOAD_HANDLER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::LOAD_HANDLER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::LOAD_HANDLER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::MAP_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::MAP_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::MEGA_DOM_HANDLER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::MEGA_DOM_HANDLER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::MEGA_DOM_HANDLER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::MEGA_DOM_HANDLER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MEGA_DOM_HANDLER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::MODULE_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::MODULE_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::MODULE_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::MODULE_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MODULE_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::MODULE_REQUEST_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::MODULE_REQUEST_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::MODULE_REQUEST_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::MODULE_REQUEST_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::MODULE_REQUEST_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::NAME_DICTIONARY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::NAME_DICTIONARY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NAME_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::NATIVE_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::NATIVE_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::NATIVE_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::NATIVE_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NATIVE_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::NUMBER_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::NUMBER_DICTIONARY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::NUMBER_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::NUMBER_DICTIONARY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ODDBALL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ODDBALL_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::ODDBALL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ODDBALL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ODDBALL_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::ODDBALL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ODDBALL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::ORDERED_HASH_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ORDERED_HASH_MAP_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ORDERED_HASH_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ORDERED_HASH_MAP_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ORDERED_HASH_SET_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ORDERED_HASH_SET_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ORDERED_HASH_SET_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ORDERED_HASH_SET_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PREPARSE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PREPARSE_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PREPARSE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PREPARSE_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PREPARSE_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROMISE_CAPABILITY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_CAPABILITY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROMISE_CAPABILITY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_CAPABILITY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_CAPABILITY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROMISE_REACTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_REACTION_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROMISE_REACTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_REACTION_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_REACTION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROPERTY_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROPERTY_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROPERTY_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROPERTY_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROPERTY_CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROPERTY_CELL_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROPERTY_CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROPERTY_CELL_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROTOTYPE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROTOTYPE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROTOTYPE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROTOTYPE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTOTYPE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::REG_EXP_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REG_EXP_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::REG_EXP_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REG_EXP_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::REG_EXP_MATCH_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REG_EXP_MATCH_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::REG_EXP_MATCH_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::REG_EXP_MATCH_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::REG_EXP_MATCH_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCOPE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCOPE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::SCOPE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCOPE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCOPE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::SCOPE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCOPE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCRIPT_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCRIPT_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCRIPT_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCRIPT_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCRIPT_OR_MODULE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCRIPT_OR_MODULE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCRIPT_OR_MODULE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCRIPT_OR_MODULE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_OR_MODULE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCRIPT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCRIPT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::SCRIPT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SCRIPT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SCRIPT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::SCRIPT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SCRIPT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SHARED_FUNCTION_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SHARED_FUNCTION_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SHARED_FUNCTION_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SHARED_FUNCTION_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::SORT_STATE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SORT_STATE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::SORT_STATE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SORT_STATE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SORT_STATE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::SORT_STATE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SORT_STATE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::SOURCE_TEXT_MODULE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SOURCE_TEXT_MODULE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SOURCE_TEXT_MODULE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SOURCE_TEXT_MODULE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SOURCE_TEXT_MODULE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::STACK_FRAME_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::STACK_FRAME_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::STACK_FRAME_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::STACK_FRAME_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STACK_FRAME_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::STACK_TRACE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::STACK_TRACE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::STACK_TRACE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::STACK_TRACE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STACK_TRACE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::STORE_HANDLER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::STORE_HANDLER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::STORE_HANDLER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::STORE_HANDLER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::STORE_HANDLER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::STORE_HANDLER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::STORE_HANDLER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SWISS_NAME_DICTIONARY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SYMBOL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SYMBOL_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::SYMBOL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SYMBOL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SYMBOL_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::SYMBOL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SYMBOL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SYNTHETIC_MODULE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SYNTHETIC_MODULE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::SYNTHETIC_MODULE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::SYNTHETIC_MODULE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::SYNTHETIC_MODULE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TRANSITION_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRANSITION_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TRANSITION_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRANSITION_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRANSITION_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TRUSTED_FOREIGN_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRUSTED_FOREIGN_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TRUSTED_FOREIGN_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRUSTED_FOREIGN_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_FOREIGN_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TUPLE2_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TUPLE2_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TUPLE2_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TUPLE2_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TUPLE2_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::TUPLE2_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TUPLE2_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOFAN_UNION_TYPE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
            == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
            == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
        >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
            == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
        >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
            == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
        >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
            == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
        >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
            == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WASM_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::WASM_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WASM_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WASM_CUSTOM_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_CUSTOM_MAP_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_CUSTOM_MAP_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_CUSTOM_MAP_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WASM_DISPATCH_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_DISPATCH_TABLE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_DISPATCH_TABLE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_DISPATCH_TABLE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_DISPATCH_TABLE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_EXCEPTION_TAG_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_EXCEPTION_TAG_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_EXCEPTION_TAG_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_EXCEPTION_TAG_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXCEPTION_TAG_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_FUNCTION_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_FUNCTION_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_FUNCTION_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_FUNCTION_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FUNCTION_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_FUNC_REF_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_FUNC_REF_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_FUNC_REF_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_FUNC_REF_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_FUNC_REF_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_GLOBAL_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_IMPORT_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_IMPORT_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_IMPORT_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_IMPORT_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_IMPORT_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_INSTANCE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_MEMORY_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_MEMORY_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_MEMORY_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_MEMORY_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_MEMORY_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_MODULE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_MODULE_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_MODULE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_MODULE_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_MODULE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_NULL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_NULL_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::WASM_NULL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_NULL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_NULL_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WASM_NULL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_NULL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_RESUME_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_RESUME_DATA_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_RESUME_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_RESUME_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_RESUME_DATA_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_STACK_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_STACK_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_STACK_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_STACK_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STACK_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STRING_VIEW_ITER_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_STRUCT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_STRUCT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::WASM_STRUCT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_STRUCT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_STRUCT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WASM_STRUCT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_STRUCT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_TABLE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_TABLE_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_TABLE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_TABLE_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TABLE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_TAG_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_TAG_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_TAG_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_TAG_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TAG_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WASM_TYPE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_TYPE_INFO_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_TYPE_INFO_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_TYPE_INFO_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_TYPE_INFO_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_VALUE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_VALUE_OBJECT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WASM_VALUE_OBJECT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WASM_VALUE_OBJECT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WASM_VALUE_OBJECT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WEAK_ARRAY_LIST_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WEAK_ARRAY_LIST_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WEAK_ARRAY_LIST_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WEAK_ARRAY_LIST_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_ARRAY_LIST_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WEAK_CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WEAK_CELL_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::WEAK_CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WEAK_CELL_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WEAK_CELL_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WEAK_CELL_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_CELL_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WEAK_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WEAK_FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32)
        as i32
        == (instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WEAK_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WEAK_FIXED_ARRAY_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32)
        as i32
        == (instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_FIXED_ARRAY_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32
            <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32
            <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32
                == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32) as i32
);

const _: () = assert!(
    (instance_types::WITH_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WITH_CONTEXT_TYPE as i32 <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as i32) as i32
        == (instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)
            as i32
);

const _: () = assert!(
    (instance_types::WITH_CONTEXT_TYPE as i32 >= instance_types::FIRST_JS_RECEIVER_TYPE as i32
        && instance_types::WITH_CONTEXT_TYPE as i32 <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as i32) as i32
        == (instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::WASM_STRUCT_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::WASM_ARRAY_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_PROXY_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_OBJECT_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_GLOBAL_PROXY_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32
            || instance_types::WITH_CONTEXT_TYPE as i32 == instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32)
            as i32
);

// Make sure it doesn't matter whether we sign-extend or zero-extend these
// values, because Torque treats InstanceType as signed.
const _: () = assert!((instance_types::LAST_TYPE as i32) < 1 << 15);

pub const PROPERTY_DICTIONARY_TYPE: InstanceType = instance_types::NAME_DICTIONARY_TYPE;

impl Map {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn try_get_map_root_idx_for(type_: InstanceType) -> optional<RootIndex> {
        match type_ {
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::PromiseFulfillReactionJobTaskMap);
            }
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::PromiseRejectReactionJobTaskMap);
            }
            instance_types::ASYNC_RESUME_TASK_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::AsyncResumeTaskMap);
            }
            instance_types::CALLABLE_TASK_TYPE => return optional::<RootIndex>::from_v(RootIndex::CallableTaskMap),
            instance_types::CALLBACK_TASK_TYPE => return optional::<RootIndex>::from_v(RootIndex::CallbackTaskMap),
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::PromiseResolveThenableJobTaskMap);
            }
            instance_types::ACCESS_CHECK_INFO_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::AccessCheckInfoMap);
            }
            instance_types::ACCESSOR_PAIR_TYPE => return optional::<RootIndex>::from_v(RootIndex::AccessorPairMap),
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::AliasedArgumentsEntryMap);
            }
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::ArrayBoilerplateDescriptionMap);
            }
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::AsyncGeneratorRequestMap);
            }
            instance_types::BREAK_POINT_TYPE => return optional::<RootIndex>::from_v(RootIndex::BreakPointMap),
            instance_types::BREAK_POINT_INFO_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::BreakPointInfoMap);
            }
            instance_types::BYTECODE_WRAPPER_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::BytecodeWrapperMap);
            }
            instance_types::CALL_SITE_INFO_TYPE => return optional::<RootIndex>::from_v(RootIndex::CallSiteInfoMap),
            instance_types::CLASS_BOILERPLATE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::ClassBoilerplateMap);
            }
            instance_types::CLASS_POSITIONS_TYPE => return optional::<RootIndex>::from_v(RootIndex::ClassPositionsMap),
            instance_types::CODE_WRAPPER_TYPE => return optional::<RootIndex>::from_v(RootIndex::CodeWrapperMap),
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::DebugScriptScopeInfoMap);
            }
            instance_types::ENUM_CACHE_TYPE => return optional::<RootIndex>::from_v(RootIndex::EnumCacheMap),
            instance_types::ERROR_STACK_DATA_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::ErrorStackDataMap);
            }
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::ForInEnumeratorHolderMap);
            }
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::FunctionTemplateRareDataMap);
            }
            instance_types::MODULE_REQUEST_TYPE => return optional::<RootIndex>::from_v(RootIndex::ModuleRequestMap),
            instance_types::PROMISE_CAPABILITY_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::PromiseCapabilityMap);
            }
            instance_types::PROMISE_REACTION_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::PromiseReactionMap);
            }
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::PropertyDescriptorObjectMap);
            }
            instance_types::PROTOTYPE_INFO_TYPE => return optional::<RootIndex>::from_v(RootIndex::PrototypeInfoMap),
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::PrototypeSharedClosureInfoMap);
            }
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::RegExpBoilerplateDescriptionMap);
            }
            instance_types::REG_EXP_DATA_WRAPPER_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::RegExpDataWrapperMap);
            }
            instance_types::SCRIPT_TYPE => return optional::<RootIndex>::from_v(RootIndex::ScriptMap),
            instance_types::SCRIPT_OR_MODULE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::ScriptOrModuleMap);
            }
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::SourceTextModuleInfoEntryMap);
            }
            instance_types::STACK_FRAME_INFO_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::StackFrameInfoMap);
            }
            instance_types::STACK_TRACE_INFO_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::StackTraceInfoMap);
            }
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TemplateObjectDescriptionMap);
            }
            instance_types::TUPLE2_TYPE => return optional::<RootIndex>::from_v(RootIndex::Tuple2Map),
            instance_types::WASM_EXCEPTION_TAG_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::WasmExceptionTagMap);
            }
            instance_types::ALLOCATION_SITE_TYPE => return optional::<RootIndex>::from_v(RootIndex::AllocationSiteMap),
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::DescriptorArrayMap);
            }
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::OnHeapBasicBlockProfilerDataMap);
            }
            instance_types::TURBOFAN_BITSET_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurbofanBitsetTypeMap);
            }
            instance_types::TURBOFAN_UNION_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurbofanUnionTypeMap);
            }
            instance_types::TURBOFAN_RANGE_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurbofanRangeTypeMap);
            }
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurbofanHeapConstantTypeMap);
            }
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurbofanOtherNumberConstantTypeMap);
            }
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurboshaftWord32RangeTypeMap);
            }
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurboshaftWord32SetTypeMap);
            }
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurboshaftWord64RangeTypeMap);
            }
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurboshaftWord64SetTypeMap);
            }
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurboshaftFloat64RangeTypeMap);
            }
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::TurboshaftFloat64SetTypeMap);
            }
            instance_types::SORT_STATE_TYPE => return optional::<RootIndex>::from_v(RootIndex::SortStateMap),
            instance_types::WASM_FAST_API_CALL_DATA_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::WasmFastApiCallDataMap);
            }
            instance_types::WASM_STRING_VIEW_ITER_TYPE => {
                return optional::<RootIndex>::from_v(RootIndex::WasmStringViewIterMap);
            }
            _ => {}
        }
        optional::<RootIndex>::new_root_index()
    }
}

#[inline(always)]
pub unsafe fn unique_map_of_instance_type(type_: InstanceType) -> optional<RootIndex> {
    if type_ == instance_types::SYMBOL_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::SymbolMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::BIG_INT_BASE_TYPE, type_);
    if type_ == instance_types::HEAP_NUMBER_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::HeapNumberMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::ODDBALL_TYPE, type_);
    instance_type_check!(instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE, type_);
    instance_type_check!(instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE, type_);
    instance_type_check!(instance_types::ASYNC_RESUME_TASK_TYPE, type_);
    instance_type_check!(instance_types::CALLABLE_TASK_TYPE, type_);
    instance_type_check!(instance_types::CALLBACK_TASK_TYPE, type_);
    instance_type_check!(instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE, type_);
    instance_type_check!(instance_types::LOAD_HANDLER_TYPE, type_);
    instance_type_check!(instance_types::STORE_HANDLER_TYPE, type_);
    instance_type_check!(instance_types::ACCESS_CHECK_INFO_TYPE, type_);
    if type_ == instance_types::ACCESSOR_PAIR_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::AccessorPairMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE, type_);
    if type_ == instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::ArrayBoilerplateDescriptionMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::ASYNC_GENERATOR_REQUEST_TYPE, type_);
    if type_ == instance_types::BREAK_POINT_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::BreakPointMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BREAK_POINT_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::BreakPointInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::BYTECODE_WRAPPER_TYPE, type_);
    instance_type_check!(instance_types::CALL_SITE_INFO_TYPE, type_);
    instance_type_check!(instance_types::CLASS_BOILERPLATE_TYPE, type_);
    instance_type_check!(instance_types::CLASS_POSITIONS_TYPE, type_);
    instance_type_check!(instance_types::CODE_WRAPPER_TYPE, type_);
    instance_type_check!(instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE, type_);
    instance_type_check!(instance_types::ENUM_CACHE_TYPE, type_);
    instance_type_check!(instance_types::ERROR_STACK_DATA_TYPE, type_);
    instance_type_check!(instance_types::FEEDBACK_CELL_TYPE, type_);
    instance_type_check!(instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE, type_);
    instance_type_check!(instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE, type_);
    instance_type_check!(instance_types::MODULE_REQUEST_TYPE, type_);
    instance_type_check!(instance_types::PROMISE_CAPABILITY_TYPE, type_);
    instance_type_check!(instance_types::PROMISE_REACTION_TYPE, type_);
    instance_type_check!(instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE, type_);
    if type_ == instance_types::PROTOTYPE_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::PrototypeInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE, type_);
    instance_type_check!(instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE, type_);
    instance_type_check!(instance_types::REG_EXP_DATA_WRAPPER_TYPE, type_);
    instance_type_check!(instance_types::SCRIPT_TYPE, type_);
    instance_type_check!(instance_types::SCRIPT_OR_MODULE_TYPE, type_);
    instance_type_check!(instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE, type_);
    instance_type_check!(instance_types::STACK_FRAME_INFO_TYPE, type_);
    instance_type_check!(instance_types::STACK_TRACE_INFO_TYPE, type_);
    instance_type_check!(instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE, type_);
    if type_ == instance_types::TUPLE2_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::Tuple2Map,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::WASM_EXCEPTION_TAG_TYPE, type_);
    instance_type_check!(instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE, type_);
    instance_type_check!(instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE, type_);
    instance_type_check!(instance_types::ATOM_REG_EXP_DATA_TYPE, type_);
    instance_type_check!(instance_types::IR_REG_EXP_DATA_TYPE, type_);
    instance_type_check!(instance_types::WASM_CAPI_FUNCTION_DATA_TYPE, type_);
    instance_type_check!(instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE, type_);
    if type_ == instance_types::BYTECODE_ARRAY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::BytecodeArrayMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CODE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::CodeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::DEBUG_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::DebugInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::INTERPRETER_DATA_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::InterpreterDataMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::WASM_DISPATCH_TABLE_TYPE, type_);
    instance_type_check!(instance_types::WASM_INTERNAL_FUNCTION_TYPE, type_);
    instance_type_check!(instance_types::WASM_SUSPENDER_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE, type_);
    instance_type_check!(instance_types::PROTECTED_FIXED_ARRAY_TYPE, type_);
    instance_type_check!(instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE, type_);
    instance_type_check!(instance_types::TRUSTED_BYTE_ARRAY_TYPE, type_);
    instance_type_check!(instance_types::TRUSTED_FIXED_ARRAY_TYPE, type_);
    instance_type_check!(instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE, type_);
    if type_ == instance_types::INSTRUCTION_STREAM_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::InstructionStreamMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE, type_);
    instance_type_check!(instance_types::TRUSTED_FOREIGN_TYPE, type_);
    instance_type_check!(instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE, type_);
    instance_type_check!(instance_types::WASM_IMPORT_DATA_TYPE, type_);
    instance_type_check!(instance_types::WASM_CUSTOM_MAP_TYPE, type_);
    instance_type_check!(instance_types::FOREIGN_TYPE, type_);
    instance_type_check!(instance_types::EPHEMERON_HASH_TABLE_TYPE, type_);
    if type_ == instance_types::GLOBAL_DICTIONARY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::GlobalDictionaryMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::NAME_DICTIONARY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::NameDictionaryMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE, type_);
    instance_type_check!(instance_types::NUMBER_DICTIONARY_TYPE, type_);
    instance_type_check!(instance_types::REGISTERED_SYMBOL_TABLE_TYPE, type_);
    instance_type_check!(instance_types::SIMPLE_NAME_DICTIONARY_TYPE, type_);
    instance_type_check!(instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE, type_);
    instance_type_check!(instance_types::ORDERED_HASH_MAP_TYPE, type_);
    instance_type_check!(instance_types::ORDERED_HASH_SET_TYPE, type_);
    if type_ == instance_types::ORDERED_NAME_DICTIONARY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::OrderedNameDictionaryMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TRANSITION_ARRAY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TransitionArrayMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::BYTE_ARRAY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::ByteArrayMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE, type_);
    if type_ == instance_types::FIXED_DOUBLE_ARRAY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::FixedDoubleArrayMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE, type_);
    instance_type_check!(instance_types::REG_EXP_MATCH_INFO_TYPE, type_);
    if type_ == instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::SloppyArgumentsElementsMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::WeakHomomorphicFixedArrayMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::AWAIT_CONTEXT_TYPE, type_);
    instance_type_check!(instance_types::BLOCK_CONTEXT_TYPE, type_);
    instance_type_check!(instance_types::CATCH_CONTEXT_TYPE, type_);
    instance_type_check!(instance_types::DEBUG_EVALUATE_CONTEXT_TYPE, type_);
    instance_type_check!(instance_types::EVAL_CONTEXT_TYPE, type_);
    instance_type_check!(instance_types::FUNCTION_CONTEXT_TYPE, type_);
    instance_type_check!(instance_types::MODULE_CONTEXT_TYPE, type_);
    instance_type_check!(instance_types::NATIVE_CONTEXT_TYPE, type_);
    instance_type_check!(instance_types::SCRIPT_CONTEXT_TYPE, type_);
    instance_type_check!(instance_types::WITH_CONTEXT_TYPE, type_);
    if type_ == instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurboshaftFloat64RangeTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurboshaftFloat64SetTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurboshaftWord32RangeTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurboshaftWord32SetTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurboshaftWord64RangeTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurboshaftWord64SetTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_BITSET_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurbofanBitsetTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurbofanHeapConstantTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurbofanOtherNumberConstantTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_RANGE_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurbofanRangeTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::TURBOFAN_UNION_TYPE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::TurbofanUnionTypeMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SMALL_ORDERED_HASH_MAP_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::SmallOrderedHashMapMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SMALL_ORDERED_HASH_SET_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::SmallOrderedHashSetMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::SmallOrderedNameDictionaryMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::FUNCTION_TEMPLATE_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::FunctionTemplateInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::OBJECT_TEMPLATE_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::ObjectTemplateInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::DICTIONARY_TEMPLATE_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::DictionaryTemplateInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::SOURCE_TEXT_MODULE_TYPE, type_);
    instance_type_check!(instance_types::SYNTHETIC_MODULE_TYPE, type_);
    if type_ == instance_types::ACCESSOR_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::AccessorInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ALLOCATION_SITE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::AllocationSiteMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::ARRAY_LIST_TYPE, type_);
    if type_ == instance_types::CELL_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::CellMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::CONTEXT_CELL_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::ContextCellMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::COVERAGE_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::CoverageInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::CPP_GCMANAGED_BASE_TYPE, type_);
    instance_type_check!(instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE, type_);
    if type_ == instance_types::DESCRIPTOR_ARRAY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::DescriptorArrayMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::DOUBLE_STRING_CACHE_TYPE, type_);
    instance_type_check!(instance_types::EMBEDDER_DATA_ARRAY_TYPE, type_);
    instance_type_check!(instance_types::FEEDBACK_METADATA_TYPE, type_);
    if type_ == instance_types::FEEDBACK_VECTOR_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::FeedbackVectorMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::FILLER_TYPE, type_);
    if type_ == instance_types::FREE_SPACE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::FreeSpaceMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::HASH_SEED_WRAPPER_TYPE, type_);
    instance_type_check!(instance_types::HOLE_TYPE, type_);
    instance_type_check!(instance_types::INTERCEPTOR_INFO_TYPE, type_);
    if type_ == instance_types::MEGA_DOM_HANDLER_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::MegaDomHandlerMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::OnHeapBasicBlockProfilerDataMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PREPARSE_DATA_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::PreparseDataMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROPERTY_ARRAY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::PropertyArrayMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::PROPERTY_CELL_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::GlobalPropertyCellMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SCOPE_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::ScopeInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::SCRIPT_CONTEXT_TABLE_TYPE, type_);
    if type_ == instance_types::SHARED_FUNCTION_INFO_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::SharedFunctionInfoMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SORT_STATE_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::SortStateMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::SWISS_NAME_DICTIONARY_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::SwissNameDictionaryMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::UninitializedHeapNumberMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::WASM_CONTINUATION_OBJECT_TYPE, type_);
    if type_ == instance_types::WASM_FAST_API_CALL_DATA_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::WasmFastApiCallDataMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::WASM_FUNC_REF_TYPE, type_);
    instance_type_check!(instance_types::WASM_RESUME_DATA_TYPE, type_);
    instance_type_check!(instance_types::WASM_STACK_OBJECT_TYPE, type_);
    if type_ == instance_types::WASM_STRING_VIEW_ITER_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::WasmStringViewIterMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::WASM_TYPE_INFO_TYPE, type_);
    if type_ == instance_types::WEAK_ARRAY_LIST_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::WeakArrayListMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    if type_ == instance_types::WEAK_CELL_TYPE {
        return optional::<RootIndex> {
            base: OptionalMoveAssignBaseTrue::<RootIndex> {
                base: OptionalCopyAssignBaseTrue::<RootIndex> {
                    base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>> {
                        base: __optional_copy_base::<RootIndex> {
                            base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
                                base: OptionalDestructBaseTrue::<RootIndex> {
                                    __val: RootIndex::WeakCellMap,
                                    __engaged: true,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        };
    }
    instance_type_check!(instance_types::WASM_ARRAY_TYPE, type_);
    instance_type_check!(instance_types::WASM_STRUCT_TYPE, type_);
    instance_type_check!(instance_types::JS_PROXY_TYPE, type_);
    instance_type_check!(instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE, type_);
    instance_type_check!(instance_types::JS_GLOBAL_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::JS_GLOBAL_PROXY_TYPE, type_);
    instance_type_check!(instance_types::JS_SPECIAL_API_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::JS_PRIMITIVE_WRAPPER_TYPE, type_);
    instance_type_check!(instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::JS_DATA_VIEW_TYPE, type_);
    instance_type_check!(instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE, type_);
    instance_type_check!(instance_types::JS_DETACHED_TYPED_ARRAY_TYPE, type_);
    instance_type_check!(instance_types::JS_ARRAY_BUFFER_TYPE, type_);
    instance_type_check!(instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::JS_ARRAY_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::JS_PROMISE_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::JS_CLASS_CONSTRUCTOR_TYPE, type_);
    instance_type_check!(instance_types::JS_BOUND_FUNCTION_TYPE, type_);
    instance_type_check!(instance_types::JS_WRAPPED_FUNCTION_TYPE, type_);
    instance_type_check!(instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_ITERATOR_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_OBJECT_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_PROMISE_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_REG_EXP_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_SET_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE, type_);
    instance_type_check!(instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE, type_);
    instance_type_check!(instance_types::JS_ITERATOR_DROP_HELPER_TYPE, type_);
    instance_type_check!(instance_types::JS_ITERATOR_FILTER_HELPER_TYPE, type_);
    instance_type_check!(instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE, type_);
    instance_type_check!(instance_types::JS_ITERATOR_MAP_HELPER_TYPE, type_);
    instance_type_check!(instance_types::JS_ITERATOR_TAKE_HELPER_TYPE, type_);
    instance_type_check!(instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE, type_);
    instance_type_check!(instance_types::JS_MAP_KEY_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_MAP_VALUE_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_SET_VALUE_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE, type_);
    instance_type_check!(instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE, type_);
    instance_type_check!(instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::JS_MAP_TYPE, type_);
    instance_type_check!(instance_types::JS_SET_TYPE, type_);
    instance_type_check!(instance_types::JS_PROMISE_TYPE, type_);
    instance_type_check!(instance_types::JS_WEAK_MAP_TYPE, type_);
    instance_type_check!(instance_types::JS_WEAK_SET_TYPE, type_);
    instance_type_check!(instance_types::JS_ARGUMENTS_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::JS_ARRAY_TYPE, type_);
    instance_type_check!(instance_types::JS_ARRAY_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_COLLATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::JS_DATE_TYPE, type_);
    instance_type_check!(instance_types::JS_DATE_TIME_FORMAT_TYPE, type_);
    instance_type_check!(instance_types::JS_DISPLAY_NAMES_TYPE, type_);
    instance_type_check!(instance_types::JS_DURATION_FORMAT_TYPE, type_);
    instance_type_check!(instance_types::JS_ERROR_TYPE, type_);
    instance_type_check!(instance_types::JS_EXTERNAL_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::JS_FINALIZATION_REGISTRY_TYPE, type_);
    instance_type_check!(instance_types::JS_LIST_FORMAT_TYPE, type_);
    instance_type_check!(instance_types::JS_LOCALE_TYPE, type_);
    instance_type_check!(instance_types::JS_MESSAGE_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::JS_NUMBER_FORMAT_TYPE, type_);
    instance_type_check!(instance_types::JS_PLURAL_RULES_TYPE, type_);
    instance_type_check!(instance_types::JS_RAW_JSON_TYPE, type_);
    instance_type_check!(instance_types::JS_REG_EXP_TYPE, type_);
    instance_type_check!(instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_RELATIVE_TIME_FORMAT_TYPE, type_);
    instance_type_check!(instance_types::JS_SEGMENT_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_SEGMENTER_TYPE, type_);
    instance_type_check!(instance_types::JS_SEGMENTS_TYPE, type_);
    instance_type_check!(instance_types::JS_SHADOW_REALM_TYPE, type_);
    instance_type_check!(instance_types::JS_STRING_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_TEMPORAL_DURATION_TYPE, type_);
    instance_type_check!(instance_types::JS_TEMPORAL_INSTANT_TYPE, type_);
    instance_type_check!(instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE, type_);
    instance_type_check!(instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE, type_);
    instance_type_check!(instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE, type_);
    instance_type_check!(instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE, type_);
    instance_type_check!(instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE, type_);
    instance_type_check!(instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE, type_);
    instance_type_check!(instance_types::JS_V8_BREAK_ITERATOR_TYPE, type_);
    instance_type_check!(instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE, type_);
    instance_type_check!(instance_types::JS_WEAK_REF_TYPE, type_);
    instance_type_check!(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE, type_);
    instance_type_check!(instance_types::WASM_EXCEPTION_PACKAGE_TYPE, type_);
    instance_type_check!(instance_types::WASM_GLOBAL_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::WASM_INSTANCE_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::WASM_MEMORY_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::WASM_MODULE_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::WASM_SUSPENDING_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::WASM_TABLE_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::WASM_TAG_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::WASM_VALUE_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::BIGINT_TYPE, type_);
    instance_type_check!(instance_types::JS_OBJECT_TYPE, type_);
    instance_type_check!(instance_types::FIXED_ARRAY_TYPE, type_);
    Map::try_get_map_root_idx_for(type_)
}

macro_rules! instance_type_check {
    ($forinstancetype:expr, $type:expr) => {
        if $type == $forinstancetype {
            return crate::lib::optional::optional::<crate::src::roots::roots::RootIndex> {
                base: crate::lib::optional::OptionalMoveAssignBaseTrue::<crate::src::roots::roots::RootIndex> {
                    base: crate::lib::optional::OptionalCopyAssignBaseTrue::<crate::src::roots::roots::RootIndex> {
                        base: crate::lib::optional::OptionalMoveBaseTrue::<
                            crate::src::roots::roots::RootIndex,
                            crate::lib::optional::__optional_copy_base<crate::src::roots::roots::RootIndex>,
                        > {
                            base: crate::lib::optional::__optional_copy_base::<crate::src::roots::roots::RootIndex> {
                                base: crate::lib::optional::__optional_storage_base::<
                                    crate::src::roots::roots::RootIndex,
                                    crate::lib::optional::OptionalDestructBaseTrue<crate::src::roots::roots::RootIndex>,
                                > {
                                    base: crate::lib::optional::OptionalDestructBaseTrue::<
                                        crate::src::roots::roots::RootIndex,
                                    > {
                                        __val: crate::src::roots::roots::RootIndex::UndefinedValue,
                                        __engaged: false,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            };
        }
    };
}
pub(crate) use instance_type_check;

pub static UNIQUE_MAP_RANGE_OF_INSTANCE_TYPE_RANGE_LIST: rt::Const<array<PairInstanceType, 8>> =
    rt::Const::new(array::<PairInstanceType, 8> {
        __elems: [
            PairInstanceType {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::FIRST_STRING_TYPE,
                    second: LAST_STRING_TYPE,
                },
                second: pair::<u32, u32> { first: STRING_MAP_LOWER_BOUND, second: STRING_MAP_UPPER_BOUND },
            },
            PairInstanceType {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::FIRST_NAME_TYPE,
                    second: instance_types::LAST_NAME_TYPE,
                },
                second: pair::<u32, u32> { first: STRING_MAP_LOWER_BOUND, second: crate::static_roots::SymbolMap },
            },
            PairInstanceType {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::ODDBALL_TYPE,
                    second: instance_types::ODDBALL_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::UndefinedMap,
                    second: crate::static_roots::BooleanMap,
                },
            },
            PairInstanceType {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::HEAP_NUMBER_TYPE,
                    second: instance_types::ODDBALL_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::UndefinedMap,
                    second: crate::static_roots::HeapNumberMap,
                },
            },
            PairInstanceType {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::BIGINT_TYPE,
                    second: instance_types::HEAP_NUMBER_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::HeapNumberMap,
                    second: crate::static_roots::BigIntMap,
                },
            },
            PairInstanceType {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::FIRST_SMALL_ORDERED_HASH_TABLE_TYPE,
                    second: instance_types::LAST_SMALL_ORDERED_HASH_TABLE_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::SmallOrderedHashMapMap,
                    second: crate::static_roots::SmallOrderedNameDictionaryMap,
                },
            },
            PairInstanceType {
                first: pair::<InstanceType, InstanceType> {
                    first: instance_types::FIRST_TURBOFAN_TYPE_TYPE,
                    second: instance_types::LAST_TURBOFAN_TYPE_TYPE,
                },
                second: pair::<u32, u32> {
                    first: crate::static_roots::TurbofanBitsetTypeMap,
                    second: crate::static_roots::TurbofanOtherNumberConstantTypeMap,
                },
            },
            PairInstanceType {
                first: pair::<InstanceType, InstanceType> { first: 0, second: 0 },
                second: pair::<u32, u32> { first: 0, second: 0 },
            },
        ],
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueMapRangeOfStringType {
    pub _empty: u8,
}

impl UniqueMapRangeOfStringType {
    pub const SEQ_STRING: pair<u32, u32> =
        pair::<u32, u32> { first: STRING_MAP_LOWER_BOUND, second: crate::static_roots::InternalizedOneByteStringMap };

    pub const INTERNALIZED_STRING: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::InternalizedTwoByteStringMap,
        second: crate::static_roots::UncachedExternalInternalizedOneByteStringMap,
    };

    pub const EXTERNAL_STRING: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::ExternalInternalizedTwoByteStringMap,
        second: crate::static_roots::ExternalOneByteStringMap,
    };

    pub const UNCACHED_EXTERNAL_STRING: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::UncachedExternalInternalizedTwoByteStringMap,
        second: crate::static_roots::SharedUncachedExternalOneByteStringMap,
    };

    pub const CONS_STRING: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::ConsTwoByteStringMap,
        second: crate::static_roots::ConsOneByteStringMap,
    };

    pub const SLICED_STRING: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::SlicedTwoByteStringMap,
        second: crate::static_roots::SlicedOneByteStringMap,
    };

    pub const THIN_STRING: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::ThinTwoByteStringMap,
        second: crate::static_roots::ThinOneByteStringMap,
    };

    pub const SHARED_SEQ_STRING: pair<u32, u32> =
        pair::<u32, u32> { first: STRING_MAP_LOWER_BOUND, second: crate::static_roots::SharedSeqOneByteStringMap };

    pub const SHARED_EXTERNAL_STRING: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::SharedUncachedExternalTwoByteStringMap,
        second: crate::static_roots::SharedExternalOneByteStringMap,
    };

    pub const DIRECT_STRING: pair<u32, u32> =
        pair::<u32, u32> { first: STRING_MAP_LOWER_BOUND, second: crate::static_roots::ExternalOneByteStringMap };

    pub const INDIRECT_STRING: pair<u32, u32> = pair::<u32, u32> {
        first: crate::static_roots::ConsTwoByteStringMap,
        second: crate::static_roots::ThinOneByteStringMap,
    };
}

/// This one is very sneaky. String maps are laid out sequentially, and
/// alternate between two-byte and one-byte. Since they're sequential, each
/// address is one Map::SIZE larger than the previous. This means that the LSB
/// of the map size alternates being set and unset for alternating string map
/// addresses, and therefore is on/off for all two-byte/one-byte strings. Which
/// of the two has the on-bit depends on the current RO heap layout, so just
/// sniff this by checking an arbitrary one-byte map's value.
pub const STRING_MAP_ENCODING_MASK: u32 = 8;

pub const ONE_BYTE_STRING_MAP_BIT: u32 = crate::static_roots::SeqOneByteStringMap & STRING_MAP_ENCODING_MASK;

pub const TWO_BYTE_STRING_MAP_BIT: u32 = crate::static_roots::SeqTwoByteStringMap & STRING_MAP_ENCODING_MASK;

#[inline]
pub unsafe fn unique_map_range_of_instance_type_range(
    first: InstanceType,
    last: InstanceType,
) -> optional_2<pair<u32, u32>, OptionalMoveBaseU32Pair> {
    // Doesn't use range based for loop due to LLVM <11 bug re. constexpr
    // functions.
    for i in 0..8usize {
        if (*array::<PairInstanceType, 8>::index(UNIQUE_MAP_RANGE_OF_INSTANCE_TYPE_RANGE_LIST.p(), i)).first.first
            == first
            && (*array::<PairInstanceType, 8>::index(UNIQUE_MAP_RANGE_OF_INSTANCE_TYPE_RANGE_LIST.p(), i)).first.second
                == last
        {
            return optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::from_v_2(
                (*array::<PairInstanceType, 8>::index(UNIQUE_MAP_RANGE_OF_INSTANCE_TYPE_RANGE_LIST.p(), i)).second,
            );
        }
    }
    optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::new()
}

#[inline]
pub unsafe fn check_instance_map(expected: RootIndex, map: Tagged<Map>) -> bool {
    V8HeapCompressionScheme::compress_object(map.base.base.ptr()) == crate::static_roots::AddressOf(expected)
}

#[inline]
pub unsafe fn check_instance_map_range(expected: pair<u32, u32>, map: Tagged<Map>) -> bool {
    let ptr = V8HeapCompressionScheme::compress_object(map.base.base.ptr());
    // Make the upper limit be the end of the map object, rather than the start;
    // this helps the C++ optimizer realize there are no "holes" between
    // neighbouring map ranges, such as string map ranges.
    is_in_range_3(ptr, expected.first, expected.second.wrapping_add(Map::SIZE as u32).wrapping_sub(1))
}

#[inline(always)]
pub unsafe fn is_access_check_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ACCESS_CHECK_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_accessor_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ACCESSOR_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_accessor_pair(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ACCESSOR_PAIR_TYPE
}

#[inline(always)]
pub unsafe fn is_aliased_arguments_entry(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE
}

#[inline(always)]
pub unsafe fn is_allocation_site(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ALLOCATION_SITE_TYPE
}

#[inline(always)]
pub unsafe fn is_array_boilerplate_description(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn is_array_list(instance_type: InstanceType) -> bool { instance_type == instance_types::ARRAY_LIST_TYPE }

#[inline(always)]
pub unsafe fn is_async_generator_request(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ASYNC_GENERATOR_REQUEST_TYPE
}

#[inline(always)]
pub unsafe fn is_async_resume_task(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ASYNC_RESUME_TASK_TYPE
}

#[inline(always)]
pub unsafe fn is_atom_regexp_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ATOM_REG_EXP_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_await_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::AWAIT_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_bigint(instance_type: InstanceType) -> bool { instance_type == instance_types::BIGINT_TYPE }

#[inline(always)]
pub unsafe fn is_bigint_base(instance_type: InstanceType) -> bool { instance_type == instance_types::BIG_INT_BASE_TYPE }

#[inline(always)]
pub unsafe fn is_bigint64_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_biguint64_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_block_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BLOCK_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_break_point(instance_type: InstanceType) -> bool { instance_type == instance_types::BREAK_POINT_TYPE }

#[inline(always)]
pub unsafe fn is_break_point_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BREAK_POINT_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_byte_array(instance_type: InstanceType) -> bool { instance_type == instance_types::BYTE_ARRAY_TYPE }

#[inline(always)]
pub unsafe fn is_bytecode_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BYTECODE_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_bytecode_wrapper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::BYTECODE_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn is_call_site_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CALL_SITE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_callable_task(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CALLABLE_TASK_TYPE
}

#[inline(always)]
pub unsafe fn is_callback_task(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CALLBACK_TASK_TYPE
}

#[inline(always)]
pub unsafe fn is_catch_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CATCH_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_cell(instance_type: InstanceType) -> bool { instance_type == instance_types::CELL_TYPE }

#[inline(always)]
pub unsafe fn is_class_boilerplate(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CLASS_BOILERPLATE_TYPE
}

#[inline(always)]
pub unsafe fn is_class_positions(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CLASS_POSITIONS_TYPE
}

#[inline(always)]
pub unsafe fn is_closure_feedback_cell_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_code(instance_type: InstanceType) -> bool { instance_type == instance_types::CODE_TYPE }

#[inline(always)]
pub unsafe fn is_code_wrapper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CODE_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn is_context_cell(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CONTEXT_CELL_TYPE
}

#[inline(always)]
pub unsafe fn is_coverage_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::COVERAGE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_cpp_gc_managed_base(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CPP_GCMANAGED_BASE_TYPE
}

#[inline(always)]
pub unsafe fn is_cpp_heap_external_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_debug_evaluate_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_debug_info(instance_type: InstanceType) -> bool { instance_type == instance_types::DEBUG_INFO_TYPE }

#[inline(always)]
pub unsafe fn is_debug_script_scope_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_descriptor_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DESCRIPTOR_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_dictionary_template_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DICTIONARY_TEMPLATE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_double_string_cache(instance_type: InstanceType) -> bool {
    instance_type == instance_types::DOUBLE_STRING_CACHE_TYPE
}

#[inline(always)]
pub unsafe fn is_embedder_data_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::EMBEDDER_DATA_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_enum_cache(instance_type: InstanceType) -> bool { instance_type == instance_types::ENUM_CACHE_TYPE }

#[inline(always)]
pub unsafe fn is_ephemeron_hash_table(instance_type: InstanceType) -> bool {
    instance_type == instance_types::EPHEMERON_HASH_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn is_error_stack_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ERROR_STACK_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_eval_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::EVAL_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_feedback_cell(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FEEDBACK_CELL_TYPE
}

#[inline(always)]
pub unsafe fn is_feedback_metadata(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FEEDBACK_METADATA_TYPE
}

#[inline(always)]
pub unsafe fn is_feedback_vector(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FEEDBACK_VECTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_filler(instance_type: InstanceType) -> bool { instance_type == instance_types::FILLER_TYPE }

#[inline(always)]
pub unsafe fn is_fixed_array_exact(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_fixed_double_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FIXED_DOUBLE_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_float16_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_float32_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_float64_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_for_in_enumerator_holder(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE
}

#[inline(always)]
pub unsafe fn is_foreign(instance_type: InstanceType) -> bool { instance_type == instance_types::FOREIGN_TYPE }

#[inline(always)]
pub unsafe fn is_free_space(instance_type: InstanceType) -> bool { instance_type == instance_types::FREE_SPACE_TYPE }

#[inline(always)]
pub unsafe fn is_function_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FUNCTION_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_function_template_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FUNCTION_TEMPLATE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_function_template_rare_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_global_dictionary(instance_type: InstanceType) -> bool {
    instance_type == instance_types::GLOBAL_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn is_hash_seed_wrapper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::HASH_SEED_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn is_heap_number(instance_type: InstanceType) -> bool { instance_type == instance_types::HEAP_NUMBER_TYPE }

#[inline(always)]
pub unsafe fn is_hole(instance_type: InstanceType) -> bool { instance_type == instance_types::HOLE_TYPE }

#[inline(always)]
pub unsafe fn is_instruction_stream(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INSTRUCTION_STREAM_TYPE
}

#[inline(always)]
pub unsafe fn is_int16_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_int32_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_int8_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_interceptor_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INTERCEPTOR_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_interpreter_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::INTERPRETER_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_ir_regexp_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::IR_REG_EXP_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_js_arguments_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARGUMENTS_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_array(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_ARRAY_TYPE }

#[inline(always)]
pub unsafe fn is_js_array_buffer(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARRAY_BUFFER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_array_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARRAY_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_array_iterator_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_async_disposable_stack(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE
}

#[inline(always)]
pub unsafe fn is_js_async_from_sync_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_async_function_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_async_generator_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_bound_function(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_BOUND_FUNCTION_TYPE
}

#[inline(always)]
pub unsafe fn is_js_class_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_CLASS_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_collator(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_COLLATOR_TYPE }

#[inline(always)]
pub unsafe fn is_js_context_extension_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_data_view(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DATA_VIEW_TYPE
}

#[inline(always)]
pub unsafe fn is_js_date(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_DATE_TYPE }

#[inline(always)]
pub unsafe fn is_js_date_time_format(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DATE_TIME_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_deferred_module_namespace(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_detached_typed_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_js_display_names(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DISPLAY_NAMES_TYPE
}

#[inline(always)]
pub unsafe fn is_js_duration_format(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_DURATION_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_error(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_ERROR_TYPE }

#[inline(always)]
pub unsafe fn is_js_external_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_EXTERNAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_finalization_registry(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_FINALIZATION_REGISTRY_TYPE
}

#[inline(always)]
pub unsafe fn is_js_function_without_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_global_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_GLOBAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_global_proxy(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_GLOBAL_PROXY_TYPE
}

#[inline(always)]
pub unsafe fn is_js_iterator_concat_helper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_iterator_drop_helper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_DROP_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_iterator_filter_helper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_FILTER_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_iterator_flat_map_helper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_iterator_map_helper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_MAP_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_iterator_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_iterator_take_helper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_TAKE_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_iterator_zip_keyed_helper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_last_dummy_api_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_list_format(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_LIST_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_locale(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_LOCALE_TYPE }

#[inline(always)]
pub unsafe fn is_js_map(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_MAP_TYPE }

#[inline(always)]
pub unsafe fn is_js_map_iterator_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_map_key_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MAP_KEY_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_map_key_value_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_map_value_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MAP_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_message_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_MESSAGE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_number_format(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_NUMBER_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_object_exact(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_object_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_OBJECT_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_plural_rules(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PLURAL_RULES_TYPE
}

#[inline(always)]
pub unsafe fn is_js_primitive_wrapper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PRIMITIVE_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_promise(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_PROMISE_TYPE }

#[inline(always)]
pub unsafe fn is_js_promise_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PROMISE_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_promise_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_PROMISE_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_proxy(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_PROXY_TYPE }

#[inline(always)]
pub unsafe fn is_js_rab_gsab_data_view(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE
}

#[inline(always)]
pub unsafe fn is_js_raw_json(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_RAW_JSON_TYPE }

#[inline(always)]
pub unsafe fn is_js_regexp(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_REG_EXP_TYPE }

#[inline(always)]
pub unsafe fn is_js_regexp_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_regexp_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_REG_EXP_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_regexp_string_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_relative_time_format(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_RELATIVE_TIME_FORMAT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_segment_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SEGMENT_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_segmenter(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SEGMENTER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_segments(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_SEGMENTS_TYPE }

#[inline(always)]
pub unsafe fn is_js_set(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_SET_TYPE }

#[inline(always)]
pub unsafe fn is_js_set_iterator_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_set_key_value_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_set_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SET_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_set_value_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SET_VALUE_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_shadow_realm(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SHADOW_REALM_TYPE
}

#[inline(always)]
pub unsafe fn is_js_special_api_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SPECIAL_API_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_string_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_STRING_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_string_iterator_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_sync_disposable_stack(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE
}

#[inline(always)]
pub unsafe fn is_js_temporal_duration(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_DURATION_TYPE
}

#[inline(always)]
pub unsafe fn is_js_temporal_instant(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_INSTANT_TYPE
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_date(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_date_time(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_month_day(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_time(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_year_month(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE
}

#[inline(always)]
pub unsafe fn is_js_temporal_zoned_date_time(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE
}

#[inline(always)]
pub unsafe fn is_js_typed_array_prototype(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_jsv8_break_iterator(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_V8_BREAK_ITERATOR_TYPE
}

#[inline(always)]
pub unsafe fn is_js_valid_iterator_wrapper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn is_js_weak_map(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_WEAK_MAP_TYPE }

#[inline(always)]
pub unsafe fn is_js_weak_ref(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_WEAK_REF_TYPE }

#[inline(always)]
pub unsafe fn is_js_weak_set(instance_type: InstanceType) -> bool { instance_type == instance_types::JS_WEAK_SET_TYPE }

#[inline(always)]
pub unsafe fn is_js_wrapped_function(instance_type: InstanceType) -> bool {
    instance_type == instance_types::JS_WRAPPED_FUNCTION_TYPE
}

#[inline(always)]
pub unsafe fn is_load_handler(instance_type: InstanceType) -> bool {
    instance_type == instance_types::LOAD_HANDLER_TYPE
}

#[inline(always)]
pub unsafe fn is_mega_dom_handler(instance_type: InstanceType) -> bool {
    instance_type == instance_types::MEGA_DOM_HANDLER_TYPE
}

#[inline(always)]
pub unsafe fn is_module_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::MODULE_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_module_request(instance_type: InstanceType) -> bool {
    instance_type == instance_types::MODULE_REQUEST_TYPE
}

#[inline(always)]
pub unsafe fn is_name_dictionary(instance_type: InstanceType) -> bool {
    instance_type == instance_types::NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn is_name_to_index_hash_table(instance_type: InstanceType) -> bool {
    instance_type == instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn is_native_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::NATIVE_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_number_dictionary(instance_type: InstanceType) -> bool {
    instance_type == instance_types::NUMBER_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn is_object_boilerplate_description(instance_type: InstanceType) -> bool {
    instance_type == instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn is_object_template_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::OBJECT_TEMPLATE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_oddball(instance_type: InstanceType) -> bool { instance_type == instance_types::ODDBALL_TYPE }

#[inline(always)]
pub unsafe fn is_on_heap_basic_block_profiler_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_ordered_hash_map(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ORDERED_HASH_MAP_TYPE
}

#[inline(always)]
pub unsafe fn is_ordered_hash_set(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ORDERED_HASH_SET_TYPE
}

#[inline(always)]
pub unsafe fn is_ordered_name_dictionary(instance_type: InstanceType) -> bool {
    instance_type == instance_types::ORDERED_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn is_preparse_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PREPARSE_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_promise_capability(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_CAPABILITY_TYPE
}

#[inline(always)]
pub unsafe fn is_promise_fulfill_reaction_job_task(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE
}

#[inline(always)]
pub unsafe fn is_promise_reaction(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_REACTION_TYPE
}

#[inline(always)]
pub unsafe fn is_promise_reject_reaction_job_task(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE
}

#[inline(always)]
pub unsafe fn is_promise_resolve_thenable_job_task(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE
}

#[inline(always)]
pub unsafe fn is_property_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROPERTY_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_property_cell(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROPERTY_CELL_TYPE
}

#[inline(always)]
pub unsafe fn is_property_descriptor_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_protected_fixed_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROTECTED_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_protected_weak_fixed_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_prototype_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROTOTYPE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_prototype_shared_closure_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_regexp_boilerplate_description(instance_type: InstanceType) -> bool {
    instance_type == instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn is_regexp_data_wrapper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::REG_EXP_DATA_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn is_regexp_match_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::REG_EXP_MATCH_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_registered_symbol_table(instance_type: InstanceType) -> bool {
    instance_type == instance_types::REGISTERED_SYMBOL_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn is_scope_info(instance_type: InstanceType) -> bool { instance_type == instance_types::SCOPE_INFO_TYPE }

#[inline(always)]
pub unsafe fn is_script(instance_type: InstanceType) -> bool { instance_type == instance_types::SCRIPT_TYPE }

#[inline(always)]
pub unsafe fn is_script_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SCRIPT_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_script_context_table(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SCRIPT_CONTEXT_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn is_script_or_module(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SCRIPT_OR_MODULE_TYPE
}

#[inline(always)]
pub unsafe fn is_shared_function_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SHARED_FUNCTION_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_shared_function_info_wrapper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn is_simple_name_dictionary(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SIMPLE_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn is_simple_number_dictionary(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn is_sloppy_arguments_elements(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE
}

#[inline(always)]
pub unsafe fn is_small_ordered_hash_map(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SMALL_ORDERED_HASH_MAP_TYPE
}

#[inline(always)]
pub unsafe fn is_small_ordered_hash_set(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SMALL_ORDERED_HASH_SET_TYPE
}

#[inline(always)]
pub unsafe fn is_small_ordered_name_dictionary(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn is_sort_state(instance_type: InstanceType) -> bool { instance_type == instance_types::SORT_STATE_TYPE }

#[inline(always)]
pub unsafe fn is_source_text_module(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SOURCE_TEXT_MODULE_TYPE
}

#[inline(always)]
pub unsafe fn is_source_text_module_info_entry(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE
}

#[inline(always)]
pub unsafe fn is_stack_frame_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::STACK_FRAME_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_stack_trace_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::STACK_TRACE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_store_handler(instance_type: InstanceType) -> bool {
    instance_type == instance_types::STORE_HANDLER_TYPE
}

#[inline(always)]
pub unsafe fn is_swiss_name_dictionary(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SWISS_NAME_DICTIONARY_TYPE
}

#[inline(always)]
pub unsafe fn is_symbol(instance_type: InstanceType) -> bool { instance_type == instance_types::SYMBOL_TYPE }

#[inline(always)]
pub unsafe fn is_synthetic_module(instance_type: InstanceType) -> bool {
    instance_type == instance_types::SYNTHETIC_MODULE_TYPE
}

#[inline(always)]
pub unsafe fn is_template_object_description(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE
}

#[inline(always)]
pub unsafe fn is_transition_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRANSITION_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_trusted_byte_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRUSTED_BYTE_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_trusted_fixed_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRUSTED_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_trusted_foreign(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRUSTED_FOREIGN_TYPE
}

#[inline(always)]
pub unsafe fn is_trusted_weak_fixed_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_tuple2(instance_type: InstanceType) -> bool { instance_type == instance_types::TUPLE2_TYPE }

#[inline(always)]
pub unsafe fn is_turbofan_bitset_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_BITSET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turbofan_heap_constant_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turbofan_other_number_constant_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turbofan_range_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turbofan_union_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOFAN_UNION_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turboshaft_float64_range_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turboshaft_float64_set_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turboshaft_word32_range_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turboshaft_word32_set_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turboshaft_word64_range_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_turboshaft_word64_set_type(instance_type: InstanceType) -> bool {
    instance_type == instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE
}

#[inline(always)]
pub unsafe fn is_uint16_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_uint32_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_uint8_clamped_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_uint8_typed_array_constructor(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_with_preparse_data_and_job(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_without_preparse_data_with_job(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE
}

#[inline(always)]
pub unsafe fn is_uninitialized_heap_number(instance_type: InstanceType) -> bool {
    instance_type == instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_array(instance_type: InstanceType) -> bool { instance_type == instance_types::WASM_ARRAY_TYPE }

#[inline(always)]
pub unsafe fn is_wasm_capi_function_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_CAPI_FUNCTION_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_continuation_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_CONTINUATION_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_custom_map(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_CUSTOM_MAP_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_custom_map_wrapper(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_dispatch_table(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_DISPATCH_TABLE_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_dispatch_table_for_imports(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_exception_package(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_EXCEPTION_PACKAGE_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_exception_tag(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_EXCEPTION_TAG_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_exported_function_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_fast_api_call_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_FAST_API_CALL_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_func_ref(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_FUNC_REF_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_global_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_GLOBAL_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_import_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_IMPORT_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_instance_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_INSTANCE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_internal_function(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_INTERNAL_FUNCTION_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_memory_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_MEMORY_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_module_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_MODULE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_resume_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_RESUME_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_stack_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_STACK_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_string_view_iter(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_STRING_VIEW_ITER_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_struct(instance_type: InstanceType) -> bool { instance_type == instance_types::WASM_STRUCT_TYPE }

#[inline(always)]
pub unsafe fn is_wasm_suspender_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_SUSPENDER_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_suspending_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_SUSPENDING_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_table_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_TABLE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_tag_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_TAG_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_trusted_instance_data(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_type_info(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_TYPE_INFO_TYPE
}

#[inline(always)]
pub unsafe fn is_wasm_value_object(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WASM_VALUE_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_weak_array_list(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WEAK_ARRAY_LIST_TYPE
}

#[inline(always)]
pub unsafe fn is_weak_cell(instance_type: InstanceType) -> bool { instance_type == instance_types::WEAK_CELL_TYPE }

#[inline(always)]
pub unsafe fn is_weak_homomorphic_fixed_array(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE
}

#[inline(always)]
pub unsafe fn is_with_context(instance_type: InstanceType) -> bool {
    instance_type == instance_types::WITH_CONTEXT_TYPE
}

#[inline(always)]
pub unsafe fn is_access_check_info_map(map_object: Tagged<Map>) -> bool {
    is_access_check_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_accessor_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::AccessorInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_accessor_pair_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::AccessorPairMap, map_object)
}

#[inline(always)]
pub unsafe fn is_aliased_arguments_entry_map(map_object: Tagged<Map>) -> bool {
    is_aliased_arguments_entry(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_allocation_site_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::AllocationSiteMap, map_object)
}

#[inline(always)]
pub unsafe fn is_array_boilerplate_description_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::ArrayBoilerplateDescriptionMap, map_object)
}

#[inline(always)]
pub unsafe fn is_array_list_map(map_object: Tagged<Map>) -> bool {
    is_array_list(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_async_generator_request_map(map_object: Tagged<Map>) -> bool {
    is_async_generator_request(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_async_resume_task_map(map_object: Tagged<Map>) -> bool {
    is_async_resume_task(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_atom_regexp_data_map(map_object: Tagged<Map>) -> bool {
    is_atom_regexp_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_await_context_map(map_object: Tagged<Map>) -> bool {
    is_await_context(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_bigint_map(map_object: Tagged<Map>) -> bool { is_bigint(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_bigint_base_map(map_object: Tagged<Map>) -> bool {
    is_bigint_base(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_bigint64_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_bigint64_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_biguint64_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_biguint64_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_block_context_map(map_object: Tagged<Map>) -> bool {
    is_block_context(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_break_point_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::BreakPointMap, map_object)
}

#[inline(always)]
pub unsafe fn is_break_point_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::BreakPointInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_byte_array_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::ByteArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn is_bytecode_array_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::BytecodeArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn is_bytecode_wrapper_map(map_object: Tagged<Map>) -> bool {
    is_bytecode_wrapper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_call_site_info_map(map_object: Tagged<Map>) -> bool {
    is_call_site_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_callable_task_map(map_object: Tagged<Map>) -> bool {
    is_callable_task(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_callback_task_map(map_object: Tagged<Map>) -> bool {
    is_callback_task(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_catch_context_map(map_object: Tagged<Map>) -> bool {
    is_catch_context(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_cell_map(map_object: Tagged<Map>) -> bool { check_instance_map(RootIndex::CellMap, map_object) }

#[inline(always)]
pub unsafe fn is_class_boilerplate_map(map_object: Tagged<Map>) -> bool {
    is_class_boilerplate(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_class_positions_map(map_object: Tagged<Map>) -> bool {
    is_class_positions(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_closure_feedback_cell_array_map(map_object: Tagged<Map>) -> bool {
    is_closure_feedback_cell_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_code_map(map_object: Tagged<Map>) -> bool { check_instance_map(RootIndex::CodeMap, map_object) }

#[inline(always)]
pub unsafe fn is_code_wrapper_map(map_object: Tagged<Map>) -> bool {
    is_code_wrapper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_context_cell_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::ContextCellMap, map_object)
}

#[inline(always)]
pub unsafe fn is_coverage_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::CoverageInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_cpp_gc_managed_base_map(map_object: Tagged<Map>) -> bool {
    is_cpp_gc_managed_base(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_cpp_heap_external_object_map(map_object: Tagged<Map>) -> bool {
    is_cpp_heap_external_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_debug_evaluate_context_map(map_object: Tagged<Map>) -> bool {
    is_debug_evaluate_context(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_debug_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::DebugInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_debug_script_scope_info_map(map_object: Tagged<Map>) -> bool {
    is_debug_script_scope_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_descriptor_array_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::DescriptorArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn is_dictionary_template_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::DictionaryTemplateInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_double_string_cache_map(map_object: Tagged<Map>) -> bool {
    is_double_string_cache(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_embedder_data_array_map(map_object: Tagged<Map>) -> bool {
    is_embedder_data_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_enum_cache_map(map_object: Tagged<Map>) -> bool {
    is_enum_cache(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_ephemeron_hash_table_map(map_object: Tagged<Map>) -> bool {
    is_ephemeron_hash_table(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_error_stack_data_map(map_object: Tagged<Map>) -> bool {
    is_error_stack_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_eval_context_map(map_object: Tagged<Map>) -> bool {
    is_eval_context(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_feedback_cell_map(map_object: Tagged<Map>) -> bool {
    is_feedback_cell(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_feedback_metadata_map(map_object: Tagged<Map>) -> bool {
    is_feedback_metadata(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_feedback_vector_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::FeedbackVectorMap, map_object)
}

#[inline(always)]
pub unsafe fn is_filler_map(map_object: Tagged<Map>) -> bool { is_filler(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_fixed_array_exact_map(map_object: Tagged<Map>) -> bool {
    is_fixed_array_exact(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_fixed_double_array_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::FixedDoubleArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn is_float16_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_float16_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_float32_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_float32_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_float64_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_float64_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_for_in_enumerator_holder_map(map_object: Tagged<Map>) -> bool {
    is_for_in_enumerator_holder(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_foreign_map(map_object: Tagged<Map>) -> bool { is_foreign(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_free_space_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::FreeSpaceMap, map_object)
}

#[inline(always)]
pub unsafe fn is_function_context_map(map_object: Tagged<Map>) -> bool {
    is_function_context(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_function_template_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::FunctionTemplateInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_function_template_rare_data_map(map_object: Tagged<Map>) -> bool {
    is_function_template_rare_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_global_dictionary_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::GlobalDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn is_hash_seed_wrapper_map(map_object: Tagged<Map>) -> bool {
    is_hash_seed_wrapper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_heap_number_map_(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::HeapNumberMap, map_object)
}

#[inline(always)]
pub unsafe fn is_hole_map(map_object: Tagged<Map>) -> bool { is_hole(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_instruction_stream_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::InstructionStreamMap, map_object)
}

#[inline(always)]
pub unsafe fn is_int16_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_int16_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_int32_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_int32_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_int8_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_int8_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_interceptor_info_map(map_object: Tagged<Map>) -> bool {
    is_interceptor_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_interpreter_data_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::InterpreterDataMap, map_object)
}

#[inline(always)]
pub unsafe fn is_ir_regexp_data_map(map_object: Tagged<Map>) -> bool {
    is_ir_regexp_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_arguments_object_map_(map_object: Tagged<Map>) -> bool {
    is_js_arguments_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_array_map_(map_object: Tagged<Map>) -> bool { is_js_array(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_js_array_buffer_map(map_object: Tagged<Map>) -> bool {
    is_js_array_buffer(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_js_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_array_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_array_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_array_iterator_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_array_iterator_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_async_disposable_stack_map(map_object: Tagged<Map>) -> bool {
    is_js_async_disposable_stack(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_async_from_sync_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_async_from_sync_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_async_function_object_map(map_object: Tagged<Map>) -> bool {
    is_js_async_function_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_async_generator_object_map(map_object: Tagged<Map>) -> bool {
    is_js_async_generator_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_bound_function_map(map_object: Tagged<Map>) -> bool {
    is_js_bound_function(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_class_constructor_map(map_object: Tagged<Map>) -> bool {
    is_js_class_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_collator_map(map_object: Tagged<Map>) -> bool {
    is_js_collator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_context_extension_object_map(map_object: Tagged<Map>) -> bool {
    is_js_context_extension_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_data_view_map(map_object: Tagged<Map>) -> bool {
    is_js_data_view(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_date_map(map_object: Tagged<Map>) -> bool { is_js_date(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_js_date_time_format_map(map_object: Tagged<Map>) -> bool {
    is_js_date_time_format(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_deferred_module_namespace_map(map_object: Tagged<Map>) -> bool {
    is_js_deferred_module_namespace(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_detached_typed_array_map(map_object: Tagged<Map>) -> bool {
    is_js_detached_typed_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_display_names_map(map_object: Tagged<Map>) -> bool {
    is_js_display_names(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_duration_format_map(map_object: Tagged<Map>) -> bool {
    is_js_duration_format(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_error_map_(map_object: Tagged<Map>) -> bool { is_js_error(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_js_external_object_map(map_object: Tagged<Map>) -> bool {
    is_js_external_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_finalization_registry_map(map_object: Tagged<Map>) -> bool {
    is_js_finalization_registry(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_function_without_prototype_map_(map_object: Tagged<Map>) -> bool {
    is_js_function_without_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_global_object_map_(map_object: Tagged<Map>) -> bool {
    is_js_global_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_global_proxy_map_(map_object: Tagged<Map>) -> bool {
    is_js_global_proxy(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_concat_helper_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_concat_helper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_drop_helper_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_drop_helper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_filter_helper_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_filter_helper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_flat_map_helper_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_flat_map_helper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_map_helper_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_map_helper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_take_helper_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_take_helper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_zip_keyed_helper_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_zip_keyed_helper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_last_dummy_api_object_map(map_object: Tagged<Map>) -> bool {
    is_js_last_dummy_api_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_list_format_map(map_object: Tagged<Map>) -> bool {
    is_js_list_format(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_locale_map(map_object: Tagged<Map>) -> bool { is_js_locale(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_js_map_map(map_object: Tagged<Map>) -> bool { is_js_map(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_js_map_iterator_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_map_iterator_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_map_key_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_map_key_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_map_key_value_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_map_key_value_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_map_value_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_map_value_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_message_object_map(map_object: Tagged<Map>) -> bool {
    is_js_message_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_number_format_map(map_object: Tagged<Map>) -> bool {
    is_js_number_format(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_object_exact_map(map_object: Tagged<Map>) -> bool {
    is_js_object_exact(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_object_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_object_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_plural_rules_map(map_object: Tagged<Map>) -> bool {
    is_js_plural_rules(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_primitive_wrapper_map(map_object: Tagged<Map>) -> bool {
    is_js_primitive_wrapper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_promise_map(map_object: Tagged<Map>) -> bool {
    is_js_promise(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_promise_constructor_map(map_object: Tagged<Map>) -> bool {
    is_js_promise_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_promise_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_promise_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_proxy_map_(map_object: Tagged<Map>) -> bool { is_js_proxy(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_js_rab_gsab_data_view_map(map_object: Tagged<Map>) -> bool {
    is_js_rab_gsab_data_view(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_raw_json_map(map_object: Tagged<Map>) -> bool {
    is_js_raw_json(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_regexp_map(map_object: Tagged<Map>) -> bool { is_js_regexp(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_js_regexp_constructor_map(map_object: Tagged<Map>) -> bool {
    is_js_regexp_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_regexp_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_regexp_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_regexp_string_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_regexp_string_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_relative_time_format_map(map_object: Tagged<Map>) -> bool {
    is_js_relative_time_format(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_segment_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_segment_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_segmenter_map(map_object: Tagged<Map>) -> bool {
    is_js_segmenter(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_segments_map(map_object: Tagged<Map>) -> bool {
    is_js_segments(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_set_map(map_object: Tagged<Map>) -> bool { is_js_set(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_js_set_iterator_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_set_iterator_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_set_key_value_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_set_key_value_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_set_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_set_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_set_value_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_set_value_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_shadow_realm_map(map_object: Tagged<Map>) -> bool {
    is_js_shadow_realm(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_special_api_object_map(map_object: Tagged<Map>) -> bool {
    is_js_special_api_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_string_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_string_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_string_iterator_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_string_iterator_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_sync_disposable_stack_map(map_object: Tagged<Map>) -> bool {
    is_js_sync_disposable_stack(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_temporal_duration_map(map_object: Tagged<Map>) -> bool {
    is_js_temporal_duration(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_temporal_instant_map(map_object: Tagged<Map>) -> bool {
    is_js_temporal_instant(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_date_map(map_object: Tagged<Map>) -> bool {
    is_js_temporal_plain_date(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_date_time_map(map_object: Tagged<Map>) -> bool {
    is_js_temporal_plain_date_time(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_month_day_map(map_object: Tagged<Map>) -> bool {
    is_js_temporal_plain_month_day(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_time_map(map_object: Tagged<Map>) -> bool {
    is_js_temporal_plain_time(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_year_month_map(map_object: Tagged<Map>) -> bool {
    is_js_temporal_plain_year_month(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_temporal_zoned_date_time_map(map_object: Tagged<Map>) -> bool {
    is_js_temporal_zoned_date_time(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_typed_array_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_typed_array_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_jsv8_break_iterator_map(map_object: Tagged<Map>) -> bool {
    is_jsv8_break_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_valid_iterator_wrapper_map(map_object: Tagged<Map>) -> bool {
    is_js_valid_iterator_wrapper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_weak_map_map(map_object: Tagged<Map>) -> bool {
    is_js_weak_map(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_weak_ref_map(map_object: Tagged<Map>) -> bool {
    is_js_weak_ref(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_weak_set_map(map_object: Tagged<Map>) -> bool {
    is_js_weak_set(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_wrapped_function_map(map_object: Tagged<Map>) -> bool {
    is_js_wrapped_function(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_load_handler_map(map_object: Tagged<Map>) -> bool {
    is_load_handler(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_mega_dom_handler_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::MegaDomHandlerMap, map_object)
}

#[inline(always)]
pub unsafe fn is_module_context_map(map_object: Tagged<Map>) -> bool {
    is_module_context(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_module_request_map(map_object: Tagged<Map>) -> bool {
    is_module_request(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_name_dictionary_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::NameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn is_name_to_index_hash_table_map(map_object: Tagged<Map>) -> bool {
    is_name_to_index_hash_table(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_native_context_map(map_object: Tagged<Map>) -> bool {
    is_native_context(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_number_dictionary_map(map_object: Tagged<Map>) -> bool {
    is_number_dictionary(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_object_boilerplate_description_map(map_object: Tagged<Map>) -> bool {
    is_object_boilerplate_description(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_object_template_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::ObjectTemplateInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_oddball_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(
        pair::<u32, u32> { first: crate::static_roots::UndefinedMap, second: crate::static_roots::BooleanMap },
        map_object,
    )
}

#[inline(always)]
pub unsafe fn is_on_heap_basic_block_profiler_data_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::OnHeapBasicBlockProfilerDataMap, map_object)
}

#[inline(always)]
pub unsafe fn is_ordered_hash_map_map(map_object: Tagged<Map>) -> bool {
    is_ordered_hash_map(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_ordered_hash_set_map(map_object: Tagged<Map>) -> bool {
    is_ordered_hash_set(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_ordered_name_dictionary_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::OrderedNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn is_preparse_data_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::PreparseDataMap, map_object)
}

#[inline(always)]
pub unsafe fn is_promise_capability_map(map_object: Tagged<Map>) -> bool {
    is_promise_capability(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_promise_fulfill_reaction_job_task_map(map_object: Tagged<Map>) -> bool {
    is_promise_fulfill_reaction_job_task(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_promise_reaction_map(map_object: Tagged<Map>) -> bool {
    is_promise_reaction(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_promise_reject_reaction_job_task_map(map_object: Tagged<Map>) -> bool {
    is_promise_reject_reaction_job_task(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_promise_resolve_thenable_job_task_map(map_object: Tagged<Map>) -> bool {
    is_promise_resolve_thenable_job_task(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_property_array_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::PropertyArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn is_property_cell_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::GlobalPropertyCellMap, map_object)
}

#[inline(always)]
pub unsafe fn is_property_descriptor_object_map(map_object: Tagged<Map>) -> bool {
    is_property_descriptor_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_protected_fixed_array_map(map_object: Tagged<Map>) -> bool {
    is_protected_fixed_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_protected_weak_fixed_array_map(map_object: Tagged<Map>) -> bool {
    is_protected_weak_fixed_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_prototype_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::PrototypeInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_prototype_shared_closure_info_map(map_object: Tagged<Map>) -> bool {
    is_prototype_shared_closure_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_regexp_boilerplate_description_map(map_object: Tagged<Map>) -> bool {
    is_regexp_boilerplate_description(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_regexp_data_wrapper_map(map_object: Tagged<Map>) -> bool {
    is_regexp_data_wrapper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_regexp_match_info_map(map_object: Tagged<Map>) -> bool {
    is_regexp_match_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_registered_symbol_table_map(map_object: Tagged<Map>) -> bool {
    is_registered_symbol_table(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_scope_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::ScopeInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_script_map(map_object: Tagged<Map>) -> bool { is_script(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_script_context_map(map_object: Tagged<Map>) -> bool {
    is_script_context(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_script_context_table_map(map_object: Tagged<Map>) -> bool {
    is_script_context_table(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_script_or_module_map(map_object: Tagged<Map>) -> bool {
    is_script_or_module(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_shared_function_info_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::SharedFunctionInfoMap, map_object)
}

#[inline(always)]
pub unsafe fn is_shared_function_info_wrapper_map(map_object: Tagged<Map>) -> bool {
    is_shared_function_info_wrapper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_simple_name_dictionary_map(map_object: Tagged<Map>) -> bool {
    is_simple_name_dictionary(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_simple_number_dictionary_map(map_object: Tagged<Map>) -> bool {
    is_simple_number_dictionary(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_sloppy_arguments_elements_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::SloppyArgumentsElementsMap, map_object)
}

#[inline(always)]
pub unsafe fn is_small_ordered_hash_map_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::SmallOrderedHashMapMap, map_object)
}

#[inline(always)]
pub unsafe fn is_small_ordered_hash_set_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::SmallOrderedHashSetMap, map_object)
}

#[inline(always)]
pub unsafe fn is_small_ordered_name_dictionary_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::SmallOrderedNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn is_sort_state_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::SortStateMap, map_object)
}

#[inline(always)]
pub unsafe fn is_source_text_module_map(map_object: Tagged<Map>) -> bool {
    is_source_text_module(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_source_text_module_info_entry_map(map_object: Tagged<Map>) -> bool {
    is_source_text_module_info_entry(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_stack_frame_info_map(map_object: Tagged<Map>) -> bool {
    is_stack_frame_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_stack_trace_info_map(map_object: Tagged<Map>) -> bool {
    is_stack_trace_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_store_handler_map(map_object: Tagged<Map>) -> bool {
    is_store_handler(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_swiss_name_dictionary_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::SwissNameDictionaryMap, map_object)
}

#[inline(always)]
pub unsafe fn is_symbol_map(map_object: Tagged<Map>) -> bool { check_instance_map(RootIndex::SymbolMap, map_object) }

#[inline(always)]
pub unsafe fn is_synthetic_module_map(map_object: Tagged<Map>) -> bool {
    is_synthetic_module(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_template_object_description_map(map_object: Tagged<Map>) -> bool {
    is_template_object_description(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_transition_array_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TransitionArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn is_trusted_byte_array_map(map_object: Tagged<Map>) -> bool {
    is_trusted_byte_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_trusted_fixed_array_map(map_object: Tagged<Map>) -> bool {
    is_trusted_fixed_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_trusted_foreign_map(map_object: Tagged<Map>) -> bool {
    is_trusted_foreign(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_trusted_weak_fixed_array_map(map_object: Tagged<Map>) -> bool {
    is_trusted_weak_fixed_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_tuple2_map(map_object: Tagged<Map>) -> bool { check_instance_map(RootIndex::Tuple2Map, map_object) }

#[inline(always)]
pub unsafe fn is_turbofan_bitset_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurbofanBitsetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turbofan_heap_constant_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurbofanHeapConstantTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turbofan_other_number_constant_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurbofanOtherNumberConstantTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turbofan_range_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurbofanRangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turbofan_union_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurbofanUnionTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turboshaft_float64_range_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurboshaftFloat64RangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turboshaft_float64_set_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurboshaftFloat64SetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turboshaft_word32_range_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurboshaftWord32RangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turboshaft_word32_set_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurboshaftWord32SetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turboshaft_word64_range_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurboshaftWord64RangeTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_turboshaft_word64_set_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::TurboshaftWord64SetTypeMap, map_object)
}

#[inline(always)]
pub unsafe fn is_uint16_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_uint16_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_uint32_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_uint32_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_uint8_clamped_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_uint8_clamped_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_uint8_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_uint8_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_with_preparse_data_and_job_map(map_object: Tagged<Map>) -> bool {
    is_uncompiled_data_with_preparse_data_and_job(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_without_preparse_data_with_job_map(map_object: Tagged<Map>) -> bool {
    is_uncompiled_data_without_preparse_data_with_job(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_uninitialized_heap_number_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::UninitializedHeapNumberMap, map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_array_map(map_object: Tagged<Map>) -> bool {
    is_wasm_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_capi_function_data_map(map_object: Tagged<Map>) -> bool {
    is_wasm_capi_function_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_continuation_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_continuation_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_custom_map_map_(map_object: Tagged<Map>) -> bool {
    is_wasm_custom_map(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_custom_map_wrapper_map(map_object: Tagged<Map>) -> bool {
    is_wasm_custom_map_wrapper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_dispatch_table_map(map_object: Tagged<Map>) -> bool {
    is_wasm_dispatch_table(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_dispatch_table_for_imports_map(map_object: Tagged<Map>) -> bool {
    is_wasm_dispatch_table_for_imports(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_exception_package_map(map_object: Tagged<Map>) -> bool {
    is_wasm_exception_package(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_exception_tag_map(map_object: Tagged<Map>) -> bool {
    is_wasm_exception_tag(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_exported_function_data_map(map_object: Tagged<Map>) -> bool {
    is_wasm_exported_function_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_fast_api_call_data_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::WasmFastApiCallDataMap, map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_func_ref_map(map_object: Tagged<Map>) -> bool {
    is_wasm_func_ref(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_global_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_global_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_import_data_map(map_object: Tagged<Map>) -> bool {
    is_wasm_import_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_instance_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_instance_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_internal_function_map(map_object: Tagged<Map>) -> bool {
    is_wasm_internal_function(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_memory_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_memory_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_module_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_module_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_resume_data_map(map_object: Tagged<Map>) -> bool {
    is_wasm_resume_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_stack_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_stack_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_string_view_iter_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::WasmStringViewIterMap, map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_struct_map(map_object: Tagged<Map>) -> bool {
    is_wasm_struct(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_suspender_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_suspender_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_suspending_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_suspending_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_table_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_table_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_tag_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_tag_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_trusted_instance_data_map(map_object: Tagged<Map>) -> bool {
    is_wasm_trusted_instance_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_type_info_map(map_object: Tagged<Map>) -> bool {
    is_wasm_type_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_value_object_map(map_object: Tagged<Map>) -> bool {
    is_wasm_value_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_weak_array_list_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::WeakArrayListMap, map_object)
}

#[inline(always)]
pub unsafe fn is_weak_cell_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::WeakCellMap, map_object)
}

#[inline(always)]
pub unsafe fn is_weak_homomorphic_fixed_array_map(map_object: Tagged<Map>) -> bool {
    check_instance_map(RootIndex::WeakHomomorphicFixedArrayMap, map_object)
}

#[inline(always)]
pub unsafe fn is_with_context_map(map_object: Tagged<Map>) -> bool {
    is_with_context(Map::instance_type(map_object.arrow()))
}

/// Checks if value is in range [lower_limit, higher_limit] using a single
/// branch. Assumes that the input instance type is valid.
#[inline(always)]
pub unsafe fn is_instance_type_in_range(
    value: InstanceType,
    lower_limit: InstanceType,
    upper_limit: InstanceType,
) -> bool {
    if lower_limit == instance_types::FIRST_TYPE {
        return value <= upper_limit;
    }
    if upper_limit == instance_types::LAST_TYPE {
        return value >= lower_limit;
    }
    is_in_range_2(value, lower_limit, upper_limit)
}

#[inline(always)]
pub unsafe fn is_callable_js_function(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_CALLABLE_JS_FUNCTION_TYPE,
        instance_types::LAST_CALLABLE_JS_FUNCTION_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_context(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(instance_type, instance_types::FIRST_CONTEXT_TYPE, instance_types::LAST_CONTEXT_TYPE)
}

#[inline(always)]
pub unsafe fn is_data_handler(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_DATA_HANDLER_TYPE,
        instance_types::LAST_DATA_HANDLER_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_exposed_trusted_object(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_EXPOSED_TRUSTED_OBJECT_TYPE,
        instance_types::LAST_EXPOSED_TRUSTED_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_fixed_array(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_FIXED_ARRAY_TYPE,
        instance_types::LAST_FIXED_ARRAY_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_fixed_array_base(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_FIXED_ARRAY_BASE_TYPE,
        instance_types::LAST_FIXED_ARRAY_BASE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_hash_table(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_HASH_TABLE_TYPE,
        instance_types::LAST_HASH_TABLE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_jsapi_object_with_embedder_slots(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_APIOBJECT_WITH_EMBEDDER_SLOTS_TYPE,
        instance_types::LAST_JS_APIOBJECT_WITH_EMBEDDER_SLOTS_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_api_object(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_API_OBJECT_TYPE,
        instance_types::LAST_JS_API_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_array_buffer_view(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE,
        instance_types::LAST_JS_ARRAY_BUFFER_VIEW_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_collection(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_COLLECTION_TYPE,
        instance_types::LAST_JS_COLLECTION_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_collection_iterator(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_COLLECTION_ITERATOR_TYPE,
        instance_types::LAST_JS_COLLECTION_ITERATOR_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_custom_elements_object(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE,
        instance_types::LAST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_data_view_or_rab_gsab_data_view(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_TYPE,
        instance_types::LAST_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_disposable_stack_base(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_DISPOSABLE_STACK_BASE_TYPE,
        instance_types::LAST_JS_DISPOSABLE_STACK_BASE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_function(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_FUNCTION_TYPE,
        instance_types::LAST_JS_FUNCTION_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_function_or_bound_function_or_wrapped_function(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE,
        instance_types::LAST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_function_with_prototype(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_FUNCTION_WITH_PROTOTYPE_TYPE,
        instance_types::LAST_JS_FUNCTION_WITH_PROTOTYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_generator_object(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_GENERATOR_OBJECT_TYPE,
        instance_types::LAST_JS_GENERATOR_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_internal_prototype_base(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_INTERNAL_PROTOTYPE_BASE_TYPE,
        instance_types::LAST_JS_INTERNAL_PROTOTYPE_BASE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_iterator_helper(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_ITERATOR_HELPER_TYPE,
        instance_types::LAST_JS_ITERATOR_HELPER_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_iterator_helper_simple(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_ITERATOR_HELPER_SIMPLE_TYPE,
        instance_types::LAST_JS_ITERATOR_HELPER_SIMPLE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_iterator_zip_helper(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_ITERATOR_ZIP_HELPER_TYPE,
        instance_types::LAST_JS_ITERATOR_ZIP_HELPER_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_map_iterator(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_MAP_ITERATOR_TYPE,
        instance_types::LAST_JS_MAP_ITERATOR_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_module_namespace(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_MODULE_NAMESPACE_TYPE,
        instance_types::LAST_JS_MODULE_NAMESPACE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_object(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(instance_type, instance_types::FIRST_JS_OBJECT_TYPE, instance_types::LAST_JS_OBJECT_TYPE)
}

#[inline(always)]
pub unsafe fn is_js_object_with_embedder_slots(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE,
        instance_types::LAST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_receiver(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_RECEIVER_TYPE,
        instance_types::LAST_JS_RECEIVER_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_set_iterator(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_SET_ITERATOR_TYPE,
        instance_types::LAST_JS_SET_ITERATOR_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_special_object(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_SPECIAL_OBJECT_TYPE,
        instance_types::LAST_JS_SPECIAL_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_typed_array(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_TYPED_ARRAY_TYPE,
        instance_types::LAST_JS_TYPED_ARRAY_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_js_weak_collection(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_JS_WEAK_COLLECTION_TYPE,
        instance_types::LAST_JS_WEAK_COLLECTION_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_map(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(instance_type, instance_types::FIRST_MAP_TYPE, instance_types::LAST_MAP_TYPE)
}

#[inline(always)]
pub unsafe fn is_microtask(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(instance_type, instance_types::FIRST_MICROTASK_TYPE, instance_types::LAST_MICROTASK_TYPE)
}

#[inline(always)]
pub unsafe fn is_module(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(instance_type, instance_types::FIRST_MODULE_TYPE, instance_types::LAST_MODULE_TYPE)
}

#[inline(always)]
pub unsafe fn is_name(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(instance_type, instance_types::FIRST_NAME_TYPE, instance_types::LAST_NAME_TYPE)
}

#[inline(always)]
pub unsafe fn is_primitive_heap_object(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_PRIMITIVE_HEAP_OBJECT_TYPE,
        instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_promise_reaction_job_task(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_PROMISE_REACTION_JOB_TASK_TYPE,
        instance_types::LAST_PROMISE_REACTION_JOB_TASK_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_regexp_data(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_REG_EXP_DATA_TYPE,
        instance_types::LAST_REG_EXP_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_small_ordered_hash_table(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_SMALL_ORDERED_HASH_TABLE_TYPE,
        instance_types::LAST_SMALL_ORDERED_HASH_TABLE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_string(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(instance_type, instance_types::FIRST_STRING_TYPE, LAST_STRING_TYPE)
}

#[inline(always)]
pub unsafe fn is_struct(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(instance_type, instance_types::FIRST_STRUCT_TYPE, instance_types::LAST_STRUCT_TYPE)
}

#[inline(always)]
pub unsafe fn is_template_info(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TEMPLATE_INFO_TYPE,
        instance_types::LAST_TEMPLATE_INFO_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_template_info_with_properties(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TEMPLATE_INFO_WITH_PROPERTIES_TYPE,
        instance_types::LAST_TEMPLATE_INFO_WITH_PROPERTIES_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_trusted_fixed_array_base(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TRUSTED_FIXED_ARRAY_BASE_TYPE,
        instance_types::LAST_TRUSTED_FIXED_ARRAY_BASE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_trusted_object(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TRUSTED_OBJECT_TYPE,
        instance_types::LAST_TRUSTED_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_turbofan_type(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TURBOFAN_TYPE_TYPE,
        instance_types::LAST_TURBOFAN_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_turboshaft_float64_type(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TURBOSHAFT_FLOAT64_TYPE_TYPE,
        instance_types::LAST_TURBOSHAFT_FLOAT64_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_turboshaft_type(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TURBOSHAFT_TYPE_TYPE,
        instance_types::LAST_TURBOSHAFT_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_turboshaft_word32_type(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TURBOSHAFT_WORD32_TYPE_TYPE,
        instance_types::LAST_TURBOSHAFT_WORD32_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_turboshaft_word64_type(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TURBOSHAFT_WORD64_TYPE_TYPE,
        instance_types::LAST_TURBOSHAFT_WORD64_TYPE_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_typed_array_constructor(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_TYPED_ARRAY_CONSTRUCTOR_TYPE,
        instance_types::LAST_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_uncompiled_data(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_UNCOMPILED_DATA_TYPE,
        instance_types::LAST_UNCOMPILED_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_with_preparse_data(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE,
        instance_types::LAST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_without_preparse_data(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
        instance_types::LAST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_wasm_function_data(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_WASM_FUNCTION_DATA_TYPE,
        instance_types::LAST_WASM_FUNCTION_DATA_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_wasm_object(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_WASM_OBJECT_TYPE,
        instance_types::LAST_WASM_OBJECT_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_weak_fixed_array(instance_type: InstanceType) -> bool {
    is_instance_type_in_range(
        instance_type,
        instance_types::FIRST_WEAK_FIXED_ARRAY_TYPE,
        instance_types::LAST_WEAK_FIXED_ARRAY_TYPE,
    )
}

#[inline(always)]
pub unsafe fn is_callable_js_function_map(map_object: Tagged<Map>) -> bool {
    is_callable_js_function(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_context_map_(map_object: Tagged<Map>) -> bool { is_context(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_data_handler_map(map_object: Tagged<Map>) -> bool {
    is_data_handler(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_exposed_trusted_object_map(map_object: Tagged<Map>) -> bool {
    is_exposed_trusted_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_fixed_array_map(map_object: Tagged<Map>) -> bool {
    is_fixed_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_fixed_array_base_map(map_object: Tagged<Map>) -> bool {
    is_fixed_array_base(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_hash_table_map(map_object: Tagged<Map>) -> bool {
    is_hash_table(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_jsapi_object_with_embedder_slots_map(map_object: Tagged<Map>) -> bool {
    is_jsapi_object_with_embedder_slots(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_api_object_map(map_object: Tagged<Map>) -> bool {
    is_js_api_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_array_buffer_view_map(map_object: Tagged<Map>) -> bool {
    is_js_array_buffer_view(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_collection_map(map_object: Tagged<Map>) -> bool {
    is_js_collection(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_collection_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_collection_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_custom_elements_object_map(map_object: Tagged<Map>) -> bool {
    is_js_custom_elements_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_data_view_or_rab_gsab_data_view_map(map_object: Tagged<Map>) -> bool {
    is_js_data_view_or_rab_gsab_data_view(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_disposable_stack_base_map(map_object: Tagged<Map>) -> bool {
    is_js_disposable_stack_base(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_function_map(map_object: Tagged<Map>) -> bool {
    is_js_function(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_function_or_bound_function_or_wrapped_function_map(map_object: Tagged<Map>) -> bool {
    is_js_function_or_bound_function_or_wrapped_function(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_function_with_prototype_map(map_object: Tagged<Map>) -> bool {
    is_js_function_with_prototype(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_generator_object_map(map_object: Tagged<Map>) -> bool {
    is_js_generator_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_internal_prototype_base_map(map_object: Tagged<Map>) -> bool {
    is_js_internal_prototype_base(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_helper_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_helper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_helper_simple_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_helper_simple(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_iterator_zip_helper_map(map_object: Tagged<Map>) -> bool {
    is_js_iterator_zip_helper(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_map_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_map_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_module_namespace_map_(map_object: Tagged<Map>) -> bool {
    is_js_module_namespace(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_object_map_(map_object: Tagged<Map>) -> bool {
    is_js_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_object_with_embedder_slots_map(map_object: Tagged<Map>) -> bool {
    is_js_object_with_embedder_slots(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_receiver_map_(map_object: Tagged<Map>) -> bool {
    is_js_receiver(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_set_iterator_map(map_object: Tagged<Map>) -> bool {
    is_js_set_iterator(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_special_object_map(map_object: Tagged<Map>) -> bool {
    is_js_special_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_typed_array_map_(map_object: Tagged<Map>) -> bool {
    is_js_typed_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_weak_collection_map(map_object: Tagged<Map>) -> bool {
    is_js_weak_collection(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_map_map(map_object: Tagged<Map>) -> bool { is_map(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_microtask_map(map_object: Tagged<Map>) -> bool { is_microtask(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_module_map(map_object: Tagged<Map>) -> bool { is_module(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_name_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(
        pair::<u32, u32> { first: STRING_MAP_LOWER_BOUND, second: crate::static_roots::SymbolMap },
        map_object,
    )
}

#[inline(always)]
pub unsafe fn is_primitive_heap_object_map(map_object: Tagged<Map>) -> bool {
    is_primitive_heap_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_promise_reaction_job_task_map(map_object: Tagged<Map>) -> bool {
    is_promise_reaction_job_task(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_regexp_data_map(map_object: Tagged<Map>) -> bool {
    is_regexp_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_small_ordered_hash_table_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(
        pair::<u32, u32> {
            first: crate::static_roots::SmallOrderedHashMapMap,
            second: crate::static_roots::SmallOrderedNameDictionaryMap,
        },
        map_object,
    )
}

#[inline(always)]
pub unsafe fn is_string_map_(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(
        pair::<u32, u32> { first: STRING_MAP_LOWER_BOUND, second: STRING_MAP_UPPER_BOUND },
        map_object,
    )
}

#[inline(always)]
pub unsafe fn is_struct_map(map_object: Tagged<Map>) -> bool { is_struct(Map::instance_type(map_object.arrow())) }

#[inline(always)]
pub unsafe fn is_template_info_map(map_object: Tagged<Map>) -> bool {
    is_template_info(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_template_info_with_properties_map(map_object: Tagged<Map>) -> bool {
    is_template_info_with_properties(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_trusted_fixed_array_base_map(map_object: Tagged<Map>) -> bool {
    is_trusted_fixed_array_base(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_trusted_object_map(map_object: Tagged<Map>) -> bool {
    is_trusted_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_turbofan_type_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(
        pair::<u32, u32> {
            first: crate::static_roots::TurbofanBitsetTypeMap,
            second: crate::static_roots::TurbofanOtherNumberConstantTypeMap,
        },
        map_object,
    )
}

#[inline(always)]
pub unsafe fn is_turboshaft_float64_type_map(map_object: Tagged<Map>) -> bool {
    is_turboshaft_float64_type(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_turboshaft_type_map(map_object: Tagged<Map>) -> bool {
    is_turboshaft_type(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_turboshaft_word32_type_map(map_object: Tagged<Map>) -> bool {
    is_turboshaft_word32_type(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_turboshaft_word64_type_map(map_object: Tagged<Map>) -> bool {
    is_turboshaft_word64_type(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_typed_array_constructor_map(map_object: Tagged<Map>) -> bool {
    is_typed_array_constructor(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_map(map_object: Tagged<Map>) -> bool {
    is_uncompiled_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_with_preparse_data_map(map_object: Tagged<Map>) -> bool {
    is_uncompiled_data_with_preparse_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_without_preparse_data_map(map_object: Tagged<Map>) -> bool {
    is_uncompiled_data_without_preparse_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_function_data_map(map_object: Tagged<Map>) -> bool {
    is_wasm_function_data(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_wasm_object_map_(map_object: Tagged<Map>) -> bool {
    is_wasm_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_weak_fixed_array_map(map_object: Tagged<Map>) -> bool {
    is_weak_fixed_array(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_heap_object(instance_type: InstanceType) -> bool { true }

#[inline(always)]
pub unsafe fn is_internalized_string(instance_type: InstanceType) -> bool {
    const { assert!(kNotInternalizedTag != 0) };
    (instance_type as u32 & (IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK)) == (STRING_TAG | kInternalizedTag)
}

#[inline(always)]
pub unsafe fn is_internalized_string_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(UniqueMapRangeOfStringType::INTERNALIZED_STRING, map_object)
}

#[inline(always)]
pub unsafe fn is_seq_string(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (IS_NOT_STRING_MASK | STRING_REPRESENTATION_MASK)) == kSeqStringTag
}

#[inline(always)]
pub unsafe fn is_seq_string_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(UniqueMapRangeOfStringType::SEQ_STRING, map_object)
}

#[inline(always)]
pub unsafe fn is_seq_one_byte_string(map_object: Tagged<Map>) -> bool {
    is_seq_string_map(map_object) && is_one_byte_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_seq_two_byte_string(map_object: Tagged<Map>) -> bool {
    is_seq_string_map(map_object) && is_two_byte_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_external_string(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (IS_NOT_STRING_MASK | STRING_REPRESENTATION_MASK)) == kExternalStringTag
}

#[inline(always)]
pub unsafe fn is_external_string_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(UniqueMapRangeOfStringType::EXTERNAL_STRING, map_object)
}

#[inline(always)]
pub unsafe fn is_external_one_byte_string(map_object: Tagged<Map>) -> bool {
    is_external_string_map(map_object) && is_one_byte_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_external_two_byte_string(map_object: Tagged<Map>) -> bool {
    is_external_string_map(map_object) && is_two_byte_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_uncached_external_string(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (IS_NOT_STRING_MASK | UNCACHED_EXTERNAL_STRING_MASK | STRING_REPRESENTATION_MASK))
        == (kExternalStringTag | kUncachedExternalStringTag)
}

#[inline(always)]
pub unsafe fn is_uncached_external_string_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING, map_object)
}

#[inline(always)]
pub unsafe fn is_cons_string(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (IS_NOT_STRING_MASK | STRING_REPRESENTATION_MASK)) == kConsStringTag
}

#[inline(always)]
pub unsafe fn is_cons_string_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(UniqueMapRangeOfStringType::CONS_STRING, map_object)
}

#[inline(always)]
pub unsafe fn is_sliced_string(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (IS_NOT_STRING_MASK | STRING_REPRESENTATION_MASK)) == kSlicedStringTag
}

#[inline(always)]
pub unsafe fn is_sliced_string_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(UniqueMapRangeOfStringType::SLICED_STRING, map_object)
}

#[inline(always)]
pub unsafe fn is_thin_string(instance_type: InstanceType) -> bool {
    (instance_type as u32 & (IS_NOT_STRING_MASK | STRING_REPRESENTATION_MASK)) == kThinStringTag
}

#[inline(always)]
pub unsafe fn is_thin_string_map(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(UniqueMapRangeOfStringType::THIN_STRING, map_object)
}

#[inline(always)]
pub unsafe fn is_one_byte_string(instance_type: InstanceType) -> bool {
    (instance_type as u32 & STRING_ENCODING_MASK) == kOneByteStringTag
}

#[inline(always)]
pub unsafe fn is_one_byte_string_map(map_object: Tagged<Map>) -> bool {
    let ptr = V8HeapCompressionScheme::compress_object(map_object.base.base.ptr());
    (ptr & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT
}

#[inline(always)]
pub unsafe fn is_two_byte_string(instance_type: InstanceType) -> bool {
    (instance_type as u32 & STRING_ENCODING_MASK) == kTwoByteStringTag
}

#[inline(always)]
pub unsafe fn is_two_byte_string_map(map_object: Tagged<Map>) -> bool {
    let ptr = V8HeapCompressionScheme::compress_object(map_object.base.base.ptr());
    (ptr & STRING_MAP_ENCODING_MASK) == TWO_BYTE_STRING_MAP_BIT
}

#[inline(always)]
pub unsafe fn is_shared_string(instance_type: InstanceType) -> bool {
    // TODO(v8:12007): Set is_shared to true on internalized string when
    // v8_flags.shared_string_table is removed.
    (instance_type as u32 & SHARED_STRING_MASK) == kSharedStringTag
        || (FlagValues::SHARED_STRING_TABLE.to_bool() && is_internalized_string(instance_type))
}

#[inline(always)]
pub unsafe fn is_shared_string_map(map_object: Tagged<Map>) -> bool {
    // TODO(v8:12007): Set is_shared to true on internalized string when
    // v8_flags.shared_string_table is removed.
    check_instance_map_range(UniqueMapRangeOfStringType::SHARED_SEQ_STRING, map_object)
        || check_instance_map_range(UniqueMapRangeOfStringType::SHARED_EXTERNAL_STRING, map_object)
        || (FlagValues::SHARED_STRING_TABLE.to_bool() && is_internalized_string_map(map_object))
}

#[inline(always)]
pub unsafe fn is_indirect_string(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(UniqueMapRangeOfStringType::INDIRECT_STRING, map_object)
}

#[inline(always)]
pub unsafe fn is_direct_string(map_object: Tagged<Map>) -> bool {
    check_instance_map_range(UniqueMapRangeOfStringType::DIRECT_STRING, map_object)
}

#[inline(always)]
pub unsafe fn is_reference_comparable(instance_type: InstanceType) -> bool {
    !is_string(instance_type) && !is_bigint(instance_type) && instance_type != instance_types::HEAP_NUMBER_TYPE
}

#[inline(always)]
pub unsafe fn is_gc_safe_code(map_object: Tagged<Map>) -> bool { is_code_map(map_object) }

#[inline(always)]
pub unsafe fn is_abstract_code(instance_type: InstanceType) -> bool {
    is_bytecode_array(instance_type) || is_code(instance_type)
}

#[inline(always)]
pub unsafe fn is_abstract_code_map(map_object: Tagged<Map>) -> bool {
    is_abstract_code(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_free_space_or_filler(map: Tagged<Map>) -> bool {
    const { assert!(crate::static_roots::FreeSpaceMap + Map::SIZE as u32 == crate::static_roots::OnePointerFillerMap) };
    const {
        assert!(crate::static_roots::OnePointerFillerMap + Map::SIZE as u32 == crate::static_roots::TwoPointerFillerMap)
    };
    // Make sure that we can use fast immediate constants on arm64.
    check_instance_map_range(
        pair::<u32, u32>::with_t1(crate::static_roots::FreeSpaceMap, crate::static_roots::TwoPointerFillerMap),
        map,
    )
}

/// These JSObject types are wrappers around a set of primitive values
/// and exist only for the purpose of passing the data across V8 Api.
/// They are not supposed to be ever leaked to user JS code and their maps
/// are not supposed to be ever extended or changed.
#[inline(always)]
pub unsafe fn is_maybe_read_only_js_object(instance_type: InstanceType) -> bool {
    is_js_external_object(instance_type) || is_js_message_object(instance_type)
}

#[inline(always)]
pub unsafe fn is_maybe_read_only_js_object_map_(map_object: Tagged<Map>) -> bool {
    is_maybe_read_only_js_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_property_dictionary(instance_type: InstanceType) -> bool { instance_type == PROPERTY_DICTIONARY_TYPE }

#[inline(always)]
pub unsafe fn is_property_dictionary_map(map_object: Tagged<Map>) -> bool {
    is_property_dictionary(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_js_api_wrapper_object(instance_type: InstanceType) -> bool {
    is_jsapi_object_with_embedder_slots(instance_type) || is_js_special_object(instance_type)
}

#[inline(always)]
pub unsafe fn is_js_api_wrapper_object_map_(map_object: Tagged<Map>) -> bool {
    is_js_api_wrapper_object(Map::instance_type(map_object.arrow()))
}

#[inline(always)]
pub unsafe fn is_cpp_heap_pointer_wrapper_object(instance_type: InstanceType) -> bool {
    is_js_api_wrapper_object(instance_type)
        || is_cpp_heap_external_object(instance_type)
        || is_cpp_gc_managed_base(instance_type)
        || is_embedder_data_array(instance_type)
        || is_external_string(instance_type)
}

#[inline(always)]
pub unsafe fn is_cpp_heap_pointer_wrapper_object_map(map_object: Tagged<Map>) -> bool {
    is_cpp_heap_pointer_wrapper_object(Map::instance_type(map_object.arrow()))
}

#[inline]
pub unsafe fn is_context_map(map: Tagged<Map>) -> bool { is_context_map_(map) }

#[inline]
pub unsafe fn is_free_space_or_filler_map(map: Tagged<Map>) -> bool { is_free_space_or_filler(map) }

#[inline]
pub unsafe fn is_heap_number_map(map: Tagged<Map>) -> bool { is_heap_number_map_(map) }

#[inline]
pub unsafe fn is_js_api_wrapper_object_map(map: Tagged<Map>) -> bool { is_js_api_wrapper_object_map_(map) }

#[inline]
pub unsafe fn is_js_arguments_object_map(map: Tagged<Map>) -> bool { is_js_arguments_object_map_(map) }

#[inline]
pub unsafe fn is_js_array_map(map: Tagged<Map>) -> bool { is_js_array_map_(map) }

#[inline]
pub unsafe fn is_js_error_map(map: Tagged<Map>) -> bool { is_js_error_map_(map) }

#[inline]
pub unsafe fn is_js_function_without_prototype_map(map: Tagged<Map>) -> bool {
    is_js_function_without_prototype_map_(map)
}

#[inline]
pub unsafe fn is_js_global_object_map(map: Tagged<Map>) -> bool { is_js_global_object_map_(map) }

#[inline]
pub unsafe fn is_js_global_proxy_map(map: Tagged<Map>) -> bool { is_js_global_proxy_map_(map) }

#[inline]
pub unsafe fn is_js_module_namespace_map(map: Tagged<Map>) -> bool { is_js_module_namespace_map_(map) }

#[inline]
pub unsafe fn is_js_object_map(map: Tagged<Map>) -> bool { is_js_object_map_(map) }

#[inline]
pub unsafe fn is_js_proxy_map(map: Tagged<Map>) -> bool { is_js_proxy_map_(map) }

#[inline]
pub unsafe fn is_js_receiver_map(map: Tagged<Map>) -> bool { is_js_receiver_map_(map) }

#[inline]
pub unsafe fn is_js_typed_array_map(map: Tagged<Map>) -> bool { is_js_typed_array_map_(map) }

#[inline]
pub unsafe fn is_maybe_read_only_js_object_map(map: Tagged<Map>) -> bool { is_maybe_read_only_js_object_map_(map) }

#[inline]
pub unsafe fn is_string_map(map: Tagged<Map>) -> bool { is_string_map_(map) }

#[inline]
pub unsafe fn is_wasm_custom_map_map(map: Tagged<Map>) -> bool { is_wasm_custom_map_map_(map) }

#[inline]
pub unsafe fn is_wasm_object_map(map: Tagged<Map>) -> bool { is_wasm_object_map_(map) }

#[inline]
pub unsafe fn is_any_wasm_object_map(map: Tagged<Map>) -> bool {
    // Most Wasm object types form a contiguous range and can be covered by a
    // single generated range-based check, but WASM_CUSTOM_MAP_TYPE is separate.
    is_wasm_object_map(map) || is_wasm_custom_map_map(map)
}
