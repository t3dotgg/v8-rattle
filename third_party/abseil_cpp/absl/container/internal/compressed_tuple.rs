// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Helper class to perform the Empty Base Optimization.
// Ts can contain classes and non-classes, empty or not. For the ones that
// are empty classes, we perform the optimization. If all types in Ts are empty
// classes, then CompressedTuple<Ts...> is itself an empty class.
//
// To access the members, use member get<N>() function.
//
// Eg:
//   absl::container_internal::CompressedTuple<int, T1, T2, T3> value(7, t1, t2,
//                                                                    t3);
//   assert(value.get<0>() == 7);
//   T1& t1 = value.get<1>();
//   const T2& t2 = value.get<2>();
//   ...
//
// https://en.cppreference.com/w/cpp/language/ebo
//
// From third_party/abseil-cpp/absl/container/internal/compressed_tuple.h

use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::memory::{AllocatorStringViewBasicStringView, allocator};
use crate::lib::utility::{IN_PLACE, IntegerSequence0, PairU32ConstU8, in_place_t, integer_sequence_2};
use crate::opaque::{
    StorageTag, StorageTagI32, StorageTagPayload, StorageTagSourceLocation, StorageTagU32, StorageTagU8,
    StorageTagUsizePayload, StorageTagUsizeSourceLocation, StorageTagUsizeU8,
};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "unittests")]
use crate::opaque::StorageTagInstCond;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::onepass::InstCond;
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
use crate::opaque::StorageTagUsizeFormatArgImpl;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTupleU32;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::btree::{btree_node, checked_compare};

/// The storage class provides two specializations:
///  - For empty classes, it stores T as a base class.
///  - For everything else, it stores T as a member.
/// Tag should be set to StorageTag<Ts...>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage<T, const I: usize, Tag> {
    pub value: T,
    pub _of: std::marker::PhantomData<Tag>,
}

pub type StorageSourceLocationSourceLocation = Storage<*mut SourceLocation, 1, StorageTagSourceLocation>;

#[cfg(feature = "v8")]
pub type StorageU32MapParamsImplBtreeNodePtrU32 = Storage<*mut btree_node, 2, StorageTagU32>;

pub type StoragePayloadPayload = Storage<*mut Payload, 1, StorageTagPayload>;

pub type StorageU8U8 = Storage<*mut u8, 1, StorageTagU8>;

pub type StorageI32 = Storage<usize, 0, StorageTagI32>;

#[cfg(feature = "unittests")]
pub type StorageInstCond = Storage<usize, 0, StorageTagInstCond>;

pub type StorageStringViewBasicStringView = Storage<usize, 0, StorageTag<usize, AllocatorStringViewBasicStringView>>;

pub type StorageSourceLocationUsize = Storage<usize, 1, StorageTagUsizeSourceLocation>;

pub type StoragePayloadUsize = Storage<usize, 1, StorageTagUsizePayload>;

#[cfg(feature = "v8")]
pub type StorageFormatArgImpl = Storage<usize, 1, StorageTagUsizeFormatArgImpl>;

pub type StorageU8Usize = Storage<usize, 1, StorageTagUsizeU8>;

impl<T: Copy> Storage<*mut T, 1, StorageTag<allocator<T>, *mut T>> {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: in_place_t, v: *mut *mut rt::c_void) -> Self {
        Self { value: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData }
    }
}

impl<T: Copy, const I: usize, Tag: Copy> Storage<T, I, Tag> {
    #[inline]
    pub unsafe fn new(p1: in_place_t, v: T) -> Self { Self { value: v, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const T { &raw const (*this).value }

    #[inline]
    pub unsafe fn get_mut(this: *mut Self) -> *mut T { &raw mut (*this).value }
}

impl<T: Copy> Storage<usize, 1, StorageTag<allocator<T>, usize>> {
    #[inline]
    pub unsafe fn new_u32(p1: in_place_t, v: u32) -> Self { Self { value: v as usize, _of: std::marker::PhantomData } }
}

pub trait New<T, V>: Sized {
    unsafe fn new(p1: in_place_t, v: T) -> Self;
}

impl<T: Copy> New<*mut *mut rt::c_void, *mut rt::c_void> for Storage<*mut T, 1, StorageTag<allocator<T>, *mut T>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, v: *mut *mut rt::c_void) -> Self {
        Storage::<*mut T, 1, StorageTag<allocator<T>, *mut T>>::new_mutrtcvoid(p1, v)
    }
}

