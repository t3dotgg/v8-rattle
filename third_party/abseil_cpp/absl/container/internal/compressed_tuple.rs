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
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::utility::{IN_PLACE, in_place_t, integer_sequence, integer_sequence_2};
use crate::opaque::{StorageTag, StorageTagCheckedCompare};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::onepass::InstCond;
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTupleU32;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_node;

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

pub type StorageSourceLocationSourceLocation =
    Storage<*mut SourceLocation, 1, StorageTag<allocator<SourceLocation>, *mut SourceLocation>>;

pub type StoragePayloadPayload = Storage<*mut Payload, 1, StorageTag<allocator<Payload>, *mut Payload>>;

pub type StorageU8U8 = Storage<*mut u8, 1, StorageTag<allocator<u8>, *mut u8>>;

pub type StorageI32 = Storage<usize, 0, StorageTag<usize, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type StorageInstCond = Storage<usize, 0, StorageTag<usize, allocator<InstCond>>>;

pub type StorageStringViewBasicStringView = Storage<usize, 0, StorageTag<usize, allocator<string_view>>>;

pub type StorageSourceLocationUsize = Storage<usize, 1, StorageTag<allocator<SourceLocation>, usize>>;

pub type StoragePayloadUsize = Storage<usize, 1, StorageTag<allocator<Payload>, usize>>;

#[cfg(feature = "v8")]
pub type StorageFormatArgImpl = Storage<usize, 1, StorageTag<allocator<FormatArgImpl>, usize>>;

pub type StorageU8Usize = Storage<usize, 1, StorageTag<allocator<u8>, usize>>;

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

pub type StorageSourceLocationPtr =
    StorageUseBase<allocator<SourceLocation>, 0, StorageTag<allocator<SourceLocation>, *mut SourceLocation>>;

pub type StorageUsizeSourceLocation =
    StorageUseBase<allocator<SourceLocation>, 0, StorageTag<allocator<SourceLocation>, usize>>;

pub type StoragePayloadPtr = StorageUseBase<allocator<Payload>, 0, StorageTag<allocator<Payload>, *mut Payload>>;

pub type StorageUsizePayload = StorageUseBase<allocator<Payload>, 0, StorageTag<allocator<Payload>, usize>>;

#[cfg(feature = "v8")]
pub type StorageUsizeFormatArgImpl =
    StorageUseBase<allocator<FormatArgImpl>, 0, StorageTag<allocator<FormatArgImpl>, usize>>;

pub type StorageI32Allocator = StorageUseBase<allocator<i32>, 1, StorageTag<usize, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type StorageInstCondAllocator = StorageUseBase<allocator<InstCond>, 1, StorageTag<usize, allocator<InstCond>>>;

pub type StorageStringViewAllocator =
    StorageUseBase<allocator<string_view>, 1, StorageTag<usize, allocator<string_view>>>;

pub type StorageU8Ptr = StorageUseBase<allocator<u8>, 0, StorageTag<allocator<u8>, *mut u8>>;

pub type StorageUsizeU8 = StorageUseBase<allocator<u8>, 0, StorageTag<allocator<u8>, usize>>;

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
    CompressedTupleImpl<CompressedTupleU32, integer_sequence<usize>, *mut btree_node, 2, StorageTagCheckedCompare>;

pub type CompressedTupleImplSourceLocation = CompressedTupleImpl<
    CompressedTupleSourceLocation,
    integer_sequence_2<usize>,
    *mut SourceLocation,
    1,
    StorageTag<allocator<SourceLocation>, *mut SourceLocation>,
>;

pub type CompressedTupleImplUsizeSourceLocation = CompressedTupleImpl<
    CompressedTupleUsizeSourceLocation,
    integer_sequence_2<usize>,
    usize,
    1,
    StorageTag<allocator<SourceLocation>, usize>,
>;

