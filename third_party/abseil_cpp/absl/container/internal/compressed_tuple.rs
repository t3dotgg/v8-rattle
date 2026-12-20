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

use crate::lib::__memory::allocator::{allocator, allocator_string_view};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__utility::integer_sequence::{__Cr_integer_sequence_9525d, __Cr_integer_sequence_b668b};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::opaque::{
    StorageTag, StorageTag_85cc, StorageTag_allocator_Payload_Payload_ptr, StorageTag_allocator_Payload_usize,
    StorageTag_allocator_SourceLocation_usize, StorageTag_allocator_u8_u8_ptr, StorageTag_allocator_u8_usize,
    StorageTag_checked_compare_88bc, StorageTag_usize_allocator_i32,
};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "unittests")]
use crate::opaque::StorageTag_usize_allocator_InstCond;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::onepass::InstCond;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::allocator_pair_const_u32_SmallVector_u8_8;
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
use crate::opaque::StorageTag_allocator_FormatArgImpl_usize;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTuple_checked_compare_acec;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::btree::{
    btree_node_c0b6, key_compare_adapter_less_u32_u32_checked_compare,
};

/// The storage class provides two specializations:
///  - For empty classes, it stores T as a base class.
///  - For everything else, it stores T as a member.
/// Tag should be set to StorageTag<Ts...>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_compressed_tuple_Storage_8b923<T, const I: usize, Tag> {
    pub value: T,
    pub _of: std::marker::PhantomData<Tag>,
}

pub type Storage_ec5e = internal_compressed_tuple_Storage_8b923<*mut SourceLocation, 1, StorageTag_85cc>;

#[cfg(feature = "v8")]
pub type Storage_a4fe =
    internal_compressed_tuple_Storage_8b923<*mut btree_node_c0b6, 2, StorageTag_checked_compare_88bc>;

pub type Storage_Payload_ptr_1_fc82 =
    internal_compressed_tuple_Storage_8b923<*mut Payload, 1, StorageTag_allocator_Payload_Payload_ptr>;

pub type Storage_u8_ptr_1_f7b2 = internal_compressed_tuple_Storage_8b923<*mut u8, 1, StorageTag_allocator_u8_u8_ptr>;

pub type Storage_usize_0_636d = internal_compressed_tuple_Storage_8b923<usize, 0, StorageTag_usize_allocator_i32>;

#[cfg(feature = "unittests")]
pub type Storage_usize_0_8c6d = internal_compressed_tuple_Storage_8b923<usize, 0, StorageTag_usize_allocator_InstCond>;

pub type Storage_usize_0_eb67 =
    internal_compressed_tuple_Storage_8b923<usize, 0, StorageTag<usize, allocator_string_view>>;

pub type Storage_usize_1_f669 =
    internal_compressed_tuple_Storage_8b923<usize, 1, StorageTag_allocator_SourceLocation_usize>;

pub type Storage_usize_1_64e7 = internal_compressed_tuple_Storage_8b923<usize, 1, StorageTag_allocator_Payload_usize>;

#[cfg(feature = "v8")]
pub type Storage_usize_1_cc23 =
    internal_compressed_tuple_Storage_8b923<usize, 1, StorageTag_allocator_FormatArgImpl_usize>;

pub type Storage_usize_1_ece6 = internal_compressed_tuple_Storage_8b923<usize, 1, StorageTag_allocator_u8_usize>;

impl<T: Copy> internal_compressed_tuple_Storage_8b923<*mut T, 1, StorageTag<allocator<T>, *mut T>> {
    #[inline]
    pub unsafe fn new_mutrtcvoid_ref(p1: in_place_t, v: *mut *mut rt::c_void) -> Self {
        Self { value: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData }
    }
}

