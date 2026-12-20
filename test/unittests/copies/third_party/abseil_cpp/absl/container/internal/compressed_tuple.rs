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
use crate::src::copies::lib::__memory::allocator::{allocator_i32, allocator_string_view, allocator_u8};
use crate::test_::unittests::copies::lib::__memory::allocator::allocator_InstCond;

// The storage class provides two specializations:
//  - For empty classes, it stores T as a base class.
//  - For everything else, it stores T as a member.
// Tag should be set to StorageTag<Ts...>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_u8_ptr_1_f7b2 {
    pub value: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_usize_0_636d {
    pub value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_usize_0_8c6d {
    pub value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_usize_0_eb67 {
    pub value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_usize_1_ece6 {
    pub value: usize,
}

impl Storage_u8_ptr_1_f7b2 {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: in_place_t, v: *mut *mut rt::c_void) -> Self {
        Self { value: std::ptr::null_mut::<u8>() }
    }
}

impl Storage_usize_0_636d {
    #[inline]
    pub unsafe fn new_usize_ref(p1: in_place_t, v: usize) -> Self { Self { value: v } }
}

impl Storage_usize_0_8c6d {
    #[inline]
    pub unsafe fn new_usize_ref(p1: in_place_t, v: usize) -> Self { Self { value: v } }
}

impl Storage_usize_0_eb67 {
    #[inline]
    pub unsafe fn new_usize_ref(p1: in_place_t, v: usize) -> Self { Self { value: v } }
}

impl Storage_usize_1_ece6 {
    #[inline]
    pub unsafe fn new_u32(p1: in_place_t, v: u32) -> Self { Self { value: v as usize } }
}

impl Storage_usize_0_636d {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const usize { &raw const (*this).value }
}

impl Storage_usize_0_8c6d {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const usize { &raw const (*this).value }
}

impl Storage_usize_0_eb67 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const usize { &raw const (*this).value }
}

impl Storage_usize_1_ece6 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const usize { &raw const (*this).value }
}

impl Storage_u8_ptr_1_f7b2 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut u8 { &raw mut (*this).value }
}

impl Storage_usize_1_ece6 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut usize { &raw mut (*this).value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_allocator_i32_1_241c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_10bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_e512 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_allocator_u8_0_3063 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_allocator_u8_0_5918 {
    pub _empty: u8,
}

impl Storage_allocator_i32_1_241c {
    #[inline]
    pub unsafe fn new_allocator_i32_ref(p1: in_place_t, v: allocator_i32) -> Self { Self { _empty: 0 } }
}

impl Storage_10bd {
    #[inline]
    pub unsafe fn new_allocator_InstCond_ref(p1: in_place_t, v: allocator_InstCond) -> Self { Self { _empty: 0 } }
}

impl Storage_e512 {
    #[inline]
    pub unsafe fn new_allocator_string_view_ref(p1: in_place_t, v: allocator_string_view) -> Self { Self { _empty: 0 } }
}

impl Storage_allocator_u8_0_3063 {
    #[inline]
    pub unsafe fn new_allocator_u8_ref(p1: in_place_t, v: allocator_u8) -> Self { Self { _empty: 0 } }
}

impl Storage_allocator_u8_0_5918 {
    #[inline]
    pub unsafe fn new_allocator_u8(p1: in_place_t, v: allocator_u8) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const allocator_u8 { this as *const allocator_u8 }
}

impl Storage_allocator_i32_1_241c {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_i32 { this as *mut allocator_i32 }
}

impl Storage_10bd {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_InstCond { this as *mut allocator_InstCond }
}

impl Storage_e512 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_string_view { this as *mut allocator_string_view }
}

impl Storage_allocator_u8_0_3063 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_u8 { this as *mut allocator_u8 }
}

