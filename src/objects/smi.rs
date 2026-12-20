// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/smi.h

use crate::include::v8_internal::{
    Internals, kNullAddress, kSmiMaxValue, kSmiMinValue, kSmiShiftSize, kSmiTag, kSmiTagSize, kSmiValueSize,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::LanguageMode;
use crate::src::common::message_template::MessageTemplate;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::js_disposable_stack::DisposableStackResourcesType;
use crate::src::objects::js_regexp::RegExpData_Type;
use crate::src::objects::script::Script_Type;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};

// Smi represents integer Numbers that can be stored in 31 bits.
// Smis are immediate which means they are NOT allocated in the heap.
// The ptr_ value has the following format: [31 bit signed int] 0
// For long smis it has the following format:
//     [32 bit signed int] [31 bits zero padding] 0
// Smi stands for small integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Smi {
    pub _empty: u8,
}

impl Smi {
    pub const kMinValue: i32 = kSmiMinValue;

    pub const kMaxValue: i32 = kSmiMaxValue;

    // Convert a Smi object to an int.
    #[inline]
    pub unsafe fn ToInt(object: Tagged_Object) -> i32 { Tagged_Smi::new_usize(object.base.ptr()).value() }

    // Convert a positive Smi object to an uint32_t.
    #[inline]
    pub unsafe fn ToUInt(object: Tagged_Object) -> u32 {
        let value = Self::ToInt(object);
        value as u32
    }

    // Returns whether value can be represented in a Smi.
    #[inline]
    pub unsafe fn IsValid_i32(value: i32) -> bool { Internals::IsValidSmi_i32(value) }

    #[inline]
    pub unsafe fn IsValid_isize(value: isize) -> bool { Internals::IsValidSmi_isize(value) }

    #[inline]
    pub unsafe fn IsValid_u32(value: u32) -> bool { Internals::IsValidSmi_u32(value) }

    // Convert a value to a Smi object.
    #[inline]
    pub unsafe fn FromInt(value: i32) -> Tagged_Smi { Tagged_Smi::new_usize(Internals::IntegralToSmi_i32(value)) }

    // Convert a value from [0, kSmiMaxValue] range to a Smi object.
    #[inline]
    pub unsafe fn FromUInt(value: u32) -> Tagged_Smi { Tagged_Smi::new_usize(Internals::IntegralToSmi_u32(value)) }

    #[inline]
    pub unsafe fn FromIntptr(value: isize) -> Tagged_Smi {
        let smi_shift_bits: i32 = kSmiTagSize + kSmiShiftSize;
        Tagged_Smi::new_usize((value as usize).wrapping_shl(smi_shift_bits as u32) | kSmiTag as usize)
    }

    // Given {value} in [0, 2^31-1], force it into Smi range by changing at most
    // the MSB (leaving the lower 31 bit unchanged).
    #[inline]
    pub unsafe fn From31BitPattern(value: i32) -> Tagged_Smi {
        Self::FromInt(value.wrapping_shl((32 - kSmiValueSize) as u32).wrapping_shr((32 - kSmiValueSize) as u32))
    }

    // Inverse of From31BitPattern: recovers the original value in [0, 2^31-1] by
    // masking off the MSB that From31BitPattern may have changed.
    #[inline]
    pub unsafe fn To31BitPattern(object: Tagged_Object) -> u32 { Self::ToInt(object) as u32 & 0x7FFFFFFF }

    #[inline]
    pub unsafe fn FromEnum_AbortReason(value: AbortReason) -> Tagged_Smi { Self::FromInt(value as i32) }

    #[inline]
    pub unsafe fn FromEnum_Builtin(value: Builtin) -> Tagged_Smi { Self::FromInt(value) }

    #[inline]
    pub unsafe fn FromEnum_DisposableStackResourcesType(value: DisposableStackResourcesType) -> Tagged_Smi {
        Self::FromInt(value)
    }

    #[inline]
    pub unsafe fn FromEnum_LanguageMode(value: LanguageMode) -> Tagged_Smi { Self::FromInt(value as i32) }

    #[inline]
    pub unsafe fn FromEnum_MessageTemplate(value: MessageTemplate) -> Tagged_Smi { Self::FromInt(value) }

    #[inline]
    pub unsafe fn internal_FromEnum_Type_Type_92_02278(value: RegExpData_Type) -> Tagged_Smi {
        Self::FromInt(value as i32)
    }

    #[inline]
    pub unsafe fn internal_FromEnum_Type_Type_92_bc115(value: Script_Type) -> Tagged_Smi { Self::FromInt(value) }

    #[inline]
    pub unsafe fn FromEnum_NodeType(value: NodeType) -> Tagged_Smi { Self::FromInt(value as i32) }

    // Since this is a constexpr, "calling" it is just as efficient
    // as reading a constant.
    #[inline]
    pub unsafe fn zero() -> Tagged_Smi { Self::FromInt(0) }

    // Smi value for filling in not-yet initialized tagged field values with a
    // valid tagged pointer. A field value equal to this doesn't necessarily
    // indicate that a field is uninitialized, but an uninitialized field should
    // definitely equal this value.
    //
    // This _has_ to be kNullAddress, so that an uninitialized field value read as
    // an embedded pointer field is interpreted as nullptr. This is so that
    // uninitialised embedded pointers are not forwarded to the embedder as part
    // of embedder tracing (and similar mechanisms), as nullptrs are skipped for
    // those cases and otherwise the embedder would try to dereference the
    // uninitialized pointer value.
    #[inline]
    pub unsafe fn uninitialized_deserialization_value() -> Tagged_Smi { Tagged_Smi::new_usize(kNullAddress) }
}
