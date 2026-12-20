// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/list

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeTicks;
use crate::src::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_BasicBlockProfilerData};
use crate::src::copies::lib::list::{__list_node_2e71, __list_node_base_75da, list_d9b3};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator_i32, ZoneIntAllocator};
use crate::test_::unittests::copies::include::v8_internal::StrongRootAllocator___list_node_usize_void_ptr;
use crate::test_::unittests::copies::lib::__memory::allocation_guard::{
    __allocation_guard_0d25, __allocation_guard_1142, __allocation_guard_165c, __allocation_guard_3035,
    __allocation_guard_3283, __allocation_guard_5bc4, __allocation_guard_6426, __allocation_guard_6d82,
    __allocation_guard_700b, __allocation_guard_7230, __allocation_guard_7665, __allocation_guard_8fba,
    __allocation_guard_a7c7, __allocation_guard_acb5, __allocation_guard_dd9d, __allocation_guard_ea27,
    __allocation_guard_ea28, __allocation_guard_ec0e, __allocation_guard_ef5a, __allocation_guard_f4ef,
    __allocation_guard_fd03,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_0b87, allocator_2903, allocator_2d38, allocator_514c, allocator_5206, allocator_5221, allocator_6304,
    allocator_6b8a, allocator_750f, allocator_822b, allocator_8b79, allocator_92fa,
    allocator___list_node_CopyableAny_void_ptr, allocator___list_node_i32_void_ptr,
    allocator___list_node_tuple_i8_void_ptr, allocator_be29, allocator_bf8c, allocator_dd0b,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_f1b3_cf1b3, allocator_traits_02c3, allocator_traits_056b, allocator_traits_39c4,
    allocator_traits_3b36, allocator_traits_442b, allocator_traits_5ed0, allocator_traits_6f41, allocator_traits_7d93,
    allocator_traits_819a, allocator_traits_8403, allocator_traits_8600, allocator_traits_a8cc, allocator_traits_b894,
    allocator_traits_d584, allocator_traits_ddd8, allocator_traits_e009, allocator_traits_ecc9, allocator_traits_ed03,
    allocator_traits_edd2, allocator_traits_f7d1,
};
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __construct_at_0120, __construct_at_21ef, __construct_at_2308, __construct_at_2eb0, __construct_at_4ef7,
    __construct_at_694b, __construct_at_6cc6, __construct_at_7411, __construct_at_7add, __construct_at_94ed,
    __construct_at_98b9, __construct_at_b2b9, __construct_at_b973, __construct_at_cd6b, __construct_at_d761,
    __construct_at_d988, __construct_at_e0f2, __construct_at_f62e, __construct_at_f7c5, __destroy_at_04f3,
    __destroy_at_2f9f, __destroy_at_5729, __destroy_at___list_node_CopyableAny_void_ptr, __destroy_at_b2f3,
    __destroy_at_b41e, __destroy_at_cd82, __destroy_at_ebef, __destroy_at_f780,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    pointer_traits_0353, pointer_traits_0643, pointer_traits_0f78, pointer_traits_15aa, pointer_traits_1f05,
    pointer_traits_2425, pointer_traits_295c, pointer_traits_2a38, pointer_traits_3b44, pointer_traits_584e,
    pointer_traits_59bb, pointer_traits_5dfe, pointer_traits_5e39, pointer_traits_6a5b, pointer_traits_6e0d,
    pointer_traits_790c, pointer_traits_89a6, pointer_traits_8a4a, pointer_traits_8f03, pointer_traits_8f99,
    pointer_traits_909d, pointer_traits_989d, pointer_traits___list_node_i32_void_ptr_ptr,
    pointer_traits___list_node_usize_void_ptr_ptr, pointer_traits_a388, pointer_traits_a5cc, pointer_traits_ab12,
    pointer_traits_b162, pointer_traits_b884, pointer_traits_b996, pointer_traits_d489, pointer_traits_d949,
    pointer_traits_e2d5, pointer_traits_e3e5, pointer_traits_e6b9, pointer_traits_e79c, pointer_traits_e8a0,
    pointer_traits_ea2a, pointer_traits_fc7e,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_unique_ptr_Task_TimeTicks;
use crate::test_::unittests::copies::lib::tuple::{
    tuple_59c5, tuple_5bd2, tuple_8365, tuple_ElementOfImplCorpusType_u8, tuple_d73d, tuple_e895, tuple_f893, tuple_i8,
    tuple_string_CopyableAny, tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::variant::variant_37e9;
use crate::test_::unittests::copies::src::zone::zone_allocator::{
    RecyclingZoneAllocator___list_node_i32_void_ptr, ZoneAllocator___list_node_i32_void_ptr,
};
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    ThreadWithNewIsolate, WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_CopyableAny_void_ptr {
    pub __prev_: *mut __list_node_base_CopyableAny_void_ptr,
    pub __next_: *mut __list_node_base_CopyableAny_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_ElementOfImplCorpusType_void_ptr {
    pub __prev_: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
    pub __next_: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_i32_void_ptr {
    pub __prev_: *mut __list_node_base_i32_void_ptr,
    pub __next_: *mut __list_node_base_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_d8c2 {
    pub __prev_: *mut __list_node_base_d8c2,
    pub __next_: *mut __list_node_base_d8c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_tuple_i8_void_ptr {
    pub __prev_: *mut __list_node_base_tuple_i8_void_ptr,
    pub __next_: *mut __list_node_base_tuple_i8_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_091d {
    pub __prev_: *mut __list_node_base_091d,
    pub __next_: *mut __list_node_base_091d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_d25b {
    pub __prev_: *mut __list_node_base_d25b,
    pub __next_: *mut __list_node_base_d25b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_3c03 {
    pub __prev_: *mut __list_node_base_3c03,
    pub __next_: *mut __list_node_base_3c03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_9588 {
    pub __prev_: *mut __list_node_base_9588,
    pub __next_: *mut __list_node_base_9588,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_2b2d {
    pub __prev_: *mut __list_node_base_2b2d,
    pub __next_: *mut __list_node_base_2b2d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_33ac {
    pub __prev_: *mut __list_node_base_33ac,
    pub __next_: *mut __list_node_base_33ac,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_7ef9 {
    pub __prev_: *mut __list_node_base_7ef9,
    pub __next_: *mut __list_node_base_7ef9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_a542 {
    pub __prev_: *mut __list_node_base_a542,
    pub __next_: *mut __list_node_base_a542,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_50e2 {
    pub __prev_: *mut __list_node_base_50e2,
    pub __next_: *mut __list_node_base_50e2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_3414 {
    pub __prev_: *mut __list_node_base_3414,
    pub __next_: *mut __list_node_base_3414,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_usize_void_ptr {
    pub __prev_: *mut __list_node_base_usize_void_ptr,
    pub __next_: *mut __list_node_base_usize_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_JumpTablePatcher_void_ptr {
    pub __prev_: *mut __list_node_base_JumpTablePatcher_void_ptr,
    pub __next_: *mut __list_node_base_JumpTablePatcher_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_JumpTableRunner_void_ptr {
    pub __prev_: *mut __list_node_base_JumpTableRunner_void_ptr,
    pub __next_: *mut __list_node_base_JumpTableRunner_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_ThreadWithNewIsolate_void_ptr {
    pub __prev_: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
    pub __next_: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
}

impl __list_node_base_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_d8c2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_091d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_d25b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_3c03 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_9588 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_2b2d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_33ac {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_7ef9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_a542 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_50e2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_3414 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_usize_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_i32_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_d8c2 {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_091d {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_d25b {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_3c03 {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_9588 {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_2b2d {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_33ac {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_7ef9 {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_a542 {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_50e2 {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_3414 {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_usize_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_e79c::pointer_to(this) }
}

impl __list_node_base_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_e6b9::pointer_to(this) }
}

impl __list_node_base_i32_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_ea2a::pointer_to(this) }
}

impl __list_node_base_d8c2 {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_8a4a::pointer_to(this) }
}

impl __list_node_base_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_989d::pointer_to(this) }
}

impl __list_node_base_091d {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_8f03::pointer_to(this) }
}

impl __list_node_base_d25b {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_59bb::pointer_to(this) }
}

impl __list_node_base_3c03 {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_0f78::pointer_to(this) }
}

impl __list_node_base_9588 {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_2425::pointer_to(this) }
}

impl __list_node_base_2b2d {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_e2d5::pointer_to(this) }
}

impl __list_node_base_33ac {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_909d::pointer_to(this) }
}

impl __list_node_base_7ef9 {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_6a5b::pointer_to(this) }
}

impl __list_node_base_a542 {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_b996::pointer_to(this) }
}

impl __list_node_base_50e2 {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_790c::pointer_to(this) }
}

impl __list_node_base_3414 {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_e8a0::pointer_to(this) }
}

impl __list_node_base_usize_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_584e::pointer_to(this) }
}

impl __list_node_base_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_5e39::pointer_to(this) }
}

impl __list_node_base_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_295c::pointer_to(this) }
}

impl __list_node_base_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_89a6::pointer_to(this) }
}

impl __list_node_base_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_CopyableAny_void_ptr {
        pointer_traits_ab12::pointer_to(this as *mut __list_node_CopyableAny_void_ptr)
    }
}

impl __list_node_base_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
        pointer_traits_fc7e::pointer_to(this as *mut __list_node_ElementOfImplCorpusType_void_ptr)
    }
}

impl __list_node_base_i32_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_i32_void_ptr {
        pointer_traits___list_node_i32_void_ptr_ptr::pointer_to(this as *mut __list_node_i32_void_ptr)
    }
}

impl __list_node_base_d8c2 {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_261e {
        pointer_traits_0643::pointer_to(this as *mut __list_node_261e)
    }
}

impl __list_node_base_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_tuple_i8_void_ptr {
        pointer_traits_5dfe::pointer_to(this as *mut __list_node_tuple_i8_void_ptr)
    }
}

impl __list_node_base_091d {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_6b16 {
        pointer_traits_e3e5::pointer_to(this as *mut __list_node_6b16)
    }
}

impl __list_node_base_d25b {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_ba5d {
        pointer_traits_a388::pointer_to(this as *mut __list_node_ba5d)
    }
}

impl __list_node_base_3c03 {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_4eab {
        pointer_traits_b162::pointer_to(this as *mut __list_node_4eab)
    }
}

impl __list_node_base_9588 {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_df83 {
        pointer_traits_6e0d::pointer_to(this as *mut __list_node_df83)
    }
}

impl __list_node_base_2b2d {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_3af6 {
        pointer_traits_2a38::pointer_to(this as *mut __list_node_3af6)
    }
}

impl __list_node_base_33ac {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_3656 {
        pointer_traits_8f99::pointer_to(this as *mut __list_node_3656)
    }
}

impl __list_node_base_7ef9 {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_ff9f {
        pointer_traits_b884::pointer_to(this as *mut __list_node_ff9f)
    }
}

impl __list_node_base_a542 {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_6e62 {
        pointer_traits_15aa::pointer_to(this as *mut __list_node_6e62)
    }
}

impl __list_node_base_50e2 {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_a585 {
        pointer_traits_0353::pointer_to(this as *mut __list_node_a585)
    }
}

impl __list_node_base_3414 {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_cdb3 {
        pointer_traits_1f05::pointer_to(this as *mut __list_node_cdb3)
    }
}

impl __list_node_base_usize_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_usize_void_ptr {
        pointer_traits___list_node_usize_void_ptr_ptr::pointer_to(this as *mut __list_node_usize_void_ptr)
    }
}

impl __list_node_base_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_JumpTablePatcher_void_ptr {
        pointer_traits_a5cc::pointer_to(this as *mut __list_node_JumpTablePatcher_void_ptr)
    }
}

impl __list_node_base_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_JumpTableRunner_void_ptr {
        pointer_traits_d949::pointer_to(this as *mut __list_node_JumpTableRunner_void_ptr)
    }
}

impl __list_node_base_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
        pointer_traits_d489::pointer_to(this as *mut __list_node_ThreadWithNewIsolate_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_CopyableAny_void_ptr {
    pub base: __list_node_base_CopyableAny_void_ptr,
    pub __value_: CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_ElementOfImplCorpusType_void_ptr {
    pub base: __list_node_base_ElementOfImplCorpusType_void_ptr,
    pub __value_: ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_i32_void_ptr {
    pub base: __list_node_base_i32_void_ptr,
    pub __value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_261e {
    pub base: __list_node_base_d8c2,
    pub __value_: pair_unique_ptr_Task_TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_tuple_i8_void_ptr {
    pub base: __list_node_base_tuple_i8_void_ptr,
    pub __value_: tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_6b16 {
    pub base: __list_node_base_091d,
    pub __value_: tuple_59c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_ba5d {
    pub base: __list_node_base_d25b,
    pub __value_: tuple_ElementOfImplCorpusType_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_4eab {
    pub base: __list_node_base_3c03,
    pub __value_: tuple_5bd2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_df83 {
    pub base: __list_node_base_9588,
    pub __value_: tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_3af6 {
    pub base: __list_node_base_2b2d,
    pub __value_: tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_3656 {
    pub base: __list_node_base_33ac,
    pub __value_: tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_ff9f {
    pub base: __list_node_base_7ef9,
    pub __value_: tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_6e62 {
    pub base: __list_node_base_a542,
    pub __value_: tuple_f893,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_a585 {
    pub base: __list_node_base_50e2,
    pub __value_: tuple_u8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_cdb3 {
    pub base: __list_node_base_3414,
    pub __value_: variant_37e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_usize_void_ptr {
    pub base: __list_node_base_usize_void_ptr,
    pub __value_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_JumpTablePatcher_void_ptr {
    pub base: __list_node_base_JumpTablePatcher_void_ptr,
    pub __value_: JumpTablePatcher,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_JumpTableRunner_void_ptr {
    pub base: __list_node_base_JumpTableRunner_void_ptr,
    pub __value_: JumpTableRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_ThreadWithNewIsolate_void_ptr {
    pub base: __list_node_base_ThreadWithNewIsolate_void_ptr,
    pub __value_: ThreadWithNewIsolate,
}

impl __list_node_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut CopyableAny { &raw mut (*this).__value_ }
}

impl __list_node_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut ElementOfImplCorpusType { &raw mut (*this).__value_ }
}

impl __list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut i32 { &raw mut (*this).__value_ }
}

impl __list_node_261e {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_unique_ptr_Task_TimeTicks { &raw mut (*this).__value_ }
}

impl __list_node_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_i8 { &raw mut (*this).__value_ }
}

impl __list_node_6b16 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_59c5 { &raw mut (*this).__value_ }
}

impl __list_node_ba5d {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_ElementOfImplCorpusType_u8 { &raw mut (*this).__value_ }
}

impl __list_node_4eab {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_5bd2 { &raw mut (*this).__value_ }
}

impl __list_node_df83 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_string_CopyableAny { &raw mut (*this).__value_ }
}

impl __list_node_3af6 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_e895 { &raw mut (*this).__value_ }
}

impl __list_node_3656 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_8365 { &raw mut (*this).__value_ }
}

impl __list_node_ff9f {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_d73d { &raw mut (*this).__value_ }
}

impl __list_node_6e62 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_f893 { &raw mut (*this).__value_ }
}

impl __list_node_a585 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut tuple_u8_ElementOfImplCorpusType { &raw mut (*this).__value_ }
}

impl __list_node_cdb3 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut variant_37e9 { &raw mut (*this).__value_ }
}

impl __list_node_usize_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut usize { &raw mut (*this).__value_ }
}

impl __list_node_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut JumpTablePatcher { &raw mut (*this).__value_ }
}

impl __list_node_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut JumpTableRunner { &raw mut (*this).__value_ }
}

impl __list_node_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut ThreadWithNewIsolate { &raw mut (*this).__value_ }
}

impl __list_node_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_CopyableAny_void_ptr,
        __next: *mut __list_node_base_CopyableAny_void_ptr,
    ) -> Self {
        Self { base: __list_node_base_CopyableAny_void_ptr::new(__prev, __next), __value_: rt::room!(CopyableAny) }
    }
}

impl __list_node_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        __next: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
    ) -> Self {
        Self { base: __list_node_base_ElementOfImplCorpusType_void_ptr::new(__prev, __next), __value_: 0 }
    }
}

impl __list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_i32_void_ptr, __next: *mut __list_node_base_i32_void_ptr) -> Self {
        Self { base: __list_node_base_i32_void_ptr::new(__prev, __next), __value_: 0 }
    }
}

impl __list_node_261e {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_d8c2, __next: *mut __list_node_base_d8c2) -> Self {
        Self { base: __list_node_base_d8c2::new(__prev, __next), __value_: rt::room!(pair_unique_ptr_Task_TimeTicks) }
    }
}

impl __list_node_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_tuple_i8_void_ptr,
        __next: *mut __list_node_base_tuple_i8_void_ptr,
    ) -> Self {
        Self { base: __list_node_base_tuple_i8_void_ptr::new(__prev, __next), __value_: rt::room!(tuple_i8) }
    }
}

impl __list_node_6b16 {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_091d, __next: *mut __list_node_base_091d) -> Self {
        Self { base: __list_node_base_091d::new(__prev, __next), __value_: rt::room!(tuple_59c5) }
    }
}

impl __list_node_ba5d {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_d25b, __next: *mut __list_node_base_d25b) -> Self {
        Self { base: __list_node_base_d25b::new(__prev, __next), __value_: rt::room!(tuple_ElementOfImplCorpusType_u8) }
    }
}

impl __list_node_4eab {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_3c03, __next: *mut __list_node_base_3c03) -> Self {
        Self { base: __list_node_base_3c03::new(__prev, __next), __value_: rt::room!(tuple_5bd2) }
    }
}

impl __list_node_df83 {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_9588, __next: *mut __list_node_base_9588) -> Self {
        Self { base: __list_node_base_9588::new(__prev, __next), __value_: rt::room!(tuple_string_CopyableAny) }
    }
}

impl __list_node_3af6 {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_2b2d, __next: *mut __list_node_base_2b2d) -> Self {
        Self { base: __list_node_base_2b2d::new(__prev, __next), __value_: rt::room!(tuple_e895) }
    }
}

impl __list_node_3656 {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_33ac, __next: *mut __list_node_base_33ac) -> Self {
        Self { base: __list_node_base_33ac::new(__prev, __next), __value_: rt::room!(tuple_8365) }
    }
}

impl __list_node_ff9f {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_7ef9, __next: *mut __list_node_base_7ef9) -> Self {
        Self { base: __list_node_base_7ef9::new(__prev, __next), __value_: rt::room!(tuple_d73d) }
    }
}

impl __list_node_6e62 {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_a542, __next: *mut __list_node_base_a542) -> Self {
        Self { base: __list_node_base_a542::new(__prev, __next), __value_: rt::room!(tuple_f893) }
    }
}

impl __list_node_a585 {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_50e2, __next: *mut __list_node_base_50e2) -> Self {
        Self { base: __list_node_base_50e2::new(__prev, __next), __value_: rt::room!(tuple_u8_ElementOfImplCorpusType) }
    }
}

impl __list_node_cdb3 {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_3414, __next: *mut __list_node_base_3414) -> Self {
        Self { base: __list_node_base_3414::new(__prev, __next), __value_: rt::room!(variant_37e9) }
    }
}

impl __list_node_usize_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_usize_void_ptr,
        __next: *mut __list_node_base_usize_void_ptr,
    ) -> Self {
        Self { base: __list_node_base_usize_void_ptr::new(__prev, __next), __value_: 0 }
    }
}

impl __list_node_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_JumpTablePatcher_void_ptr,
        __next: *mut __list_node_base_JumpTablePatcher_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_JumpTablePatcher_void_ptr::new(__prev, __next),
            __value_: rt::room!(JumpTablePatcher),
        }
    }
}

impl __list_node_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_JumpTableRunner_void_ptr,
        __next: *mut __list_node_base_JumpTableRunner_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_JumpTableRunner_void_ptr::new(__prev, __next),
            __value_: rt::room!(JumpTableRunner),
        }
    }
}

impl __list_node_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
        __next: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_ThreadWithNewIsolate_void_ptr::new(__prev, __next),
            __value_: rt::room!(ThreadWithNewIsolate),
        }
    }
}

