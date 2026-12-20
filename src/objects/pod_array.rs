// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/pod-array-inl.h, src/objects/pod-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__utility::pair::pair;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::source_position::InliningPosition;
use crate::src::common::globals::{AllocationType, allocation_type, kTaggedAligned};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::numbers::math_random::MathRandom_State;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d4b93, internal_TrustedCast_T_SourceLocation_390_77a4d,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::utils::memcopy::MemCopy;
use crate::src::wasm::wasm_module::WireBytesRef;

impl PodArrayBase_pair_i32_i32_ByteArray {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn internal_length_const_e3235(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
            (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                this as *const FixedArrayBase,
            )) as usize
                / size_of::<pair<i32, i32>>()) as u32,
        )
    }

    #[inline]
    pub unsafe fn internal_get_u32_16a2c(this: *mut Self, index: u32) -> pair<i32, i32> {
        let mut result = pair::<i32, i32>::new_1a6b();
        Self::internal_copy_out_u32_T_u32_baa77(this, index, &raw mut result, 1);
        result
    }
}

impl PodArrayBase<InliningPosition, TrustedByteArray> {
    #[inline]
    pub unsafe fn internal_length_const_dd151(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
            (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                this as *const TrustedFixedArrayBase,
            )) as usize
                / size_of::<InliningPosition>()) as u32,
        )
    }

    #[inline]
    pub unsafe fn internal_get_u32_61371(this: *mut Self, index: u32) -> InliningPosition {
        let mut result = InliningPosition::new();
        Self::internal_copy_out_u32_T_u32_58a25(this, index, &raw mut result, 1);
        result
    }
}

impl<T: Copy> PodArray<T> {
    pub unsafe fn New(isolate: *mut Isolate, length: u32, allocation: AllocationType) -> Handle<Self> {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::new_u32(length);
        CheckedNumeric::<u32>::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<T>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        internal_Cast_T_SourceLocation_520_d4b93::<ByteArray, PodArray<T>>(
            FactoryBase::<Factory>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                byte_length,
                allocation,
                kTaggedAligned,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TrustedPodArray<WireBytesRef> {
    pub unsafe fn New(isolate: *mut Isolate, length: u32) -> DirectHandle<TrustedPodArray<WireBytesRef>> {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::new_u32(length);
        CheckedNumeric::<u32>::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<WireBytesRef>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        DirectHandle::<TrustedPodArray<WireBytesRef>>::internal_new_T_674_f08ef(
            internal_TrustedCast_T_SourceLocation_390_77a4d::<TrustedByteArray, TrustedPodArray<WireBytesRef>>(
                FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    byte_length,
                    allocation_type::kTrusted,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }
}

impl TrustedPodArray<InliningPosition> {
    pub unsafe fn New_LocalIsolate_ptr(
        isolate: *mut LocalIsolate,
        length: u32,
    ) -> DirectHandle<TrustedPodArray<InliningPosition>> {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::new_u32(length);
        CheckedNumeric::<u32>::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<InliningPosition>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        DirectHandle::<TrustedPodArray<InliningPosition>>::internal_new_T_674_f08ef(
            internal_TrustedCast_T_SourceLocation_390_77a4d::<TrustedByteArray, TrustedPodArray<InliningPosition>>(
                FactoryBase::<LocalFactory>::internal_NewTrustedByteArray_u32_AllocationType_dcfcd(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    byte_length,
                    allocation_type::kTrusted,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArrayBase<T, Super> {
    pub base: Super,
    pub _of: std::marker::PhantomData<T>,
}

pub type PodArrayBase_pair_i32_i32_ByteArray = PodArrayBase<pair<i32, i32>, ByteArray>;

impl<T: Copy> PodArrayBase<T, ByteArray> {
    #[inline]
    pub unsafe fn internal_copy_out_u32_T_u32_baa77(this: *mut Self, index: u32, result: *mut T, length: u32) {
        MemCopy(
            result as *mut rt::c_void,
            (ByteArray::values(this as *mut ByteArray) as *mut u8).add((index as usize).wrapping_mul(size_of::<T>()))
                as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline]
    pub unsafe fn internal_copy_in_u32_T_u32_9dea1(this: *mut Self, index: u32, buffer: *const T, length: u32) {
        MemCopy(
            (ByteArray::values(this as *mut ByteArray) as *mut u8).add((index as usize).wrapping_mul(size_of::<T>()))
                as *mut rt::c_void,
            buffer as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline]
    pub unsafe fn internal_set_u32_T_1f921(this: *mut Self, index: u32, value: *const T) {
        Self::internal_copy_in_u32_T_u32_9dea1(this, index, value, 1);
    }
}

impl<T: Copy> PodArrayBase<T, TrustedByteArray> {
    #[inline]
    pub unsafe fn internal_copy_out_u32_T_u32_58a25(this: *mut Self, index: u32, result: *mut T, length: u32) {
        MemCopy(
            result as *mut rt::c_void,
            (TrustedByteArray::values(this as *mut TrustedByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<T>())) as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline]
    pub unsafe fn internal_copy_in_u32_T_u32_cf38d(this: *mut Self, index: u32, buffer: *const T, length: u32) {
        MemCopy(
            (TrustedByteArray::values(this as *mut TrustedByteArray) as *mut u8)
                .add((index as usize).wrapping_mul(size_of::<T>())) as *mut rt::c_void,
            buffer as *const rt::c_void,
            (length as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline]
    pub unsafe fn internal_set_u32_T_4b9f5(this: *mut Self, index: u32, value: *const T) {
        Self::internal_copy_in_u32_T_u32_cf38d(this, index, value, 1);
    }
}

impl PodArrayBase<MathRandom_State, ByteArray> {
    #[inline]
    pub unsafe fn internal_get_u32_4c8b7(this: *mut Self, index: u32) -> MathRandom_State {
        let mut result = rt::room!(MathRandom_State);
        Self::internal_copy_out_u32_T_u32_baa77(this, index, &raw mut result, 1);
        result
    }
}

impl PodArrayBase<WireBytesRef, TrustedByteArray> {
    #[inline]
    pub unsafe fn internal_get_u32_7cafc(this: *mut Self, index: u32) -> WireBytesRef {
        let mut result = WireBytesRef::new();
        Self::internal_copy_out_u32_T_u32_58a25(this, index, &raw mut result, 1);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArray<T> {
    pub base: PodArrayBase<T, ByteArray>,
    pub _of: std::marker::PhantomData<T>,
}

pub type PodArray_pair_i32_i32 = PodArray<pair<i32, i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPodArray<T> {
    pub base: PodArrayBase<T, TrustedByteArray>,
    pub _of: std::marker::PhantomData<T>,
}
