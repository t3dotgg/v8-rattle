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

use crate::lib::__memory::allocator::{allocator_Payload, allocator_SourceLocation};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;

// The storage class provides two specializations:
//  - For empty classes, it stores T as a base class.
//  - For everything else, it stores T as a member.
// Tag should be set to StorageTag<Ts...>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_ec5e {
    pub value: *mut SourceLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_Payload_ptr_1_fc82 {
    pub value: *mut Payload,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_usize_1_f669 {
    pub value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_usize_1_64e7 {
    pub value: usize,
}

impl Storage_ec5e {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: in_place_t, v: *mut *mut rt::c_void) -> Self {
        Self { value: std::ptr::null_mut::<SourceLocation>() }
    }
}

impl Storage_Payload_ptr_1_fc82 {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: in_place_t, v: *mut *mut rt::c_void) -> Self {
        Self { value: std::ptr::null_mut::<Payload>() }
    }
}

impl Storage_usize_1_f669 {
    #[inline]
    pub unsafe fn new_u32(p1: in_place_t, v: u32) -> Self { Self { value: v as usize } }
}

impl Storage_usize_1_64e7 {
    #[inline]
    pub unsafe fn new_u32(p1: in_place_t, v: u32) -> Self { Self { value: v as usize } }
}

impl Storage_usize_1_f669 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const usize { &raw const (*this).value }
}

impl Storage_usize_1_64e7 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const usize { &raw const (*this).value }
}

impl Storage_ec5e {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut SourceLocation { &raw mut (*this).value }
}

impl Storage_Payload_ptr_1_fc82 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut Payload { &raw mut (*this).value }
}

impl Storage_usize_1_f669 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut usize { &raw mut (*this).value }
}

impl Storage_usize_1_64e7 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut usize { &raw mut (*this).value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_7e6e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_bd01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_48d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_1751 {
    pub _empty: u8,
}

impl Storage_7e6e {
    #[inline]
    pub unsafe fn new_allocator_SourceLocation_ref(p1: in_place_t, v: allocator_SourceLocation) -> Self {
        Self { _empty: 0 }
    }
}

impl Storage_bd01 {
    #[inline]
    pub unsafe fn new_allocator_SourceLocation(p1: in_place_t, v: allocator_SourceLocation) -> Self {
        Self { _empty: 0 }
    }
}

impl Storage_48d5 {
    #[inline]
    pub unsafe fn new_allocator_Payload_ref(p1: in_place_t, v: allocator_Payload) -> Self { Self { _empty: 0 } }
}

impl Storage_1751 {
    #[inline]
    pub unsafe fn new_allocator_Payload_ref(p1: in_place_t, v: allocator_Payload) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_allocator_Payload(p1: in_place_t, v: allocator_Payload) -> Self { Self { _empty: 0 } }
}

impl Storage_bd01 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const allocator_SourceLocation {
        this as *const allocator_SourceLocation
    }
}

impl Storage_1751 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const allocator_Payload { this as *const allocator_Payload }
}

impl Storage_7e6e {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_SourceLocation { this as *mut allocator_SourceLocation }
}

impl Storage_bd01 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_SourceLocation { this as *mut allocator_SourceLocation }
}

impl Storage_48d5 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_Payload { this as *mut allocator_Payload }
}