impl __list_node_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_261e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_4eab {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_df83 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_ff9f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_cdb3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_CopyableAny_void_ptr {
        pointer_traits_e79c::pointer_to(this as *mut __list_node_base_CopyableAny_void_ptr)
    }
}

impl __list_node_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_ElementOfImplCorpusType_void_ptr {
        pointer_traits_e6b9::pointer_to(this as *mut __list_node_base_ElementOfImplCorpusType_void_ptr)
    }
}

impl __list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_i32_void_ptr {
        pointer_traits_ea2a::pointer_to(this as *mut __list_node_base_i32_void_ptr)
    }
}

impl __list_node_261e {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_d8c2 {
        pointer_traits_8a4a::pointer_to(this as *mut __list_node_base_d8c2)
    }
}

impl __list_node_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_tuple_i8_void_ptr {
        pointer_traits_989d::pointer_to(this as *mut __list_node_base_tuple_i8_void_ptr)
    }
}

impl __list_node_6b16 {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_091d {
        pointer_traits_8f03::pointer_to(this as *mut __list_node_base_091d)
    }
}

impl __list_node_ba5d {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_d25b {
        pointer_traits_59bb::pointer_to(this as *mut __list_node_base_d25b)
    }
}

impl __list_node_4eab {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_3c03 {
        pointer_traits_0f78::pointer_to(this as *mut __list_node_base_3c03)
    }
}

impl __list_node_df83 {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_9588 {
        pointer_traits_2425::pointer_to(this as *mut __list_node_base_9588)
    }
}

impl __list_node_3af6 {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_2b2d {
        pointer_traits_e2d5::pointer_to(this as *mut __list_node_base_2b2d)
    }
}

impl __list_node_3656 {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_33ac {
        pointer_traits_909d::pointer_to(this as *mut __list_node_base_33ac)
    }
}

impl __list_node_ff9f {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_7ef9 {
        pointer_traits_6a5b::pointer_to(this as *mut __list_node_base_7ef9)
    }
}

impl __list_node_6e62 {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_a542 {
        pointer_traits_b996::pointer_to(this as *mut __list_node_base_a542)
    }
}

impl __list_node_a585 {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_50e2 {
        pointer_traits_790c::pointer_to(this as *mut __list_node_base_50e2)
    }
}

impl __list_node_cdb3 {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_3414 {
        pointer_traits_e8a0::pointer_to(this as *mut __list_node_base_3414)
    }
}

impl __list_node_usize_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_usize_void_ptr {
        pointer_traits_584e::pointer_to(this as *mut __list_node_base_usize_void_ptr)
    }
}

impl __list_node_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_JumpTablePatcher_void_ptr {
        pointer_traits_5e39::pointer_to(this as *mut __list_node_base_JumpTablePatcher_void_ptr)
    }
}

impl __list_node_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_JumpTableRunner_void_ptr {
        pointer_traits_295c::pointer_to(this as *mut __list_node_base_JumpTableRunner_void_ptr)
    }
}

