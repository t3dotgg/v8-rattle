// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/pod-array-inl.h, src/objects/pod-array.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::utility::pair;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::check;
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::numerics::safe_conversions_impl::IntegerRepresentation;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::source_position::InliningPosition;
use crate::src::common::globals::{AllocationAlignment, AllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::numbers::math_random::MathRandomState;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::fixed_array_base::Length;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray, Values};
use crate::src::utils::memcopy::mem_copy;
use crate::src::wasm::wasm_module::WireBytesRef;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArrayBase<T, Super> {
    pub base: Super,
    pub _of: std::marker::PhantomData<T>,
}

pub type PodArrayBaseI32 = PodArrayBase<pair<i32, i32>, ByteArray>;

impl<T: Copy, Super: Copy> PodArrayBase<T, Super> {
    #[inline]
    pub unsafe fn copy_out(this: *mut Self, index: u32, result: *mut T, length: u32)
    where
        Super: Values,
    {
        mem_copy(
            result as *mut rt::c_void,
            (<Super as Values>::values(this as *mut Super) as *mut u8).add(index as usize * size_of::<T>())
                as *const rt::c_void,
            length as usize * size_of::<T>(),
        );
    }

    #[inline]
    pub unsafe fn copy_in(this: *mut Self, index: u32, buffer: *const T, length: u32)
    where
        Super: Values,
    {
        mem_copy(
            (<Super as Values>::values(this as *mut Super) as *mut u8).add(index as usize * size_of::<T>())
                as *mut rt::c_void,
            buffer as *const rt::c_void,
            length as usize * size_of::<T>(),
        );
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, index: u32) -> T
    where
        T: New,
        Super: Values,
    {
        let mut result = <T as New>::new();
        Self::copy_out(this, index, &raw mut result, 1);
        result
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: *const T)
    where
        Super: Values,
    {
        Self::copy_in(this, index, value, 1);
    }

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length<U: Copy>(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32>
    where
        U: Length,
    {
        StrongAlias::<HeapObjectSizeTag, u32>::from_move(
            (*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut <U as Length>::length(this as *const U)) as usize
                / size_of::<T>()) as u32,
        )
    }
}

impl PodArrayBase<MathRandomState, ByteArray> {
    #[inline]
    pub unsafe fn get_math_random_state(this: *mut Self, index: u32) -> MathRandomState {
        let mut result = rt::room!(MathRandomState);
        Self::copy_out(this, index, &raw mut result, 1);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PodArray<T> {
    pub base: PodArrayBase<T, ByteArray>,
    pub _of: std::marker::PhantomData<T>,
}

pub type PodArrayI32 = PodArray<pair<i32, i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPodArray<T> {
    pub base: PodArrayBase<T, TrustedByteArray>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> PodArray<T> {
    pub unsafe fn make(isolate: *mut Isolate, length: u32, allocation: AllocationType) -> Handle<Self> {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::from_value(length);
        CheckedNumeric::<u32>::mul_assign(&raw mut checked_byte_length, size_of::<T>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(&raw mut byte_length),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        cast::<Handle<ByteArray>, Handle<PodArray<T>>, PodArray<T>, ByteArray>(FactoryBase::<Factory>::new_byte_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            byte_length,
            allocation,
            AllocationAlignment::TaggedAligned,
        ))
    }
}

impl TrustedPodArray<WireBytesRef> {
    pub unsafe fn make(isolate: *mut Isolate, length: u32) -> DirectHandle<TrustedPodArray<WireBytesRef>> {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::from_value(length);
        CheckedNumeric::<u32>::mul_assign(&raw mut checked_byte_length, size_of::<WireBytesRef>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(&raw mut byte_length),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        DirectHandle::from_handle(trusted_cast::<
            Handle<TrustedByteArray>,
            Handle<TrustedPodArray<WireBytesRef>>,
            TrustedPodArray<WireBytesRef>,
            TrustedByteArray,
        >(FactoryBase::<Factory>::new_trusted_byte_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            byte_length,
            AllocationType::Trusted,
        )))
    }
}

impl TrustedPodArray<InliningPosition> {
    pub unsafe fn make_local_isolate(
        isolate: *mut LocalIsolate,
        length: u32,
    ) -> DirectHandle<TrustedPodArray<InliningPosition>> {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::from_value(length);
        CheckedNumeric::<u32>::mul_assign(&raw mut checked_byte_length, size_of::<InliningPosition>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(&raw mut byte_length),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        DirectHandle::from_handle(trusted_cast::<
            Handle<TrustedByteArray>,
            Handle<TrustedPodArray<InliningPosition>>,
            TrustedPodArray<InliningPosition>,
            TrustedByteArray,
        >(FactoryBase::<LocalFactory>::new_trusted_byte_array(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            byte_length,
            AllocationType::Trusted,
        )))
    }
}
