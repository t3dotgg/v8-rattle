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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__utility::pair::pair_const_u32_SmallVector_u8_8;
use crate::third_party::abseil_cpp::absl::container::internal::btree::{
    btree_node_c0b6, key_compare_adapter_less_u32_u32_checked_compare,
};
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::{
    CompressedTupleImpl_8018, Storage_95a0, Storage_a4fe, Storage_checked_compare_37fb,
};

impl CompressedTupleImpl_8018 {
    #[inline]
    pub unsafe fn new_c34d(
        p1: in_place_t,
        args: key_compare_adapter_less_u32_u32_checked_compare,
        args_3: allocator<pair_const_u32_SmallVector_u8_8>,
        args_4: *mut btree_node_c0b6,
    ) -> Self {
        let mut this = Self { base: rt::room!(Storage_a4fe), _of: std::marker::PhantomData };
        _ = Storage_checked_compare_37fb::new(in_place, args);
        _ = Storage_95a0::new(in_place, args_3);
        *(&raw mut this as *mut Storage_a4fe) = Storage_a4fe::new(in_place, args_4);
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
pub struct CompressedTuple_checked_compare_acec {
    pub base: CompressedTupleImpl_8018,
}

impl CompressedTuple_checked_compare_acec {
    #[inline]
    pub unsafe fn new_03f2(
        first: key_compare_adapter_less_u32_u32_checked_compare,
        base: allocator<pair_const_u32_SmallVector_u8_8>,
        base_3: *mut btree_node_c0b6,
    ) -> Self {
        Self { base: CompressedTupleImpl_8018::new_c34d(in_place, first, base, base_3) }
    }

    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut allocator<pair_const_u32_SmallVector_u8_8> {
        Storage_95a0::get(this as *mut Storage_95a0)
    }

    #[inline]
    pub unsafe fn get_2(this: *mut Self) -> *mut *mut btree_node_c0b6 { Storage_a4fe::get(&raw mut (*this).base.base) }

    #[inline]
    pub unsafe fn get_0(this: *const Self) -> *const key_compare_adapter_less_u32_u32_checked_compare {
        Storage_checked_compare_37fb::get_const(this as *const Storage_checked_compare_37fb)
    }

    #[inline]
    pub unsafe fn get_2_const(this: *const Self) -> *const *mut btree_node_c0b6 {
        Storage_a4fe::get_const(&raw const (*this).base.base)
    }
}
