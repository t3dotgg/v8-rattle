// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/pod-array-inl.h, src/objects/pod-array.h

use std::marker::PhantomData;
use crate::include::v8_maybe::New;
use crate::lib::utility::pair;
use crate::src::base::logging::check;
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::numerics::safe_conversions_impl::IntegerRepresentation;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::source_position::InliningPosition;
use crate::src::common::globals::{AllocationAlignment, AllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::numbers::math_random::MathRandomState;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::utils::memcopy::mem_copy;
use crate::src::wasm::wasm_module::WireBytesRef;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArrayBase<T, Super> {
    pub base: Super,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy, Super: Copy] PodArrayBase<T, Super>, base: Super);

impl<T: Copy> PodArrayBase<T, ByteArray> {
    #[inline]
    pub unsafe fn copy_out(&self, index: u32, result: Ptr<T>, length: u32) {
        mem_copy(
            result.cast(),
            self.values_mut().cast::<u8>().add((index as usize).wrapping_mul(size_of::<T>())).cast(),
            (length as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline]
    pub unsafe fn copy_in(&self, index: u32, buffer: Ptr<T>, length: u32) {
        mem_copy(
            self.values_mut().cast::<u8>().add((index as usize).wrapping_mul(size_of::<T>())).cast(),
            buffer.cast(),
            (length as usize).wrapping_mul(size_of::<T>()),
        );
    }
}

impl<T: Copy> PodArrayBase<T, TrustedByteArray> {
    #[inline]
    pub unsafe fn copy_out(&self, index: u32, result: Ptr<T>, length: u32) {
        mem_copy(
            result.cast(),
            self.values_mut().cast::<u8>().add((index as usize).wrapping_mul(size_of::<T>())).cast(),
            (length as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline]
    pub unsafe fn copy_in(&self, index: u32, buffer: Ptr<T>, length: u32) {
        mem_copy(
            self.values_mut().cast::<u8>().add((index as usize).wrapping_mul(size_of::<T>())).cast(),
            buffer.cast(),
            (length as usize).wrapping_mul(size_of::<T>()),
        );
    }
}

impl<T: Copy, Super: Copy> PodArrayBase<T, Super> {
    #[inline]
    pub unsafe fn get(&self, index: u32) -> T
    where
        T: New,
        Self: CopyOut<T>,
    {
        // DCHECK_LT(index, this->length().value());
        let mut result = <T as New>::new();
        <Self as CopyOut<T>>::copy_out(self, index, result.p(), 1);
        result
    }

    #[inline]
    pub unsafe fn set(&self, index: u32, value: Ptr<T>)
    where
        Self: CopyIn<T>,
    {
        // DCHECK_LT(index, this->length().value());
        <Self as CopyIn<T>>::copy_in(self, index, value, 1);
    }
}

impl PodArrayBase<MathRandomState, ByteArray> {
    #[inline]
    pub unsafe fn get_math_random_state(&self, index: u32) -> MathRandomState {
        // DCHECK_LT(index, this->length().value());
        let mut result = rt::room!(MathRandomState);
        self.copy_out(index, result.p(), 1);
        result
    }
}

impl<T: Copy> CopyOut<T> for PodArrayBase<T, ByteArray> {
    #[inline(always)]
    unsafe fn copy_out(&self, index: u32, result: Ptr<T>, length: u32) {
        PodArrayBase::<T, ByteArray>::copy_out(self, index, result, length)
    }
}

impl<T: Copy> CopyOut<T> for PodArrayBase<T, TrustedByteArray> {
    #[inline(always)]
    unsafe fn copy_out(&self, index: u32, result: Ptr<T>, length: u32) {
        PodArrayBase::<T, TrustedByteArray>::copy_out(self, index, result, length)
    }
}

impl<T: Copy> CopyIn<T> for PodArrayBase<T, ByteArray> {
    #[inline(always)]
    unsafe fn copy_in(&self, index: u32, buffer: Ptr<T>, length: u32) {
        PodArrayBase::<T, ByteArray>::copy_in(self, index, buffer, length)
    }
}

impl<T: Copy> CopyIn<T> for PodArrayBase<T, TrustedByteArray> {
    #[inline(always)]
    unsafe fn copy_in(&self, index: u32, buffer: Ptr<T>, length: u32) {
        PodArrayBase::<T, TrustedByteArray>::copy_in(self, index, buffer, length)
    }
}

pub trait CopyOut<T>: Sized {
    unsafe fn copy_out(&self, index: u32, result: Ptr<T>, length: u32);
}

pub trait CopyIn<T>: Sized {
    unsafe fn copy_in(&self, index: u32, buffer: Ptr<T>, length: u32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArray<T> {
    pub base: PodArrayBase<T, ByteArray>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] PodArray<T>, base: PodArrayBase<T, ByteArray>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPodArray<T> {
    pub base: PodArrayBase<T, TrustedByteArray>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] TrustedPodArray<T>, base: PodArrayBase<T, TrustedByteArray>);

impl PodArrayBase<pair<i32, i32>, ByteArray> {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length(&self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::new(
            (*Ptr::to(&mut FixedArrayBase::length(self)).value_move() as usize / size_of::<pair<i32, i32>>()) as u32,
        )
    }
}

impl PodArrayBase<InliningPosition, TrustedByteArray> {
    #[inline]
    pub unsafe fn length(&self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::new(
            (*Ptr::to(&mut TrustedFixedArrayBase::length(self)).value_move() as usize / size_of::<InliningPosition>())
                as u32,
        )
    }
}

impl<T: Copy> PodArray<T> {
    pub unsafe fn make(isolate: Ptr<Isolate>, length: u32, allocation: AllocationType) -> Handle_2<Self> {
        let mut byte_length: u32 = 0;
        let checked_byte_length = CheckedNumeric::from_value(length);
        checked_byte_length.mul_assign(size_of::<T>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(byte_length.p()),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        cast::<PodArray<T>, ByteArray, _, _>(isolate.factory().new_byte_array(
            byte_length,
            allocation,
            AllocationAlignment::TaggedAligned,
        ))
    }
}

impl TrustedPodArray<WireBytesRef> {
    pub unsafe fn make(isolate: Ptr<Isolate>, length: u32) -> DirectHandle<TrustedPodArray<WireBytesRef>> {
        let mut byte_length: u32 = 0;
        let checked_byte_length = CheckedNumeric::from_value(length);
        checked_byte_length.mul_assign(size_of::<WireBytesRef>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(byte_length.p()),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        DirectHandle::from_handle(trusted_cast::<
            TrustedPodArray<WireBytesRef>,
            TrustedByteArray,
            _,
            Handle_2<TrustedPodArray<WireBytesRef>>,
        >(
            isolate.factory().new_trusted_byte_array(byte_length, AllocationType::Trusted)
        ))
    }
}

impl TrustedPodArray<InliningPosition> {
    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        length: u32,
    ) -> DirectHandle<TrustedPodArray<InliningPosition>> {
        let mut byte_length: u32 = 0;
        let checked_byte_length = CheckedNumeric::from_value(length);
        checked_byte_length.mul_assign(size_of::<InliningPosition>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(byte_length.p()),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        DirectHandle::from_handle(trusted_cast::<
            TrustedPodArray<InliningPosition>,
            TrustedByteArray,
            _,
            Handle_2<TrustedPodArray<InliningPosition>>,
        >(
            isolate.factory().new_trusted_byte_array(byte_length, AllocationType::Trusted)
        ))
    }
}