pub type CompressedTupleImplPayload = CompressedTupleImpl<
    CompressedTuplePayload,
    integer_sequence_2<usize>,
    *mut Payload,
    1,
    StorageTag<allocator<Payload>, *mut Payload>,
>;

pub type CompressedTupleImplUsizePayload = CompressedTupleImpl<
    CompressedTupleUsizePayload,
    integer_sequence_2<usize>,
    usize,
    1,
    StorageTag<allocator<Payload>, usize>,
>;

#[cfg(feature = "v8")]
pub type CompressedTupleImplUsizeFormatArgImpl = CompressedTupleImpl<
    CompressedTupleUsizeFormatArgImpl,
    integer_sequence_2<usize>,
    usize,
    1,
    StorageTag<allocator<FormatArgImpl>, usize>,
>;

pub type CompressedTupleImplU8 =
    CompressedTupleImpl<CompressedTupleU8, integer_sequence_2<usize>, *mut u8, 1, StorageTag<allocator<u8>, *mut u8>>;

pub type CompressedTupleImplUsizeU8 =
    CompressedTupleImpl<CompressedTupleUsizeU8, integer_sequence_2<usize>, usize, 1, StorageTag<allocator<u8>, usize>>;

pub type CompressedTupleImplI32 =
    CompressedTupleImpl<CompressedTupleI32, integer_sequence_2<usize>, usize, 0, StorageTag<usize, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type CompressedTupleImplInstCond = CompressedTupleImpl<
    CompressedTupleInstCond,
    integer_sequence_2<usize>,
    usize,
    0,
    StorageTag<usize, allocator<InstCond>>,
>;

pub type CompressedTupleImplStringView = CompressedTupleImpl<
    CompressedTupleStringView,
    integer_sequence_2<usize>,
    usize,
    0,
    StorageTag<usize, allocator<string_view>>,
>;

impl<T: Copy, U: Copy>
    CompressedTupleImpl<
        CompressedTuple<allocator<T>, U, U, 1>,
        integer_sequence_2<usize>,
        U,
        1,
        StorageTag<allocator<T>, U>,
    >
{
    #[inline]
    pub unsafe fn new<V: Copy, Vs1: Copy>(p1: in_place_t, args: allocator<T>, args_2: V) -> Self
    where
        Storage<U, 1, StorageTag<allocator<T>, U>>: New<V, Vs1>,
    {
        let mut this =
            Self { base: rt::room::<Storage<U, 1, StorageTag<allocator<T>, U>>>(), _of: std::marker::PhantomData };
        _ = StorageUseBase::<allocator<T>, 0, StorageTag<allocator<T>, U>>::new(IN_PLACE, args);
        *(&raw mut this as *mut Storage<U, 1, StorageTag<allocator<T>, U>>) =
            <Storage<U, 1, StorageTag<allocator<T>, U>> as New<V, Vs1>>::new(IN_PLACE, args_2);
        this
    }
}

impl<T: Copy>
    CompressedTupleImpl<
        CompressedTuple<usize, allocator<T>, usize, 0>,
        integer_sequence_2<usize>,
        usize,
        0,
        StorageTag<usize, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn new(p1: in_place_t, args: usize, args_2: allocator<T>) -> Self {
        let this = Self {
            base: Storage::<usize, 0, StorageTag<usize, allocator<T>>>::new(IN_PLACE, args),
            _of: std::marker::PhantomData,
        };
        _ = StorageUseBase::<allocator<T>, 1, StorageTag<usize, allocator<T>>>::new(IN_PLACE, args_2);
        this
    }
}

pub trait New<T, V>: Sized {
    unsafe fn new(p1: in_place_t, v: T) -> Self;
}

impl<T: Copy, V: Copy, U: Copy, Vs1: Copy, U_2: Copy> NewWithArgs<allocator<T>, V, U, Vs1>
    for CompressedTupleImpl<
        CompressedTuple<allocator<T>, U_2, U_2, 1>,
        integer_sequence_2<usize>,
        U_2,
        1,
        StorageTag<allocator<T>, U_2>,
    >