impl __list_node_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_ThreadWithNewIsolate_void_ptr {
        pointer_traits_89a6::pointer_to(this as *mut __list_node_base_ThreadWithNewIsolate_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_CopyableAny_void_ptr {
    pub __ptr_: *mut __list_node_base_CopyableAny_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_ElementOfImplCorpusType_void_ptr {
    pub __ptr_: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_i32_void_ptr {
    pub __ptr_: *mut __list_node_base_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_d5db {
    pub __ptr_: *mut __list_node_base_d8c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_tuple_i8_void_ptr {
    pub __ptr_: *mut __list_node_base_tuple_i8_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_e52d {
    pub __ptr_: *mut __list_node_base_091d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_199d {
    pub __ptr_: *mut __list_node_base_d25b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_cbf7 {
    pub __ptr_: *mut __list_node_base_3c03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_fa09 {
    pub __ptr_: *mut __list_node_base_9588,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_0a15 {
    pub __ptr_: *mut __list_node_base_2b2d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_2401 {
    pub __ptr_: *mut __list_node_base_33ac,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_8479 {
    pub __ptr_: *mut __list_node_base_7ef9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_47e2 {
    pub __ptr_: *mut __list_node_base_a542,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_c9d6 {
    pub __ptr_: *mut __list_node_base_50e2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_f661 {
    pub __ptr_: *mut __list_node_base_3414,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_JumpTablePatcher_void_ptr {
    pub __ptr_: *mut __list_node_base_JumpTablePatcher_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_JumpTableRunner_void_ptr {
    pub __ptr_: *mut __list_node_base_JumpTableRunner_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_ThreadWithNewIsolate_void_ptr {
    pub __ptr_: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
}

impl __list_iterator_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_CopyableAny_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_ElementOfImplCorpusType_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_i32_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_i32_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_d5db {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_d8c2) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_tuple_i8_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_e52d {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_091d) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_199d {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_d25b) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_cbf7 {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_3c03) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_fa09 {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_9588) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_0a15 {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_2b2d) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_2401 {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_33ac) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_8479 {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_7ef9) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_47e2 {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_a542) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_c9d6 {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_50e2) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_f661 {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_3414) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_JumpTablePatcher_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_JumpTableRunner_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_ThreadWithNewIsolate_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut CopyableAny {
        __list_node_CopyableAny_void_ptr::__get_value(__list_node_base_CopyableAny_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_iterator_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ElementOfImplCorpusType {
        __list_node_ElementOfImplCorpusType_void_ptr::__get_value(
            __list_node_base_ElementOfImplCorpusType_void_ptr::__as_node(self.__ptr_),
        )
    }
}

impl __list_iterator_i32_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut i32 {
        __list_node_i32_void_ptr::__get_value(__list_node_base_i32_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_iterator_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_i8 {
        __list_node_tuple_i8_void_ptr::__get_value(__list_node_base_tuple_i8_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_iterator_e52d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_59c5 {
        __list_node_6b16::__get_value(__list_node_base_091d::__as_node(self.__ptr_))
    }
}

impl __list_iterator_199d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_ElementOfImplCorpusType_u8 {
        __list_node_ba5d::__get_value(__list_node_base_d25b::__as_node(self.__ptr_))
    }
}

impl __list_iterator_cbf7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_5bd2 {
        __list_node_4eab::__get_value(__list_node_base_3c03::__as_node(self.__ptr_))
    }
}

impl __list_iterator_0a15 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_e895 {
        __list_node_3af6::__get_value(__list_node_base_2b2d::__as_node(self.__ptr_))
    }
}

impl __list_iterator_2401 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_8365 {
        __list_node_3656::__get_value(__list_node_base_33ac::__as_node(self.__ptr_))
    }
}

impl __list_iterator_8479 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_d73d {
        __list_node_ff9f::__get_value(__list_node_base_7ef9::__as_node(self.__ptr_))
    }
}

impl __list_iterator_47e2 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_f893 {
        __list_node_6e62::__get_value(__list_node_base_a542::__as_node(self.__ptr_))
    }
}

impl __list_iterator_c9d6 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_u8_ElementOfImplCorpusType {
        __list_node_a585::__get_value(__list_node_base_50e2::__as_node(self.__ptr_))
    }
}

impl __list_iterator_f661 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut variant_37e9 {
        __list_node_cdb3::__get_value(__list_node_base_3414::__as_node(self.__ptr_))
    }
}

impl __list_iterator_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut JumpTablePatcher {
        __list_node_JumpTablePatcher_void_ptr::__get_value(__list_node_base_JumpTablePatcher_void_ptr::__as_node(
            self.__ptr_,
        ))
    }
}

impl __list_iterator_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut JumpTableRunner {
        __list_node_JumpTableRunner_void_ptr::__get_value(__list_node_base_JumpTableRunner_void_ptr::__as_node(
            self.__ptr_,
        ))
    }
}

impl __list_iterator_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ThreadWithNewIsolate {
        __list_node_ThreadWithNewIsolate_void_ptr::__get_value(
            __list_node_base_ThreadWithNewIsolate_void_ptr::__as_node(self.__ptr_),
        )
    }
}

impl __list_iterator_d5db {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_unique_ptr_Task_TimeTicks {
        pointer_traits_3b44::pointer_to(__list_node_261e::__get_value(__list_node_base_d8c2::__as_node(self.__ptr_)))
    }
}

impl __list_iterator_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_i32_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_d5db {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_e52d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_199d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_cbf7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_fa09 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_0a15 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_2401 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_8479 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_47e2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_c9d6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_f661 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_JumpTablePatcher_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_JumpTableRunner_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_ThreadWithNewIsolate_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_i32_void_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_e52d {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_199d {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_cbf7 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_fa09 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_0a15 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_2401 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_8479 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_47e2 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_c9d6 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

impl __list_iterator_f661 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___list_iterator_199d_ref(__x: __list_iterator_199d, __y: __list_iterator_199d) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_cbf7_ref(__x: __list_iterator_cbf7, __y: __list_iterator_cbf7) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_8479_ref(__x: __list_iterator_8479, __y: __list_iterator_8479) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_CopyableAny_void_ptr_ref(
    __x: __list_iterator_CopyableAny_void_ptr,
    __y: __list_iterator_CopyableAny_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_e52d_ref(__x: __list_iterator_e52d, __y: __list_iterator_e52d) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_2401_ref(__x: __list_iterator_2401, __y: __list_iterator_2401) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_c9d6_ref(__x: __list_iterator_c9d6, __y: __list_iterator_c9d6) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_i32_void_ptr_ref(
    __x: __list_iterator_i32_void_ptr,
    __y: __list_iterator_i32_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_ElementOfImplCorpusType_void_ptr_ref(
    __x: __list_iterator_ElementOfImplCorpusType_void_ptr,
    __y: __list_iterator_ElementOfImplCorpusType_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_47e2_ref(__x: __list_iterator_47e2, __y: __list_iterator_47e2) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __list_iterator_0a15, __y: __list_iterator_0a15) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_eq___list_iterator_JumpTablePatcher_void_ptr_ref(
    __x: __list_iterator_JumpTablePatcher_void_ptr,
    __y: __list_iterator_JumpTablePatcher_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_f661_ref(__x: __list_iterator_f661, __y: __list_iterator_f661) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_JumpTableRunner_void_ptr_ref(
    __x: __list_iterator_JumpTableRunner_void_ptr,
    __y: __list_iterator_JumpTableRunner_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_d5db_ref(__x: __list_iterator_d5db, __y: __list_iterator_d5db) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_tuple_i8_void_ptr_ref(
    __x: __list_iterator_tuple_i8_void_ptr,
    __y: __list_iterator_tuple_i8_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_ThreadWithNewIsolate_void_ptr_ref(
    __x: __list_iterator_ThreadWithNewIsolate_void_ptr,
    __y: __list_iterator_ThreadWithNewIsolate_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___list_iterator_199d_ref(__x: __list_iterator_199d, __y: __list_iterator_199d) -> bool {
    !op_eq___list_iterator_199d_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_cbf7_ref(__x: __list_iterator_cbf7, __y: __list_iterator_cbf7) -> bool {
    !op_eq___list_iterator_cbf7_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_8479_ref(__x: __list_iterator_8479, __y: __list_iterator_8479) -> bool {
    !op_eq___list_iterator_8479_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_CopyableAny_void_ptr_ref(
    __x: __list_iterator_CopyableAny_void_ptr,
    __y: __list_iterator_CopyableAny_void_ptr,
) -> bool {
    !op_eq___list_iterator_CopyableAny_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_e52d_ref(__x: __list_iterator_e52d, __y: __list_iterator_e52d) -> bool {
    !op_eq___list_iterator_e52d_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_2401_ref(__x: __list_iterator_2401, __y: __list_iterator_2401) -> bool {
    !op_eq___list_iterator_2401_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_c9d6_ref(__x: __list_iterator_c9d6, __y: __list_iterator_c9d6) -> bool {
    !op_eq___list_iterator_c9d6_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_i32_void_ptr_ref(
    __x: __list_iterator_i32_void_ptr,
    __y: __list_iterator_i32_void_ptr,
) -> bool {
    !op_eq___list_iterator_i32_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_ElementOfImplCorpusType_void_ptr_ref(
    __x: __list_iterator_ElementOfImplCorpusType_void_ptr,
    __y: __list_iterator_ElementOfImplCorpusType_void_ptr,
) -> bool {
    !op_eq___list_iterator_ElementOfImplCorpusType_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_47e2_ref(__x: __list_iterator_47e2, __y: __list_iterator_47e2) -> bool {
    !op_eq___list_iterator_47e2_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __list_iterator_0a15, __y: __list_iterator_0a15) -> bool { !op_eq(__x, __y) }

#[inline]
pub unsafe fn op_ne___list_iterator_JumpTablePatcher_void_ptr_ref(
    __x: __list_iterator_JumpTablePatcher_void_ptr,
    __y: __list_iterator_JumpTablePatcher_void_ptr,
) -> bool {
    !op_eq___list_iterator_JumpTablePatcher_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_f661_ref(__x: __list_iterator_f661, __y: __list_iterator_f661) -> bool {
    !op_eq___list_iterator_f661_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_JumpTableRunner_void_ptr_ref(
    __x: __list_iterator_JumpTableRunner_void_ptr,
    __y: __list_iterator_JumpTableRunner_void_ptr,
) -> bool {
    !op_eq___list_iterator_JumpTableRunner_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_d5db_ref(__x: __list_iterator_d5db, __y: __list_iterator_d5db) -> bool {
    !op_eq___list_iterator_d5db_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_tuple_i8_void_ptr_ref(
    __x: __list_iterator_tuple_i8_void_ptr,
    __y: __list_iterator_tuple_i8_void_ptr,
) -> bool {
    !op_eq___list_iterator_tuple_i8_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_ThreadWithNewIsolate_void_ptr_ref(
    __x: __list_iterator_ThreadWithNewIsolate_void_ptr,
    __y: __list_iterator_ThreadWithNewIsolate_void_ptr,
) -> bool {
    !op_eq___list_iterator_ThreadWithNewIsolate_void_ptr_ref(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_CopyableAny_void_ptr {
    pub __ptr_: *mut __list_node_base_CopyableAny_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_ElementOfImplCorpusType_void_ptr {
    pub __ptr_: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_i32_void_ptr {
    pub __ptr_: *mut __list_node_base_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_ae61 {
    pub __ptr_: *mut __list_node_base_d8c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_tuple_i8_void_ptr {
    pub __ptr_: *mut __list_node_base_tuple_i8_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_c263 {
    pub __ptr_: *mut __list_node_base_091d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_23ee {
    pub __ptr_: *mut __list_node_base_d25b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_1e47 {
    pub __ptr_: *mut __list_node_base_3c03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_86c4 {
    pub __ptr_: *mut __list_node_base_9588,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_c0c8 {
    pub __ptr_: *mut __list_node_base_2b2d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_f3ad {
    pub __ptr_: *mut __list_node_base_33ac,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_f75f {
    pub __ptr_: *mut __list_node_base_7ef9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_efa4 {
    pub __ptr_: *mut __list_node_base_a542,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_d148 {
    pub __ptr_: *mut __list_node_base_50e2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_5fba {
    pub __ptr_: *mut __list_node_base_3414,
}

impl __list_const_iterator_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn new___list_node_base_CopyableAny_void_ptr_ptr(
        __p: *mut __list_node_base_CopyableAny_void_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __list_const_iterator_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn new___list_node_base_ElementOfImplCorpusType_void_ptr_ptr(
        __p: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __list_const_iterator_i32_void_ptr {
    #[inline]
    pub unsafe fn new___list_node_base_i32_void_ptr_ptr(__p: *mut __list_node_base_i32_void_ptr) -> Self {
        Self { __ptr_: __p }
    }
}

impl __list_const_iterator_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn new___list_node_base_tuple_i8_void_ptr_ptr(__p: *mut __list_node_base_tuple_i8_void_ptr) -> Self {
        Self { __ptr_: __p }
    }
}

impl __list_const_iterator_c263 {
    #[inline]
    pub unsafe fn new___list_node_base_091d_ptr(__p: *mut __list_node_base_091d) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_23ee {
    #[inline]
    pub unsafe fn new___list_node_base_d25b_ptr(__p: *mut __list_node_base_d25b) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_1e47 {
    #[inline]
    pub unsafe fn new___list_node_base_3c03_ptr(__p: *mut __list_node_base_3c03) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_86c4 {
    #[inline]
    pub unsafe fn new___list_node_base_9588_ptr(__p: *mut __list_node_base_9588) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_c0c8 {
    #[inline]
    pub unsafe fn new___list_node_base_2b2d_ptr(__p: *mut __list_node_base_2b2d) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_f3ad {
    #[inline]
    pub unsafe fn new___list_node_base_33ac_ptr(__p: *mut __list_node_base_33ac) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_f75f {
    #[inline]
    pub unsafe fn new___list_node_base_7ef9_ptr(__p: *mut __list_node_base_7ef9) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_efa4 {
    #[inline]
    pub unsafe fn new___list_node_base_a542_ptr(__p: *mut __list_node_base_a542) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_d148 {
    #[inline]
    pub unsafe fn new___list_node_base_50e2_ptr(__p: *mut __list_node_base_50e2) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_5fba {
    #[inline]
    pub unsafe fn new___list_node_base_3414_ptr(__p: *mut __list_node_base_3414) -> Self { Self { __ptr_: __p } }
}

impl __list_const_iterator_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_CopyableAny_void_ptr) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_ElementOfImplCorpusType_void_ptr) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_i32_void_ptr {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_i32_void_ptr) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_ae61 {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_d5db) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_tuple_i8_void_ptr) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_c263 {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_e52d) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_23ee {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_199d) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_1e47 {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_cbf7) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_86c4 {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_fa09) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_c0c8 {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_0a15) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_f3ad {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_2401) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_f75f {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_8479) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_efa4 {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_47e2) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_d148 {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_c9d6) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_5fba {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_f661) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const CopyableAny {
        __list_node_CopyableAny_void_ptr::__get_value(__list_node_base_CopyableAny_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ElementOfImplCorpusType {
        __list_node_ElementOfImplCorpusType_void_ptr::__get_value(
            __list_node_base_ElementOfImplCorpusType_void_ptr::__as_node(self.__ptr_),
        )
    }
}

impl __list_const_iterator_i32_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const i32 {
        __list_node_i32_void_ptr::__get_value(__list_node_base_i32_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_i8 {
        __list_node_tuple_i8_void_ptr::__get_value(__list_node_base_tuple_i8_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_c263 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_59c5 {
        __list_node_6b16::__get_value(__list_node_base_091d::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_23ee {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_ElementOfImplCorpusType_u8 {
        __list_node_ba5d::__get_value(__list_node_base_d25b::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_1e47 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_5bd2 {
        __list_node_4eab::__get_value(__list_node_base_3c03::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_86c4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_string_CopyableAny {
        __list_node_df83::__get_value(__list_node_base_9588::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_c0c8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_e895 {
        __list_node_3af6::__get_value(__list_node_base_2b2d::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_f3ad {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_8365 {
        __list_node_3656::__get_value(__list_node_base_33ac::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_f75f {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_d73d {
        __list_node_ff9f::__get_value(__list_node_base_7ef9::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_efa4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_f893 {
        __list_node_6e62::__get_value(__list_node_base_a542::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_d148 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const tuple_u8_ElementOfImplCorpusType {
        __list_node_a585::__get_value(__list_node_base_50e2::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_5fba {
    #[inline]
    pub unsafe fn op_deref(self) -> *const variant_37e9 {
        __list_node_cdb3::__get_value(__list_node_base_3414::__as_node(self.__ptr_))
    }
}

impl __list_const_iterator_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_ElementOfImplCorpusType_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_i32_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_c263 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_23ee {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_1e47 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_86c4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_c0c8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_f3ad {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_f75f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_efa4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_d148 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_const_iterator_5fba {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_1e47_ref(
    __x: __list_const_iterator_1e47,
    __y: __list_const_iterator_1e47,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_d148_ref(
    __x: __list_const_iterator_d148,
    __y: __list_const_iterator_d148,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_i32_void_ptr_ref(
    __x: __list_const_iterator_i32_void_ptr,
    __y: __list_const_iterator_i32_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_c0c8_ref(
    __x: __list_const_iterator_c0c8,
    __y: __list_const_iterator_c0c8,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_efa4_ref(
    __x: __list_const_iterator_efa4,
    __y: __list_const_iterator_efa4,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_CopyableAny_void_ptr_ref(
    __x: __list_const_iterator_CopyableAny_void_ptr,
    __y: __list_const_iterator_CopyableAny_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref(
    __x: __list_const_iterator_ElementOfImplCorpusType_void_ptr,
    __y: __list_const_iterator_ElementOfImplCorpusType_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_tuple_i8_void_ptr_ref(
    __x: __list_const_iterator_tuple_i8_void_ptr,
    __y: __list_const_iterator_tuple_i8_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_f75f_ref(
    __x: __list_const_iterator_f75f,
    __y: __list_const_iterator_f75f,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_f3ad_ref(
    __x: __list_const_iterator_f3ad,
    __y: __list_const_iterator_f3ad,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_c263_ref(
    __x: __list_const_iterator_c263,
    __y: __list_const_iterator_c263,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_86c4_ref(
    __x: __list_const_iterator_86c4,
    __y: __list_const_iterator_86c4,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_23ee_ref(
    __x: __list_const_iterator_23ee,
    __y: __list_const_iterator_23ee,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_5fba_ref(
    __x: __list_const_iterator_5fba,
    __y: __list_const_iterator_5fba,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_ae61_ref(
    __x: __list_const_iterator_ae61,
    __y: __list_const_iterator_ae61,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_1e47_ref(
    __x: __list_const_iterator_1e47,
    __y: __list_const_iterator_1e47,
) -> bool {
    !op_eq___list_const_iterator_1e47_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_d148_ref(
    __x: __list_const_iterator_d148,
    __y: __list_const_iterator_d148,
) -> bool {
    !op_eq___list_const_iterator_d148_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_i32_void_ptr_ref(
    __x: __list_const_iterator_i32_void_ptr,
    __y: __list_const_iterator_i32_void_ptr,
) -> bool {
    !op_eq___list_const_iterator_i32_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_c0c8_ref(
    __x: __list_const_iterator_c0c8,
    __y: __list_const_iterator_c0c8,
) -> bool {
    !op_eq___list_const_iterator_c0c8_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_efa4_ref(
    __x: __list_const_iterator_efa4,
    __y: __list_const_iterator_efa4,
) -> bool {
    !op_eq___list_const_iterator_efa4_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_CopyableAny_void_ptr_ref(
    __x: __list_const_iterator_CopyableAny_void_ptr,
    __y: __list_const_iterator_CopyableAny_void_ptr,
) -> bool {
    !op_eq___list_const_iterator_CopyableAny_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref(
    __x: __list_const_iterator_ElementOfImplCorpusType_void_ptr,
    __y: __list_const_iterator_ElementOfImplCorpusType_void_ptr,
) -> bool {
    !op_eq___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_tuple_i8_void_ptr_ref(
    __x: __list_const_iterator_tuple_i8_void_ptr,
    __y: __list_const_iterator_tuple_i8_void_ptr,
) -> bool {
    !op_eq___list_const_iterator_tuple_i8_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_f75f_ref(
    __x: __list_const_iterator_f75f,
    __y: __list_const_iterator_f75f,
) -> bool {
    !op_eq___list_const_iterator_f75f_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_f3ad_ref(
    __x: __list_const_iterator_f3ad,
    __y: __list_const_iterator_f3ad,
) -> bool {
    !op_eq___list_const_iterator_f3ad_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_c263_ref(
    __x: __list_const_iterator_c263,
    __y: __list_const_iterator_c263,
) -> bool {
    !op_eq___list_const_iterator_c263_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_86c4_ref(
    __x: __list_const_iterator_86c4,
    __y: __list_const_iterator_86c4,
) -> bool {
    !op_eq___list_const_iterator_86c4_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_23ee_ref(
    __x: __list_const_iterator_23ee,
    __y: __list_const_iterator_23ee,
) -> bool {
    !op_eq___list_const_iterator_23ee_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_5fba_ref(
    __x: __list_const_iterator_5fba,
    __y: __list_const_iterator_5fba,
) -> bool {
    !op_eq___list_const_iterator_5fba_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_ae61_ref(
    __x: __list_const_iterator_ae61,
    __y: __list_const_iterator_ae61,
) -> bool {
    !op_eq___list_const_iterator_ae61_ref(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_CopyableAny_6082 {
    pub __end_: __list_node_base_CopyableAny_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_e803 {
    pub __end_: __list_node_base_ElementOfImplCorpusType_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_i32_allocator_i32 {
    pub __end_: __list_node_base_i32_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_i32_RecyclingZoneAllocator_i32 {
    pub __end_: __list_node_base_i32_void_ptr,
    pub __size_: usize,
    pub __node_alloc_: RecyclingZoneAllocator___list_node_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_i32_ZoneIntAllocator {
    pub __end_: __list_node_base_i32_void_ptr,
    pub __size_: usize,
    pub __node_alloc_: ZoneAllocator___list_node_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_3610 {
    pub __end_: __list_node_base_d8c2,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_tuple_i8_allocator_tuple_i8 {
    pub __end_: __list_node_base_tuple_i8_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_db33 {
    pub __end_: __list_node_base_091d,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_855a {
    pub __end_: __list_node_base_d25b,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_1810 {
    pub __end_: __list_node_base_3c03,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_0235 {
    pub __end_: __list_node_base_9588,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_1336 {
    pub __end_: __list_node_base_2b2d,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_fa9e {
    pub __end_: __list_node_base_33ac,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_a91d {
    pub __end_: __list_node_base_7ef9,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_1b65 {
    pub __end_: __list_node_base_a542,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_03d3 {
    pub __end_: __list_node_base_50e2,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_66a8 {
    pub __end_: __list_node_base_3414,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_usize_StrongRootAllocator_usize {
    pub __end_: __list_node_base_usize_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_JumpTablePatcher_cbab {
    pub __end_: __list_node_base_JumpTablePatcher_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_JumpTableRunner_d294 {
    pub __end_: __list_node_base_JumpTableRunner_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_6d90 {
    pub __end_: __list_node_base_ThreadWithNewIsolate_void_ptr,
    pub __size_: usize,
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_CopyableAny_void_ptr {
        pointer_traits_e79c::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_CopyableAny_void_ptr)
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_ElementOfImplCorpusType_void_ptr {
        pointer_traits_e6b9::pointer_to(
            &raw const (*this).__end_ as *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        )
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_i32_void_ptr {
        pointer_traits_ea2a::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_i32_void_ptr)
    }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_i32_void_ptr {
        pointer_traits_ea2a::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_i32_void_ptr)
    }
}

impl __list_imp_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_i32_void_ptr {
        pointer_traits_ea2a::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_i32_void_ptr)
    }
}

impl __list_imp_3610 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_d8c2 {
        pointer_traits_8a4a::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_d8c2)
    }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_tuple_i8_void_ptr {
        pointer_traits_989d::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_tuple_i8_void_ptr)
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_091d {
        pointer_traits_8f03::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_091d)
    }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_d25b {
        pointer_traits_59bb::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_d25b)
    }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_3c03 {
        pointer_traits_0f78::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_3c03)
    }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_9588 {
        pointer_traits_2425::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_9588)
    }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_2b2d {
        pointer_traits_e2d5::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_2b2d)
    }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_33ac {
        pointer_traits_909d::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_33ac)
    }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_7ef9 {
        pointer_traits_6a5b::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_7ef9)
    }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_a542 {
        pointer_traits_b996::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_a542)
    }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_50e2 {
        pointer_traits_790c::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_50e2)
    }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_3414 {
        pointer_traits_e8a0::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_3414)
    }
}

impl __list_imp_usize_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_usize_void_ptr {
        pointer_traits_584e::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_usize_void_ptr)
    }
}

impl __list_imp_JumpTablePatcher_cbab {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_JumpTablePatcher_void_ptr {
        pointer_traits_5e39::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_JumpTablePatcher_void_ptr)
    }
}

impl __list_imp_JumpTableRunner_d294 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_JumpTableRunner_void_ptr {
        pointer_traits_295c::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_JumpTableRunner_void_ptr)
    }
}

impl __list_imp_6d90 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_ThreadWithNewIsolate_void_ptr {
        pointer_traits_89a6::pointer_to(
            &raw const (*this).__end_ as *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
        )
    }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_3610 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_usize_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_JumpTablePatcher_cbab {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_JumpTableRunner_d294 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_6d90 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_CopyableAny_void_ptr {
        __list_iterator_CopyableAny_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_ElementOfImplCorpusType_void_ptr {
        __list_iterator_ElementOfImplCorpusType_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_iterator_i32_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_iterator_i32_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_iterator_i32_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_3610 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_d5db { __list_iterator_d5db::new((*this).__end_.__next_) }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_tuple_i8_void_ptr {
        __list_iterator_tuple_i8_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_e52d { __list_iterator_e52d::new((*this).__end_.__next_) }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_199d { __list_iterator_199d::new((*this).__end_.__next_) }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_cbf7 { __list_iterator_cbf7::new((*this).__end_.__next_) }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_fa09 { __list_iterator_fa09::new((*this).__end_.__next_) }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_0a15 { __list_iterator_0a15::new((*this).__end_.__next_) }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_2401 { __list_iterator_2401::new((*this).__end_.__next_) }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_8479 { __list_iterator_8479::new((*this).__end_.__next_) }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_47e2 { __list_iterator_47e2::new((*this).__end_.__next_) }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_c9d6 { __list_iterator_c9d6::new((*this).__end_.__next_) }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_f661 { __list_iterator_f661::new((*this).__end_.__next_) }
}

impl __list_imp_JumpTablePatcher_cbab {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_JumpTablePatcher_void_ptr {
        __list_iterator_JumpTablePatcher_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_JumpTableRunner_d294 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_JumpTableRunner_void_ptr {
        __list_iterator_JumpTableRunner_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_6d90 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_ThreadWithNewIsolate_void_ptr {
        __list_iterator_ThreadWithNewIsolate_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_CopyableAny_void_ptr {
        __list_const_iterator_CopyableAny_void_ptr::new___list_node_base_CopyableAny_void_ptr_ptr(
            (*this).__end_.__next_,
        )
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_ElementOfImplCorpusType_void_ptr {
        __list_const_iterator_ElementOfImplCorpusType_void_ptr::new___list_node_base_ElementOfImplCorpusType_void_ptr_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_i32_void_ptr {
        __list_const_iterator_i32_void_ptr::new___list_node_base_i32_void_ptr_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_tuple_i8_void_ptr {
        __list_const_iterator_tuple_i8_void_ptr::new___list_node_base_tuple_i8_void_ptr_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_c263 {
        __list_const_iterator_c263::new___list_node_base_091d_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_23ee {
        __list_const_iterator_23ee::new___list_node_base_d25b_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_1e47 {
        __list_const_iterator_1e47::new___list_node_base_3c03_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_86c4 {
        __list_const_iterator_86c4::new___list_node_base_9588_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_c0c8 {
        __list_const_iterator_c0c8::new___list_node_base_2b2d_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_f3ad {
        __list_const_iterator_f3ad::new___list_node_base_33ac_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_f75f {
        __list_const_iterator_f75f::new___list_node_base_7ef9_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_efa4 {
        __list_const_iterator_efa4::new___list_node_base_a542_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_d148 {
        __list_const_iterator_d148::new___list_node_base_50e2_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_5fba {
        __list_const_iterator_5fba::new___list_node_base_3414_ptr((*this).__end_.__next_)
    }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_CopyableAny_void_ptr {
        __list_iterator_CopyableAny_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_ElementOfImplCorpusType_void_ptr {
        __list_iterator_ElementOfImplCorpusType_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_iterator_i32_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_iterator_i32_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_iterator_i32_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_3610 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_d5db { __list_iterator_d5db::new(Self::__end_as_link(this)) }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_tuple_i8_void_ptr {
        __list_iterator_tuple_i8_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_e52d { __list_iterator_e52d::new(Self::__end_as_link(this)) }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_199d { __list_iterator_199d::new(Self::__end_as_link(this)) }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_cbf7 { __list_iterator_cbf7::new(Self::__end_as_link(this)) }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_fa09 { __list_iterator_fa09::new(Self::__end_as_link(this)) }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_0a15 { __list_iterator_0a15::new(Self::__end_as_link(this)) }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_2401 { __list_iterator_2401::new(Self::__end_as_link(this)) }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_8479 { __list_iterator_8479::new(Self::__end_as_link(this)) }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_47e2 { __list_iterator_47e2::new(Self::__end_as_link(this)) }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_c9d6 { __list_iterator_c9d6::new(Self::__end_as_link(this)) }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_f661 { __list_iterator_f661::new(Self::__end_as_link(this)) }
}

impl __list_imp_JumpTablePatcher_cbab {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_JumpTablePatcher_void_ptr {
        __list_iterator_JumpTablePatcher_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_JumpTableRunner_d294 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_JumpTableRunner_void_ptr {
        __list_iterator_JumpTableRunner_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_6d90 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_ThreadWithNewIsolate_void_ptr {
        __list_iterator_ThreadWithNewIsolate_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_CopyableAny_void_ptr {
        __list_const_iterator_CopyableAny_void_ptr::new___list_node_base_CopyableAny_void_ptr_ptr(Self::__end_as_link(
            this,
        ))
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_ElementOfImplCorpusType_void_ptr {
        __list_const_iterator_ElementOfImplCorpusType_void_ptr::new___list_node_base_ElementOfImplCorpusType_void_ptr_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_i32_void_ptr {
        __list_const_iterator_i32_void_ptr::new___list_node_base_i32_void_ptr_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_tuple_i8_void_ptr {
        __list_const_iterator_tuple_i8_void_ptr::new___list_node_base_tuple_i8_void_ptr_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_c263 {
        __list_const_iterator_c263::new___list_node_base_091d_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_23ee {
        __list_const_iterator_23ee::new___list_node_base_d25b_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_1e47 {
        __list_const_iterator_1e47::new___list_node_base_3c03_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_86c4 {
        __list_const_iterator_86c4::new___list_node_base_9588_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_c0c8 {
        __list_const_iterator_c0c8::new___list_node_base_2b2d_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_f3ad {
        __list_const_iterator_f3ad::new___list_node_base_33ac_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_f75f {
        __list_const_iterator_f75f::new___list_node_base_7ef9_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_efa4 {
        __list_const_iterator_efa4::new___list_node_base_a542_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_d148 {
        __list_const_iterator_d148::new___list_node_base_50e2_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_5fba {
        __list_const_iterator_5fba::new___list_node_base_3414_ptr(Self::__end_as_link(this))
    }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn __create_node_CopyableAny_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_CopyableAny_void_ptr,
        __next: *mut __list_node_base_CopyableAny_void_ptr,
        __args: *const CopyableAny,
    ) -> *mut __list_node_CopyableAny_void_ptr {
        let mut guard = rt::room!(__allocation_guard_7230);
        __allocation_guard_7230::ctor_a74c(
            &raw mut guard,
            *(this as *mut allocator___list_node_CopyableAny_void_ptr),
            1,
        );
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2eb0(__allocation_guard_7230::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_f7d1::construct_CopyableAny_CopyableAny_ref_0(
            *(this as *mut allocator___list_node_CopyableAny_void_ptr),
            __list_node_CopyableAny_void_ptr::__get_value(__allocation_guard_7230::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_7230::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_CopyableAny(
        this: *mut Self,
        __prev: *mut __list_node_base_CopyableAny_void_ptr,
        __next: *mut __list_node_base_CopyableAny_void_ptr,
        __args: *mut CopyableAny,
    ) -> *mut __list_node_CopyableAny_void_ptr {
        let mut guard = rt::room!(__allocation_guard_7230);
        __allocation_guard_7230::ctor_a74c(
            &raw mut guard,
            *(this as *mut allocator___list_node_CopyableAny_void_ptr),
            1,
        );
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2eb0(__allocation_guard_7230::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_f7d1::construct_CopyableAny_CopyableAny_0(
            *(this as *mut allocator___list_node_CopyableAny_void_ptr),
            __list_node_CopyableAny_void_ptr::__get_value(__allocation_guard_7230::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_7230::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn __create_node_ElementOfImplCorpusType_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        __next: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        __args: *const ElementOfImplCorpusType,
    ) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
        let mut guard = rt::room!(__allocation_guard_a7c7);
        __allocation_guard_a7c7::ctor_4025(&raw mut guard, *(this as *mut allocator_dd0b), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_b973(__allocation_guard_a7c7::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_5ed0::construct_d7d8(
            *(this as *mut allocator_dd0b),
            __list_node_ElementOfImplCorpusType_void_ptr::__get_value(__allocation_guard_a7c7::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_a7c7::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_ElementOfImplCorpusType(
        this: *mut Self,
        __prev: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        __next: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
        let mut guard = rt::room!(__allocation_guard_a7c7);
        __allocation_guard_a7c7::ctor_4025(&raw mut guard, *(this as *mut allocator_dd0b), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_b973(__allocation_guard_a7c7::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_5ed0::construct_4f1e(
            *(this as *mut allocator_dd0b),
            __list_node_ElementOfImplCorpusType_void_ptr::__get_value(__allocation_guard_a7c7::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_a7c7::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __create_node_i32_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_i32_void_ptr,
        __next: *mut __list_node_base_i32_void_ptr,
        __args: *const i32,
    ) -> *mut __list_node_i32_void_ptr {
        let mut guard = rt::room!(__allocation_guard_3283);
        __allocation_guard_3283::ctor_1924(&raw mut guard, *(this as *mut allocator___list_node_i32_void_ptr), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2308(__allocation_guard_3283::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_02c3::construct_i32_i32_ref_0(
            *(this as *mut allocator___list_node_i32_void_ptr),
            __list_node_i32_void_ptr::__get_value(__allocation_guard_3283::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_3283::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_i32(
        this: *mut Self,
        __prev: *mut __list_node_base_i32_void_ptr,
        __next: *mut __list_node_base_i32_void_ptr,
        __args: *mut i32,
    ) -> *mut __list_node_i32_void_ptr {
        let mut guard = rt::room!(__allocation_guard_3283);
        __allocation_guard_3283::ctor_1924(&raw mut guard, *(this as *mut allocator___list_node_i32_void_ptr), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2308(__allocation_guard_3283::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_02c3::construct_i32_i32_0(
            *(this as *mut allocator___list_node_i32_void_ptr),
            __list_node_i32_void_ptr::__get_value(__allocation_guard_3283::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_3283::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __create_node_i32_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_i32_void_ptr,
        __next: *mut __list_node_base_i32_void_ptr,
        __args: *const i32,
    ) -> *mut __list_node_i32_void_ptr {
        let mut guard = rt::room!(__allocation_guard_ec0e);
        __allocation_guard_ec0e::ctor_91b8(&raw mut guard, (*this).__node_alloc_, 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2308(__allocation_guard_ec0e::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_442b::construct_i32_i32_ref_0(
            &raw mut (*this).__node_alloc_,
            __list_node_i32_void_ptr::__get_value(__allocation_guard_ec0e::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_ec0e::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn __create_node_i32_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_i32_void_ptr,
        __next: *mut __list_node_base_i32_void_ptr,
        __args: *const i32,
    ) -> *mut __list_node_i32_void_ptr {
        let mut guard = rt::room!(__allocation_guard_ea27);
        __allocation_guard_ea27::ctor_6f77(&raw mut guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2308(__allocation_guard_ea27::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_7d93::construct_i32_i32_ref_0(
            &raw mut (*this).__node_alloc_,
            __list_node_i32_void_ptr::__get_value(__allocation_guard_ea27::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_ea27::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_3610 {
    #[inline]
    pub unsafe fn __create_node_unique_ptr_Task_TimeTicks(
        this: *mut Self,
        __prev: *mut __list_node_base_d8c2,
        __next: *mut __list_node_base_d8c2,
        __args: *mut __Cr_unique_ptr_Task_abff1,
        __args_4: *mut TimeTicks,
    ) -> *mut __list_node_261e {
        let mut guard = rt::room!(__allocation_guard_165c);
        __allocation_guard_165c::ctor_470d(&raw mut guard, *(this as *mut allocator_5206), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_94ed(__allocation_guard_165c::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_ecc9::construct_db86(
            *(this as *mut allocator_5206),
            __list_node_261e::__get_value(__allocation_guard_165c::__get(&raw const guard)),
            __args,
            __args_4,
        );
        __allocation_guard_165c::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn __create_node_tuple_i8_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_tuple_i8_void_ptr,
        __next: *mut __list_node_base_tuple_i8_void_ptr,
        __args: *const tuple_i8,
    ) -> *mut __list_node_tuple_i8_void_ptr {
        let mut guard = rt::room!(__allocation_guard_1142);
        __allocation_guard_1142::ctor_27d0(&raw mut guard, *(this as *mut allocator___list_node_tuple_i8_void_ptr), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_0120(__allocation_guard_1142::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_39c4::construct_tuple_i8_tuple_i8_ref_0(
            *(this as *mut allocator___list_node_tuple_i8_void_ptr),
            __list_node_tuple_i8_void_ptr::__get_value(__allocation_guard_1142::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_1142::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_tuple_i8(
        this: *mut Self,
        __prev: *mut __list_node_base_tuple_i8_void_ptr,
        __next: *mut __list_node_base_tuple_i8_void_ptr,
        __args: *mut tuple_i8,
    ) -> *mut __list_node_tuple_i8_void_ptr {
        let mut guard = rt::room!(__allocation_guard_1142);
        __allocation_guard_1142::ctor_27d0(&raw mut guard, *(this as *mut allocator___list_node_tuple_i8_void_ptr), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_0120(__allocation_guard_1142::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_39c4::construct_tuple_i8_tuple_i8_0(
            *(this as *mut allocator___list_node_tuple_i8_void_ptr),
            __list_node_tuple_i8_void_ptr::__get_value(__allocation_guard_1142::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_1142::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn __create_node_65e8(
        this: *mut Self,
        __prev: *mut __list_node_base_091d,
        __next: *mut __list_node_base_091d,
        __args: *const tuple_59c5,
    ) -> *mut __list_node_6b16 {
        let mut guard = rt::room!(__allocation_guard_8fba);
        __allocation_guard_8fba::ctor_077d(&raw mut guard, *(this as *mut allocator_2903), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_694b(__allocation_guard_8fba::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_b894::construct_e98e(
            *(this as *mut allocator_2903),
            __list_node_6b16::__get_value(__allocation_guard_8fba::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_8fba::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_ea5b(
        this: *mut Self,
        __prev: *mut __list_node_base_091d,
        __next: *mut __list_node_base_091d,
        __args: *mut tuple_59c5,
    ) -> *mut __list_node_6b16 {
        let mut guard = rt::room!(__allocation_guard_8fba);
        __allocation_guard_8fba::ctor_077d(&raw mut guard, *(this as *mut allocator_2903), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_694b(__allocation_guard_8fba::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_b894::construct_c6f4(
            *(this as *mut allocator_2903),
            __list_node_6b16::__get_value(__allocation_guard_8fba::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_8fba::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn __create_node_0312(
        this: *mut Self,
        __prev: *mut __list_node_base_d25b,
        __next: *mut __list_node_base_d25b,
        __args: *const tuple_ElementOfImplCorpusType_u8,
    ) -> *mut __list_node_ba5d {
        let mut guard = rt::room!(__allocation_guard_6d82);
        __allocation_guard_6d82::ctor_df65(&raw mut guard, *(this as *mut allocator_6b8a), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_cd6b(__allocation_guard_6d82::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_819a::construct_220b(
            *(this as *mut allocator_6b8a),
            __list_node_ba5d::__get_value(__allocation_guard_6d82::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_6d82::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_tuple_ElementOfImplCorpusType_u8(
        this: *mut Self,
        __prev: *mut __list_node_base_d25b,
        __next: *mut __list_node_base_d25b,
        __args: *mut tuple_ElementOfImplCorpusType_u8,
    ) -> *mut __list_node_ba5d {
        let mut guard = rt::room!(__allocation_guard_6d82);
        __allocation_guard_6d82::ctor_df65(&raw mut guard, *(this as *mut allocator_6b8a), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_cd6b(__allocation_guard_6d82::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_819a::construct_c010(
            *(this as *mut allocator_6b8a),
            __list_node_ba5d::__get_value(__allocation_guard_6d82::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_6d82::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn __create_node_29b3(
        this: *mut Self,
        __prev: *mut __list_node_base_3c03,
        __next: *mut __list_node_base_3c03,
        __args: *const tuple_5bd2,
    ) -> *mut __list_node_4eab {
        let mut guard = rt::room!(__allocation_guard_acb5);
        __allocation_guard_acb5::ctor_d931(&raw mut guard, *(this as *mut allocator_92fa), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_d988(__allocation_guard_acb5::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_ddd8::construct_eda5(
            *(this as *mut allocator_92fa),
            __list_node_4eab::__get_value(__allocation_guard_acb5::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_acb5::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_db0b(
        this: *mut Self,
        __prev: *mut __list_node_base_3c03,
        __next: *mut __list_node_base_3c03,
        __args: *mut tuple_5bd2,
    ) -> *mut __list_node_4eab {
        let mut guard = rt::room!(__allocation_guard_acb5);
        __allocation_guard_acb5::ctor_d931(&raw mut guard, *(this as *mut allocator_92fa), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_d988(__allocation_guard_acb5::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_ddd8::construct_ab6d(
            *(this as *mut allocator_92fa),
            __list_node_4eab::__get_value(__allocation_guard_acb5::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_acb5::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn __create_node_tuple_string_CopyableAny_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_9588,
        __next: *mut __list_node_base_9588,
        __args: *const tuple_string_CopyableAny,
    ) -> *mut __list_node_df83 {
        let mut guard = rt::room!(__allocation_guard_3035);
        __allocation_guard_3035::ctor_cb68(&raw mut guard, *(this as *mut allocator_bf8c), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_21ef(__allocation_guard_3035::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_edd2::construct_4f94(
            *(this as *mut allocator_bf8c),
            __list_node_df83::__get_value(__allocation_guard_3035::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_3035::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_tuple_string_CopyableAny(
        this: *mut Self,
        __prev: *mut __list_node_base_9588,
        __next: *mut __list_node_base_9588,
        __args: *mut tuple_string_CopyableAny,
    ) -> *mut __list_node_df83 {
        let mut guard = rt::room!(__allocation_guard_3035);
        __allocation_guard_3035::ctor_cb68(&raw mut guard, *(this as *mut allocator_bf8c), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_21ef(__allocation_guard_3035::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_edd2::construct_36b6(
            *(this as *mut allocator_bf8c),
            __list_node_df83::__get_value(__allocation_guard_3035::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_3035::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn __create_node_6287(
        this: *mut Self,
        __prev: *mut __list_node_base_2b2d,
        __next: *mut __list_node_base_2b2d,
        __args: *const tuple_e895,
    ) -> *mut __list_node_3af6 {
        let mut guard = rt::room!(__allocation_guard_7665);
        __allocation_guard_7665::ctor_23f4(&raw mut guard, *(this as *mut allocator_822b), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_f62e(__allocation_guard_7665::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a8cc::construct_08f8(
            *(this as *mut allocator_822b),
            __list_node_3af6::__get_value(__allocation_guard_7665::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_7665::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_f648(
        this: *mut Self,
        __prev: *mut __list_node_base_2b2d,
        __next: *mut __list_node_base_2b2d,
        __args: *mut tuple_e895,
    ) -> *mut __list_node_3af6 {
        let mut guard = rt::room!(__allocation_guard_7665);
        __allocation_guard_7665::ctor_23f4(&raw mut guard, *(this as *mut allocator_822b), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_f62e(__allocation_guard_7665::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a8cc::construct_6ff1(
            *(this as *mut allocator_822b),
            __list_node_3af6::__get_value(__allocation_guard_7665::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_7665::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn __create_node_0c72(
        this: *mut Self,
        __prev: *mut __list_node_base_33ac,
        __next: *mut __list_node_base_33ac,
        __args: *const tuple_8365,
    ) -> *mut __list_node_3656 {
        let mut guard = rt::room!(__allocation_guard_6426);
        __allocation_guard_6426::ctor_6565(&raw mut guard, *(this as *mut allocator_0b87), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_7411(__allocation_guard_6426::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_ed03::construct_ee38(
            *(this as *mut allocator_0b87),
            __list_node_3656::__get_value(__allocation_guard_6426::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_6426::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_fb78(
        this: *mut Self,
        __prev: *mut __list_node_base_33ac,
        __next: *mut __list_node_base_33ac,
        __args: *mut tuple_8365,
    ) -> *mut __list_node_3656 {
        let mut guard = rt::room!(__allocation_guard_6426);
        __allocation_guard_6426::ctor_6565(&raw mut guard, *(this as *mut allocator_0b87), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_7411(__allocation_guard_6426::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_ed03::construct_04f3(
            *(this as *mut allocator_0b87),
            __list_node_3656::__get_value(__allocation_guard_6426::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_6426::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn __create_node_2a02(
        this: *mut Self,
        __prev: *mut __list_node_base_7ef9,
        __next: *mut __list_node_base_7ef9,
        __args: *const tuple_d73d,
    ) -> *mut __list_node_ff9f {
        let mut guard = rt::room!(__allocation_guard_dd9d);
        __allocation_guard_dd9d::ctor_3883(&raw mut guard, *(this as *mut allocator_5221), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_d761(__allocation_guard_dd9d::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        __Cr_allocator_traits_f1b3_cf1b3::construct_423a(
            *(this as *mut allocator_5221),
            __list_node_ff9f::__get_value(__allocation_guard_dd9d::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_dd9d::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_aeb8(
        this: *mut Self,
        __prev: *mut __list_node_base_7ef9,
        __next: *mut __list_node_base_7ef9,
        __args: *mut tuple_d73d,
    ) -> *mut __list_node_ff9f {
        let mut guard = rt::room!(__allocation_guard_dd9d);
        __allocation_guard_dd9d::ctor_3883(&raw mut guard, *(this as *mut allocator_5221), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_d761(__allocation_guard_dd9d::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        __Cr_allocator_traits_f1b3_cf1b3::construct_da17(
            *(this as *mut allocator_5221),
            __list_node_ff9f::__get_value(__allocation_guard_dd9d::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_dd9d::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn __create_node_62d8(
        this: *mut Self,
        __prev: *mut __list_node_base_a542,
        __next: *mut __list_node_base_a542,
        __args: *const tuple_f893,
    ) -> *mut __list_node_6e62 {
        let mut guard = rt::room!(__allocation_guard_ef5a);
        __allocation_guard_ef5a::ctor_8559(&raw mut guard, *(this as *mut allocator_6304), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_98b9(__allocation_guard_ef5a::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_8600::construct_cac8(
            *(this as *mut allocator_6304),
            __list_node_6e62::__get_value(__allocation_guard_ef5a::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_ef5a::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_f914(
        this: *mut Self,
        __prev: *mut __list_node_base_a542,
        __next: *mut __list_node_base_a542,
        __args: *mut tuple_f893,
    ) -> *mut __list_node_6e62 {
        let mut guard = rt::room!(__allocation_guard_ef5a);
        __allocation_guard_ef5a::ctor_8559(&raw mut guard, *(this as *mut allocator_6304), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_98b9(__allocation_guard_ef5a::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_8600::construct_e808(
            *(this as *mut allocator_6304),
            __list_node_6e62::__get_value(__allocation_guard_ef5a::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_ef5a::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn __create_node_8efe(
        this: *mut Self,
        __prev: *mut __list_node_base_50e2,
        __next: *mut __list_node_base_50e2,
        __args: *const tuple_u8_ElementOfImplCorpusType,
    ) -> *mut __list_node_a585 {
        let mut guard = rt::room!(__allocation_guard_ea28);
        __allocation_guard_ea28::ctor_0fa5(&raw mut guard, *(this as *mut allocator_2d38), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_7add(__allocation_guard_ea28::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_e009::construct_0f15(
            *(this as *mut allocator_2d38),
            __list_node_a585::__get_value(__allocation_guard_ea28::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_ea28::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_tuple_u8_ElementOfImplCorpusType(
        this: *mut Self,
        __prev: *mut __list_node_base_50e2,
        __next: *mut __list_node_base_50e2,
        __args: *mut tuple_u8_ElementOfImplCorpusType,
    ) -> *mut __list_node_a585 {
        let mut guard = rt::room!(__allocation_guard_ea28);
        __allocation_guard_ea28::ctor_0fa5(&raw mut guard, *(this as *mut allocator_2d38), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_7add(__allocation_guard_ea28::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_e009::construct_ac00(
            *(this as *mut allocator_2d38),
            __list_node_a585::__get_value(__allocation_guard_ea28::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_ea28::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn __create_node_96eb(
        this: *mut Self,
        __prev: *mut __list_node_base_3414,
        __next: *mut __list_node_base_3414,
        __args: *const variant_37e9,
    ) -> *mut __list_node_cdb3 {
        let mut guard = rt::room!(__allocation_guard_700b);
        __allocation_guard_700b::ctor_89de(&raw mut guard, *(this as *mut allocator_514c), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_e0f2(__allocation_guard_700b::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_8403::construct_36dc(
            *(this as *mut allocator_514c),
            __list_node_cdb3::__get_value(__allocation_guard_700b::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_700b::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_8f5f(
        this: *mut Self,
        __prev: *mut __list_node_base_3414,
        __next: *mut __list_node_base_3414,
        __args: *mut variant_37e9,
    ) -> *mut __list_node_cdb3 {
        let mut guard = rt::room!(__allocation_guard_700b);
        __allocation_guard_700b::ctor_89de(&raw mut guard, *(this as *mut allocator_514c), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_e0f2(__allocation_guard_700b::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_8403::construct_413c(
            *(this as *mut allocator_514c),
            __list_node_cdb3::__get_value(__allocation_guard_700b::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_700b::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_usize_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn __create_node_usize(
        this: *mut Self,
        __prev: *mut __list_node_base_usize_void_ptr,
        __next: *mut __list_node_base_usize_void_ptr,
        __args: *mut usize,
    ) -> *mut __list_node_usize_void_ptr {
        let mut guard = rt::room!(__allocation_guard_5bc4);
        __allocation_guard_5bc4::ctor_80b1(
            &raw mut guard,
            *(this as *mut StrongRootAllocator___list_node_usize_void_ptr),
            1,
        );
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_b2b9(__allocation_guard_5bc4::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_056b::construct_usize_usize_0(
            *(this as *mut StrongRootAllocator___list_node_usize_void_ptr),
            __list_node_usize_void_ptr::__get_value(__allocation_guard_5bc4::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_5bc4::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_JumpTablePatcher_cbab {
    #[inline]
    pub unsafe fn __create_node_Isolate_ptr_a89d(
        this: *mut Self,
        __prev: *mut __list_node_base_JumpTablePatcher_void_ptr,
        __next: *mut __list_node_base_JumpTablePatcher_void_ptr,
        __args: *mut *mut Isolate,
        __args_4: *mut usize,
        __args_5: *mut i32,
        __args_6: *mut usize,
        __args_7: *mut usize,
        __args_8: *mut *mut Mutex,
    ) -> *mut __list_node_JumpTablePatcher_void_ptr {
        let mut guard = rt::room!(__allocation_guard_0d25);
        __allocation_guard_0d25::ctor_519a(&raw mut guard, *(this as *mut allocator_750f), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_f7c5(__allocation_guard_0d25::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_6f41::construct_JumpTablePatcher_5ebc(
            *(this as *mut allocator_750f),
            __list_node_JumpTablePatcher_void_ptr::__get_value(__allocation_guard_0d25::__get(&raw const guard)),
            *__args,
            *__args_4,
            *__args_5,
            *__args_6,
            *__args_7,
            *__args_8,
        );
        __allocation_guard_0d25::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_JumpTableRunner_d294 {
    #[inline]
    pub unsafe fn __create_node_Isolate_ptr_usize_i32_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_JumpTableRunner_void_ptr,
        __next: *mut __list_node_base_JumpTableRunner_void_ptr,
        __args: *mut *mut Isolate,
        __args_4: *mut usize,
        __args_5: *mut i32,
    ) -> *mut __list_node_JumpTableRunner_void_ptr {
        let mut guard = rt::room!(__allocation_guard_f4ef);
        __allocation_guard_f4ef::ctor_3918(&raw mut guard, *(this as *mut allocator_be29), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_6cc6(__allocation_guard_f4ef::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_3b36::construct_JumpTableRunner_111c(
            *(this as *mut allocator_be29),
            __list_node_JumpTableRunner_void_ptr::__get_value(__allocation_guard_f4ef::__get(&raw const guard)),
            *__args,
            *__args_4,
            *__args_5,
        );
        __allocation_guard_f4ef::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_6d90 {
    #[inline]
    pub unsafe fn __Cr___create_node_Lambda___list_node_base_ThreadWithNewIsolate_void_ptr__b6e66(
        this: *mut Self,
        __prev: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
        __next: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    ) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
        let mut guard = rt::room!(__allocation_guard_fd03);
        __allocation_guard_fd03::ctor_7eb2(&raw mut guard, *(this as *mut allocator_8b79), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_4ef7(__allocation_guard_fd03::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_d584::__Cr_construct_ThreadWithNewIsolate_Lambda_0_allocator_8b79_ref_ThreadWithNewIsolate_ptr_Lam_2aa4d(*(this as *mut allocator_8b79), __list_node_ThreadWithNewIsolate_void_ptr::__get_value(__allocation_guard_fd03::__get(&raw const guard)), __args);
        __allocation_guard_fd03::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __Cr___create_node_Lambda___list_node_base_ThreadWithNewIsolate_void_ptr__a3602(
        this: *mut Self,
        __prev: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
        __next: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
    ) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
        let mut guard = rt::room!(__allocation_guard_fd03);
        __allocation_guard_fd03::ctor_7eb2(&raw mut guard, *(this as *mut allocator_8b79), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_4ef7(__allocation_guard_fd03::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_d584::__Cr_construct_ThreadWithNewIsolate_Lambda_0_allocator_8b79_ref_ThreadWithNewIsolate_ptr_Lam_8bd42(*(this as *mut allocator_8b79), __list_node_ThreadWithNewIsolate_void_ptr::__get_value(__allocation_guard_fd03::__get(&raw const guard)), __args);
        __allocation_guard_fd03::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_CopyableAny_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_f7d1::destroy_CopyableAny_0(
            *(this as *mut allocator___list_node_CopyableAny_void_ptr),
            __list_node_CopyableAny_void_ptr::__get_value(__node),
        );
        __destroy_at___list_node_CopyableAny_void_ptr(__node);
        allocator_traits_f7d1::deallocate(this as *mut allocator___list_node_CopyableAny_void_ptr, __node, 1);
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_ElementOfImplCorpusType_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_5ed0::deallocate(this as *mut allocator_dd0b, __node, 1);
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_i32_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_02c3::deallocate(this as *mut allocator___list_node_i32_void_ptr, __node, 1);
    }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_i32_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_442b::deallocate(&raw mut (*this).__node_alloc_, __node, 1);
    }
}

impl __list_imp_3610 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_261e) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_ecc9::destroy_pair_unique_ptr_Task_TimeTicks_0(
            *(this as *mut allocator_5206),
            __list_node_261e::__get_value(__node),
        );
        __destroy_at_b2f3(__node);
        allocator_traits_ecc9::deallocate(this as *mut allocator_5206, __node, 1);
    }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_tuple_i8_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_39c4::deallocate(this as *mut allocator___list_node_tuple_i8_void_ptr, __node, 1);
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_6b16) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_b894::deallocate(this as *mut allocator_2903, __node, 1);
    }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_ba5d) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_819a::deallocate(this as *mut allocator_6b8a, __node, 1);
    }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_4eab) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_ddd8::destroy_d9db(*(this as *mut allocator_92fa), __list_node_4eab::__get_value(__node));
        __destroy_at_ebef(__node);
        allocator_traits_ddd8::deallocate(this as *mut allocator_92fa, __node, 1);
    }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_df83) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_edd2::destroy_tuple_string_CopyableAny_0(
            *(this as *mut allocator_bf8c),
            __list_node_df83::__get_value(__node),
        );
        __destroy_at_5729(__node);
        allocator_traits_edd2::deallocate(this as *mut allocator_bf8c, __node, 1);
    }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_3af6) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_a8cc::deallocate(this as *mut allocator_822b, __node, 1);
    }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_3656) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_ed03::deallocate(this as *mut allocator_0b87, __node, 1);
    }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_ff9f) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        __Cr_allocator_traits_f1b3_cf1b3::destroy_e82e(
            *(this as *mut allocator_5221),
            __list_node_ff9f::__get_value(__node),
        );
        __destroy_at_b41e(__node);
        __Cr_allocator_traits_f1b3_cf1b3::deallocate(this as *mut allocator_5221, __node, 1);
    }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_6e62) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_8600::deallocate(this as *mut allocator_6304, __node, 1);
    }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_a585) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_e009::deallocate(this as *mut allocator_2d38, __node, 1);
    }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_cdb3) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_8403::destroy_8ea2(*(this as *mut allocator_514c), __list_node_cdb3::__get_value(__node));
        __destroy_at_cd82(__node);
        allocator_traits_8403::deallocate(this as *mut allocator_514c, __node, 1);
    }
}

impl __list_imp_usize_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_usize_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_056b::deallocate(this as *mut StrongRootAllocator___list_node_usize_void_ptr, __node, 1);
    }
}

impl __list_imp_JumpTablePatcher_cbab {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_JumpTablePatcher_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_6f41::destroy_JumpTablePatcher_0(
            *(this as *mut allocator_750f),
            __list_node_JumpTablePatcher_void_ptr::__get_value(__node),
        );
        __destroy_at_2f9f(__node);
        allocator_traits_6f41::deallocate(this as *mut allocator_750f, __node, 1);
    }
}

impl __list_imp_JumpTableRunner_d294 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_JumpTableRunner_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_3b36::destroy_JumpTableRunner_0(
            *(this as *mut allocator_be29),
            __list_node_JumpTableRunner_void_ptr::__get_value(__node),
        );
        __destroy_at_04f3(__node);
        allocator_traits_3b36::deallocate(this as *mut allocator_be29, __node, 1);
    }
}

impl __list_imp_6d90 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_ThreadWithNewIsolate_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_d584::destroy_ThreadWithNewIsolate_0(
            *(this as *mut allocator_8b79),
            __list_node_ThreadWithNewIsolate_void_ptr::__get_value(__node),
        );
        __destroy_at_f780(__node);
        allocator_traits_d584::deallocate(this as *mut allocator_8b79, __node, 1);
    }
}

impl __list_imp_CopyableAny_6082 {
    // Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_CopyableAny_void_ptr,
        __l: *mut __list_node_base_CopyableAny_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        __l: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_i32_void_ptr, __l: *mut __list_node_base_i32_void_ptr) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_i32_void_ptr, __l: *mut __list_node_base_i32_void_ptr) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_i32_void_ptr, __l: *mut __list_node_base_i32_void_ptr) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_3610 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_d8c2, __l: *mut __list_node_base_d8c2) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_tuple_i8_void_ptr,
        __l: *mut __list_node_base_tuple_i8_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_091d, __l: *mut __list_node_base_091d) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_d25b, __l: *mut __list_node_base_d25b) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_3c03, __l: *mut __list_node_base_3c03) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_9588, __l: *mut __list_node_base_9588) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_2b2d, __l: *mut __list_node_base_2b2d) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_33ac, __l: *mut __list_node_base_33ac) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_7ef9, __l: *mut __list_node_base_7ef9) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_a542, __l: *mut __list_node_base_a542) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_50e2, __l: *mut __list_node_base_50e2) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_3414, __l: *mut __list_node_base_3414) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_usize_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_usize_void_ptr, __l: *mut __list_node_base_usize_void_ptr) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_JumpTablePatcher_cbab {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_JumpTablePatcher_void_ptr,
        __l: *mut __list_node_base_JumpTablePatcher_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_JumpTableRunner_d294 {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_JumpTableRunner_void_ptr,
        __l: *mut __list_node_base_JumpTableRunner_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_6d90 {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
        __l: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_CopyableAny_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_ElementOfImplCorpusType_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_i32_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_3610 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_d8c2::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_tuple_i8_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_091d::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_d25b::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_3c03::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_9588::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_2b2d::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_33ac::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_7ef9::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_a542::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_50e2::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_3414::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_JumpTablePatcher_cbab {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_JumpTablePatcher_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_JumpTableRunner_d294 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_JumpTableRunner_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_6d90 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_ThreadWithNewIsolate_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_i32) {
        __list_node_base_i32_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        (*this).__node_alloc_ = RecyclingZoneAllocator___list_node_i32_void_ptr::new_i32(__a);
    }
}

impl __list_imp_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneIntAllocator) {
        __list_node_base_i32_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        (*this).__node_alloc_ = ZoneAllocator___list_node_i32_void_ptr::new_i32(__a);
    }
}

impl __list_imp_usize_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: *const StrongRootAllocator_usize) {
        __list_node_base_usize_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        _ = StrongRootAllocator___list_node_usize_void_ptr::new_usize(__a);
    }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn ctor_allocator___list_node_CopyableAny_void_ptr_ref(
        this: *mut Self,
        __a: allocator___list_node_CopyableAny_void_ptr,
    ) {
        __list_node_base_CopyableAny_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn ctor_allocator_dd0b_ref(this: *mut Self, __a: allocator_dd0b) {
        __list_node_base_ElementOfImplCorpusType_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn ctor_allocator___list_node_i32_void_ptr_ref(
        this: *mut Self,
        __a: allocator___list_node_i32_void_ptr,
    ) {
        __list_node_base_i32_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_allocator___list_node_tuple_i8_void_ptr_ref(
        this: *mut Self,
        __a: allocator___list_node_tuple_i8_void_ptr,
    ) {
        __list_node_base_tuple_i8_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_db33 {
    #[inline]
    pub unsafe fn ctor_allocator_2903_ref(this: *mut Self, __a: allocator_2903) {
        __list_node_base_091d::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_855a {
    #[inline]
    pub unsafe fn ctor_allocator_6b8a_ref(this: *mut Self, __a: allocator_6b8a) {
        __list_node_base_d25b::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn ctor_allocator_92fa_ref(this: *mut Self, __a: allocator_92fa) {
        __list_node_base_3c03::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn ctor_allocator_bf8c_ref(this: *mut Self, __a: allocator_bf8c) {
        __list_node_base_9588::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_1336 {
    #[inline]
    pub unsafe fn ctor_allocator_822b_ref(this: *mut Self, __a: allocator_822b) {
        __list_node_base_2b2d::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_fa9e {
    #[inline]
    pub unsafe fn ctor_allocator_0b87_ref(this: *mut Self, __a: allocator_0b87) {
        __list_node_base_33ac::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn ctor_allocator_5221_ref(this: *mut Self, __a: allocator_5221) {
        __list_node_base_7ef9::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_1b65 {
    #[inline]
    pub unsafe fn ctor_allocator_6304_ref(this: *mut Self, __a: allocator_6304) {
        __list_node_base_a542::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_03d3 {
    #[inline]
    pub unsafe fn ctor_allocator_2d38_ref(this: *mut Self, __a: allocator_2d38) {
        __list_node_base_50e2::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn ctor_allocator_514c_ref(this: *mut Self, __a: allocator_514c) {
        __list_node_base_3414::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_CopyableAny_6082 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_e803 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_i32_allocator_i32 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_i32_ZoneIntAllocator {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_3610 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_db33 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_855a {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_1810 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_0235 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_1336 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_fa9e {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_a91d {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_1b65 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_03d3 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_66a8 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_usize_StrongRootAllocator_usize {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_JumpTablePatcher_cbab {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_JumpTableRunner_d294 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_6d90 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_CopyableAny_6082 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_CopyableAny_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_e803 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_ElementOfImplCorpusType_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_i32_allocator_i32 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_i32_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_i32_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_i32_ZoneIntAllocator {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            f = l;
        }
    }
}

impl __list_imp_3610 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_d8c2::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_tuple_i8_allocator_tuple_i8 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_tuple_i8_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_db33 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_091d::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_855a {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_d25b::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_1810 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_3c03::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_0235 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_9588::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_1336 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_2b2d::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_fa9e {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_33ac::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_a91d {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_7ef9::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_1b65 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_a542::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_03d3 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_50e2::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_66a8 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_3414::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_usize_StrongRootAllocator_usize {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_usize_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_JumpTablePatcher_cbab {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_JumpTablePatcher_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_JumpTableRunner_d294 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_JumpTableRunner_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_6d90 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_ThreadWithNewIsolate_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_CopyableAny {
    pub base: __list_imp_CopyableAny_6082,
}

impl rt::Destroy for list_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_CopyableAny) { list_CopyableAny::dtor(this) }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_CopyableAny_6082::dtor(this as *mut __list_imp_CopyableAny_6082); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_ElementOfImplCorpusType {
    pub base: __list_imp_e803,
}

impl rt::Destroy for list_ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_ElementOfImplCorpusType) { list_ElementOfImplCorpusType::dtor(this) }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_e803::dtor(this as *mut __list_imp_e803); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_i32 {
    pub base: __list_imp_i32_allocator_i32,
}

impl rt::Destroy for list_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_i32) { list_i32::dtor(this) }
}

impl list_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_i32_allocator_i32::dtor(this as *mut __list_imp_i32_allocator_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_i32_RecyclingZoneAllocator_i32 {
    pub base: __list_imp_i32_RecyclingZoneAllocator_i32,
}

impl rt::Destroy for list_i32_RecyclingZoneAllocator_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_i32_RecyclingZoneAllocator_i32) {
        list_i32_RecyclingZoneAllocator_i32::dtor(this)
    }
}

impl list_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_i32_RecyclingZoneAllocator_i32::dtor(this as *mut __list_imp_i32_RecyclingZoneAllocator_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_i32_ZoneIntAllocator {
    pub base: __list_imp_i32_ZoneIntAllocator,
}

impl rt::Destroy for list_i32_ZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_i32_ZoneIntAllocator) { list_i32_ZoneIntAllocator::dtor(this) }
}

impl list_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_i32_ZoneIntAllocator::dtor(this as *mut __list_imp_i32_ZoneIntAllocator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_pair_unique_ptr_Task_TimeTicks {
    pub base: __list_imp_3610,
}

impl list_pair_unique_ptr_Task_TimeTicks {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_3610::dtor(this as *mut __list_imp_3610); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_tuple_i8 {
    pub base: __list_imp_tuple_i8_allocator_tuple_i8,
}

impl rt::Destroy for list_tuple_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_tuple_i8) { list_tuple_i8::dtor(this) }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_tuple_i8_allocator_tuple_i8::dtor(this as *mut __list_imp_tuple_i8_allocator_tuple_i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_db77 {
    pub base: __list_imp_db33,
}

impl rt::Destroy for list_db77 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_db77) { list_db77::dtor(this) }
}

impl list_db77 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_db33::dtor(this as *mut __list_imp_db33); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_tuple_ElementOfImplCorpusType_u8 {
    pub base: __list_imp_855a,
}

impl rt::Destroy for list_tuple_ElementOfImplCorpusType_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_tuple_ElementOfImplCorpusType_u8) {
        list_tuple_ElementOfImplCorpusType_u8::dtor(this)
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_855a::dtor(this as *mut __list_imp_855a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_6dd3 {
    pub base: __list_imp_1810,
}

impl rt::Destroy for list_6dd3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_6dd3) { list_6dd3::dtor(this) }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_1810::dtor(this as *mut __list_imp_1810); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_tuple_string_CopyableAny {
    pub base: __list_imp_0235,
}

impl rt::Destroy for list_tuple_string_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_tuple_string_CopyableAny) { list_tuple_string_CopyableAny::dtor(this) }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_0235::dtor(this as *mut __list_imp_0235); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_ff33 {
    pub base: __list_imp_1336,
}

impl rt::Destroy for list_ff33 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_ff33) { list_ff33::dtor(this) }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_1336::dtor(this as *mut __list_imp_1336); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_98dd {
    pub base: __list_imp_fa9e,
}

impl rt::Destroy for list_98dd {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_98dd) { list_98dd::dtor(this) }
}

impl list_98dd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_fa9e::dtor(this as *mut __list_imp_fa9e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_c7b7 {
    pub base: __list_imp_a91d,
}

impl rt::Destroy for list_c7b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_c7b7) { list_c7b7::dtor(this) }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_a91d::dtor(this as *mut __list_imp_a91d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_c801 {
    pub base: __list_imp_1b65,
}

impl rt::Destroy for list_c801 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_c801) { list_c801::dtor(this) }
}

impl list_c801 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_1b65::dtor(this as *mut __list_imp_1b65); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_tuple_u8_ElementOfImplCorpusType {
    pub base: __list_imp_03d3,
}

impl rt::Destroy for list_tuple_u8_ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_tuple_u8_ElementOfImplCorpusType) {
        list_tuple_u8_ElementOfImplCorpusType::dtor(this)
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_03d3::dtor(this as *mut __list_imp_03d3); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_24c3 {
    pub base: __list_imp_66a8,
}

impl rt::Destroy for list_24c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_24c3) { list_24c3::dtor(this) }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_66a8::dtor(this as *mut __list_imp_66a8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_usize_StrongRootAllocator_usize {
    pub base: __list_imp_usize_StrongRootAllocator_usize,
}

impl rt::Destroy for list_usize_StrongRootAllocator_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_usize_StrongRootAllocator_usize) {
        list_usize_StrongRootAllocator_usize::dtor(this)
    }
}

impl list_usize_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_usize_StrongRootAllocator_usize::dtor(this as *mut __list_imp_usize_StrongRootAllocator_usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_JumpTablePatcher {
    pub base: __list_imp_JumpTablePatcher_cbab,
}

impl rt::Destroy for list_JumpTablePatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_JumpTablePatcher) { list_JumpTablePatcher::dtor(this) }
}

impl list_JumpTablePatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_JumpTablePatcher_cbab::dtor(this as *mut __list_imp_JumpTablePatcher_cbab);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_JumpTableRunner {
    pub base: __list_imp_JumpTableRunner_d294,
}

impl rt::Destroy for list_JumpTableRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_JumpTableRunner) { list_JumpTableRunner::dtor(this) }
}

impl list_JumpTableRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_JumpTableRunner_d294::dtor(this as *mut __list_imp_JumpTableRunner_d294);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_ThreadWithNewIsolate {
    pub base: __list_imp_6d90,
}

impl rt::Destroy for list_ThreadWithNewIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_ThreadWithNewIsolate) { list_ThreadWithNewIsolate::dtor(this) }
}

impl list_ThreadWithNewIsolate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_6d90::dtor(this as *mut __list_imp_6d90); }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_CopyableAny_6082::ctor(this as *mut __list_imp_CopyableAny_6082); }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_e803::ctor(this as *mut __list_imp_e803); }
}

impl list_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_imp_i32_allocator_i32::ctor(this as *mut __list_imp_i32_allocator_i32);
    }
}

impl list_pair_unique_ptr_Task_TimeTicks {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_3610::ctor(this as *mut __list_imp_3610); }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_imp_tuple_i8_allocator_tuple_i8::ctor(this as *mut __list_imp_tuple_i8_allocator_tuple_i8);
    }
}

impl list_db77 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_db33::ctor(this as *mut __list_imp_db33); }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_855a::ctor(this as *mut __list_imp_855a); }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_1810::ctor(this as *mut __list_imp_1810); }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_0235::ctor(this as *mut __list_imp_0235); }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_1336::ctor(this as *mut __list_imp_1336); }
}

impl list_98dd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_fa9e::ctor(this as *mut __list_imp_fa9e); }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_a91d::ctor(this as *mut __list_imp_a91d); }
}

impl list_c801 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_1b65::ctor(this as *mut __list_imp_1b65); }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_03d3::ctor(this as *mut __list_imp_03d3); }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_66a8::ctor(this as *mut __list_imp_66a8); }
}

impl list_JumpTablePatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_imp_JumpTablePatcher_cbab::ctor(this as *mut __list_imp_JumpTablePatcher_cbab);
    }
}

impl list_JumpTableRunner {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_imp_JumpTableRunner_d294::ctor(this as *mut __list_imp_JumpTableRunner_d294);
    }
}

impl list_ThreadWithNewIsolate {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_6d90::ctor(this as *mut __list_imp_6d90); }
}

impl list_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_i32) {
        __list_imp_i32_RecyclingZoneAllocator_i32::ctor(this as *mut __list_imp_i32_RecyclingZoneAllocator_i32, __a);
    }
}

impl list_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneIntAllocator) {
        __list_imp_i32_ZoneIntAllocator::ctor(this as *mut __list_imp_i32_ZoneIntAllocator, __a);
    }
}

impl list_usize_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: *const StrongRootAllocator_usize) {
        __list_imp_usize_StrongRootAllocator_usize::ctor(this as *mut __list_imp_usize_StrongRootAllocator_usize, __a);
    }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_db77 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_98dd {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_c801 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_d9b3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_CopyableAny_6082::empty(this as *const __list_imp_CopyableAny_6082)
    }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_e803::empty(this as *const __list_imp_e803) }
}

impl list_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_i32_allocator_i32::empty(this as *const __list_imp_i32_allocator_i32)
    }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_tuple_i8_allocator_tuple_i8::empty(this as *const __list_imp_tuple_i8_allocator_tuple_i8)
    }
}

impl list_db77 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_db33::empty(this as *const __list_imp_db33) }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_855a::empty(this as *const __list_imp_855a) }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_1810::empty(this as *const __list_imp_1810) }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_0235::empty(this as *const __list_imp_0235) }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_1336::empty(this as *const __list_imp_1336) }
}

impl list_98dd {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_fa9e::empty(this as *const __list_imp_fa9e) }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_a91d::empty(this as *const __list_imp_a91d) }
}

impl list_c801 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_1b65::empty(this as *const __list_imp_1b65) }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_03d3::empty(this as *const __list_imp_03d3) }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_66a8::empty(this as *const __list_imp_66a8) }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_CopyableAny_void_ptr {
        __list_imp_CopyableAny_6082::begin(this as *mut __list_imp_CopyableAny_6082)
    }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_ElementOfImplCorpusType_void_ptr {
        __list_imp_e803::begin(this as *mut __list_imp_e803)
    }
}

impl list_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_imp_i32_allocator_i32::begin(this as *mut __list_imp_i32_allocator_i32)
    }
}

impl list_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_imp_i32_RecyclingZoneAllocator_i32::begin(this as *mut __list_imp_i32_RecyclingZoneAllocator_i32)
    }
}

impl list_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_imp_i32_ZoneIntAllocator::begin(this as *mut __list_imp_i32_ZoneIntAllocator)
    }
}

impl list_pair_unique_ptr_Task_TimeTicks {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_d5db {
        __list_imp_3610::begin(this as *mut __list_imp_3610)
    }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_tuple_i8_void_ptr {
        __list_imp_tuple_i8_allocator_tuple_i8::begin(this as *mut __list_imp_tuple_i8_allocator_tuple_i8)
    }
}

impl list_db77 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_e52d {
        __list_imp_db33::begin(this as *mut __list_imp_db33)
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_199d {
        __list_imp_855a::begin(this as *mut __list_imp_855a)
    }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_cbf7 {
        __list_imp_1810::begin(this as *mut __list_imp_1810)
    }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_fa09 {
        __list_imp_0235::begin(this as *mut __list_imp_0235)
    }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_0a15 {
        __list_imp_1336::begin(this as *mut __list_imp_1336)
    }
}

impl list_98dd {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_2401 {
        __list_imp_fa9e::begin(this as *mut __list_imp_fa9e)
    }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_8479 {
        __list_imp_a91d::begin(this as *mut __list_imp_a91d)
    }
}

impl list_c801 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_47e2 {
        __list_imp_1b65::begin(this as *mut __list_imp_1b65)
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_c9d6 {
        __list_imp_03d3::begin(this as *mut __list_imp_03d3)
    }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_f661 {
        __list_imp_66a8::begin(this as *mut __list_imp_66a8)
    }
}

impl list_JumpTablePatcher {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_JumpTablePatcher_void_ptr {
        __list_imp_JumpTablePatcher_cbab::begin(this as *mut __list_imp_JumpTablePatcher_cbab)
    }
}

impl list_JumpTableRunner {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_JumpTableRunner_void_ptr {
        __list_imp_JumpTableRunner_d294::begin(this as *mut __list_imp_JumpTableRunner_d294)
    }
}

impl list_ThreadWithNewIsolate {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_ThreadWithNewIsolate_void_ptr {
        __list_imp_6d90::begin(this as *mut __list_imp_6d90)
    }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_CopyableAny_void_ptr {
        __list_imp_CopyableAny_6082::begin_const(this as *const __list_imp_CopyableAny_6082)
    }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_ElementOfImplCorpusType_void_ptr {
        __list_imp_e803::begin_const(this as *const __list_imp_e803)
    }
}

impl list_i32 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_i32_void_ptr {
        __list_imp_i32_allocator_i32::begin_const(this as *const __list_imp_i32_allocator_i32)
    }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_tuple_i8_void_ptr {
        __list_imp_tuple_i8_allocator_tuple_i8::begin_const(this as *const __list_imp_tuple_i8_allocator_tuple_i8)
    }
}

impl list_db77 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_c263 {
        __list_imp_db33::begin_const(this as *const __list_imp_db33)
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_23ee {
        __list_imp_855a::begin_const(this as *const __list_imp_855a)
    }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_1e47 {
        __list_imp_1810::begin_const(this as *const __list_imp_1810)
    }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_86c4 {
        __list_imp_0235::begin_const(this as *const __list_imp_0235)
    }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_c0c8 {
        __list_imp_1336::begin_const(this as *const __list_imp_1336)
    }
}

impl list_98dd {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_f3ad {
        __list_imp_fa9e::begin_const(this as *const __list_imp_fa9e)
    }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_f75f {
        __list_imp_a91d::begin_const(this as *const __list_imp_a91d)
    }
}

impl list_c801 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_efa4 {
        __list_imp_1b65::begin_const(this as *const __list_imp_1b65)
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_d148 {
        __list_imp_03d3::begin_const(this as *const __list_imp_03d3)
    }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator_5fba {
        __list_imp_66a8::begin_const(this as *const __list_imp_66a8)
    }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_CopyableAny_void_ptr {
        __list_imp_CopyableAny_6082::end(this as *mut __list_imp_CopyableAny_6082)
    }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_ElementOfImplCorpusType_void_ptr {
        __list_imp_e803::end(this as *mut __list_imp_e803)
    }
}

impl list_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_imp_i32_allocator_i32::end(this as *mut __list_imp_i32_allocator_i32)
    }
}

impl list_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_imp_i32_RecyclingZoneAllocator_i32::end(this as *mut __list_imp_i32_RecyclingZoneAllocator_i32)
    }
}

impl list_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_i32_void_ptr {
        __list_imp_i32_ZoneIntAllocator::end(this as *mut __list_imp_i32_ZoneIntAllocator)
    }
}

impl list_pair_unique_ptr_Task_TimeTicks {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_d5db { __list_imp_3610::end(this as *mut __list_imp_3610) }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_tuple_i8_void_ptr {
        __list_imp_tuple_i8_allocator_tuple_i8::end(this as *mut __list_imp_tuple_i8_allocator_tuple_i8)
    }
}

impl list_db77 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_e52d { __list_imp_db33::end(this as *mut __list_imp_db33) }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_199d { __list_imp_855a::end(this as *mut __list_imp_855a) }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_cbf7 { __list_imp_1810::end(this as *mut __list_imp_1810) }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_fa09 { __list_imp_0235::end(this as *mut __list_imp_0235) }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_0a15 { __list_imp_1336::end(this as *mut __list_imp_1336) }
}

impl list_98dd {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_2401 { __list_imp_fa9e::end(this as *mut __list_imp_fa9e) }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_8479 { __list_imp_a91d::end(this as *mut __list_imp_a91d) }
}

impl list_c801 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_47e2 { __list_imp_1b65::end(this as *mut __list_imp_1b65) }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_c9d6 { __list_imp_03d3::end(this as *mut __list_imp_03d3) }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_f661 { __list_imp_66a8::end(this as *mut __list_imp_66a8) }
}

impl list_JumpTablePatcher {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_JumpTablePatcher_void_ptr {
        __list_imp_JumpTablePatcher_cbab::end(this as *mut __list_imp_JumpTablePatcher_cbab)
    }
}

impl list_JumpTableRunner {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_JumpTableRunner_void_ptr {
        __list_imp_JumpTableRunner_d294::end(this as *mut __list_imp_JumpTableRunner_d294)
    }
}

impl list_ThreadWithNewIsolate {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_ThreadWithNewIsolate_void_ptr {
        __list_imp_6d90::end(this as *mut __list_imp_6d90)
    }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_CopyableAny_void_ptr {
        __list_imp_CopyableAny_6082::end_const(this as *const __list_imp_CopyableAny_6082)
    }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_ElementOfImplCorpusType_void_ptr {
        __list_imp_e803::end_const(this as *const __list_imp_e803)
    }
}

impl list_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_i32_void_ptr {
        __list_imp_i32_allocator_i32::end_const(this as *const __list_imp_i32_allocator_i32)
    }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_tuple_i8_void_ptr {
        __list_imp_tuple_i8_allocator_tuple_i8::end_const(this as *const __list_imp_tuple_i8_allocator_tuple_i8)
    }
}

impl list_db77 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_c263 {
        __list_imp_db33::end_const(this as *const __list_imp_db33)
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_23ee {
        __list_imp_855a::end_const(this as *const __list_imp_855a)
    }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_1e47 {
        __list_imp_1810::end_const(this as *const __list_imp_1810)
    }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_86c4 {
        __list_imp_0235::end_const(this as *const __list_imp_0235)
    }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_c0c8 {
        __list_imp_1336::end_const(this as *const __list_imp_1336)
    }
}

impl list_98dd {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_f3ad {
        __list_imp_fa9e::end_const(this as *const __list_imp_fa9e)
    }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_f75f {
        __list_imp_a91d::end_const(this as *const __list_imp_a91d)
    }
}

impl list_c801 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_efa4 {
        __list_imp_1b65::end_const(this as *const __list_imp_1b65)
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_d148 {
        __list_imp_03d3::end_const(this as *const __list_imp_03d3)
    }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator_5fba {
        __list_imp_66a8::end_const(this as *const __list_imp_66a8)
    }
}

impl list_i32 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut i32 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node_i32_void_ptr::__get_value(__list_node_base_i32_void_ptr::__as_node((*this).base.__end_.__next_))
    }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut tuple_string_CopyableAny {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node_df83::__get_value(__list_node_base_9588::__as_node((*this).base.__end_.__next_))
    }
}

impl list_d9b3 {
    #[inline]
    pub unsafe fn back(this: *const Self) -> *const unique_ptr_BasicBlockProfilerData {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:840: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node_2e71::__get_value(__list_node_base_75da::__as_node((*this).base.__end_.__prev_))
    }
}

impl list_CopyableAny {
    // Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_CopyableAny_void_ptr,
        __f: *mut __list_node_base_CopyableAny_void_ptr,
        __l: *mut __list_node_base_CopyableAny_void_ptr,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        __f: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        __l: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_i32 {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_i32_void_ptr,
        __f: *mut __list_node_base_i32_void_ptr,
        __l: *mut __list_node_base_i32_void_ptr,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_tuple_i8_void_ptr,
        __f: *mut __list_node_base_tuple_i8_void_ptr,
        __l: *mut __list_node_base_tuple_i8_void_ptr,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_db77 {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_091d,
        __f: *mut __list_node_base_091d,
        __l: *mut __list_node_base_091d,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_d25b,
        __f: *mut __list_node_base_d25b,
        __l: *mut __list_node_base_d25b,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_3c03,
        __f: *mut __list_node_base_3c03,
        __l: *mut __list_node_base_3c03,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_9588,
        __f: *mut __list_node_base_9588,
        __l: *mut __list_node_base_9588,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_2b2d,
        __f: *mut __list_node_base_2b2d,
        __l: *mut __list_node_base_2b2d,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_98dd {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_33ac,
        __f: *mut __list_node_base_33ac,
        __l: *mut __list_node_base_33ac,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_7ef9,
        __f: *mut __list_node_base_7ef9,
        __l: *mut __list_node_base_7ef9,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_c801 {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_a542,
        __f: *mut __list_node_base_a542,
        __l: *mut __list_node_base_a542,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_50e2,
        __f: *mut __list_node_base_50e2,
        __l: *mut __list_node_base_50e2,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_3414,
        __f: *mut __list_node_base_3414,
        __l: *mut __list_node_base_3414,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_CopyableAny {
    // Link in nodes [__f, __l] at the back of the list
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_CopyableAny_void_ptr,
        __l: *mut __list_node_base_CopyableAny_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_CopyableAny_6082::__end_as_link(this as *const __list_imp_CopyableAny_6082);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
        __l: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_e803::__end_as_link(this as *const __list_imp_e803);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_i32 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_i32_void_ptr,
        __l: *mut __list_node_base_i32_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_i32_allocator_i32::__end_as_link(this as *const __list_imp_i32_allocator_i32);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_i32_void_ptr,
        __l: *mut __list_node_base_i32_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_i32_RecyclingZoneAllocator_i32::__end_as_link(
            this as *const __list_imp_i32_RecyclingZoneAllocator_i32,
        );
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_i32_void_ptr,
        __l: *mut __list_node_base_i32_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_i32_ZoneIntAllocator::__end_as_link(this as *const __list_imp_i32_ZoneIntAllocator);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_pair_unique_ptr_Task_TimeTicks {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_d8c2,
        __l: *mut __list_node_base_d8c2,
    ) {
        (*__l).__next_ = __list_imp_3610::__end_as_link(this as *const __list_imp_3610);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_tuple_i8_void_ptr,
        __l: *mut __list_node_base_tuple_i8_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_tuple_i8_allocator_tuple_i8::__end_as_link(
            this as *const __list_imp_tuple_i8_allocator_tuple_i8,
        );
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_db77 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_091d,
        __l: *mut __list_node_base_091d,
    ) {
        (*__l).__next_ = __list_imp_db33::__end_as_link(this as *const __list_imp_db33);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_d25b,
        __l: *mut __list_node_base_d25b,
    ) {
        (*__l).__next_ = __list_imp_855a::__end_as_link(this as *const __list_imp_855a);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_3c03,
        __l: *mut __list_node_base_3c03,
    ) {
        (*__l).__next_ = __list_imp_1810::__end_as_link(this as *const __list_imp_1810);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_9588,
        __l: *mut __list_node_base_9588,
    ) {
        (*__l).__next_ = __list_imp_0235::__end_as_link(this as *const __list_imp_0235);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_2b2d,
        __l: *mut __list_node_base_2b2d,
    ) {
        (*__l).__next_ = __list_imp_1336::__end_as_link(this as *const __list_imp_1336);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_98dd {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_33ac,
        __l: *mut __list_node_base_33ac,
    ) {
        (*__l).__next_ = __list_imp_fa9e::__end_as_link(this as *const __list_imp_fa9e);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_7ef9,
        __l: *mut __list_node_base_7ef9,
    ) {
        (*__l).__next_ = __list_imp_a91d::__end_as_link(this as *const __list_imp_a91d);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_c801 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_a542,
        __l: *mut __list_node_base_a542,
    ) {
        (*__l).__next_ = __list_imp_1b65::__end_as_link(this as *const __list_imp_1b65);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_50e2,
        __l: *mut __list_node_base_50e2,
    ) {
        (*__l).__next_ = __list_imp_03d3::__end_as_link(this as *const __list_imp_03d3);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_3414,
        __l: *mut __list_node_base_3414,
    ) {
        (*__l).__next_ = __list_imp_66a8::__end_as_link(this as *const __list_imp_66a8);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_usize_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_usize_void_ptr,
        __l: *mut __list_node_base_usize_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_usize_StrongRootAllocator_usize::__end_as_link(
            this as *const __list_imp_usize_StrongRootAllocator_usize,
        );
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_JumpTablePatcher {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_JumpTablePatcher_void_ptr,
        __l: *mut __list_node_base_JumpTablePatcher_void_ptr,
    ) {
        (*__l).__next_ =
            __list_imp_JumpTablePatcher_cbab::__end_as_link(this as *const __list_imp_JumpTablePatcher_cbab);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_JumpTableRunner {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_JumpTableRunner_void_ptr,
        __l: *mut __list_node_base_JumpTableRunner_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_JumpTableRunner_d294::__end_as_link(this as *const __list_imp_JumpTableRunner_d294);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_ThreadWithNewIsolate {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
        __l: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_6d90::__end_as_link(this as *const __list_imp_6d90);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_CopyableAny {
    pub unsafe fn __Cr_ctor_list_CopyableAny_ref_33a0b(this: *mut Self, __c: *const Self) {
        __list_imp_CopyableAny_6082::ctor_allocator___list_node_CopyableAny_void_ptr_ref(
            this as *mut __list_imp_CopyableAny_6082,
            allocator_traits_f7d1::select_on_container_copy_construction_98d0(
                *(&raw const (*__c).base as *const allocator___list_node_CopyableAny_void_ptr),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(i, e) {
            Self::__Cr_push_back_CopyableAny_ref_0e40f(this, i.op_deref());
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut i);
        }
    }
}

impl list_ElementOfImplCorpusType {
    pub unsafe fn __Cr_ctor_list_ElementOfImplCorpusType_ref_cfc24(this: *mut Self, __c: *const Self) {
        __list_imp_e803::ctor_allocator_dd0b_ref(
            this as *mut __list_imp_e803,
            allocator_traits_5ed0::select_on_container_copy_construction_b79b(
                *(&raw const (*__c).base as *const allocator_dd0b),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref(i, e) {
            Self::__Cr_push_back_ElementOfImplCorpusType_ref_9c3bb(this, i.op_deref());
            __list_const_iterator_ElementOfImplCorpusType_void_ptr::op_inc(&raw mut i);
        }
    }
}

impl list_i32 {
    pub unsafe fn __Cr_ctor_list_i32_ref_4abde(this: *mut Self, __c: *const Self) {
        __list_imp_i32_allocator_i32::ctor_allocator___list_node_i32_void_ptr_ref(
            this as *mut __list_imp_i32_allocator_i32,
            allocator_traits_02c3::select_on_container_copy_construction_61df(
                *(&raw const (*__c).base as *const allocator___list_node_i32_void_ptr),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_i32_void_ptr_ref(i, e) {
            Self::__Cr_push_back_i32_ref_ba7f4(this, i.op_deref());
            __list_const_iterator_i32_void_ptr::op_inc(&raw mut i);
        }
    }
}

impl list_tuple_i8 {
    pub unsafe fn __Cr_ctor_list_tuple_i8_ref_58866(this: *mut Self, __c: *const Self) {
        __list_imp_tuple_i8_allocator_tuple_i8::ctor_allocator___list_node_tuple_i8_void_ptr_ref(
            this as *mut __list_imp_tuple_i8_allocator_tuple_i8,
            allocator_traits_39c4::select_on_container_copy_construction_5089(
                *(&raw const (*__c).base as *const allocator___list_node_tuple_i8_void_ptr),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_tuple_i8_void_ptr_ref(i, e) {
            Self::__Cr_push_back_tuple_i8_ref_41384(this, i.op_deref());
            __list_const_iterator_tuple_i8_void_ptr::op_inc(&raw mut i);
        }
    }
}

impl list_db77 {
    pub unsafe fn __Cr_ctor_list_db77_ref_e0488(this: *mut Self, __c: *const Self) {
        __list_imp_db33::ctor_allocator_2903_ref(
            this as *mut __list_imp_db33,
            allocator_traits_b894::select_on_container_copy_construction_1ed9(
                *(&raw const (*__c).base as *const allocator_2903),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_c263_ref(i, e) {
            Self::__Cr_push_back_tuple_59c5_ref_c2d20(this, i.op_deref());
            __list_const_iterator_c263::op_inc(&raw mut i);
        }
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    pub unsafe fn __Cr_ctor_list_tuple_ElementOfImplCorpusType_u8_ref_bb26b(this: *mut Self, __c: *const Self) {
        __list_imp_855a::ctor_allocator_6b8a_ref(
            this as *mut __list_imp_855a,
            allocator_traits_819a::select_on_container_copy_construction_a360(
                *(&raw const (*__c).base as *const allocator_6b8a),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_23ee_ref(i, e) {
            Self::__Cr_push_back_tuple_ElementOfImplCorpusType_u8_ref_ae794(this, i.op_deref());
            __list_const_iterator_23ee::op_inc(&raw mut i);
        }
    }
}

impl list_6dd3 {
    pub unsafe fn __Cr_ctor_list_6dd3_ref_800f4(this: *mut Self, __c: *const Self) {
        __list_imp_1810::ctor_allocator_92fa_ref(
            this as *mut __list_imp_1810,
            allocator_traits_ddd8::select_on_container_copy_construction_301a(
                *(&raw const (*__c).base as *const allocator_92fa),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_1e47_ref(i, e) {
            Self::__Cr_push_back_tuple_5bd2_ref_cf727(this, i.op_deref());
            __list_const_iterator_1e47::op_inc(&raw mut i);
        }
    }
}

impl list_tuple_string_CopyableAny {
    pub unsafe fn __Cr_ctor_list_tuple_string_CopyableAny_ref_782c7(this: *mut Self, __c: *const Self) {
        __list_imp_0235::ctor_allocator_bf8c_ref(
            this as *mut __list_imp_0235,
            allocator_traits_edd2::select_on_container_copy_construction_5018(
                *(&raw const (*__c).base as *const allocator_bf8c),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_86c4_ref(i, e) {
            Self::__Cr_push_back_tuple_string_CopyableAny_ref_c7386(this, i.op_deref());
            __list_const_iterator_86c4::op_inc(&raw mut i);
        }
    }
}

impl list_ff33 {
    pub unsafe fn __Cr_ctor_list_ff33_ref_fee77(this: *mut Self, __c: *const Self) {
        __list_imp_1336::ctor_allocator_822b_ref(
            this as *mut __list_imp_1336,
            allocator_traits_a8cc::select_on_container_copy_construction_e3e4(
                *(&raw const (*__c).base as *const allocator_822b),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_c0c8_ref(i, e) {
            Self::__Cr_push_back_tuple_e895_ref_a004b(this, i.op_deref());
            __list_const_iterator_c0c8::op_inc(&raw mut i);
        }
    }
}

impl list_98dd {
    pub unsafe fn __Cr_ctor_list_98dd_ref_7b8ef(this: *mut Self, __c: *const Self) {
        __list_imp_fa9e::ctor_allocator_0b87_ref(
            this as *mut __list_imp_fa9e,
            allocator_traits_ed03::select_on_container_copy_construction_80b4(
                *(&raw const (*__c).base as *const allocator_0b87),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_f3ad_ref(i, e) {
            Self::__Cr_push_back_tuple_8365_ref_e5d62(this, i.op_deref());
            __list_const_iterator_f3ad::op_inc(&raw mut i);
        }
    }
}

impl list_c7b7 {
    pub unsafe fn __Cr_ctor_list_c7b7_ref_a92b5(this: *mut Self, __c: *const Self) {
        __list_imp_a91d::ctor_allocator_5221_ref(
            this as *mut __list_imp_a91d,
            __Cr_allocator_traits_f1b3_cf1b3::select_on_container_copy_construction_b7bf(
                *(&raw const (*__c).base as *const allocator_5221),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_f75f_ref(i, e) {
            Self::__Cr_push_back_tuple_d73d_ref_489c9(this, i.op_deref());
            __list_const_iterator_f75f::op_inc(&raw mut i);
        }
    }
}

impl list_c801 {
    pub unsafe fn __Cr_ctor_list_c801_ref_da124(this: *mut Self, __c: *const Self) {
        __list_imp_1b65::ctor_allocator_6304_ref(
            this as *mut __list_imp_1b65,
            allocator_traits_8600::select_on_container_copy_construction_fa56(
                *(&raw const (*__c).base as *const allocator_6304),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_efa4_ref(i, e) {
            Self::__Cr_push_back_tuple_f893_ref_ad69b(this, i.op_deref());
            __list_const_iterator_efa4::op_inc(&raw mut i);
        }
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    pub unsafe fn __Cr_ctor_list_tuple_u8_ElementOfImplCorpusType_ref_fd1b6(this: *mut Self, __c: *const Self) {
        __list_imp_03d3::ctor_allocator_2d38_ref(
            this as *mut __list_imp_03d3,
            allocator_traits_e009::select_on_container_copy_construction_798d(
                *(&raw const (*__c).base as *const allocator_2d38),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_d148_ref(i, e) {
            Self::__Cr_push_back_tuple_u8_ElementOfImplCorpusType_ref_24014(this, i.op_deref());
            __list_const_iterator_d148::op_inc(&raw mut i);
        }
    }
}

impl list_24c3 {
    pub unsafe fn __Cr_ctor_list_24c3_ref_889f8(this: *mut Self, __c: *const Self) {
        __list_imp_66a8::ctor_allocator_514c_ref(
            this as *mut __list_imp_66a8,
            allocator_traits_8403::select_on_container_copy_construction_de52(
                *(&raw const (*__c).base as *const allocator_514c),
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while op_ne___list_const_iterator_5fba_ref(i, e) {
            Self::__Cr_push_back_variant_37e9_ref_87459(this, i.op_deref());
            __list_const_iterator_5fba::op_inc(&raw mut i);
        }
    }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_ctor_list_CopyableAny_ref_fe780(this: *mut Self, __c: *mut Self) {
        __list_imp_CopyableAny_6082::ctor_allocator___list_node_CopyableAny_void_ptr_ref(
            this as *mut __list_imp_CopyableAny_6082,
            *(&raw mut (*__c).base as *mut allocator___list_node_CopyableAny_void_ptr),
        );
        Self::splice(this, __list_const_iterator_CopyableAny_void_ptr::new(Self::end(this)), __c);
    }
}

impl list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __Cr_ctor_list_ElementOfImplCorpusType_ref_2beb8(this: *mut Self, __c: *mut Self) {
        __list_imp_e803::ctor_allocator_dd0b_ref(
            this as *mut __list_imp_e803,
            *(&raw mut (*__c).base as *mut allocator_dd0b),
        );
        Self::splice(this, __list_const_iterator_ElementOfImplCorpusType_void_ptr::new(Self::end(this)), __c);
    }
}

impl list_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_list_i32_ref_22e27(this: *mut Self, __c: *mut Self) {
        __list_imp_i32_allocator_i32::ctor_allocator___list_node_i32_void_ptr_ref(
            this as *mut __list_imp_i32_allocator_i32,
            *(&raw mut (*__c).base as *mut allocator___list_node_i32_void_ptr),
        );
        Self::splice(this, __list_const_iterator_i32_void_ptr::new(Self::end(this)), __c);
    }
}

impl list_tuple_i8 {
    #[inline]
    pub unsafe fn __Cr_ctor_list_tuple_i8_ref_54be9(this: *mut Self, __c: *mut Self) {
        __list_imp_tuple_i8_allocator_tuple_i8::ctor_allocator___list_node_tuple_i8_void_ptr_ref(
            this as *mut __list_imp_tuple_i8_allocator_tuple_i8,
            *(&raw mut (*__c).base as *mut allocator___list_node_tuple_i8_void_ptr),
        );
        Self::splice(this, __list_const_iterator_tuple_i8_void_ptr::new(Self::end(this)), __c);
    }
}

impl list_db77 {
    #[inline]
    pub unsafe fn __Cr_ctor_list_db77_ref_c4255(this: *mut Self, __c: *mut Self) {
        __list_imp_db33::ctor_allocator_2903_ref(
            this as *mut __list_imp_db33,
            *(&raw mut (*__c).base as *mut allocator_2903),
        );
        Self::splice(this, __list_const_iterator_c263::new(Self::end(this)), __c);
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn __Cr_ctor_list_tuple_ElementOfImplCorpusType_u8_ref_82c25(this: *mut Self, __c: *mut Self) {
        __list_imp_855a::ctor_allocator_6b8a_ref(
            this as *mut __list_imp_855a,
            *(&raw mut (*__c).base as *mut allocator_6b8a),
        );
        Self::splice(this, __list_const_iterator_23ee::new(Self::end(this)), __c);
    }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn __Cr_ctor_list_6dd3_ref_861d8(this: *mut Self, __c: *mut Self) {
        __list_imp_1810::ctor_allocator_92fa_ref(
            this as *mut __list_imp_1810,
            *(&raw mut (*__c).base as *mut allocator_92fa),
        );
        Self::splice(this, __list_const_iterator_1e47::new(Self::end(this)), __c);
    }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_ctor_list_tuple_string_CopyableAny_ref_fa7bd(this: *mut Self, __c: *mut Self) {
        __list_imp_0235::ctor_allocator_bf8c_ref(
            this as *mut __list_imp_0235,
            *(&raw mut (*__c).base as *mut allocator_bf8c),
        );
        Self::splice(this, __list_const_iterator_86c4::new(Self::end(this)), __c);
    }
}

impl list_ff33 {
    #[inline]
    pub unsafe fn __Cr_ctor_list_ff33_ref_f9551(this: *mut Self, __c: *mut Self) {
        __list_imp_1336::ctor_allocator_822b_ref(
            this as *mut __list_imp_1336,
            *(&raw mut (*__c).base as *mut allocator_822b),
        );
        Self::splice(this, __list_const_iterator_c0c8::new(Self::end(this)), __c);
    }
}

impl list_98dd {
    #[inline]
    pub unsafe fn __Cr_ctor_list_98dd_ref_4934a(this: *mut Self, __c: *mut Self) {
        __list_imp_fa9e::ctor_allocator_0b87_ref(
            this as *mut __list_imp_fa9e,
            *(&raw mut (*__c).base as *mut allocator_0b87),
        );
        Self::splice(this, __list_const_iterator_f3ad::new(Self::end(this)), __c);
    }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn __Cr_ctor_list_c7b7_ref_1a2f9(this: *mut Self, __c: *mut Self) {
        __list_imp_a91d::ctor_allocator_5221_ref(
            this as *mut __list_imp_a91d,
            *(&raw mut (*__c).base as *mut allocator_5221),
        );
        Self::splice(this, __list_const_iterator_f75f::new(Self::end(this)), __c);
    }
}

impl list_c801 {
    #[inline]
    pub unsafe fn __Cr_ctor_list_c801_ref_cb34c(this: *mut Self, __c: *mut Self) {
        __list_imp_1b65::ctor_allocator_6304_ref(
            this as *mut __list_imp_1b65,
            *(&raw mut (*__c).base as *mut allocator_6304),
        );
        Self::splice(this, __list_const_iterator_efa4::new(Self::end(this)), __c);
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __Cr_ctor_list_tuple_u8_ElementOfImplCorpusType_ref_9d864(this: *mut Self, __c: *mut Self) {
        __list_imp_03d3::ctor_allocator_2d38_ref(
            this as *mut __list_imp_03d3,
            *(&raw mut (*__c).base as *mut allocator_2d38),
        );
        Self::splice(this, __list_const_iterator_d148::new(Self::end(this)), __c);
    }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn __Cr_ctor_list_24c3_ref_6e85b(this: *mut Self, __c: *mut Self) {
        __list_imp_66a8::ctor_allocator_514c_ref(
            this as *mut __list_imp_66a8,
            *(&raw mut (*__c).base as *mut allocator_514c),
        );
        Self::splice(this, __list_const_iterator_5fba::new(Self::end(this)), __c);
    }
}

impl list_CopyableAny {
    pub unsafe fn __Cr_push_back_CopyableAny_ref_0e40f(this: *mut Self, __x: *const CopyableAny) {
        let node = __list_imp_CopyableAny_6082::__create_node_CopyableAny_ref(
            this as *mut __list_imp_CopyableAny_6082,
            std::ptr::null_mut::<__list_node_base_CopyableAny_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_CopyableAny_void_ptr>(),
            __x,
        );
        let nl = __list_node_CopyableAny_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_ElementOfImplCorpusType {
    pub unsafe fn __Cr_push_back_ElementOfImplCorpusType_ref_9c3bb(
        this: *mut Self,
        __x: *const ElementOfImplCorpusType,
    ) {
        let node = __list_imp_e803::__create_node_ElementOfImplCorpusType_ref(
            this as *mut __list_imp_e803,
            std::ptr::null_mut::<__list_node_base_ElementOfImplCorpusType_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_ElementOfImplCorpusType_void_ptr>(),
            __x,
        );
        let nl = __list_node_ElementOfImplCorpusType_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_i32 {
    pub unsafe fn __Cr_push_back_i32_ref_ba7f4(this: *mut Self, __x: *const i32) {
        let node = __list_imp_i32_allocator_i32::__create_node_i32_ref(
            this as *mut __list_imp_i32_allocator_i32,
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            __x,
        );
        let nl = __list_node_i32_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_i32_RecyclingZoneAllocator_i32 {
    pub unsafe fn push_back(this: *mut Self, __x: *const i32) {
        let node = __list_imp_i32_RecyclingZoneAllocator_i32::__create_node_i32_ref(
            this as *mut __list_imp_i32_RecyclingZoneAllocator_i32,
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            __x,
        );
        let nl = __list_node_i32_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_i32_ZoneIntAllocator {
    pub unsafe fn push_back(this: *mut Self, __x: *const i32) {
        let node = __list_imp_i32_ZoneIntAllocator::__create_node_i32_ref(
            this as *mut __list_imp_i32_ZoneIntAllocator,
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            __x,
        );
        let nl = __list_node_i32_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_tuple_i8 {
    pub unsafe fn __Cr_push_back_tuple_i8_ref_41384(this: *mut Self, __x: *const tuple_i8) {
        let node = __list_imp_tuple_i8_allocator_tuple_i8::__create_node_tuple_i8_ref(
            this as *mut __list_imp_tuple_i8_allocator_tuple_i8,
            std::ptr::null_mut::<__list_node_base_tuple_i8_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_tuple_i8_void_ptr>(),
            __x,
        );
        let nl = __list_node_tuple_i8_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_db77 {
    pub unsafe fn __Cr_push_back_tuple_59c5_ref_c2d20(this: *mut Self, __x: *const tuple_59c5) {
        let node = __list_imp_db33::__create_node_65e8(
            this as *mut __list_imp_db33,
            std::ptr::null_mut::<__list_node_base_091d>(),
            std::ptr::null_mut::<__list_node_base_091d>(),
            __x,
        );
        let nl = __list_node_6b16::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    pub unsafe fn __Cr_push_back_tuple_ElementOfImplCorpusType_u8_ref_ae794(
        this: *mut Self,
        __x: *const tuple_ElementOfImplCorpusType_u8,
    ) {
        let node = __list_imp_855a::__create_node_0312(
            this as *mut __list_imp_855a,
            std::ptr::null_mut::<__list_node_base_d25b>(),
            std::ptr::null_mut::<__list_node_base_d25b>(),
            __x,
        );
        let nl = __list_node_ba5d::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_6dd3 {
    pub unsafe fn __Cr_push_back_tuple_5bd2_ref_cf727(this: *mut Self, __x: *const tuple_5bd2) {
        let node = __list_imp_1810::__create_node_29b3(
            this as *mut __list_imp_1810,
            std::ptr::null_mut::<__list_node_base_3c03>(),
            std::ptr::null_mut::<__list_node_base_3c03>(),
            __x,
        );
        let nl = __list_node_4eab::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_tuple_string_CopyableAny {
    pub unsafe fn __Cr_push_back_tuple_string_CopyableAny_ref_c7386(
        this: *mut Self,
        __x: *const tuple_string_CopyableAny,
    ) {
        let node = __list_imp_0235::__create_node_tuple_string_CopyableAny_ref(
            this as *mut __list_imp_0235,
            std::ptr::null_mut::<__list_node_base_9588>(),
            std::ptr::null_mut::<__list_node_base_9588>(),
            __x,
        );
        let nl = __list_node_df83::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_ff33 {
    pub unsafe fn __Cr_push_back_tuple_e895_ref_a004b(this: *mut Self, __x: *const tuple_e895) {
        let node = __list_imp_1336::__create_node_6287(
            this as *mut __list_imp_1336,
            std::ptr::null_mut::<__list_node_base_2b2d>(),
            std::ptr::null_mut::<__list_node_base_2b2d>(),
            __x,
        );
        let nl = __list_node_3af6::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_98dd {
    pub unsafe fn __Cr_push_back_tuple_8365_ref_e5d62(this: *mut Self, __x: *const tuple_8365) {
        let node = __list_imp_fa9e::__create_node_0c72(
            this as *mut __list_imp_fa9e,
            std::ptr::null_mut::<__list_node_base_33ac>(),
            std::ptr::null_mut::<__list_node_base_33ac>(),
            __x,
        );
        let nl = __list_node_3656::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_c7b7 {
    pub unsafe fn __Cr_push_back_tuple_d73d_ref_489c9(this: *mut Self, __x: *const tuple_d73d) {
        let node = __list_imp_a91d::__create_node_2a02(
            this as *mut __list_imp_a91d,
            std::ptr::null_mut::<__list_node_base_7ef9>(),
            std::ptr::null_mut::<__list_node_base_7ef9>(),
            __x,
        );
        let nl = __list_node_ff9f::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_c801 {
    pub unsafe fn __Cr_push_back_tuple_f893_ref_ad69b(this: *mut Self, __x: *const tuple_f893) {
        let node = __list_imp_1b65::__create_node_62d8(
            this as *mut __list_imp_1b65,
            std::ptr::null_mut::<__list_node_base_a542>(),
            std::ptr::null_mut::<__list_node_base_a542>(),
            __x,
        );
        let nl = __list_node_6e62::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    pub unsafe fn __Cr_push_back_tuple_u8_ElementOfImplCorpusType_ref_24014(
        this: *mut Self,
        __x: *const tuple_u8_ElementOfImplCorpusType,
    ) {
        let node = __list_imp_03d3::__create_node_8efe(
            this as *mut __list_imp_03d3,
            std::ptr::null_mut::<__list_node_base_50e2>(),
            std::ptr::null_mut::<__list_node_base_50e2>(),
            __x,
        );
        let nl = __list_node_a585::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_24c3 {
    pub unsafe fn __Cr_push_back_variant_37e9_ref_87459(this: *mut Self, __x: *const variant_37e9) {
        let node = __list_imp_66a8::__create_node_96eb(
            this as *mut __list_imp_66a8,
            std::ptr::null_mut::<__list_node_base_3414>(),
            std::ptr::null_mut::<__list_node_base_3414>(),
            __x,
        );
        let nl = __list_node_cdb3::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_CopyableAny {
    pub unsafe fn __Cr_push_back_CopyableAny_ref_2204a(this: *mut Self, __x: *mut CopyableAny) {
        let node = __list_imp_CopyableAny_6082::__create_node_CopyableAny(
            this as *mut __list_imp_CopyableAny_6082,
            std::ptr::null_mut::<__list_node_base_CopyableAny_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_CopyableAny_void_ptr>(),
            __x,
        );
        let nl = __list_node_CopyableAny_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_ElementOfImplCorpusType {
    pub unsafe fn __Cr_push_back_ElementOfImplCorpusType_ref_12e5c(this: *mut Self, __x: *mut ElementOfImplCorpusType) {
        let node = __list_imp_e803::__create_node_ElementOfImplCorpusType(
            this as *mut __list_imp_e803,
            std::ptr::null_mut::<__list_node_base_ElementOfImplCorpusType_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_ElementOfImplCorpusType_void_ptr>(),
            __x,
        );
        let nl = __list_node_ElementOfImplCorpusType_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_i32 {
    pub unsafe fn __Cr_push_back_i32_ref_5a43b(this: *mut Self, __x: *mut i32) {
        let node = __list_imp_i32_allocator_i32::__create_node_i32(
            this as *mut __list_imp_i32_allocator_i32,
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            __x,
        );
        let nl = __list_node_i32_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_tuple_i8 {
    pub unsafe fn __Cr_push_back_tuple_i8_ref_eef03(this: *mut Self, __x: *mut tuple_i8) {
        let node = __list_imp_tuple_i8_allocator_tuple_i8::__create_node_tuple_i8(
            this as *mut __list_imp_tuple_i8_allocator_tuple_i8,
            std::ptr::null_mut::<__list_node_base_tuple_i8_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_tuple_i8_void_ptr>(),
            __x,
        );
        let nl = __list_node_tuple_i8_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_db77 {
    pub unsafe fn __Cr_push_back_tuple_59c5_ref_523da(this: *mut Self, __x: *mut tuple_59c5) {
        let node = __list_imp_db33::__create_node_ea5b(
            this as *mut __list_imp_db33,
            std::ptr::null_mut::<__list_node_base_091d>(),
            std::ptr::null_mut::<__list_node_base_091d>(),
            __x,
        );
        let nl = __list_node_6b16::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    pub unsafe fn __Cr_push_back_tuple_ElementOfImplCorpusType_u8_ref_e31a8(
        this: *mut Self,
        __x: *mut tuple_ElementOfImplCorpusType_u8,
    ) {
        let node = __list_imp_855a::__create_node_tuple_ElementOfImplCorpusType_u8(
            this as *mut __list_imp_855a,
            std::ptr::null_mut::<__list_node_base_d25b>(),
            std::ptr::null_mut::<__list_node_base_d25b>(),
            __x,
        );
        let nl = __list_node_ba5d::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_6dd3 {
    pub unsafe fn __Cr_push_back_tuple_5bd2_ref_8a91f(this: *mut Self, __x: *mut tuple_5bd2) {
        let node = __list_imp_1810::__create_node_db0b(
            this as *mut __list_imp_1810,
            std::ptr::null_mut::<__list_node_base_3c03>(),
            std::ptr::null_mut::<__list_node_base_3c03>(),
            __x,
        );
        let nl = __list_node_4eab::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_tuple_string_CopyableAny {
    pub unsafe fn __Cr_push_back_tuple_string_CopyableAny_ref_c2223(
        this: *mut Self,
        __x: *mut tuple_string_CopyableAny,
    ) {
        let node = __list_imp_0235::__create_node_tuple_string_CopyableAny(
            this as *mut __list_imp_0235,
            std::ptr::null_mut::<__list_node_base_9588>(),
            std::ptr::null_mut::<__list_node_base_9588>(),
            __x,
        );
        let nl = __list_node_df83::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_ff33 {
    pub unsafe fn __Cr_push_back_tuple_e895_ref_37baa(this: *mut Self, __x: *mut tuple_e895) {
        let node = __list_imp_1336::__create_node_f648(
            this as *mut __list_imp_1336,
            std::ptr::null_mut::<__list_node_base_2b2d>(),
            std::ptr::null_mut::<__list_node_base_2b2d>(),
            __x,
        );
        let nl = __list_node_3af6::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_98dd {
    pub unsafe fn __Cr_push_back_tuple_8365_ref_ea212(this: *mut Self, __x: *mut tuple_8365) {
        let node = __list_imp_fa9e::__create_node_fb78(
            this as *mut __list_imp_fa9e,
            std::ptr::null_mut::<__list_node_base_33ac>(),
            std::ptr::null_mut::<__list_node_base_33ac>(),
            __x,
        );
        let nl = __list_node_3656::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_c7b7 {
    pub unsafe fn __Cr_push_back_tuple_d73d_ref_b6a3e(this: *mut Self, __x: *mut tuple_d73d) {
        let node = __list_imp_a91d::__create_node_aeb8(
            this as *mut __list_imp_a91d,
            std::ptr::null_mut::<__list_node_base_7ef9>(),
            std::ptr::null_mut::<__list_node_base_7ef9>(),
            __x,
        );
        let nl = __list_node_ff9f::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_c801 {
    pub unsafe fn __Cr_push_back_tuple_f893_ref_3273e(this: *mut Self, __x: *mut tuple_f893) {
        let node = __list_imp_1b65::__create_node_f914(
            this as *mut __list_imp_1b65,
            std::ptr::null_mut::<__list_node_base_a542>(),
            std::ptr::null_mut::<__list_node_base_a542>(),
            __x,
        );
        let nl = __list_node_6e62::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    pub unsafe fn __Cr_push_back_tuple_u8_ElementOfImplCorpusType_ref_92ab6(
        this: *mut Self,
        __x: *mut tuple_u8_ElementOfImplCorpusType,
    ) {
        let node = __list_imp_03d3::__create_node_tuple_u8_ElementOfImplCorpusType(
            this as *mut __list_imp_03d3,
            std::ptr::null_mut::<__list_node_base_50e2>(),
            std::ptr::null_mut::<__list_node_base_50e2>(),
            __x,
        );
        let nl = __list_node_a585::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_24c3 {
    pub unsafe fn __Cr_push_back_variant_37e9_ref_42c35(this: *mut Self, __x: *mut variant_37e9) {
        let node = __list_imp_66a8::__create_node_8f5f(
            this as *mut __list_imp_66a8,
            std::ptr::null_mut::<__list_node_base_3414>(),
            std::ptr::null_mut::<__list_node_base_3414>(),
            __x,
        );
        let nl = __list_node_cdb3::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_usize_StrongRootAllocator_usize {
    pub unsafe fn push_back(this: *mut Self, __x: *mut usize) {
        let node = __list_imp_usize_StrongRootAllocator_usize::__create_node_usize(
            this as *mut __list_imp_usize_StrongRootAllocator_usize,
            std::ptr::null_mut::<__list_node_base_usize_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_usize_void_ptr>(),
            __x,
        );
        let nl = __list_node_usize_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_pair_unique_ptr_Task_TimeTicks {
    pub unsafe fn emplace_back_unique_ptr_Task_TimeTicks(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_Task_abff1,
        __args_2: *mut TimeTicks,
    ) -> *mut pair_unique_ptr_Task_TimeTicks {
        let node = __list_imp_3610::__create_node_unique_ptr_Task_TimeTicks(
            this as *mut __list_imp_3610,
            std::ptr::null_mut::<__list_node_base_d8c2>(),
            std::ptr::null_mut::<__list_node_base_d8c2>(),
            __args,
            __args_2,
        );
        let nl = __list_node_261e::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_261e::__get_value(node)
    }
}

impl list_JumpTablePatcher {
    pub unsafe fn emplace_back_Isolate_ptr_7b2c(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut usize,
        __args_3: *mut i32,
        __args_4: *mut usize,
        __args_5: *mut usize,
        __args_6: *mut *mut Mutex,
    ) -> *mut JumpTablePatcher {
        let node = __list_imp_JumpTablePatcher_cbab::__create_node_Isolate_ptr_a89d(
            this as *mut __list_imp_JumpTablePatcher_cbab,
            std::ptr::null_mut::<__list_node_base_JumpTablePatcher_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_JumpTablePatcher_void_ptr>(),
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        let nl = __list_node_JumpTablePatcher_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_JumpTablePatcher_void_ptr::__get_value(node)
    }
}

impl list_JumpTableRunner {
    pub unsafe fn emplace_back_Isolate_ptr_usize_i32_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut usize,
        __args_3: *mut i32,
    ) -> *mut JumpTableRunner {
        let node = __list_imp_JumpTableRunner_d294::__create_node_Isolate_ptr_usize_i32_ref(
            this as *mut __list_imp_JumpTableRunner_d294,
            std::ptr::null_mut::<__list_node_base_JumpTableRunner_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_JumpTableRunner_void_ptr>(),
            __args,
            __args_2,
            __args_3,
        );
        let nl = __list_node_JumpTableRunner_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_JumpTableRunner_void_ptr::__get_value(node)
    }
}

impl list_ThreadWithNewIsolate {
    pub unsafe fn __Cr_emplace_back_Lambda_Lambda_ref_1357_9582a(
        this: *mut Self,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    ) -> *mut ThreadWithNewIsolate {
        let node = __list_imp_6d90::__Cr___create_node_Lambda___list_node_base_ThreadWithNewIsolate_void_ptr__b6e66(
            this as *mut __list_imp_6d90,
            std::ptr::null_mut::<__list_node_base_ThreadWithNewIsolate_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_ThreadWithNewIsolate_void_ptr>(),
            __args,
        );
        let nl = __list_node_ThreadWithNewIsolate_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_ThreadWithNewIsolate_void_ptr::__get_value(node)
    }

    pub unsafe fn __Cr_emplace_back_Lambda_Lambda_ref_1357_7e942(
        this: *mut Self,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
    ) -> *mut ThreadWithNewIsolate {
        let node = __list_imp_6d90::__Cr___create_node_Lambda___list_node_base_ThreadWithNewIsolate_void_ptr__a3602(
            this as *mut __list_imp_6d90,
            std::ptr::null_mut::<__list_node_base_ThreadWithNewIsolate_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_ThreadWithNewIsolate_void_ptr>(),
            __args,
        );
        let nl = __list_node_ThreadWithNewIsolate_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_ThreadWithNewIsolate_void_ptr::__get_value(node)
    }
}

impl list_CopyableAny {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_CopyableAny_void_ptr,
        __x: *mut CopyableAny,
    ) -> __list_iterator_CopyableAny_void_ptr {
        let node = __list_imp_CopyableAny_6082::__create_node_CopyableAny(
            this as *mut __list_imp_CopyableAny_6082,
            std::ptr::null_mut::<__list_node_base_CopyableAny_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_CopyableAny_void_ptr>(),
            __x,
        );
        let nl = __list_node_CopyableAny_void_ptr::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_CopyableAny_void_ptr::new(nl)
    }
}

impl list_ElementOfImplCorpusType {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_ElementOfImplCorpusType_void_ptr,
        __x: *mut ElementOfImplCorpusType,
    ) -> __list_iterator_ElementOfImplCorpusType_void_ptr {
        let node = __list_imp_e803::__create_node_ElementOfImplCorpusType(
            this as *mut __list_imp_e803,
            std::ptr::null_mut::<__list_node_base_ElementOfImplCorpusType_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_ElementOfImplCorpusType_void_ptr>(),
            __x,
        );
        let nl = __list_node_ElementOfImplCorpusType_void_ptr::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_ElementOfImplCorpusType_void_ptr::new(nl)
    }
}

impl list_i32 {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_i32_void_ptr,
        __x: *mut i32,
    ) -> __list_iterator_i32_void_ptr {
        let node = __list_imp_i32_allocator_i32::__create_node_i32(
            this as *mut __list_imp_i32_allocator_i32,
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_i32_void_ptr>(),
            __x,
        );
        let nl = __list_node_i32_void_ptr::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_i32_void_ptr::new(nl)
    }
}

impl list_tuple_i8 {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_tuple_i8_void_ptr,
        __x: *mut tuple_i8,
    ) -> __list_iterator_tuple_i8_void_ptr {
        let node = __list_imp_tuple_i8_allocator_tuple_i8::__create_node_tuple_i8(
            this as *mut __list_imp_tuple_i8_allocator_tuple_i8,
            std::ptr::null_mut::<__list_node_base_tuple_i8_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_tuple_i8_void_ptr>(),
            __x,
        );
        let nl = __list_node_tuple_i8_void_ptr::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_tuple_i8_void_ptr::new(nl)
    }
}

impl list_db77 {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_c263,
        __x: *mut tuple_59c5,
    ) -> __list_iterator_e52d {
        let node = __list_imp_db33::__create_node_ea5b(
            this as *mut __list_imp_db33,
            std::ptr::null_mut::<__list_node_base_091d>(),
            std::ptr::null_mut::<__list_node_base_091d>(),
            __x,
        );
        let nl = __list_node_6b16::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_e52d::new(nl)
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_23ee,
        __x: *mut tuple_ElementOfImplCorpusType_u8,
    ) -> __list_iterator_199d {
        let node = __list_imp_855a::__create_node_tuple_ElementOfImplCorpusType_u8(
            this as *mut __list_imp_855a,
            std::ptr::null_mut::<__list_node_base_d25b>(),
            std::ptr::null_mut::<__list_node_base_d25b>(),
            __x,
        );
        let nl = __list_node_ba5d::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_199d::new(nl)
    }
}

impl list_6dd3 {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_1e47,
        __x: *mut tuple_5bd2,
    ) -> __list_iterator_cbf7 {
        let node = __list_imp_1810::__create_node_db0b(
            this as *mut __list_imp_1810,
            std::ptr::null_mut::<__list_node_base_3c03>(),
            std::ptr::null_mut::<__list_node_base_3c03>(),
            __x,
        );
        let nl = __list_node_4eab::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_cbf7::new(nl)
    }
}

impl list_tuple_string_CopyableAny {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_86c4,
        __x: *mut tuple_string_CopyableAny,
    ) -> __list_iterator_fa09 {
        let node = __list_imp_0235::__create_node_tuple_string_CopyableAny(
            this as *mut __list_imp_0235,
            std::ptr::null_mut::<__list_node_base_9588>(),
            std::ptr::null_mut::<__list_node_base_9588>(),
            __x,
        );
        let nl = __list_node_df83::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_fa09::new(nl)
    }
}

impl list_ff33 {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_c0c8,
        __x: *mut tuple_e895,
    ) -> __list_iterator_0a15 {
        let node = __list_imp_1336::__create_node_f648(
            this as *mut __list_imp_1336,
            std::ptr::null_mut::<__list_node_base_2b2d>(),
            std::ptr::null_mut::<__list_node_base_2b2d>(),
            __x,
        );
        let nl = __list_node_3af6::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_0a15::new(nl)
    }
}

impl list_98dd {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_f3ad,
        __x: *mut tuple_8365,
    ) -> __list_iterator_2401 {
        let node = __list_imp_fa9e::__create_node_fb78(
            this as *mut __list_imp_fa9e,
            std::ptr::null_mut::<__list_node_base_33ac>(),
            std::ptr::null_mut::<__list_node_base_33ac>(),
            __x,
        );
        let nl = __list_node_3656::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_2401::new(nl)
    }
}

impl list_c7b7 {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_f75f,
        __x: *mut tuple_d73d,
    ) -> __list_iterator_8479 {
        let node = __list_imp_a91d::__create_node_aeb8(
            this as *mut __list_imp_a91d,
            std::ptr::null_mut::<__list_node_base_7ef9>(),
            std::ptr::null_mut::<__list_node_base_7ef9>(),
            __x,
        );
        let nl = __list_node_ff9f::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_8479::new(nl)
    }
}

impl list_c801 {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_efa4,
        __x: *mut tuple_f893,
    ) -> __list_iterator_47e2 {
        let node = __list_imp_1b65::__create_node_f914(
            this as *mut __list_imp_1b65,
            std::ptr::null_mut::<__list_node_base_a542>(),
            std::ptr::null_mut::<__list_node_base_a542>(),
            __x,
        );
        let nl = __list_node_6e62::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_47e2::new(nl)
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_d148,
        __x: *mut tuple_u8_ElementOfImplCorpusType,
    ) -> __list_iterator_c9d6 {
        let node = __list_imp_03d3::__create_node_tuple_u8_ElementOfImplCorpusType(
            this as *mut __list_imp_03d3,
            std::ptr::null_mut::<__list_node_base_50e2>(),
            std::ptr::null_mut::<__list_node_base_50e2>(),
            __x,
        );
        let nl = __list_node_a585::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_c9d6::new(nl)
    }
}

impl list_24c3 {
    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator_5fba,
        __x: *mut variant_37e9,
    ) -> __list_iterator_f661 {
        let node = __list_imp_66a8::__create_node_8f5f(
            this as *mut __list_imp_66a8,
            std::ptr::null_mut::<__list_node_base_3414>(),
            std::ptr::null_mut::<__list_node_base_3414>(),
            __x,
        );
        let nl = __list_node_cdb3::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator_f661::new(nl)
    }
}

impl list_CopyableAny {
    pub unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator_CopyableAny_void_ptr,
    ) -> __list_iterator_CopyableAny_void_ptr {
        rt::check!(op_ne___list_const_iterator_CopyableAny_void_ptr_ref(__p, __list_const_iterator_CopyableAny_void_ptr::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_CopyableAny_6082::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_CopyableAny_6082::__delete_node(
            this as *mut __list_imp_CopyableAny_6082,
            __list_node_base_CopyableAny_void_ptr::__as_node(n),
        );
        __list_iterator_CopyableAny_void_ptr::new(r)
    }
}

impl list_ElementOfImplCorpusType {
    pub unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator_ElementOfImplCorpusType_void_ptr,
    ) -> __list_iterator_ElementOfImplCorpusType_void_ptr {
        rt::check!(op_ne___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref(__p, __list_const_iterator_ElementOfImplCorpusType_void_ptr::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_e803::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_e803::__delete_node(
            this as *mut __list_imp_e803,
            __list_node_base_ElementOfImplCorpusType_void_ptr::__as_node(n),
        );
        __list_iterator_ElementOfImplCorpusType_void_ptr::new(r)
    }
}

impl list_i32 {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_i32_void_ptr) -> __list_iterator_i32_void_ptr {
        rt::check!(op_ne___list_const_iterator_i32_void_ptr_ref(__p, __list_const_iterator_i32_void_ptr::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_i32_allocator_i32::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_i32_allocator_i32::__delete_node(
            this as *mut __list_imp_i32_allocator_i32,
            __list_node_base_i32_void_ptr::__as_node(n),
        );
        __list_iterator_i32_void_ptr::new(r)
    }
}

impl list_pair_unique_ptr_Task_TimeTicks {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_ae61) -> __list_iterator_d5db {
        rt::check!(op_ne___list_const_iterator_ae61_ref(__p, __list_const_iterator_ae61::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_3610::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_3610::__delete_node(this as *mut __list_imp_3610, __list_node_base_d8c2::__as_node(n));
        __list_iterator_d5db::new(r)
    }
}

impl list_tuple_i8 {
    pub unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator_tuple_i8_void_ptr,
    ) -> __list_iterator_tuple_i8_void_ptr {
        rt::check!(op_ne___list_const_iterator_tuple_i8_void_ptr_ref(__p, __list_const_iterator_tuple_i8_void_ptr::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_tuple_i8_allocator_tuple_i8::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_tuple_i8_allocator_tuple_i8::__delete_node(
            this as *mut __list_imp_tuple_i8_allocator_tuple_i8,
            __list_node_base_tuple_i8_void_ptr::__as_node(n),
        );
        __list_iterator_tuple_i8_void_ptr::new(r)
    }
}

impl list_db77 {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_c263) -> __list_iterator_e52d {
        rt::check!(op_ne___list_const_iterator_c263_ref(__p, __list_const_iterator_c263::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_db33::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_db33::__delete_node(this as *mut __list_imp_db33, __list_node_base_091d::__as_node(n));
        __list_iterator_e52d::new(r)
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_23ee) -> __list_iterator_199d {
        rt::check!(op_ne___list_const_iterator_23ee_ref(__p, __list_const_iterator_23ee::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_855a::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_855a::__delete_node(this as *mut __list_imp_855a, __list_node_base_d25b::__as_node(n));
        __list_iterator_199d::new(r)
    }
}

impl list_6dd3 {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_1e47) -> __list_iterator_cbf7 {
        rt::check!(op_ne___list_const_iterator_1e47_ref(__p, __list_const_iterator_1e47::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_1810::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_1810::__delete_node(this as *mut __list_imp_1810, __list_node_base_3c03::__as_node(n));
        __list_iterator_cbf7::new(r)
    }
}

impl list_tuple_string_CopyableAny {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_86c4) -> __list_iterator_fa09 {
        rt::check!(op_ne___list_const_iterator_86c4_ref(__p, __list_const_iterator_86c4::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_0235::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_0235::__delete_node(this as *mut __list_imp_0235, __list_node_base_9588::__as_node(n));
        __list_iterator_fa09::new(r)
    }
}

impl list_ff33 {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_c0c8) -> __list_iterator_0a15 {
        rt::check!(op_ne___list_const_iterator_c0c8_ref(__p, __list_const_iterator_c0c8::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_1336::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_1336::__delete_node(this as *mut __list_imp_1336, __list_node_base_2b2d::__as_node(n));
        __list_iterator_0a15::new(r)
    }
}

impl list_98dd {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_f3ad) -> __list_iterator_2401 {
        rt::check!(op_ne___list_const_iterator_f3ad_ref(__p, __list_const_iterator_f3ad::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_fa9e::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_fa9e::__delete_node(this as *mut __list_imp_fa9e, __list_node_base_33ac::__as_node(n));
        __list_iterator_2401::new(r)
    }
}

impl list_c7b7 {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_f75f) -> __list_iterator_8479 {
        rt::check!(op_ne___list_const_iterator_f75f_ref(__p, __list_const_iterator_f75f::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_a91d::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_a91d::__delete_node(this as *mut __list_imp_a91d, __list_node_base_7ef9::__as_node(n));
        __list_iterator_8479::new(r)
    }
}

impl list_c801 {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_efa4) -> __list_iterator_47e2 {
        rt::check!(op_ne___list_const_iterator_efa4_ref(__p, __list_const_iterator_efa4::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_1b65::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_1b65::__delete_node(this as *mut __list_imp_1b65, __list_node_base_a542::__as_node(n));
        __list_iterator_47e2::new(r)
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_d148) -> __list_iterator_c9d6 {
        rt::check!(op_ne___list_const_iterator_d148_ref(__p, __list_const_iterator_d148::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_03d3::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_03d3::__delete_node(this as *mut __list_imp_03d3, __list_node_base_50e2::__as_node(n));
        __list_iterator_c9d6::new(r)
    }
}

impl list_24c3 {
    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator_5fba) -> __list_iterator_f661 {
        rt::check!(op_ne___list_const_iterator_5fba_ref(__p, __list_const_iterator_5fba::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_66a8::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_66a8::__delete_node(this as *mut __list_imp_66a8, __list_node_base_3414::__as_node(n));
        __list_iterator_f661::new(r)
    }
}

impl list_CopyableAny {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_CopyableAny_void_ptr, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_CopyableAny_6082::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_ElementOfImplCorpusType {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_ElementOfImplCorpusType_void_ptr, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_e803::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_i32 {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_i32_void_ptr, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_i32_allocator_i32::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_tuple_i8 {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_tuple_i8_void_ptr, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_tuple_i8_allocator_tuple_i8::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_db77 {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_c263, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_db33::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_tuple_ElementOfImplCorpusType_u8 {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_23ee, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_855a::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_6dd3 {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_1e47, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_1810::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_tuple_string_CopyableAny {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_86c4, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_0235::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_ff33 {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_c0c8, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_1336::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_98dd {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_f3ad, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_fa9e::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_c7b7 {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_f75f, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_a91d::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_c801 {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_efa4, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_1b65::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_tuple_u8_ElementOfImplCorpusType {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_d148, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_03d3::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_24c3 {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_5fba, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_66a8::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_i32 {
    pub unsafe fn splice___list_const_iterator_i32_void_ptr(
        this: *mut Self,
        __p: __list_const_iterator_i32_void_ptr,
        __c: *mut Self,
        __i: __list_const_iterator_i32_void_ptr,
    ) {
        if __p.__ptr_ != __i.__ptr_ && __p.__ptr_ != (*__i.__ptr_).__next_ {
            let f = __i.__ptr_;
            __list_imp_i32_allocator_i32::__unlink_nodes(f, f);
            Self::__link_nodes(__p.__ptr_, f, f);
            (*__c).base.__size_ = (*__c).base.__size_.wrapping_sub(1);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        }
    }
}

impl list_tuple_string_CopyableAny {
    pub unsafe fn splice___list_const_iterator_86c4(
        this: *mut Self,
        __p: __list_const_iterator_86c4,
        __c: *mut Self,
        __i: __list_const_iterator_86c4,
    ) {
        if __p.__ptr_ != __i.__ptr_ && __p.__ptr_ != (*__i.__ptr_).__next_ {
            let f = __i.__ptr_;
            __list_imp_0235::__unlink_nodes(f, f);
            Self::__link_nodes(__p.__ptr_, f, f);
            (*__c).base.__size_ = (*__c).base.__size_.wrapping_sub(1);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        }
    }
}
