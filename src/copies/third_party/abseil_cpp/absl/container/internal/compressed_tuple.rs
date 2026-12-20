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

use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::src::copies::lib::__memory::allocator::{allocator_FormatArgImpl, allocator_pair_const_u32_SmallVector_u8_8};
use crate::third_party::abseil_cpp::absl::container::internal::btree::{
    btree_node_c0b6, key_compare_adapter_less_u32_u32_checked_compare,
};

// The storage class provides two specializations:
//  - For empty classes, it stores T as a base class.
//  - For everything else, it stores T as a member.
// Tag should be set to StorageTag<Ts...>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_a4fe {
    pub value: *mut btree_node_c0b6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_usize_1_cc23 {
    pub value: usize,
}

impl Storage_a4fe {
    #[inline]
    pub unsafe fn new_9142(p1: in_place_t, v: *mut btree_node_c0b6) -> Self { Self { value: v } }
}

impl Storage_usize_1_cc23 {
    #[inline]
    pub unsafe fn new_u32(p1: in_place_t, v: u32) -> Self { Self { value: v as usize } }
}

impl Storage_a4fe {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const *mut btree_node_c0b6 { &raw const (*this).value }
}

impl Storage_usize_1_cc23 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const usize { &raw const (*this).value }
}

impl Storage_a4fe {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut btree_node_c0b6 { &raw mut (*this).value }
}

impl Storage_usize_1_cc23 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut usize { &raw mut (*this).value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_checked_compare_37fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_fa69 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_95a0 {
    pub _empty: u8,
}

impl Storage_checked_compare_37fb {
    #[inline]
    pub unsafe fn new_checked_compare_ref(p1: in_place_t, v: key_compare_adapter_less_u32_u32_checked_compare) -> Self {
        Self { _empty: 0 }
    }
}

impl Storage_fa69 {
    #[inline]
    pub unsafe fn new_allocator_FormatArgImpl_ref(p1: in_place_t, v: allocator_FormatArgImpl) -> Self {
        Self { _empty: 0 }
    }
}

impl Storage_95a0 {
    #[inline]
    pub unsafe fn new_318d(p1: in_place_t, v: allocator_pair_const_u32_SmallVector_u8_8) -> Self { Self { _empty: 0 } }
}

impl Storage_checked_compare_37fb {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const key_compare_adapter_less_u32_u32_checked_compare {
        this as *const key_compare_adapter_less_u32_u32_checked_compare
    }
}

impl Storage_fa69 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const allocator_FormatArgImpl {
        this as *const allocator_FormatArgImpl
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_FormatArgImpl { this as *mut allocator_FormatArgImpl }
}

impl Storage_95a0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_pair_const_u32_SmallVector_u8_8 {
        this as *mut allocator_pair_const_u32_SmallVector_u8_8
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_8018 {
    pub base: Storage_a4fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_ab46 {
    pub base: Storage_usize_1_cc23,
}

impl CompressedTupleImpl_8018 {
    #[inline]
    pub unsafe fn new_c34d(
        p1: in_place_t,
        args: key_compare_adapter_less_u32_u32_checked_compare,
        args_3: allocator_pair_const_u32_SmallVector_u8_8,
        args_4: *mut btree_node_c0b6,
    ) -> Self {
        let mut this = Self { base: rt::room!(Storage_a4fe) };
        _ = Storage_checked_compare_37fb::new_checked_compare_ref(in_place, args);
        _ = Storage_95a0::new_318d(in_place, args_3);
        *(&raw mut this as *mut Storage_a4fe) = Storage_a4fe::new_9142(in_place, args_4);
        this
    }
}

impl CompressedTupleImpl_ab46 {
    #[inline]
    pub unsafe fn new_allocator_FormatArgImpl_ref_u32(
        p1: in_place_t,
        args: allocator_FormatArgImpl,
        args_3: u32,
    ) -> Self {
        let mut this = Self { base: rt::room!(Storage_usize_1_cc23) };
        _ = Storage_fa69::new_allocator_FormatArgImpl_ref(in_place, args);
        *(&raw mut this as *mut Storage_usize_1_cc23) = Storage_usize_1_cc23::new_u32(in_place, args_3);
        this
    }
}

// Helper class to perform the Empty Base Class Optimization.
// Ts can contain classes and non-classes, empty or not. For the ones that
// are empty classes, we perform the CompressedTuple. If all types in Ts are
// empty classes, then CompressedTuple<Ts...> is itself an empty class.
//
// To access the members, use member .get<N>() function.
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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple_checked_compare_acec {
    pub base: CompressedTupleImpl_8018,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple_allocator_FormatArgImpl_usize {
    pub base: CompressedTupleImpl_ab46,
}

impl CompressedTuple_checked_compare_acec {
    #[inline]
    pub unsafe fn new_03f2(
        first: key_compare_adapter_less_u32_u32_checked_compare,
        base: allocator_pair_const_u32_SmallVector_u8_8,
        base_3: *mut btree_node_c0b6,
    ) -> Self {
        Self { base: CompressedTupleImpl_8018::new_c34d(in_place, first, base, base_3) }
    }
}

impl CompressedTuple_allocator_FormatArgImpl_usize {
    #[inline]
    pub unsafe fn new_af72(first: allocator_FormatArgImpl, base: u32) -> Self {
        Self { base: CompressedTupleImpl_ab46::new_allocator_FormatArgImpl_ref_u32(in_place, first, base) }
    }
}

impl CompressedTuple_checked_compare_acec {
    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut allocator_pair_const_u32_SmallVector_u8_8 {
        Storage_95a0::get(this as *mut Storage_95a0)
    }

    #[inline]
    pub unsafe fn get_2(this: *mut Self) -> *mut *mut btree_node_c0b6 { Storage_a4fe::get(&raw mut (*this).base.base) }
}

impl CompressedTuple_allocator_FormatArgImpl_usize {
    #[inline]
    pub unsafe fn get_0(this: *mut Self) -> *mut allocator_FormatArgImpl {
        Storage_fa69::get(this as *mut Storage_fa69)
    }

    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut usize { Storage_usize_1_cc23::get(&raw mut (*this).base.base) }
}

impl CompressedTuple_checked_compare_acec {
    #[inline]
    pub unsafe fn get_0(this: *const Self) -> *const key_compare_adapter_less_u32_u32_checked_compare {
        Storage_checked_compare_37fb::get(this as *const Storage_checked_compare_37fb)
    }

    #[inline]
    pub unsafe fn get_2_const(this: *const Self) -> *const *mut btree_node_c0b6 {
        Storage_a4fe::get_const(&raw const (*this).base.base)
    }
}

impl CompressedTuple_allocator_FormatArgImpl_usize {
    #[inline]
    pub unsafe fn get_0_const(this: *const Self) -> *const allocator_FormatArgImpl {
        Storage_fa69::get_const(this as *const Storage_fa69)
    }

    #[inline]
    pub unsafe fn get_1_const(this: *const Self) -> *const usize {
        Storage_usize_1_cc23::get_const(&raw const (*this).base.base)
    }
}