where
    Storage<U_2, 1, StorageTag<allocator<T>, U_2>>: New<V, Vs1>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, args: allocator<T>, args_2: V) -> Self {
        CompressedTupleImpl::<
            CompressedTuple<allocator<T>, U_2, U_2, 1>,
            integer_sequence_2<usize>,
            U_2,
            1,
            StorageTag<allocator<T>, U_2>,
        >::new::<V, Vs1>(p1, args, args_2)
    }
}

impl<T: Copy> NewWithArgs<usize, allocator<T>, *mut usize, *const allocator<T>>
    for CompressedTupleImpl<
        CompressedTuple<usize, allocator<T>, usize, 0>,
        integer_sequence_2<usize>,
        usize,
        0,
        StorageTag<usize, allocator<T>>,
    >
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, args: usize, args_2: allocator<T>) -> Self {
        CompressedTupleImpl::<
            CompressedTuple<usize, allocator<T>, usize, 0>,
            integer_sequence_2<usize>,
            usize,
            0,
            StorageTag<usize, allocator<T>>,
        >::new(p1, args, args_2)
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
    pub base:
        CompressedTupleImpl<CompressedTuple<Ts0, Ts1, T, N>, integer_sequence_2<usize>, T, N, StorageTag<Ts0, Ts1>>,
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

pub type CompressedTupleStringView = CompressedTuple<usize, allocator<string_view>, usize, 0>;

impl<Ts0: Copy, Ts1: Copy, T: Copy, const N: usize> CompressedTuple<Ts0, Ts1, T, N> {
    #[inline]
    pub unsafe fn new<U: Copy, First: Copy, Vs0: Copy>(first: Ts0, base: U) -> Self
    where
        CompressedTupleImpl<Self, integer_sequence_2<usize>, T, N, StorageTag<Ts0, Ts1>>:
            NewWithArgs<Ts0, U, First, Vs0>,
    {
        Self {
            base: <CompressedTupleImpl<Self, integer_sequence_2<usize>, T, N, StorageTag<Ts0, Ts1>> as NewWithArgs<
                Ts0,
                U,
                First,
                Vs0,
            >>::new(IN_PLACE, first, base),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn get_mut<U: Copy, const M: usize>(this: *mut Self) -> *mut allocator<U> {
        StorageUseBase::<allocator<U>, M, StorageTag<Ts0, Ts1>>::get_mut(
            this as *mut StorageUseBase<allocator<U>, M, StorageTag<Ts0, Ts1>>,
        )
    }
}

impl<T: Copy, Ts1: Copy> CompressedTuple<allocator<T>, Ts1, Ts1, 1> {
    #[inline]
    pub unsafe fn get_mut_1(this: *mut Self) -> *mut Ts1 {
        Storage::<Ts1, 1, StorageTag<allocator<T>, Ts1>>::get_mut(&raw mut (*this).base.base)
    }
}

impl<T: Copy> CompressedTuple<allocator<T>, usize, usize, 1> {
    #[inline]
    pub unsafe fn get_0(this: *const Self) -> *const allocator<T> {
        StorageUseBase::<allocator<T>, 0, StorageTag<allocator<T>, usize>>::get(
            this as *const StorageUseBase<allocator<T>, 0, StorageTag<allocator<T>, usize>>,
        )
    }
}

impl<Ts0: Copy, Ts1: Copy, const N: usize> CompressedTuple<Ts0, Ts1, usize, N> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const usize {
        Storage::<usize, N, StorageTag<Ts0, Ts1>>::get(&raw const (*this).base.base)
    }
}

pub trait NewWithArgs<T, U, Vs0, Vs1>: Sized {
    unsafe fn new(p1: in_place_t, args: T, args_2: U) -> Self;
}