impl<T: Copy> New<u32, u32> for Storage<usize, 1, StorageTag<allocator<T>, usize>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, v: u32) -> Self {
        Storage::<usize, 1, StorageTag<allocator<T>, usize>>::new_u32(p1, v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageUseBase<T, const I: usize, Tag> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Tag)>,
}

#[cfg(feature = "v8")]
pub type StorageU32MapParamsImplBtreeNodePtrCheckedCompare = StorageUseBase<checked_compare, 0, StorageTagU32>;

pub type StorageSourceLocationPtr = StorageUseBase<allocator<SourceLocation>, 0, StorageTagSourceLocation>;

pub type StorageUsizeSourceLocation = StorageUseBase<allocator<SourceLocation>, 0, StorageTagUsizeSourceLocation>;

pub type StoragePayloadPtr = StorageUseBase<allocator<Payload>, 0, StorageTagPayload>;

pub type StorageUsizePayload = StorageUseBase<allocator<Payload>, 0, StorageTagUsizePayload>;

#[cfg(feature = "v8")]
pub type StorageUsizeFormatArgImpl = StorageUseBase<allocator<FormatArgImpl>, 0, StorageTagUsizeFormatArgImpl>;

pub type StorageI32Allocator = StorageUseBase<allocator<i32>, 1, StorageTagI32>;

#[cfg(feature = "unittests")]
pub type StorageInstCondAllocator = StorageUseBase<allocator<InstCond>, 1, StorageTagInstCond>;

pub type StorageU32PairAllocator = StorageUseBase<allocator<PairU32ConstU8>, 1, StorageTagU32>;

pub type StorageStringViewAllocator =
    StorageUseBase<AllocatorStringViewBasicStringView, 1, StorageTag<usize, AllocatorStringViewBasicStringView>>;

pub type StorageU8Ptr = StorageUseBase<allocator<u8>, 0, StorageTagU8>;

pub type StorageUsizeU8 = StorageUseBase<allocator<u8>, 0, StorageTagUsizeU8>;

impl<T: Copy, const I: usize, Tag: Copy> StorageUseBase<T, I, Tag> {
    #[inline]
    pub unsafe fn new(p1: in_place_t, v: T) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }
}

impl<T: Copy, Tag: Copy> StorageUseBase<T, 0, Tag> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const T { this as *const T }
}

