// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/pod-array-inl.h, src/objects/pod-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::checked_math::CheckedNumeric_u32;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::source_position::InliningPosition;
use crate::src::common::globals::{AllocationType, allocation_type, kTaggedAligned};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_TrustedPodArray_InliningPosition, DirectHandle_TrustedPodArray_WireBytesRef, Handle_PodArray_State,
    Handle_PodArray_pair_i32_i32,
};
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::numbers::math_random::MathRandom_State;
use crate::src::objects::casting::{Cast_5d63, Cast_PodArray_State_ByteArray_Handle, TrustedCast_1974, TrustedCast_b97b};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::utils::memcopy::MemCopy;
use crate::src::wasm::wasm_module::WireBytesRef;

impl PodArrayBase_pair_i32_i32_ByteArray {
    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(
            (*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*(this as *mut ByteArray)).base.base,
            )) as usize
                / size_of::<pair_i32_i32>()) as u32,
        )
    }
}

impl PodArrayBase_InliningPosition_9040 {
    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(
            (*SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
                &raw const (*(this as *mut TrustedByteArray)).base.base,
            )) as usize
                / size_of::<InliningPosition>()) as u32,
        )
    }
}

impl PodArray_pair_i32_i32 {
    // static
    pub unsafe fn New(isolate: *mut Isolate, length: u32, allocation: AllocationType) -> Handle_PodArray_pair_i32_i32 {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric_u32::new_u32(length);
        CheckedNumeric_u32::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<pair_i32_i32>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        Cast_5d63(
            FactoryBase_Factory::NewByteArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                byte_length,
                allocation,
                kTaggedAligned,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl PodArray_State {
    pub unsafe fn New(isolate: *mut Isolate, length: u32, allocation: AllocationType) -> Handle_PodArray_State {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric_u32::new_u32(length);
        CheckedNumeric_u32::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<MathRandom_State>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        Cast_PodArray_State_ByteArray_Handle(
            FactoryBase_Factory::NewByteArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                byte_length,
                allocation,
                kTaggedAligned,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TrustedPodArray_WireBytesRef {
    // static
    pub unsafe fn New(isolate: *mut Isolate, length: u32) -> DirectHandle_TrustedPodArray_WireBytesRef {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric_u32::new_u32(length);
        CheckedNumeric_u32::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<WireBytesRef>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        DirectHandle_TrustedPodArray_WireBytesRef::new_TrustedPodArray_WireBytesRef(TrustedCast_1974(
            FactoryBase_Factory::NewTrustedByteArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                byte_length,
                allocation_type::kTrusted,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl TrustedPodArray_InliningPosition {
    // static
    pub unsafe fn New(isolate: *mut LocalIsolate, length: u32) -> DirectHandle_TrustedPodArray_InliningPosition {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric_u32::new_u32(length);
        CheckedNumeric_u32::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<InliningPosition>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        DirectHandle_TrustedPodArray_InliningPosition::new_TrustedPodArray_InliningPosition(TrustedCast_b97b(
            FactoryBase_LocalFactory::NewTrustedByteArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                byte_length,
                allocation_type::kTrusted,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArrayBase_pair_i32_i32_ByteArray {
    pub base: ByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArrayBase_InliningPosition_9040 {
    pub base: TrustedByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArrayBase_State_ByteArray {
    pub base: ByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArrayBase_WireBytesRef_TrustedByteArray {
    pub base: TrustedByteArray,
}

impl PodArrayBase_pair_i32_i32_ByteArray {
    #[inline]
    pub unsafe fn copy_out(this: *mut Self, index: u32, result: *mut pair_i32_i32, length: u32) {
        MemCopy(
            result as *mut rt::c_void,
            (ByteArray::values(this as *mut ByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<pair_i32_i32>())) as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<pair_i32_i32>()),
        );
    }
}

impl PodArrayBase_InliningPosition_9040 {
    #[inline]
    pub unsafe fn copy_out(this: *mut Self, index: u32, result: *mut InliningPosition, length: u32) {
        MemCopy(
            result as *mut rt::c_void,
            (TrustedByteArray::values(this as *mut TrustedByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<InliningPosition>())) as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<InliningPosition>()),
        );
    }
}

impl PodArrayBase_State_ByteArray {
    #[inline]
    pub unsafe fn copy_out(this: *mut Self, index: u32, result: *mut MathRandom_State, length: u32) {
        MemCopy(
            result as *mut rt::c_void,
            (ByteArray::values(this as *mut ByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<MathRandom_State>())) as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<MathRandom_State>()),
        );
    }
}

impl PodArrayBase_WireBytesRef_TrustedByteArray {
    #[inline]
    pub unsafe fn copy_out(this: *mut Self, index: u32, result: *mut WireBytesRef, length: u32) {
        MemCopy(
            result as *mut rt::c_void,
            (TrustedByteArray::values(this as *mut TrustedByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<WireBytesRef>())) as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<WireBytesRef>()),
        );
    }
}

impl PodArrayBase_pair_i32_i32_ByteArray {
    #[inline]
    pub unsafe fn copy_in(this: *mut Self, index: u32, buffer: *const pair_i32_i32, length: u32) {
        MemCopy(
            (ByteArray::values(this as *mut ByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<pair_i32_i32>())) as *mut rt::c_void,
            buffer as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<pair_i32_i32>()),
        );
    }
}

impl PodArrayBase_InliningPosition_9040 {
    #[inline]
    pub unsafe fn copy_in(this: *mut Self, index: u32, buffer: *const InliningPosition, length: u32) {
        MemCopy(
            (TrustedByteArray::values(this as *mut TrustedByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<InliningPosition>())) as *mut rt::c_void,
            buffer as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<InliningPosition>()),
        );
    }
}

impl PodArrayBase_State_ByteArray {
    #[inline]
    pub unsafe fn copy_in(this: *mut Self, index: u32, buffer: *const MathRandom_State, length: u32) {
        MemCopy(
            (ByteArray::values(this as *mut ByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<MathRandom_State>())) as *mut rt::c_void,
            buffer as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<MathRandom_State>()),
        );
    }
}

impl PodArrayBase_WireBytesRef_TrustedByteArray {
    #[inline]
    pub unsafe fn copy_in(this: *mut Self, index: u32, buffer: *const WireBytesRef, length: u32) {
        MemCopy(
            (TrustedByteArray::values(this as *mut TrustedByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<WireBytesRef>())) as *mut rt::c_void,
            buffer as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<WireBytesRef>()),
        );
    }
}

impl PodArrayBase_pair_i32_i32_ByteArray {
    #[inline]
    pub unsafe fn get(this: *mut Self, index: u32) -> pair_i32_i32 {
        let mut result = pair_i32_i32::new_1a6b();
        Self::copy_out(this, index, &raw mut result, 1);
        result
    }
}

impl PodArrayBase_InliningPosition_9040 {
    #[inline]
    pub unsafe fn get(this: *mut Self, index: u32) -> InliningPosition {
        let mut result = InliningPosition::new();
        Self::copy_out(this, index, &raw mut result, 1);
        result
    }
}

impl PodArrayBase_State_ByteArray {
    #[inline]
    pub unsafe fn get(this: *mut Self, index: u32) -> MathRandom_State {
        let mut result = rt::room!(MathRandom_State);
        Self::copy_out(this, index, &raw mut result, 1);
        result
    }
}

impl PodArrayBase_WireBytesRef_TrustedByteArray {
    #[inline]
    pub unsafe fn get(this: *mut Self, index: u32) -> WireBytesRef {
        let mut result = WireBytesRef::new();
        Self::copy_out(this, index, &raw mut result, 1);
        result
    }
}

impl PodArrayBase_pair_i32_i32_ByteArray {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: *const pair_i32_i32) { Self::copy_in(this, index, value, 1); }
}

impl PodArrayBase_InliningPosition_9040 {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: *const InliningPosition) {
        Self::copy_in(this, index, value, 1);
    }
}

impl PodArrayBase_State_ByteArray {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: *const MathRandom_State) {
        Self::copy_in(this, index, value, 1);
    }
}

impl PodArrayBase_WireBytesRef_TrustedByteArray {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: *const WireBytesRef) { Self::copy_in(this, index, value, 1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArray_pair_i32_i32 {
    pub base: PodArrayBase_pair_i32_i32_ByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArray_State {
    pub base: PodArrayBase_State_ByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPodArray_InliningPosition {
    pub base: PodArrayBase_InliningPosition_9040,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPodArray_WireBytesRef {
    pub base: PodArrayBase_WireBytesRef_TrustedByteArray,
}
