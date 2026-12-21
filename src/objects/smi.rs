// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/smi.h

use crate::include::v8_internal::{
    Internals, IsValidSmi, NULL_ADDRESS, PlatformSmiTagging, SMI_MAX_VALUE, SMI_MIN_VALUE, SMI_SHIFT_SIZE, SMI_TAG,
    SMI_TAG_SIZE, SMI_VALUE_SIZE,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::LanguageMode;
use crate::src::common::message_template::MessageTemplate;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::js_disposable_stack::DisposableStackResourcesType;
use crate::src::objects::js_regexp::RegExpDataType;
use crate::src::objects::script::ScriptType;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Has to be the last include (doesn't have include guards):

/// Smi represents integer Numbers that can be stored in 31 bits.
/// Smis are immediate which means they are NOT allocated in the heap.
/// The ptr value has the following format: [31 bit signed int] 0
/// For long smis it has the following format:
///     [32 bit signed int] [31 bits zero padding] 0
/// Smi stands for small integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Smi {
    pub _empty: u8,
}

impl Smi {
    pub const MIN_VALUE: i32 = SMI_MIN_VALUE;

    pub const MAX_VALUE: i32 = SMI_MAX_VALUE;

    /// Convert a Smi object to an int.
    #[inline]
    pub unsafe fn to_int(object: TaggedObject) -> i32 { TaggedSmi::with_ptr(object.ptr()).value() }

    /// Convert a positive Smi object to an uint32_t.
    #[inline]
    pub unsafe fn to_uint(object: TaggedObject) -> u32 {
        let value = Self::to_int(object);
        rt::dcheck!(value >= 0);
        value as u32
    }

    /// Returns whether value can be represented in a Smi.
    #[inline]
    // DCHECK_EQ(Internals::IsValidSmi(value), value >= MIN_VALUE && value <= MAX_VALUE);
    pub unsafe fn is_valid<T: Copy>(value: T) -> bool
    where
        PlatformSmiTagging: IsValidSmi<T>,
    {
        Internals::is_valid_smi(value)
    }

    #[inline]
    // DCHECK_EQ(Internals::IsValidSmi(value), value <= MAX_VALUE);
    pub unsafe fn is_valid_u32(value: u32) -> bool { Internals::is_valid_smi(value) }

    /// Convert a value to a Smi object.
    #[inline]
    // DCHECK(Smi::is_valid(value));
    pub unsafe fn from_int(value: i32) -> TaggedSmi { TaggedSmi::with_ptr(Internals::integral_to_smi_i32(value)) }

    /// Convert a value from [0, SMI_MAX_VALUE] range to a Smi object.
    #[inline]
    // DCHECK(Smi::is_valid(value));
    pub unsafe fn from_uint(value: u32) -> TaggedSmi { TaggedSmi::with_ptr(Internals::integral_to_smi_u32(value)) }

    #[inline]
    pub unsafe fn from_intptr(value: isize) -> TaggedSmi {
        // DCHECK(Smi::is_valid(value));
        let smi_shift_bits = SMI_TAG_SIZE + SMI_SHIFT_SIZE;
        TaggedSmi::with_ptr(((value as usize) << smi_shift_bits) | SMI_TAG as usize)
    }

    /// Given {value} in [0, 2^31-1], force it into Smi range by changing at most
    /// the MSB (leaving the lower 31 bit unchanged).
    #[inline]
    pub unsafe fn from31_bit_pattern(value: i32) -> TaggedSmi {
        Self::from_int(value.wrapping_shl((32 - SMI_VALUE_SIZE) as u32).wrapping_shr((32 - SMI_VALUE_SIZE) as u32))
    }

    /// Inverse of from31_bit_pattern: recovers the original value in [0, 2^31-1] by
    /// masking off the MSB that from31_bit_pattern may have changed.
    #[inline]
    pub unsafe fn to31_bit_pattern(object: TaggedObject) -> u32 { (Self::to_int(object) & 0x7FFFFFFF) as u32 }

    #[inline]
    pub unsafe fn from_enum_abort_reason(value: AbortReason) -> TaggedSmi { Self::from_int(value as i32) }

    #[inline]
    pub unsafe fn from_enum_builtin(value: Builtin) -> TaggedSmi { Self::from_int(value) }

    #[inline]
    pub unsafe fn from_enum_disposable_stack_resources_type(value: DisposableStackResourcesType) -> TaggedSmi {
        Self::from_int(value as i32)
    }

    #[inline]
    pub unsafe fn from_enum_language_mode(value: LanguageMode) -> TaggedSmi { Self::from_int(value as i32) }

    #[inline]
    pub unsafe fn from_enum_message_template(value: MessageTemplate) -> TaggedSmi { Self::from_int(value as i32) }

    #[inline]
    pub unsafe fn from_enum_regexp_data_type(value: RegExpDataType) -> TaggedSmi { Self::from_int(value as i32) }

    #[inline]
    pub unsafe fn from_enum_script_type(value: ScriptType) -> TaggedSmi { Self::from_int(value as i32) }

    #[inline]
    pub unsafe fn from_enum_node_type(value: NodeType) -> TaggedSmi { Self::from_int(value as i32) }

    /// Since this is a constexpr, "calling" it is just as efficient
    /// as reading a constant.
    #[inline]
    pub unsafe fn zero() -> TaggedSmi { Self::from_int(0) }

    /// Smi value for filling in not-yet initialized tagged field values with a
    /// valid tagged pointer. A field value equal to this doesn't necessarily
    /// indicate that a field is uninitialized, but an uninitialized field should
    /// definitely equal this value.
    ///
    /// This _has_ to be NULL_ADDRESS, so that an uninitialized field value read as
    /// an embedded pointer field is interpreted as nullptr. This is so that
    /// uninitialised embedded pointers are not forwarded to the embedder as part
    /// of embedder tracing (and similar mechanisms), as nullptrs are skipped for
    /// those cases and otherwise the embedder would try to dereference the
    /// uninitialized pointer value.
    #[inline]
    pub unsafe fn uninitialized_deserialization_value() -> TaggedSmi { TaggedSmi::with_ptr(NULL_ADDRESS) }
}