impl<T: Copy, const I: usize, Tag: Copy> StorageUseBase<allocator<T>, I, Tag> {
    #[inline]
    pub unsafe fn get_mut(this: *mut Self) -> *mut allocator<T> { this as *mut allocator<T> }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl<D, I, T, const N: usize, U> {
    pub base: Storage<T, N, U>,
    pub _of: std::marker::PhantomData<(D, I, U)>,
}

#[cfg(feature = "v8")]
pub type CompressedTupleImplU32 =
    CompressedTupleImpl<CompressedTupleU32, integer_sequence_2<usize>, *mut btree_node, 2, StorageTagU32>;

pub type CompressedTupleImplSourceLocation = CompressedTupleImpl<
    CompressedTupleSourceLocation,
    IntegerSequence0<usize>,
    *mut SourceLocation,
    1,
    StorageTagSourceLocation,
>;

pub type CompressedTupleImplUsizeSourceLocation = CompressedTupleImpl<
    CompressedTupleUsizeSourceLocation,
    IntegerSequence0<usize>,
    usize,
    1,
    StorageTagUsizeSourceLocation,
>;

pub type CompressedTupleImplPayload =
    CompressedTupleImpl<CompressedTuplePayload, IntegerSequence0<usize>, *mut Payload, 1, StorageTagPayload>;

pub type CompressedTupleImplUsizePayload =
    CompressedTupleImpl<CompressedTupleUsizePayload, IntegerSequence0<usize>, usize, 1, StorageTagUsizePayload>;

#[cfg(feature = "v8")]
pub type CompressedTupleImplUsizeFormatArgImpl = CompressedTupleImpl<
    CompressedTupleUsizeFormatArgImpl,
    IntegerSequence0<usize>,
    usize,
    1,
    StorageTagUsizeFormatArgImpl,
>;

pub type CompressedTupleImplU8 =
    CompressedTupleImpl<CompressedTupleU8, IntegerSequence0<usize>, *mut u8, 1, StorageTagU8>;

pub type CompressedTupleImplUsizeU8 =
    CompressedTupleImpl<CompressedTupleUsizeU8, IntegerSequence0<usize>, usize, 1, StorageTagUsizeU8>;

pub type CompressedTupleImplI32 =
    CompressedTupleImpl<CompressedTupleI32, IntegerSequence0<usize>, usize, 0, StorageTagI32>;

#[cfg(feature = "unittests")]
pub type CompressedTupleImplInstCond =
    CompressedTupleImpl<CompressedTupleInstCond, IntegerSequence0<usize>, usize, 0, StorageTagInstCond>;

pub type CompressedTupleImplStringView = CompressedTupleImpl<
    CompressedTupleStringView,
    IntegerSequence0<usize>,
    usize,
    0,
    StorageTag<usize, AllocatorStringViewBasicStringView>,
>;

impl<T: Copy, U: Copy>
    CompressedTupleImpl<
        CompressedTuple<allocator<T>, U, U, 1>,
        IntegerSequence0<usize>,
        U,
        1,
        StorageTag<allocator<T>, U>,
    >
{
    #[inline]
    pub unsafe fn new<V: Copy, Vs1: Copy>(p1: in_place_t, args: allocator<T>, args_3: V) -> Self
    where
        Storage<U, 1, StorageTag<allocator<T>, U>>: New<V, Vs1>,
    {
        let mut this =
            Self { base: rt::room::<Storage<U, 1, StorageTag<allocator<T>, U>>>(), _of: std::marker::PhantomData };
        _ = StorageUseBase::<allocator<T>, 0, StorageTag<allocator<T>, U>>::new(IN_PLACE, args);
        *(&raw mut this as *mut Storage<U, 1, StorageTag<allocator<T>, U>>) =
            <Storage<U, 1, StorageTag<allocator<T>, U>> as New<V, Vs1>>::new(IN_PLACE, args_3);
        this
    }
}

impl<T: Copy>
    CompressedTupleImpl<
        CompressedTuple<usize, allocator<T>, usize, 0>,
        IntegerSequence0<usize>,
        usize,
        0,
        StorageTag<usize, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn new_usize(p1: in_place_t, args: usize, args_3: allocator<T>) -> Self {
        let this = Self {
            base: Storage::<usize, 0, StorageTag<usize, allocator<T>>>::new(IN_PLACE, args),
            _of: std::marker::PhantomData,
        };
        _ = StorageUseBase::<allocator<T>, 1, StorageTag<usize, allocator<T>>>::new(IN_PLACE, args_3);
        this
    }
}

pub trait New_2<T, U, Vs0, Vs1>: Sized {
    unsafe fn new(p1: in_place_t, args: T, args_3: U) -> Self;
}

impl<T: Copy, V: Copy, U: Copy, Vs1: Copy, U_2: Copy> New_2<allocator<T>, V, U, Vs1>
    for CompressedTupleImpl<
        CompressedTuple<allocator<T>, U_2, U_2, 1>,
        IntegerSequence0<usize>,
        U_2,
        1,
        StorageTag<allocator<T>, U_2>,
    >
where
    Storage<U_2, 1, StorageTag<allocator<T>, U_2>>: New<V, Vs1>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, args: allocator<T>, args_3: V) -> Self {
        CompressedTupleImpl::<
            CompressedTuple<allocator<T>, U_2, U_2, 1>,
            IntegerSequence0<usize>,
            U_2,
            1,
            StorageTag<allocator<T>, U_2>,
        >::new::<V, Vs1>(p1, args, args_3)
    }
}

impl<T: Copy> New_2<usize, allocator<T>, *mut usize, *const allocator<T>>
    for CompressedTupleImpl<
        CompressedTuple<usize, allocator<T>, usize, 0>,
        IntegerSequence0<usize>,
        usize,
        0,
        StorageTag<usize, allocator<T>>,
    >
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, args: usize, args_3: allocator<T>) -> Self {
        CompressedTupleImpl::<
            CompressedTuple<usize, allocator<T>, usize, 0>,
            IntegerSequence0<usize>,
            usize,
            0,
            StorageTag<usize, allocator<T>>,
        >::new_usize(p1, args, args_3)
    }
}

