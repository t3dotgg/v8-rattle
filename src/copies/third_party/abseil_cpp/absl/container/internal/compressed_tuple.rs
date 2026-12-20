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

use crate::lib::memory::AllocatorU32;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::opaque::StorageTagCheckedCompare;
use crate::third_party::abseil_cpp::absl::container::internal::btree::{btree_node, checked_compare};
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::{
    CompressedTupleImplU32, Storage, StorageUseBase,
};

impl CompressedTupleImplU32 {
    #[inline]
    pub unsafe fn new(p1: in_place_t, args: checked_compare, args_2: AllocatorU32, args_3: *mut btree_node) -> Self {
        let mut this = Self {
            base: rt::room!(Storage<*mut btree_node, 2, StorageTagCheckedCompare>),
            _of: std::marker::PhantomData,
        };
        _ = StorageUseBase::<checked_compare, 0, StorageTagCheckedCompare>::new(IN_PLACE, args);
        _ = StorageUseBase::<AllocatorU32, 1, StorageTagCheckedCompare>::new(IN_PLACE, args_2);
        *(&raw mut this as *mut Storage<*mut btree_node, 2, StorageTagCheckedCompare>) =
            Storage::<*mut btree_node, 2, StorageTagCheckedCompare>::new(IN_PLACE, args_3);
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
pub struct CompressedTupleU32 {
    pub base: CompressedTupleImplU32,
}

impl CompressedTupleU32 {
    #[inline]
    pub unsafe fn new(first: checked_compare, base: AllocatorU32, base_2: *mut btree_node) -> Self {
        Self { base: CompressedTupleImplU32::new(IN_PLACE, first, base, base_2) }
    }

    #[inline]
    pub unsafe fn get_mut_1(this: *mut Self) -> *mut AllocatorU32 {
        StorageUseBase::<AllocatorU32, 1, StorageTagCheckedCompare>::get_mut(
            this as *mut StorageUseBase<AllocatorU32, 1, StorageTagCheckedCompare>,
        )
    }

    #[inline]
    pub unsafe fn get_mut_2(this: *mut Self) -> *mut *mut btree_node {
        Storage::<*mut btree_node, 2, StorageTagCheckedCompare>::get_mut(&raw mut (*this).base.base)
    }

    #[inline]
    pub unsafe fn get_0(this: *const Self) -> *const checked_compare {
        StorageUseBase::<checked_compare, 0, StorageTagCheckedCompare>::get(
            this as *const StorageUseBase<checked_compare, 0, StorageTagCheckedCompare>,
        )
    }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const *mut btree_node {
        Storage::<*mut btree_node, 2, StorageTagCheckedCompare>::get(&raw const (*this).base.base)
    }
}