impl Storage_allocator_u8_0_5918 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut allocator_u8 { this as *mut allocator_u8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_7159 {
    pub base: Storage_u8_ptr_1_f7b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_3071 {
    pub base: Storage_usize_1_ece6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_9976 {
    pub base: Storage_usize_0_636d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_b5eb {
    pub base: Storage_usize_0_8c6d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTupleImpl_5eb3 {
    pub base: Storage_usize_0_eb67,
}

impl CompressedTupleImpl_7159 {
    #[inline]
    pub unsafe fn new_allocator_u8_ref_mutrtcvoid(
        p1: in_place_t,
        args: allocator_u8,
        args_3: *mut *mut rt::c_void,
    ) -> Self {
        let mut this = Self { base: rt::room!(Storage_u8_ptr_1_f7b2) };
        _ = Storage_allocator_u8_0_3063::new_allocator_u8_ref(in_place, args);
        *(&raw mut this as *mut Storage_u8_ptr_1_f7b2) = Storage_u8_ptr_1_f7b2::new_mutrtcvoid(in_place, args_3);
        this
    }
}

impl CompressedTupleImpl_3071 {
    #[inline]
    pub unsafe fn new_allocator_u8_u32(p1: in_place_t, args: allocator_u8, args_3: u32) -> Self {
        let mut this = Self { base: rt::room!(Storage_usize_1_ece6) };
        _ = Storage_allocator_u8_0_5918::new_allocator_u8(in_place, args);
        *(&raw mut this as *mut Storage_usize_1_ece6) = Storage_usize_1_ece6::new_u32(in_place, args_3);
        this
    }
}

impl CompressedTupleImpl_9976 {
    #[inline]
    pub unsafe fn new_usize_ref_allocator_i32_ref(p1: in_place_t, args: usize, args_3: allocator_i32) -> Self {
        let this = Self { base: Storage_usize_0_636d::new_usize_ref(in_place, args) };
        _ = Storage_allocator_i32_1_241c::new_allocator_i32_ref(in_place, args_3);
        this
    }
}

impl CompressedTupleImpl_b5eb {
    #[inline]
    pub unsafe fn new_usize_ref_allocator_InstCond_ref(
        p1: in_place_t,
        args: usize,
        args_3: allocator_InstCond,
    ) -> Self {
        let this = Self { base: Storage_usize_0_8c6d::new_usize_ref(in_place, args) };
        _ = Storage_10bd::new_allocator_InstCond_ref(in_place, args_3);
        this
    }
}

impl CompressedTupleImpl_5eb3 {
    #[inline]
    pub unsafe fn new_usize_ref_7011(p1: in_place_t, args: usize, args_3: allocator_string_view) -> Self {
        let this = Self { base: Storage_usize_0_eb67::new_usize_ref(in_place, args) };
        _ = Storage_e512::new_allocator_string_view_ref(in_place, args_3);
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
pub struct CompressedTuple_allocator_u8_u8_ptr {
    pub base: CompressedTupleImpl_7159,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple_allocator_u8_usize {
    pub base: CompressedTupleImpl_3071,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple_usize_allocator_i32 {
    pub base: CompressedTupleImpl_9976,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple_usize_allocator_InstCond {
    pub base: CompressedTupleImpl_b5eb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTuple_usize_allocator_string_view {
    pub base: CompressedTupleImpl_5eb3,
}

impl CompressedTuple_allocator_u8_u8_ptr {
    #[inline]
    pub unsafe fn new_allocator_u8_ref_mutrtcvoid_1(first: allocator_u8, base: *mut *mut rt::c_void) -> Self {
        Self { base: CompressedTupleImpl_7159::new_allocator_u8_ref_mutrtcvoid(in_place, first, base) }
    }
}

impl CompressedTuple_allocator_u8_usize {
    #[inline]
    pub unsafe fn new_allocator_u8_u32_1(first: allocator_u8, base: u32) -> Self {
        Self { base: CompressedTupleImpl_3071::new_allocator_u8_u32(in_place, first, base) }
    }
}

impl CompressedTuple_usize_allocator_i32 {
    #[inline]
    pub unsafe fn new_usize_ref_allocator_i32_ref_1(first: usize, base: allocator_i32) -> Self {
        Self { base: CompressedTupleImpl_9976::new_usize_ref_allocator_i32_ref(in_place, first, base) }
    }
}

impl CompressedTuple_usize_allocator_InstCond {
    #[inline]
    pub unsafe fn new_usize_ref_d195(first: usize, base: allocator_InstCond) -> Self {
        Self { base: CompressedTupleImpl_b5eb::new_usize_ref_allocator_InstCond_ref(in_place, first, base) }
    }
}

impl CompressedTuple_usize_allocator_string_view {
    #[inline]
    pub unsafe fn new_usize_ref_96d1(first: usize, base: allocator_string_view) -> Self {
        Self { base: CompressedTupleImpl_5eb3::new_usize_ref_7011(in_place, first, base) }
    }
}

impl CompressedTuple_allocator_u8_u8_ptr {
    #[inline]
    pub unsafe fn get_0(this: *mut Self) -> *mut allocator_u8 {
        Storage_allocator_u8_0_3063::get(this as *mut Storage_allocator_u8_0_3063)
    }

    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut *mut u8 { Storage_u8_ptr_1_f7b2::get(&raw mut (*this).base.base) }
}

impl CompressedTuple_allocator_u8_usize {
    #[inline]
    pub unsafe fn get_0(this: *mut Self) -> *mut allocator_u8 {
        Storage_allocator_u8_0_5918::get(this as *mut Storage_allocator_u8_0_5918)
    }

    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut usize { Storage_usize_1_ece6::get(&raw mut (*this).base.base) }
}

impl CompressedTuple_usize_allocator_i32 {
    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut allocator_i32 {
        Storage_allocator_i32_1_241c::get(this as *mut Storage_allocator_i32_1_241c)
    }
}

impl CompressedTuple_usize_allocator_InstCond {
    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut allocator_InstCond { Storage_10bd::get(this as *mut Storage_10bd) }
}

impl CompressedTuple_usize_allocator_string_view {
    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut allocator_string_view { Storage_e512::get(this as *mut Storage_e512) }
}

impl CompressedTuple_allocator_u8_usize {
    #[inline]
    pub unsafe fn get_0_const(this: *const Self) -> *const allocator_u8 {
        Storage_allocator_u8_0_5918::get_const(this as *const Storage_allocator_u8_0_5918)
    }

    #[inline]
    pub unsafe fn get_1_const(this: *const Self) -> *const usize {
        Storage_usize_1_ece6::get_const(&raw const (*this).base.base)
    }
}

impl CompressedTuple_usize_allocator_i32 {
    #[inline]
    pub unsafe fn get_0(this: *const Self) -> *const usize { Storage_usize_0_636d::get(&raw const (*this).base.base) }
}

impl CompressedTuple_usize_allocator_InstCond {
    #[inline]
    pub unsafe fn get_0(this: *const Self) -> *const usize { Storage_usize_0_8c6d::get(&raw const (*this).base.base) }
}

impl CompressedTuple_usize_allocator_string_view {
    #[inline]
    pub unsafe fn get_0(this: *const Self) -> *const usize { Storage_usize_0_eb67::get(&raw const (*this).base.base) }
}