impl Storage_1751 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_Payload { this as *mut allocator_Payload }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_2a2f {
    pub base: Storage_ec5e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_6961 {
    pub base: Storage_usize_1_f669,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_3a49 {
    pub base: Storage_Payload_ptr_1_fc82,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_7fd9 {
    pub base: Storage_usize_1_64e7,
}

impl CompressedTupleImpl_2a2f {
    #[inline]
    pub unsafe fn new_ef7d(p1: in_place_t, args: allocator_SourceLocation, args_3: *mut *mut rt::c_void) -> Self {
        let mut this = Self { base: rt::room!(Storage_ec5e) };
        _ = Storage_7e6e::new_allocator_SourceLocation_ref(in_place, args);
        *(&raw mut this as *mut Storage_ec5e) = Storage_ec5e::new_mutrtcvoid(in_place, args_3);
        this
    }
}

impl CompressedTupleImpl_6961 {
    #[inline]
    pub unsafe fn new_allocator_SourceLocation_u32(
        p1: in_place_t,
        args: allocator_SourceLocation,
        args_3: u32,
    ) -> Self {
        let mut this = Self { base: rt::room!(Storage_usize_1_f669) };
        _ = Storage_bd01::new_allocator_SourceLocation(in_place, args);
        *(&raw mut this as *mut Storage_usize_1_f669) = Storage_usize_1_f669::new_u32(in_place, args_3);
        this
    }
}

impl CompressedTupleImpl_3a49 {
    #[inline]
    pub unsafe fn new_allocator_Payload_ref_mutrtcvoid(
        p1: in_place_t,
        args: allocator_Payload,
        args_3: *mut *mut rt::c_void,
    ) -> Self {
        let mut this = Self { base: rt::room!(Storage_Payload_ptr_1_fc82) };
        _ = Storage_48d5::new_allocator_Payload_ref(in_place, args);
        *(&raw mut this as *mut Storage_Payload_ptr_1_fc82) =
            Storage_Payload_ptr_1_fc82::new_mutrtcvoid(in_place, args_3);
        this
    }
}

impl CompressedTupleImpl_7fd9 {
    #[inline]
    pub unsafe fn new_allocator_Payload_ref_u32(p1: in_place_t, args: allocator_Payload, args_3: u32) -> Self {
        let mut this = Self { base: rt::room!(Storage_usize_1_64e7) };
        _ = Storage_1751::new_allocator_Payload_ref(in_place, args);
        *(&raw mut this as *mut Storage_usize_1_64e7) = Storage_usize_1_64e7::new_u32(in_place, args_3);
        this
    }

    #[inline]
    pub unsafe fn new_allocator_Payload_u32(p1: in_place_t, args: allocator_Payload, args_3: u32) -> Self {
        let mut this = Self { base: rt::room!(Storage_usize_1_64e7) };
        _ = Storage_1751::new_allocator_Payload(in_place, args);
        *(&raw mut this as *mut Storage_usize_1_64e7) = Storage_usize_1_64e7::new_u32(in_place, args_3);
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
pub struct CompressedTuple_a027 {
    pub base: CompressedTupleImpl_2a2f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple_allocator_SourceLocation_usize {
    pub base: CompressedTupleImpl_6961,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple_allocator_Payload_Payload_ptr {
    pub base: CompressedTupleImpl_3a49,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple_allocator_Payload_usize {
    pub base: CompressedTupleImpl_7fd9,
}

impl CompressedTuple_a027 {
    #[inline]
    pub unsafe fn new_8fe6(first: allocator_SourceLocation, base: *mut *mut rt::c_void) -> Self {
        Self { base: CompressedTupleImpl_2a2f::new_ef7d(in_place, first, base) }
    }
}

impl CompressedTuple_allocator_SourceLocation_usize {
    #[inline]
    pub unsafe fn new_allocator_SourceLocation_u32_1(first: allocator_SourceLocation, base: u32) -> Self {
        Self { base: CompressedTupleImpl_6961::new_allocator_SourceLocation_u32(in_place, first, base) }
    }
}

impl CompressedTuple_allocator_Payload_Payload_ptr {
    #[inline]
    pub unsafe fn new_9ebc(first: allocator_Payload, base: *mut *mut rt::c_void) -> Self {
        Self { base: CompressedTupleImpl_3a49::new_allocator_Payload_ref_mutrtcvoid(in_place, first, base) }
    }
}

impl CompressedTuple_allocator_Payload_usize {
    #[inline]
    pub unsafe fn new_allocator_Payload_ref_u32_1(first: allocator_Payload, base: u32) -> Self {
        Self { base: CompressedTupleImpl_7fd9::new_allocator_Payload_ref_u32(in_place, first, base) }
    }

    #[inline]
    pub unsafe fn new_allocator_Payload_u32_1(first: allocator_Payload, base: u32) -> Self {
        Self { base: CompressedTupleImpl_7fd9::new_allocator_Payload_u32(in_place, first, base) }
    }
}

impl CompressedTuple_a027 {
    #[inline]
    pub unsafe fn get_0(this: *mut Self) -> *mut allocator_SourceLocation {
        Storage_7e6e::get(this as *mut Storage_7e6e)
    }

    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut *mut SourceLocation { Storage_ec5e::get(&raw mut (*this).base.base) }
}

impl CompressedTuple_allocator_SourceLocation_usize {
    #[inline]
    pub unsafe fn get_0(this: *mut Self) -> *mut allocator_SourceLocation {
        Storage_bd01::get(this as *mut Storage_bd01)
    }

    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut usize { Storage_usize_1_f669::get(&raw mut (*this).base.base) }
}

impl CompressedTuple_allocator_Payload_Payload_ptr {
    #[inline]
    pub unsafe fn get_0(this: *mut Self) -> *mut allocator_Payload { Storage_48d5::get(this as *mut Storage_48d5) }

    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut *mut Payload {
        Storage_Payload_ptr_1_fc82::get(&raw mut (*this).base.base)
    }
}

impl CompressedTuple_allocator_Payload_usize {
    #[inline]
    pub unsafe fn get_0(this: *mut Self) -> *mut allocator_Payload { Storage_1751::get(this as *mut Storage_1751) }

    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut usize { Storage_usize_1_64e7::get(&raw mut (*this).base.base) }
}

impl CompressedTuple_allocator_SourceLocation_usize {
    #[inline]
    pub unsafe fn get_0_const(this: *const Self) -> *const allocator_SourceLocation {
        Storage_bd01::get_const(this as *const Storage_bd01)
    }

    #[inline]
    pub unsafe fn get_1_const(this: *const Self) -> *const usize {
        Storage_usize_1_f669::get_const(&raw const (*this).base.base)
    }
}

impl CompressedTuple_allocator_Payload_usize {
    #[inline]
    pub unsafe fn get_0_const(this: *const Self) -> *const allocator_Payload {
        Storage_1751::get_const(this as *const Storage_1751)
    }

    #[inline]
    pub unsafe fn get_1_const(this: *const Self) -> *const usize {
        Storage_usize_1_64e7::get_const(&raw const (*this).base.base)
    }
}