/// Helper class to perform the Empty Base Class Optimization.
/// Ts can contain classes and non-classes, empty or not. For the ones that
/// are empty classes, we perform the CompressedTuple. If all types in Ts are
/// empty classes, then CompressedTuple<Ts...> is itself an empty class.
///
/// To access the members, use member .get<N>() function.
///
/// Eg:
///   absl::container_internal::CompressedTuple<int, T1, T2, T3> value(7, t1, t2,
///                                                                    t3);
///   assert(value.get<0>() == 7);
///   T1& t1 = value.get<1>();
///   const T2& t2 = value.get<2>();
///   ...
///
/// https://en.cppreference.com/w/cpp/language/ebo
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple<Ts0, Ts1, T, const N: usize> {
    pub base: CompressedTupleImpl<CompressedTuple<Ts0, Ts1, T, N>, IntegerSequence0<usize>, T, N, StorageTag<Ts0, Ts1>>,
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

pub type CompressedTupleSourceLocation =
    CompressedTuple<allocator<SourceLocation>, *mut SourceLocation, *mut SourceLocation, 1>;

pub type CompressedTupleUsizeSourceLocation = CompressedTuple<allocator<SourceLocation>, usize, usize, 1>;

pub type CompressedTuplePayload = CompressedTuple<allocator<Payload>, *mut Payload, *mut Payload, 1>;

pub type CompressedTupleUsizePayload = CompressedTuple<allocator<Payload>, usize, usize, 1>;

#[cfg(feature = "v8")]
pub type CompressedTupleUsizeFormatArgImpl = CompressedTuple<allocator<FormatArgImpl>, usize, usize, 1>;

pub type CompressedTupleU8 = CompressedTuple<allocator<u8>, *mut u8, *mut u8, 1>;

pub type CompressedTupleUsizeU8 = CompressedTuple<allocator<u8>, usize, usize, 1>;

pub type CompressedTupleI32 = CompressedTuple<usize, allocator<i32>, usize, 0>;

#[cfg(feature = "unittests")]
pub type CompressedTupleInstCond = CompressedTuple<usize, allocator<InstCond>, usize, 0>;

pub type CompressedTupleStringView = CompressedTuple<usize, AllocatorStringViewBasicStringView, usize, 0>;

impl<Ts0: Copy, Ts1: Copy, T: Copy, const N: usize> CompressedTuple<Ts0, Ts1, T, N> {
    #[inline]
    pub unsafe fn new<U: Copy, First: Copy, Vs0: Copy>(first: Ts0, base: U) -> Self
    where
        CompressedTupleImpl<Self, IntegerSequence0<usize>, T, N, StorageTag<Ts0, Ts1>>: New_2<Ts0, U, First, Vs0>,
    {
        Self {
            base: <CompressedTupleImpl<Self, IntegerSequence0<usize>, T, N, StorageTag<Ts0, Ts1>> as New_2<
                Ts0,
                U,
                First,
                Vs0,
            >>::new(IN_PLACE, first, base),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn get<U: Copy, const M: usize>(this: *mut Self) -> *mut allocator<U> {
        StorageUseBase::<allocator<U>, M, StorageTag<Ts0, Ts1>>::get_mut(
            this as *mut StorageUseBase<allocator<U>, M, StorageTag<Ts0, Ts1>>,
        )
    }
}

impl<T: Copy, Ts1: Copy> CompressedTuple<allocator<T>, Ts1, Ts1, 1> {
    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut Ts1 {
        Storage::<Ts1, 1, StorageTag<allocator<T>, Ts1>>::get_mut(&raw mut (*this).base.base)
    }
}

impl<T: Copy> CompressedTuple<allocator<T>, usize, usize, 1> {
    #[inline]
    pub unsafe fn get_const_0(this: *const Self) -> *const allocator<T> {
        StorageUseBase::<allocator<T>, 0, StorageTag<allocator<T>, usize>>::get(
            this as *const StorageUseBase<allocator<T>, 0, StorageTag<allocator<T>, usize>>,
        )
    }
}

impl<Ts0: Copy, Ts1: Copy, const N: usize> CompressedTuple<Ts0, Ts1, usize, N> {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const usize {
        Storage::<usize, N, StorageTag<Ts0, Ts1>>::get(&raw const (*this).base.base)
    }
}