impl<T: Copy, const I: usize, Tag: Copy> internal_compressed_tuple_Storage_8b923<T, I, Tag> {
    #[inline]
    pub unsafe fn new(p1: in_place_t, v: T) -> Self { Self { value: v, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const T { &raw const (*this).value }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut T { &raw mut (*this).value }
}

impl<T: Copy> internal_compressed_tuple_Storage_8b923<usize, 1, StorageTag<allocator<T>, usize>> {
    #[inline]
    pub unsafe fn new_u32_ref(p1: in_place_t, v: u32) -> Self {
        Self { value: v as usize, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_compressed_tuple_Storage_ecc69<T, const I: usize, Tag> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Tag)>,
}

#[cfg(feature = "v8")]
pub type Storage_checked_compare_37fb = internal_compressed_tuple_Storage_ecc69<
    key_compare_adapter_less_u32_u32_checked_compare,
    0,
    StorageTag_checked_compare_88bc,
>;

pub type Storage_7e6e = internal_compressed_tuple_Storage_ecc69<allocator<SourceLocation>, 0, StorageTag_85cc>;

pub type Storage_bd01 =
    internal_compressed_tuple_Storage_ecc69<allocator<SourceLocation>, 0, StorageTag_allocator_SourceLocation_usize>;

pub type Storage_48d5 =
    internal_compressed_tuple_Storage_ecc69<allocator<Payload>, 0, StorageTag_allocator_Payload_Payload_ptr>;

pub type Storage_1751 =
    internal_compressed_tuple_Storage_ecc69<allocator<Payload>, 0, StorageTag_allocator_Payload_usize>;

#[cfg(feature = "v8")]
pub type Storage_fa69 =
    internal_compressed_tuple_Storage_ecc69<allocator<FormatArgImpl>, 0, StorageTag_allocator_FormatArgImpl_usize>;

pub type Storage_allocator_i32_1_241c =
    internal_compressed_tuple_Storage_ecc69<allocator<i32>, 1, StorageTag_usize_allocator_i32>;

#[cfg(feature = "unittests")]
pub type Storage_10bd =
    internal_compressed_tuple_Storage_ecc69<allocator<InstCond>, 1, StorageTag_usize_allocator_InstCond>;

#[cfg(feature = "v8")]
pub type Storage_95a0 = internal_compressed_tuple_Storage_ecc69<
    allocator_pair_const_u32_SmallVector_u8_8,
    1,
    StorageTag_checked_compare_88bc,
>;

pub type Storage_e512 =
    internal_compressed_tuple_Storage_ecc69<allocator_string_view, 1, StorageTag<usize, allocator_string_view>>;

pub type Storage_allocator_u8_0_3063 =
    internal_compressed_tuple_Storage_ecc69<allocator<u8>, 0, StorageTag_allocator_u8_u8_ptr>;

pub type Storage_allocator_u8_0_5918 =
    internal_compressed_tuple_Storage_ecc69<allocator<u8>, 0, StorageTag_allocator_u8_usize>;

impl<T: Copy, const I: usize, Tag: Copy> internal_compressed_tuple_Storage_ecc69<T, I, Tag> {
    #[inline]
    pub unsafe fn new(p1: in_place_t, v: T) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }
}

impl<T: Copy, Tag: Copy> internal_compressed_tuple_Storage_ecc69<T, 0, Tag> {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const T { this as *const T }
}

impl<T: Copy, const I: usize, Tag: Copy> internal_compressed_tuple_Storage_ecc69<allocator<T>, I, Tag> {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator<T> { this as *mut allocator<T> }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl<D, I, T, const N: usize, U> {
    pub base: internal_compressed_tuple_Storage_8b923<T, N, U>,
    pub _of: std::marker::PhantomData<(D, I, U)>,
}

#[cfg(feature = "v8")]
pub type CompressedTupleImpl_8018 = CompressedTupleImpl<
    CompressedTuple_checked_compare_acec,
    __Cr_integer_sequence_b668b<usize>,
    *mut btree_node_c0b6,
    2,
    StorageTag_checked_compare_88bc,
>;

pub type CompressedTupleImpl_2a2f = CompressedTupleImpl<
    CompressedTuple_a027,
    __Cr_integer_sequence_9525d<usize>,
    *mut SourceLocation,
    1,
    StorageTag_85cc,
>;

pub type CompressedTupleImpl_6961 = CompressedTupleImpl<
    CompressedTuple_allocator_SourceLocation_usize,
    __Cr_integer_sequence_9525d<usize>,
    usize,
    1,
    StorageTag_allocator_SourceLocation_usize,
>;

pub type CompressedTupleImpl_3a49 = CompressedTupleImpl<
    CompressedTuple_allocator_Payload_Payload_ptr,
    __Cr_integer_sequence_9525d<usize>,
    *mut Payload,
    1,
    StorageTag_allocator_Payload_Payload_ptr,
>;

pub type CompressedTupleImpl_7fd9 = CompressedTupleImpl<
    CompressedTuple_allocator_Payload_usize,
    __Cr_integer_sequence_9525d<usize>,
    usize,
    1,
    StorageTag_allocator_Payload_usize,
>;

#[cfg(feature = "v8")]
pub type CompressedTupleImpl_ab46 = CompressedTupleImpl<
    CompressedTuple_allocator_FormatArgImpl_usize,
    __Cr_integer_sequence_9525d<usize>,
    usize,
    1,
    StorageTag_allocator_FormatArgImpl_usize,
>;

pub type CompressedTupleImpl_7159 = CompressedTupleImpl<
    CompressedTuple_allocator_u8_u8_ptr,
    __Cr_integer_sequence_9525d<usize>,
    *mut u8,
    1,
    StorageTag_allocator_u8_u8_ptr,
>;

pub type CompressedTupleImpl_3071 = CompressedTupleImpl<
    CompressedTuple_allocator_u8_usize,
    __Cr_integer_sequence_9525d<usize>,
    usize,
    1,
    StorageTag_allocator_u8_usize,
>;

pub type CompressedTupleImpl_9976 = CompressedTupleImpl<
    CompressedTuple_usize_allocator_i32,
    __Cr_integer_sequence_9525d<usize>,
    usize,
    0,
    StorageTag_usize_allocator_i32,
>;

#[cfg(feature = "unittests")]
pub type CompressedTupleImpl_b5eb = CompressedTupleImpl<
    CompressedTuple_usize_allocator_InstCond,
    __Cr_integer_sequence_9525d<usize>,
    usize,
    0,
    StorageTag_usize_allocator_InstCond,
>;

pub type CompressedTupleImpl_5eb3 = CompressedTupleImpl<
    CompressedTuple_usize_allocator_string_view,
    __Cr_integer_sequence_9525d<usize>,
    usize,
    0,
    StorageTag<usize, allocator_string_view>,
>;

impl<T: Copy>
    CompressedTupleImpl<
        CompressedTuple<allocator<T>, *mut T, *mut T, 1>,
        __Cr_integer_sequence_9525d<usize>,
        *mut T,
        1,
        StorageTag<allocator<T>, *mut T>,
    >
{
    #[inline]
    pub unsafe fn new_mutrtcvoid_ref(p1: in_place_t, args: allocator<T>, args_3: *mut *mut rt::c_void) -> Self {
        let mut this = Self {
            base: rt::room::<internal_compressed_tuple_Storage_8b923<*mut T, 1, StorageTag<allocator<T>, *mut T>>>(),
            _of: std::marker::PhantomData,
        };
        _ = internal_compressed_tuple_Storage_ecc69::<allocator<T>, 0, StorageTag<allocator<T>, *mut T>>::new(
            in_place, args,
        );
        *(&raw mut this as *mut internal_compressed_tuple_Storage_8b923<*mut T, 1, StorageTag<allocator<T>, *mut T>>) =
            internal_compressed_tuple_Storage_8b923::<*mut T, 1, StorageTag<allocator<T>, *mut T>>::new_mutrtcvoid_ref(
                in_place, args_3,
            );
        this
    }
}

impl<T: Copy>
    CompressedTupleImpl<
        CompressedTuple<allocator<T>, usize, usize, 1>,
        __Cr_integer_sequence_9525d<usize>,
        usize,
        1,
        StorageTag<allocator<T>, usize>,
    >
{
    #[inline]
    pub unsafe fn new(p1: in_place_t, args: allocator<T>, args_3: u32) -> Self {
        let mut this = Self {
            base: rt::room::<internal_compressed_tuple_Storage_8b923<usize, 1, StorageTag<allocator<T>, usize>>>(),
            _of: std::marker::PhantomData,
        };
        _ = internal_compressed_tuple_Storage_ecc69::<allocator<T>, 0, StorageTag<allocator<T>, usize>>::new(
            in_place, args,
        );
        *(&raw mut this as *mut internal_compressed_tuple_Storage_8b923<usize, 1, StorageTag<allocator<T>, usize>>) =
            internal_compressed_tuple_Storage_8b923::<usize, 1, StorageTag<allocator<T>, usize>>::new_u32_ref(
                in_place, args_3,
            );
        this
    }
}

impl<T: Copy>
    CompressedTupleImpl<
        CompressedTuple<usize, allocator<T>, usize, 0>,
        __Cr_integer_sequence_9525d<usize>,
        usize,
        0,
        StorageTag<usize, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn new_usize_ref(p1: in_place_t, args: usize, args_3: allocator<T>) -> Self {
        let this = Self {
            base: internal_compressed_tuple_Storage_8b923::<usize, 0, StorageTag<usize, allocator<T>>>::new(
                in_place, args,
            ),
            _of: std::marker::PhantomData,
        };
        _ = internal_compressed_tuple_Storage_ecc69::<allocator<T>, 1, StorageTag<usize, allocator<T>>>::new(
            in_place, args_3,
        );
        this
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
    pub base: CompressedTupleImpl<
        CompressedTuple<Ts0, Ts1, T, N>,
        __Cr_integer_sequence_9525d<usize>,
        T,
        N,
        StorageTag<Ts0, Ts1>,
    >,
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

pub type CompressedTuple_a027 = CompressedTuple<allocator<SourceLocation>, *mut SourceLocation, *mut SourceLocation, 1>;

pub type CompressedTuple_allocator_SourceLocation_usize = CompressedTuple<allocator<SourceLocation>, usize, usize, 1>;

pub type CompressedTuple_allocator_Payload_Payload_ptr =
    CompressedTuple<allocator<Payload>, *mut Payload, *mut Payload, 1>;

pub type CompressedTuple_allocator_Payload_usize = CompressedTuple<allocator<Payload>, usize, usize, 1>;

#[cfg(feature = "v8")]
pub type CompressedTuple_allocator_FormatArgImpl_usize = CompressedTuple<allocator<FormatArgImpl>, usize, usize, 1>;

pub type CompressedTuple_allocator_u8_u8_ptr = CompressedTuple<allocator<u8>, *mut u8, *mut u8, 1>;

pub type CompressedTuple_allocator_u8_usize = CompressedTuple<allocator<u8>, usize, usize, 1>;

pub type CompressedTuple_usize_allocator_i32 = CompressedTuple<usize, allocator<i32>, usize, 0>;

#[cfg(feature = "unittests")]
pub type CompressedTuple_usize_allocator_InstCond = CompressedTuple<usize, allocator<InstCond>, usize, 0>;

pub type CompressedTuple_usize_allocator_string_view = CompressedTuple<usize, allocator_string_view, usize, 0>;

impl<T: Copy> CompressedTuple<allocator<T>, *mut T, *mut T, 1> {
    #[inline]
    pub unsafe fn new_mutrtcvoid_ref(first: allocator<T>, base: *mut *mut rt::c_void) -> Self {
        Self {
            base: CompressedTupleImpl::<
                CompressedTuple<allocator<T>, *mut T, *mut T, 1>,
                __Cr_integer_sequence_9525d<usize>,
                *mut T,
                1,
                StorageTag<allocator<T>, *mut T>,
            >::new_mutrtcvoid_ref(in_place, first, base),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> CompressedTuple<allocator<T>, usize, usize, 1> {
    #[inline]
    pub unsafe fn new(first: allocator<T>, base: u32) -> Self {
        Self {
            base: CompressedTupleImpl::<
                CompressedTuple<allocator<T>, usize, usize, 1>,
                __Cr_integer_sequence_9525d<usize>,
                usize,
                1,
                StorageTag<allocator<T>, usize>,
            >::new(in_place, first, base),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn container_internal_get_const_247_fab45(this: *const Self) -> *const allocator<T> {
        internal_compressed_tuple_Storage_ecc69::<allocator<T>, 0, StorageTag<allocator<T>, usize>>::get_const(
            this as *const internal_compressed_tuple_Storage_ecc69<allocator<T>, 0, StorageTag<allocator<T>, usize>>,
        )
    }
}

impl<T: Copy> CompressedTuple<usize, allocator<T>, usize, 0> {
    #[inline]
    pub unsafe fn new_usize_ref(first: usize, base: allocator<T>) -> Self {
        Self {
            base: CompressedTupleImpl::<
                CompressedTuple<usize, allocator<T>, usize, 0>,
                __Cr_integer_sequence_9525d<usize>,
                usize,
                0,
                StorageTag<usize, allocator<T>>,
            >::new_usize_ref(in_place, first, base),
            _of: std::marker::PhantomData,
        }
    }
}

impl<Ts0: Copy, Ts1: Copy, T: Copy, const N: usize> CompressedTuple<Ts0, Ts1, T, N> {
    #[inline]
    pub unsafe fn container_internal_get_242_a6bd5<U: Copy, const M: usize>(this: *mut Self) -> *mut allocator<U> {
        internal_compressed_tuple_Storage_ecc69::<allocator<U>, M, StorageTag<Ts0, Ts1>>::get(
            this as *mut internal_compressed_tuple_Storage_ecc69<allocator<U>, M, StorageTag<Ts0, Ts1>>,
        )
    }
}

impl<T: Copy, Ts1: Copy> CompressedTuple<allocator<T>, Ts1, Ts1, 1> {
    #[inline]
    pub unsafe fn container_internal_get_242_be4b9(this: *mut Self) -> *mut Ts1 {
        internal_compressed_tuple_Storage_8b923::<Ts1, 1, StorageTag<allocator<T>, Ts1>>::get(
            &raw mut (*this).base.base,
        )
    }
}

impl<Ts0: Copy, Ts1: Copy, const N: usize> CompressedTuple<Ts0, Ts1, usize, N> {
    #[inline]
    pub unsafe fn container_internal_get_const_247_4569d(this: *const Self) -> *const usize {
        internal_compressed_tuple_Storage_8b923::<usize, N, StorageTag<Ts0, Ts1>>::get_const(
            &raw const (*this).base.base,
        )
    }
}
