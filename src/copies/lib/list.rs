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
use crate::lib::__memory::shared_ptr::shared_ptr_AsyncStackTrace;
use crate::lib::__type_traits::integral_constant::true_type;
use crate::src::compiler::control_equivalence::ControlEquivalence_Bracket;
use crate::src::copies::lib::__memory::allocation_guard::{
    __allocation_guard_13b1, __allocation_guard_1be3, __allocation_guard_1d64, __allocation_guard_2ab4,
    __allocation_guard_689d, __allocation_guard_74e3, __allocation_guard_752a, __allocation_guard_9bf3,
    __allocation_guard_e806,
};
use crate::src::copies::lib::__memory::allocator::{
    allocator_0473, allocator_8fdb, allocator___list_node_Request_void_ptr, allocator_c752,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_c78f_cc78f, allocator_traits_387d, allocator_traits_5855, allocator_traits_82b2,
    allocator_traits_a09d, allocator_traits_a5f4, allocator_traits_a74d, allocator_traits_b719, allocator_traits_ddb9,
};
use crate::src::copies::lib::__memory::construct_at::{
    __construct_at_2a18, __construct_at_37f2, __construct_at_6790, __construct_at_9480, __construct_at_998e,
    __construct_at_a615, __construct_at_c939, __construct_at_d3ad, __construct_at_e0c6,
    __destroy_at___list_node_BFEntry_void_ptr, __destroy_at___list_node_Request_void_ptr, __destroy_at_c266,
    __destroy_at_f27b,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    pointer_traits_1cae, pointer_traits_219a, pointer_traits_3236, pointer_traits_3ffd, pointer_traits_5ed9,
    pointer_traits_60bf, pointer_traits_63fb, pointer_traits_81e6, pointer_traits_8c49, pointer_traits_8c62,
    pointer_traits_9b51, pointer_traits_Bracket_ptr, pointer_traits___list_node_BFEntry_void_ptr_ptr,
    pointer_traits___list_node_Bracket_void_ptr_ptr, pointer_traits___list_node_Request_void_ptr_ptr,
    pointer_traits___list_node_u32_void_ptr_ptr, pointer_traits_b387, pointer_traits_ed4a, pointer_traits_effe,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_BasicBlockProfilerData;
use crate::src::copies::lib::__vector::vector::vector_Value;
use crate::src::heap::memory_measurement::MemoryMeasurement_Request;
use crate::src::interpreter::bytecode_label::BytecodeLabel;
use crate::src::regexp::experimental::experimental_compiler::FilterGroupsCompileVisitor_BFEntry;
use crate::src::regexp::regexp_ast::{Capture, Lookaround, Quantifier};
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::zone::zone_allocator::{
    ZoneAllocator_038c, ZoneAllocator_4b8b, ZoneAllocator_BFEntry, ZoneAllocator_Bracket, ZoneAllocator_BytecodeLabel,
    ZoneAllocator_Lookaround_ptr, ZoneAllocator___list_node_BFEntry_void_ptr,
    ZoneAllocator___list_node_Bracket_void_ptr, ZoneAllocator___list_node_u32_void_ptr, ZoneAllocator_u32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_4327 {
    pub __prev_: *mut __list_node_base_4327,
    pub __next_: *mut __list_node_base_4327,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_75da {
    pub __prev_: *mut __list_node_base_75da,
    pub __next_: *mut __list_node_base_75da,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_u32_void_ptr {
    pub __prev_: *mut __list_node_base_u32_void_ptr,
    pub __next_: *mut __list_node_base_u32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_Request_void_ptr {
    pub __prev_: *mut __list_node_base_Request_void_ptr,
    pub __next_: *mut __list_node_base_Request_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_Bracket_void_ptr {
    pub __prev_: *mut __list_node_base_Bracket_void_ptr,
    pub __next_: *mut __list_node_base_Bracket_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_BytecodeLabel_void_ptr {
    pub __prev_: *mut __list_node_base_BytecodeLabel_void_ptr,
    pub __next_: *mut __list_node_base_BytecodeLabel_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_BFEntry_void_ptr {
    pub __prev_: *mut __list_node_base_BFEntry_void_ptr,
    pub __next_: *mut __list_node_base_BFEntry_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_Lookaround_ptr_void_ptr {
    pub __prev_: *mut __list_node_base_Lookaround_ptr_void_ptr,
    pub __next_: *mut __list_node_base_Lookaround_ptr_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_EntryBuilder_void_ptr {
    pub __prev_: *mut __list_node_base_EntryBuilder_void_ptr,
    pub __next_: *mut __list_node_base_EntryBuilder_void_ptr,
}

impl __list_node_base_4327 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_75da {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_u32_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_Request_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_Bracket_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_Lookaround_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_4327 {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_75da {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_u32_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_Request_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_Bracket_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_Lookaround_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_4327 {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_8c49::pointer_to(this) }
}

impl __list_node_base_75da {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_63fb::pointer_to(this) }
}

impl __list_node_base_u32_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_3236::pointer_to(this) }
}

impl __list_node_base_Request_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_1cae::pointer_to(this) }
}

impl __list_node_base_Bracket_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_3ffd::pointer_to(this) }
}

impl __list_node_base_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_5ed9::pointer_to(this) }
}

impl __list_node_base_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_81e6::pointer_to(this) }
}

impl __list_node_base_Lookaround_ptr_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_60bf::pointer_to(this) }
}

impl __list_node_base_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_219a::pointer_to(this) }
}

impl __list_node_base_4327 {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_d1f4 {
        pointer_traits_ed4a::pointer_to(this as *mut __list_node_d1f4)
    }
}

impl __list_node_base_75da {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_2e71 {
        pointer_traits_effe::pointer_to(this as *mut __list_node_2e71)
    }
}

impl __list_node_base_u32_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_u32_void_ptr {
        pointer_traits___list_node_u32_void_ptr_ptr::pointer_to(this as *mut __list_node_u32_void_ptr)
    }
}

impl __list_node_base_Request_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_Request_void_ptr {
        pointer_traits___list_node_Request_void_ptr_ptr::pointer_to(this as *mut __list_node_Request_void_ptr)
    }
}

impl __list_node_base_Bracket_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_Bracket_void_ptr {
        pointer_traits___list_node_Bracket_void_ptr_ptr::pointer_to(this as *mut __list_node_Bracket_void_ptr)
    }
}

impl __list_node_base_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_BytecodeLabel_void_ptr {
        pointer_traits_b387::pointer_to(this as *mut __list_node_BytecodeLabel_void_ptr)
    }
}

impl __list_node_base_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_BFEntry_void_ptr {
        pointer_traits___list_node_BFEntry_void_ptr_ptr::pointer_to(this as *mut __list_node_BFEntry_void_ptr)
    }
}

impl __list_node_base_Lookaround_ptr_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_Lookaround_ptr_void_ptr {
        pointer_traits_9b51::pointer_to(this as *mut __list_node_Lookaround_ptr_void_ptr)
    }
}

impl __list_node_base_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_EntryBuilder_void_ptr {
        pointer_traits_8c62::pointer_to(this as *mut __list_node_EntryBuilder_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_d1f4 {
    pub base: __list_node_base_4327,
    pub __value_: shared_ptr_AsyncStackTrace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_2e71 {
    pub base: __list_node_base_75da,
    pub __value_: unique_ptr_BasicBlockProfilerData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_u32_void_ptr {
    pub base: __list_node_base_u32_void_ptr,
    pub __value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_Request_void_ptr {
    pub base: __list_node_base_Request_void_ptr,
    pub __value_: MemoryMeasurement_Request,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_Bracket_void_ptr {
    pub base: __list_node_base_Bracket_void_ptr,
    pub __value_: ControlEquivalence_Bracket,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_BytecodeLabel_void_ptr {
    pub base: __list_node_base_BytecodeLabel_void_ptr,
    pub __value_: BytecodeLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_BFEntry_void_ptr {
    pub base: __list_node_base_BFEntry_void_ptr,
    pub __value_: FilterGroupsCompileVisitor_BFEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_Lookaround_ptr_void_ptr {
    pub base: __list_node_base_Lookaround_ptr_void_ptr,
    pub __value_: *mut Lookaround,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_EntryBuilder_void_ptr {
    pub base: __list_node_base_EntryBuilder_void_ptr,
    pub __value_: DebugSideTableBuilder_EntryBuilder,
}

impl __list_node_d1f4 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut shared_ptr_AsyncStackTrace { &raw mut (*this).__value_ }
}

impl __list_node_2e71 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut unique_ptr_BasicBlockProfilerData { &raw mut (*this).__value_ }
}

impl __list_node_u32_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut u32 { &raw mut (*this).__value_ }
}

impl __list_node_Request_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut MemoryMeasurement_Request { &raw mut (*this).__value_ }
}

impl __list_node_Bracket_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut ControlEquivalence_Bracket { &raw mut (*this).__value_ }
}

impl __list_node_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut BytecodeLabel { &raw mut (*this).__value_ }
}

impl __list_node_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut FilterGroupsCompileVisitor_BFEntry { &raw mut (*this).__value_ }
}

impl __list_node_Lookaround_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut Lookaround { &raw mut (*this).__value_ }
}

impl __list_node_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut DebugSideTableBuilder_EntryBuilder { &raw mut (*this).__value_ }
}

impl __list_node_d1f4 {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_4327, __next: *mut __list_node_base_4327) -> Self {
        Self { base: __list_node_base_4327::new(__prev, __next), __value_: rt::room!(shared_ptr_AsyncStackTrace) }
    }
}

impl __list_node_2e71 {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_75da, __next: *mut __list_node_base_75da) -> Self {
        Self {
            base: __list_node_base_75da::new(__prev, __next),
            __value_: rt::room!(unique_ptr_BasicBlockProfilerData),
        }
    }
}

impl __list_node_u32_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base_u32_void_ptr, __next: *mut __list_node_base_u32_void_ptr) -> Self {
        Self { base: __list_node_base_u32_void_ptr::new(__prev, __next), __value_: 0 }
    }
}

impl __list_node_Request_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_Request_void_ptr,
        __next: *mut __list_node_base_Request_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_Request_void_ptr::new(__prev, __next),
            __value_: rt::room!(MemoryMeasurement_Request),
        }
    }
}

impl __list_node_Bracket_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_Bracket_void_ptr,
        __next: *mut __list_node_base_Bracket_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_Bracket_void_ptr::new(__prev, __next),
            __value_: rt::room!(ControlEquivalence_Bracket),
        }
    }
}

impl __list_node_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_BytecodeLabel_void_ptr,
        __next: *mut __list_node_base_BytecodeLabel_void_ptr,
    ) -> Self {
        Self { base: __list_node_base_BytecodeLabel_void_ptr::new(__prev, __next), __value_: rt::room!(BytecodeLabel) }
    }
}

impl __list_node_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_BFEntry_void_ptr,
        __next: *mut __list_node_base_BFEntry_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_BFEntry_void_ptr::new(__prev, __next),
            __value_: rt::room!(FilterGroupsCompileVisitor_BFEntry),
        }
    }
}

impl __list_node_Lookaround_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_Lookaround_ptr_void_ptr,
        __next: *mut __list_node_base_Lookaround_ptr_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_Lookaround_ptr_void_ptr::new(__prev, __next),
            __value_: std::ptr::null_mut::<Lookaround>(),
        }
    }
}

impl __list_node_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_EntryBuilder_void_ptr,
        __next: *mut __list_node_base_EntryBuilder_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_EntryBuilder_void_ptr::new(__prev, __next),
            __value_: rt::room!(DebugSideTableBuilder_EntryBuilder),
        }
    }
}

impl __list_node_d1f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_Request_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_d1f4 {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_4327 {
        pointer_traits_8c49::pointer_to(this as *mut __list_node_base_4327)
    }
}

impl __list_node_2e71 {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_75da {
        pointer_traits_63fb::pointer_to(this as *mut __list_node_base_75da)
    }
}

impl __list_node_u32_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_u32_void_ptr {
        pointer_traits_3236::pointer_to(this as *mut __list_node_base_u32_void_ptr)
    }
}

impl __list_node_Request_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_Request_void_ptr {
        pointer_traits_1cae::pointer_to(this as *mut __list_node_base_Request_void_ptr)
    }
}

impl __list_node_Bracket_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_Bracket_void_ptr {
        pointer_traits_3ffd::pointer_to(this as *mut __list_node_base_Bracket_void_ptr)
    }
}

impl __list_node_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_BytecodeLabel_void_ptr {
        pointer_traits_5ed9::pointer_to(this as *mut __list_node_base_BytecodeLabel_void_ptr)
    }
}

impl __list_node_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_BFEntry_void_ptr {
        pointer_traits_81e6::pointer_to(this as *mut __list_node_base_BFEntry_void_ptr)
    }
}

impl __list_node_Lookaround_ptr_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_Lookaround_ptr_void_ptr {
        pointer_traits_60bf::pointer_to(this as *mut __list_node_base_Lookaround_ptr_void_ptr)
    }
}

impl __list_node_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_EntryBuilder_void_ptr {
        pointer_traits_219a::pointer_to(this as *mut __list_node_base_EntryBuilder_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_0371 {
    pub __ptr_: *mut __list_node_base_75da,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_u32_void_ptr {
    pub __ptr_: *mut __list_node_base_u32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_Request_void_ptr {
    pub __ptr_: *mut __list_node_base_Request_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_Bracket_void_ptr {
    pub __ptr_: *mut __list_node_base_Bracket_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_BytecodeLabel_void_ptr {
    pub __ptr_: *mut __list_node_base_BytecodeLabel_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_EntryBuilder_void_ptr {
    pub __ptr_: *mut __list_node_base_EntryBuilder_void_ptr,
}

impl __list_iterator_0371 {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_75da) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_u32_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_u32_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_Request_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_Request_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_Bracket_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_Bracket_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_BytecodeLabel_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_EntryBuilder_void_ptr) -> Self { Self { __ptr_: __p } }
}

impl __list_iterator_0371 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_BasicBlockProfilerData {
        __list_node_2e71::__get_value(__list_node_base_75da::__as_node(self.__ptr_))
    }
}

impl __list_iterator_u32_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut u32 {
        __list_node_u32_void_ptr::__get_value(__list_node_base_u32_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_iterator_Request_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut MemoryMeasurement_Request {
        __list_node_Request_void_ptr::__get_value(__list_node_base_Request_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_iterator_Bracket_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ControlEquivalence_Bracket {
        __list_node_Bracket_void_ptr::__get_value(__list_node_base_Bracket_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_iterator_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut BytecodeLabel {
        __list_node_BytecodeLabel_void_ptr::__get_value(__list_node_base_BytecodeLabel_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_iterator_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DebugSideTableBuilder_EntryBuilder {
        __list_node_EntryBuilder_void_ptr::__get_value(__list_node_base_EntryBuilder_void_ptr::__as_node(self.__ptr_))
    }
}

impl __list_iterator_Bracket_void_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ControlEquivalence_Bracket {
        pointer_traits_Bracket_ptr::pointer_to(__list_node_Bracket_void_ptr::__get_value(
            __list_node_base_Bracket_void_ptr::__as_node(self.__ptr_),
        ))
    }
}

impl __list_iterator_0371 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_u32_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_Request_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_Bracket_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_BytecodeLabel_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

impl __list_iterator_EntryBuilder_void_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___list_iterator_u32_void_ptr_ref(
    __x: __list_iterator_u32_void_ptr,
    __y: __list_iterator_u32_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_BytecodeLabel_void_ptr_ref(
    __x: __list_iterator_BytecodeLabel_void_ptr,
    __y: __list_iterator_BytecodeLabel_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __list_iterator_0371, __y: __list_iterator_0371) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_eq___list_iterator_Request_void_ptr_ref(
    __x: __list_iterator_Request_void_ptr,
    __y: __list_iterator_Request_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_Bracket_void_ptr_ref(
    __x: __list_iterator_Bracket_void_ptr,
    __y: __list_iterator_Bracket_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___list_iterator_EntryBuilder_void_ptr_ref(
    __x: __list_iterator_EntryBuilder_void_ptr,
    __y: __list_iterator_EntryBuilder_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___list_iterator_u32_void_ptr_ref(
    __x: __list_iterator_u32_void_ptr,
    __y: __list_iterator_u32_void_ptr,
) -> bool {
    !op_eq___list_iterator_u32_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_BytecodeLabel_void_ptr_ref(
    __x: __list_iterator_BytecodeLabel_void_ptr,
    __y: __list_iterator_BytecodeLabel_void_ptr,
) -> bool {
    !op_eq___list_iterator_BytecodeLabel_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __list_iterator_0371, __y: __list_iterator_0371) -> bool { !op_eq(__x, __y) }

#[inline]
pub unsafe fn op_ne___list_iterator_Request_void_ptr_ref(
    __x: __list_iterator_Request_void_ptr,
    __y: __list_iterator_Request_void_ptr,
) -> bool {
    !op_eq___list_iterator_Request_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_Bracket_void_ptr_ref(
    __x: __list_iterator_Bracket_void_ptr,
    __y: __list_iterator_Bracket_void_ptr,
) -> bool {
    !op_eq___list_iterator_Bracket_void_ptr_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___list_iterator_EntryBuilder_void_ptr_ref(
    __x: __list_iterator_EntryBuilder_void_ptr,
    __y: __list_iterator_EntryBuilder_void_ptr,
) -> bool {
    !op_eq___list_iterator_EntryBuilder_void_ptr_ref(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_Request_void_ptr {
    pub __ptr_: *mut __list_node_base_Request_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_Bracket_void_ptr {
    pub __ptr_: *mut __list_node_base_Bracket_void_ptr,
}

impl __list_const_iterator_Request_void_ptr {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_Request_void_ptr) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __list_const_iterator_Bracket_void_ptr {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_Bracket_void_ptr) -> Self { Self { __ptr_: __p.__ptr_ } }
}

#[inline]
pub unsafe fn op_eq___list_const_iterator_Bracket_void_ptr_ref(
    __x: __list_const_iterator_Bracket_void_ptr,
    __y: __list_const_iterator_Bracket_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___list_const_iterator_Bracket_void_ptr_ref(
    __x: __list_const_iterator_Bracket_void_ptr,
    __y: __list_const_iterator_Bracket_void_ptr,
) -> bool {
    !op_eq___list_const_iterator_Bracket_void_ptr_ref(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_ba95 {
    pub __end_: __list_node_base_4327,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_a14b {
    pub __end_: __list_node_base_75da,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_u32_ZoneAllocator_u32 {
    pub __end_: __list_node_base_u32_void_ptr,
    pub __size_: usize,
    pub __node_alloc_: ZoneAllocator___list_node_u32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_Request_allocator_Request {
    pub __end_: __list_node_base_Request_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_Bracket_ZoneAllocator_Bracket {
    pub __end_: __list_node_base_Bracket_void_ptr,
    pub __size_: usize,
    pub __node_alloc_: ZoneAllocator___list_node_Bracket_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_BytecodeLabel_94ee {
    pub __end_: __list_node_base_BytecodeLabel_void_ptr,
    pub __size_: usize,
    pub __node_alloc_: ZoneAllocator_038c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_BFEntry_ZoneAllocator_BFEntry {
    pub __end_: __list_node_base_BFEntry_void_ptr,
    pub __size_: usize,
    pub __node_alloc_: ZoneAllocator___list_node_BFEntry_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_Lookaround_ptr_f2d3 {
    pub __end_: __list_node_base_Lookaround_ptr_void_ptr,
    pub __size_: usize,
    pub __node_alloc_: ZoneAllocator_4b8b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_EntryBuilder_9422 {
    pub __end_: __list_node_base_EntryBuilder_void_ptr,
    pub __size_: usize,
}

impl __list_imp_ba95 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_4327 {
        pointer_traits_8c49::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_4327)
    }
}

impl __list_imp_a14b {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_75da {
        pointer_traits_63fb::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_75da)
    }
}

impl __list_imp_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_u32_void_ptr {
        pointer_traits_3236::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_u32_void_ptr)
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_Request_void_ptr {
        pointer_traits_1cae::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_Request_void_ptr)
    }
}

impl __list_imp_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_Bracket_void_ptr {
        pointer_traits_3ffd::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_Bracket_void_ptr)
    }
}

impl __list_imp_BytecodeLabel_94ee {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_BytecodeLabel_void_ptr {
        pointer_traits_5ed9::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_BytecodeLabel_void_ptr)
    }
}

impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_BFEntry_void_ptr {
        pointer_traits_81e6::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_BFEntry_void_ptr)
    }
}

impl __list_imp_Lookaround_ptr_f2d3 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_Lookaround_ptr_void_ptr {
        pointer_traits_60bf::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_Lookaround_ptr_void_ptr)
    }
}

impl __list_imp_EntryBuilder_9422 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_EntryBuilder_void_ptr {
        pointer_traits_219a::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_EntryBuilder_void_ptr)
    }
}

impl __list_imp_ba95 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_a14b {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_BytecodeLabel_94ee {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_Lookaround_ptr_f2d3 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_EntryBuilder_9422 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_a14b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_0371 { __list_iterator_0371::new((*this).__end_.__next_) }
}

impl __list_imp_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_u32_void_ptr {
        __list_iterator_u32_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_Request_void_ptr {
        __list_iterator_Request_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_Bracket_void_ptr {
        __list_iterator_Bracket_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_BytecodeLabel_94ee {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_BytecodeLabel_void_ptr {
        __list_iterator_BytecodeLabel_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_EntryBuilder_9422 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_EntryBuilder_void_ptr {
        __list_iterator_EntryBuilder_void_ptr::new((*this).__end_.__next_)
    }
}

impl __list_imp_a14b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_0371 { __list_iterator_0371::new(Self::__end_as_link(this)) }
}

impl __list_imp_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_u32_void_ptr {
        __list_iterator_u32_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_Request_void_ptr {
        __list_iterator_Request_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_Bracket_void_ptr {
        __list_iterator_Bracket_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_BytecodeLabel_94ee {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_BytecodeLabel_void_ptr {
        __list_iterator_BytecodeLabel_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_EntryBuilder_9422 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_EntryBuilder_void_ptr {
        __list_iterator_EntryBuilder_void_ptr::new(Self::__end_as_link(this))
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }
}

impl __list_imp_ba95 {
    #[inline]
    pub unsafe fn __create_node_shared_ptr_AsyncStackTrace(
        this: *mut Self,
        __prev: *mut __list_node_base_4327,
        __next: *mut __list_node_base_4327,
        __args: *mut shared_ptr_AsyncStackTrace,
    ) -> *mut __list_node_d1f4 {
        let mut guard = rt::room!(__allocation_guard_1be3);
        __allocation_guard_1be3::ctor_60b2(&raw mut guard, *(this as *mut allocator_0473), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_e0c6(__allocation_guard_1be3::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_ddb9::construct_0e6d(
            *(this as *mut allocator_0473),
            __list_node_d1f4::__get_value(__allocation_guard_1be3::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_1be3::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_a14b {
    #[inline]
    pub unsafe fn __create_node_3143(
        this: *mut Self,
        __prev: *mut __list_node_base_75da,
        __next: *mut __list_node_base_75da,
        __args: *mut unique_ptr_BasicBlockProfilerData,
    ) -> *mut __list_node_2e71 {
        let mut guard = rt::room!(__allocation_guard_1d64);
        __allocation_guard_1d64::ctor_edbf(&raw mut guard, *(this as *mut allocator_c752), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2a18(__allocation_guard_1d64::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_5855::construct_e077(
            *(this as *mut allocator_c752),
            __list_node_2e71::__get_value(__allocation_guard_1d64::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_1d64::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn __create_node_u32(
        this: *mut Self,
        __prev: *mut __list_node_base_u32_void_ptr,
        __next: *mut __list_node_base_u32_void_ptr,
        __args: *mut u32,
    ) -> *mut __list_node_u32_void_ptr {
        let mut guard = rt::room!(__allocation_guard_13b1);
        __allocation_guard_13b1::ctor_f3f9(&raw mut guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_6790(__allocation_guard_13b1::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a09d::construct_u32_u32_0(
            &raw mut (*this).__node_alloc_,
            __list_node_u32_void_ptr::__get_value(__allocation_guard_13b1::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_13b1::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn __create_node_Request(
        this: *mut Self,
        __prev: *mut __list_node_base_Request_void_ptr,
        __next: *mut __list_node_base_Request_void_ptr,
        __args: *mut MemoryMeasurement_Request,
    ) -> *mut __list_node_Request_void_ptr {
        let mut guard = rt::room!(__allocation_guard_e806);
        __allocation_guard_e806::ctor_5808(&raw mut guard, *(this as *mut allocator___list_node_Request_void_ptr), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_9480(__allocation_guard_e806::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_b719::construct_Request_Request_0(
            *(this as *mut allocator___list_node_Request_void_ptr),
            __list_node_Request_void_ptr::__get_value(__allocation_guard_e806::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_e806::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn __create_node_Bracket_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_Bracket_void_ptr,
        __next: *mut __list_node_base_Bracket_void_ptr,
        __args: *const ControlEquivalence_Bracket,
    ) -> *mut __list_node_Bracket_void_ptr {
        let mut guard = rt::room!(__allocation_guard_74e3);
        __allocation_guard_74e3::ctor_f549(&raw mut guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_c939(__allocation_guard_74e3::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        __Cr_allocator_traits_c78f_cc78f::construct_Bracket_Bracket_ref_0(
            &raw mut (*this).__node_alloc_,
            __list_node_Bracket_void_ptr::__get_value(__allocation_guard_74e3::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_74e3::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_BytecodeLabel_94ee {
    #[inline]
    pub unsafe fn __create_node_BytecodeLabel(
        this: *mut Self,
        __prev: *mut __list_node_base_BytecodeLabel_void_ptr,
        __next: *mut __list_node_base_BytecodeLabel_void_ptr,
        __args: *mut BytecodeLabel,
    ) -> *mut __list_node_BytecodeLabel_void_ptr {
        let mut guard = rt::room!(__allocation_guard_689d);
        __allocation_guard_689d::ctor_8c2f(&raw mut guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_a615(__allocation_guard_689d::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a74d::construct_BytecodeLabel_BytecodeLabel_0(
            &raw mut (*this).__node_alloc_,
            __list_node_BytecodeLabel_void_ptr::__get_value(__allocation_guard_689d::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_689d::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn __create_node_Capture_ptr_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_BFEntry_void_ptr,
        __next: *mut __list_node_base_BFEntry_void_ptr,
        __args: *mut *mut Capture,
    ) -> *mut __list_node_BFEntry_void_ptr {
        let mut guard = rt::room!(__allocation_guard_2ab4);
        __allocation_guard_2ab4::ctor_700d(&raw mut guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_d3ad(__allocation_guard_2ab4::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a5f4::construct_BFEntry_Capture_ptr_ref_0(
            &raw mut (*this).__node_alloc_,
            __list_node_BFEntry_void_ptr::__get_value(__allocation_guard_2ab4::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_2ab4::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_Lookaround_ptr_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_BFEntry_void_ptr,
        __next: *mut __list_node_base_BFEntry_void_ptr,
        __args: *mut *mut Lookaround,
    ) -> *mut __list_node_BFEntry_void_ptr {
        let mut guard = rt::room!(__allocation_guard_2ab4);
        __allocation_guard_2ab4::ctor_700d(&raw mut guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_d3ad(__allocation_guard_2ab4::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a5f4::construct_BFEntry_Lookaround_ptr_ref_0(
            &raw mut (*this).__node_alloc_,
            __list_node_BFEntry_void_ptr::__get_value(__allocation_guard_2ab4::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_2ab4::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __create_node_Quantifier_ptr_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_BFEntry_void_ptr,
        __next: *mut __list_node_base_BFEntry_void_ptr,
        __args: *mut *mut Quantifier,
    ) -> *mut __list_node_BFEntry_void_ptr {
        let mut guard = rt::room!(__allocation_guard_2ab4);
        __allocation_guard_2ab4::ctor_700d(&raw mut guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_d3ad(__allocation_guard_2ab4::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a5f4::construct_BFEntry_Quantifier_ptr_ref_0(
            &raw mut (*this).__node_alloc_,
            __list_node_BFEntry_void_ptr::__get_value(__allocation_guard_2ab4::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_2ab4::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_Lookaround_ptr_f2d3 {
    #[inline]
    pub unsafe fn __create_node_Lookaround_ptr_ref(
        this: *mut Self,
        __prev: *mut __list_node_base_Lookaround_ptr_void_ptr,
        __next: *mut __list_node_base_Lookaround_ptr_void_ptr,
        __args: *const *mut Lookaround,
    ) -> *mut __list_node_Lookaround_ptr_void_ptr {
        let mut guard = rt::room!(__allocation_guard_752a);
        __allocation_guard_752a::ctor_abf1(&raw mut guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_998e(__allocation_guard_752a::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_387d::construct_Lookaround_ptr_280b(
            &raw mut (*this).__node_alloc_,
            __list_node_Lookaround_ptr_void_ptr::__get_value(__allocation_guard_752a::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_752a::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_EntryBuilder_9422 {
    #[inline]
    pub unsafe fn __create_node_i32_ref_i32_vector_Value(
        this: *mut Self,
        __prev: *mut __list_node_base_EntryBuilder_void_ptr,
        __next: *mut __list_node_base_EntryBuilder_void_ptr,
        __args: *const i32,
        __args_4: *mut i32,
        __args_5: *mut vector_Value,
    ) -> *mut __list_node_EntryBuilder_void_ptr {
        let mut guard = rt::room!(__allocation_guard_9bf3);
        __allocation_guard_9bf3::ctor_e765(&raw mut guard, *(this as *mut allocator_8fdb), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_37f2(__allocation_guard_9bf3::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_82b2::construct_EntryBuilder_72ad(
            *(this as *mut allocator_8fdb),
            __list_node_EntryBuilder_void_ptr::__get_value(__allocation_guard_9bf3::__get(&raw const guard)),
            *__args,
            *__args_4,
            __args_5,
        );
        __allocation_guard_9bf3::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_ba95 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_d1f4) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_ddb9::destroy_shared_ptr_AsyncStackTrace_0(
            *(this as *mut allocator_0473),
            __list_node_d1f4::__get_value(__node),
        );
        __destroy_at_f27b(__node);
        allocator_traits_ddb9::deallocate(this as *mut allocator_0473, __node, 1);
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_Request_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_b719::destroy_Request_0(
            *(this as *mut allocator___list_node_Request_void_ptr),
            __list_node_Request_void_ptr::__get_value(__node),
        );
        __destroy_at___list_node_Request_void_ptr(__node);
        allocator_traits_b719::deallocate(this as *mut allocator___list_node_Request_void_ptr, __node, 1);
    }
}

impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_BFEntry_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        __destroy_at___list_node_BFEntry_void_ptr(__node);
    }
}

impl __list_imp_EntryBuilder_9422 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_EntryBuilder_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_82b2::destroy_EntryBuilder_0(
            *(this as *mut allocator_8fdb),
            __list_node_EntryBuilder_void_ptr::__get_value(__node),
        );
        __destroy_at_c266(__node);
        allocator_traits_82b2::deallocate(this as *mut allocator_8fdb, __node, 1);
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl __list_imp_ba95 {
    // Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_4327, __l: *mut __list_node_base_4327) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_u32_void_ptr, __l: *mut __list_node_base_u32_void_ptr) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_Request_void_ptr,
        __l: *mut __list_node_base_Request_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_Bracket_void_ptr,
        __l: *mut __list_node_base_Bracket_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_BytecodeLabel_94ee {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_BytecodeLabel_void_ptr,
        __l: *mut __list_node_base_BytecodeLabel_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_BFEntry_void_ptr,
        __l: *mut __list_node_base_BFEntry_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_Lookaround_ptr_f2d3 {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_Lookaround_ptr_void_ptr,
        __l: *mut __list_node_base_Lookaround_ptr_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_EntryBuilder_9422 {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_EntryBuilder_void_ptr,
        __l: *mut __list_node_base_EntryBuilder_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_ba95 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_4327::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_a14b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_75da::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_Request_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_EntryBuilder_9422 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_EntryBuilder_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_u32) {
        __list_node_base_u32_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        (*this).__node_alloc_ = ZoneAllocator___list_node_u32_void_ptr::new_u32(__a);
    }
}

impl __list_imp_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_Bracket) {
        __list_node_base_Bracket_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        (*this).__node_alloc_ = ZoneAllocator___list_node_Bracket_void_ptr::new_Bracket(__a);
    }
}

impl __list_imp_BytecodeLabel_94ee {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_BytecodeLabel) {
        __list_node_base_BytecodeLabel_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        (*this).__node_alloc_ = ZoneAllocator_038c::new_BytecodeLabel(__a);
    }
}

impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_BFEntry) {
        __list_node_base_BFEntry_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        (*this).__node_alloc_ = ZoneAllocator___list_node_BFEntry_void_ptr::new_BFEntry(__a);
    }
}

impl __list_imp_Lookaround_ptr_f2d3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_Lookaround_ptr) {
        __list_node_base_Lookaround_ptr_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        (*this).__node_alloc_ = ZoneAllocator_4b8b::new_Lookaround_ptr(__a);
    }
}

impl __list_imp_ba95 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_u32_ZoneAllocator_u32 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_Request_allocator_Request {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_BytecodeLabel_94ee {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_Lookaround_ptr_f2d3 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_EntryBuilder_9422 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_ba95 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_4327::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_u32_ZoneAllocator_u32 {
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

impl __list_imp_Request_allocator_Request {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_Request_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_BytecodeLabel_94ee {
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

impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_BFEntry_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_Lookaround_ptr_f2d3 {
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

impl __list_imp_EntryBuilder_9422 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_EntryBuilder_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_shared_ptr_AsyncStackTrace {
    pub base: __list_imp_ba95,
}

impl list_shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_ba95::dtor(this as *mut __list_imp_ba95); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_d9b3 {
    pub base: __list_imp_a14b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_u32_ZoneAllocator_u32 {
    pub base: __list_imp_u32_ZoneAllocator_u32,
}

impl list_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_u32_ZoneAllocator_u32::dtor(this as *mut __list_imp_u32_ZoneAllocator_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_Request {
    pub base: __list_imp_Request_allocator_Request,
}

impl list_Request {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_Request_allocator_Request::dtor(this as *mut __list_imp_Request_allocator_Request);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_Bracket_ZoneAllocator_Bracket {
    pub base: __list_imp_Bracket_ZoneAllocator_Bracket,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_BytecodeLabel_bafd {
    pub base: __list_imp_BytecodeLabel_94ee,
}

impl list_BytecodeLabel_bafd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_BytecodeLabel_94ee::dtor(this as *mut __list_imp_BytecodeLabel_94ee);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_BFEntry_ZoneAllocator_BFEntry {
    pub base: __list_imp_BFEntry_ZoneAllocator_BFEntry,
}

impl list_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_BFEntry_ZoneAllocator_BFEntry::dtor(this as *mut __list_imp_BFEntry_ZoneAllocator_BFEntry);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_Lookaround_ptr_fa1f {
    pub base: __list_imp_Lookaround_ptr_f2d3,
}

impl list_Lookaround_ptr_fa1f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_Lookaround_ptr_f2d3::dtor(this as *mut __list_imp_Lookaround_ptr_f2d3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_EntryBuilder {
    pub base: __list_imp_EntryBuilder_9422,
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_EntryBuilder_9422::dtor(this as *mut __list_imp_EntryBuilder_9422);
    }
}

impl list_shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_ba95::ctor(this as *mut __list_imp_ba95); }
}

impl list_d9b3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_a14b::ctor(this as *mut __list_imp_a14b); }
}

impl list_Request {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_imp_Request_allocator_Request::ctor(this as *mut __list_imp_Request_allocator_Request);
    }
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_imp_EntryBuilder_9422::ctor(this as *mut __list_imp_EntryBuilder_9422);
    }
}

impl list_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_u32) {
        __list_imp_u32_ZoneAllocator_u32::ctor(this as *mut __list_imp_u32_ZoneAllocator_u32, __a);
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_Bracket) {
        __list_imp_Bracket_ZoneAllocator_Bracket::ctor(this as *mut __list_imp_Bracket_ZoneAllocator_Bracket, __a);
    }
}

impl list_BytecodeLabel_bafd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_BytecodeLabel) {
        __list_imp_BytecodeLabel_94ee::ctor(this as *mut __list_imp_BytecodeLabel_94ee, __a);
    }
}

impl list_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_BFEntry) {
        __list_imp_BFEntry_ZoneAllocator_BFEntry::ctor(this as *mut __list_imp_BFEntry_ZoneAllocator_BFEntry, __a);
    }
}

impl list_Lookaround_ptr_fa1f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator_Lookaround_ptr) {
        __list_imp_Lookaround_ptr_f2d3::ctor(this as *mut __list_imp_Lookaround_ptr_f2d3, __a);
    }
}

impl list_shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }
}

impl list_shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_ba95::empty(this as *const __list_imp_ba95) }
}

impl list_d9b3 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_a14b::empty(this as *const __list_imp_a14b) }
}

impl list_Request {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_Request_allocator_Request::empty(this as *const __list_imp_Request_allocator_Request)
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_Bracket_ZoneAllocator_Bracket::empty(this as *const __list_imp_Bracket_ZoneAllocator_Bracket)
    }
}

impl list_BytecodeLabel_bafd {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_BytecodeLabel_94ee::empty(this as *const __list_imp_BytecodeLabel_94ee)
    }
}

impl list_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_BFEntry_ZoneAllocator_BFEntry::empty(this as *const __list_imp_BFEntry_ZoneAllocator_BFEntry)
    }
}

impl list_Lookaround_ptr_fa1f {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_Lookaround_ptr_f2d3::empty(this as *const __list_imp_Lookaround_ptr_f2d3)
    }
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_EntryBuilder_9422::empty(this as *const __list_imp_EntryBuilder_9422)
    }
}

impl list_d9b3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_0371 {
        __list_imp_a14b::begin(this as *mut __list_imp_a14b)
    }
}

impl list_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_u32_void_ptr {
        __list_imp_u32_ZoneAllocator_u32::begin(this as *mut __list_imp_u32_ZoneAllocator_u32)
    }
}

impl list_Request {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_Request_void_ptr {
        __list_imp_Request_allocator_Request::begin(this as *mut __list_imp_Request_allocator_Request)
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_Bracket_void_ptr {
        __list_imp_Bracket_ZoneAllocator_Bracket::begin(this as *mut __list_imp_Bracket_ZoneAllocator_Bracket)
    }
}

impl list_BytecodeLabel_bafd {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_BytecodeLabel_void_ptr {
        __list_imp_BytecodeLabel_94ee::begin(this as *mut __list_imp_BytecodeLabel_94ee)
    }
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_EntryBuilder_void_ptr {
        __list_imp_EntryBuilder_9422::begin(this as *mut __list_imp_EntryBuilder_9422)
    }
}

impl list_d9b3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_0371 { __list_imp_a14b::end(this as *mut __list_imp_a14b) }
}

impl list_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_u32_void_ptr {
        __list_imp_u32_ZoneAllocator_u32::end(this as *mut __list_imp_u32_ZoneAllocator_u32)
    }
}

impl list_Request {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_Request_void_ptr {
        __list_imp_Request_allocator_Request::end(this as *mut __list_imp_Request_allocator_Request)
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_Bracket_void_ptr {
        __list_imp_Bracket_ZoneAllocator_Bracket::end(this as *mut __list_imp_Bracket_ZoneAllocator_Bracket)
    }
}

impl list_BytecodeLabel_bafd {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_BytecodeLabel_void_ptr {
        __list_imp_BytecodeLabel_94ee::end(this as *mut __list_imp_BytecodeLabel_94ee)
    }
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_EntryBuilder_void_ptr {
        __list_imp_EntryBuilder_9422::end(this as *mut __list_imp_EntryBuilder_9422)
    }
}

impl list_Request {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut MemoryMeasurement_Request {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node_Request_void_ptr::__get_value(__list_node_base_Request_void_ptr::__as_node(
            (*this).base.__end_.__next_,
        ))
    }
}

impl list_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut FilterGroupsCompileVisitor_BFEntry {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node_BFEntry_void_ptr::__get_value(__list_node_base_BFEntry_void_ptr::__as_node(
            (*this).base.__end_.__next_,
        ))
    }
}

impl list_Lookaround_ptr_fa1f {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Lookaround {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node_Lookaround_ptr_void_ptr::__get_value(__list_node_base_Lookaround_ptr_void_ptr::__as_node(
            (*this).base.__end_.__next_,
        ))
    }
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut DebugSideTableBuilder_EntryBuilder {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node_EntryBuilder_void_ptr::__get_value(__list_node_base_EntryBuilder_void_ptr::__as_node(
            (*this).base.__end_.__next_,
        ))
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut ControlEquivalence_Bracket {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node_Bracket_void_ptr::__get_value(__list_node_base_Bracket_void_ptr::__as_node(
            (*this).base.__end_.__prev_,
        ))
    }
}

impl list_BytecodeLabel_bafd {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut BytecodeLabel {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node_BytecodeLabel_void_ptr::__get_value(__list_node_base_BytecodeLabel_void_ptr::__as_node(
            (*this).base.__end_.__prev_,
        ))
    }
}

impl list_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut FilterGroupsCompileVisitor_BFEntry {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node_BFEntry_void_ptr::__get_value(__list_node_base_BFEntry_void_ptr::__as_node(
            (*this).base.__end_.__prev_,
        ))
    }
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut DebugSideTableBuilder_EntryBuilder {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node_EntryBuilder_void_ptr::__get_value(__list_node_base_EntryBuilder_void_ptr::__as_node(
            (*this).base.__end_.__prev_,
        ))
    }
}

impl list_shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __list_imp_ba95::clear(this as *mut __list_imp_ba95); }
}

impl list_Request {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        __list_imp_Request_allocator_Request::clear(this as *mut __list_imp_Request_allocator_Request);
    }

    // Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_Request_void_ptr,
        __f: *mut __list_node_base_Request_void_ptr,
        __l: *mut __list_node_base_Request_void_ptr,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_Bracket_void_ptr,
        __f: *mut __list_node_base_Bracket_void_ptr,
        __l: *mut __list_node_base_Bracket_void_ptr,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }
}

impl list_shared_ptr_AsyncStackTrace {
    // Link in nodes [__f, __l] at the back of the list
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_4327,
        __l: *mut __list_node_base_4327,
    ) {
        (*__l).__next_ = __list_imp_ba95::__end_as_link(this as *const __list_imp_ba95);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_d9b3 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_75da,
        __l: *mut __list_node_base_75da,
    ) {
        (*__l).__next_ = __list_imp_a14b::__end_as_link(this as *const __list_imp_a14b);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_u32_void_ptr,
        __l: *mut __list_node_base_u32_void_ptr,
    ) {
        (*__l).__next_ =
            __list_imp_u32_ZoneAllocator_u32::__end_as_link(this as *const __list_imp_u32_ZoneAllocator_u32);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_Request {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_Request_void_ptr,
        __l: *mut __list_node_base_Request_void_ptr,
    ) {
        (*__l).__next_ =
            __list_imp_Request_allocator_Request::__end_as_link(this as *const __list_imp_Request_allocator_Request);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_Bracket_void_ptr,
        __l: *mut __list_node_base_Bracket_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_Bracket_ZoneAllocator_Bracket::__end_as_link(
            this as *const __list_imp_Bracket_ZoneAllocator_Bracket,
        );
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_BytecodeLabel_bafd {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_BytecodeLabel_void_ptr,
        __l: *mut __list_node_base_BytecodeLabel_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_BytecodeLabel_94ee::__end_as_link(this as *const __list_imp_BytecodeLabel_94ee);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_BFEntry_void_ptr,
        __l: *mut __list_node_base_BFEntry_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_BFEntry_ZoneAllocator_BFEntry::__end_as_link(
            this as *const __list_imp_BFEntry_ZoneAllocator_BFEntry,
        );
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_Lookaround_ptr_fa1f {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_Lookaround_ptr_void_ptr,
        __l: *mut __list_node_base_Lookaround_ptr_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_Lookaround_ptr_f2d3::__end_as_link(this as *const __list_imp_Lookaround_ptr_f2d3);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_EntryBuilder_void_ptr,
        __l: *mut __list_node_base_EntryBuilder_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_EntryBuilder_9422::__end_as_link(this as *const __list_imp_EntryBuilder_9422);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_Request {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __c: *mut Self) -> *mut Self {
        Self::__move_assign(this, __c, rt::zeroed!(true_type));
        this
    }

    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::clear(this);
        __list_imp_Request_allocator_Request::__move_assign_alloc(
            this as *mut __list_imp_Request_allocator_Request,
            __c as *mut __list_imp_Request_allocator_Request,
        );
        Self::splice(this, __list_const_iterator_Request_void_ptr::new(Self::end(this)), __c);
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    pub unsafe fn push_back(this: *mut Self, __x: *const ControlEquivalence_Bracket) {
        let node = __list_imp_Bracket_ZoneAllocator_Bracket::__create_node_Bracket_ref(
            this as *mut __list_imp_Bracket_ZoneAllocator_Bracket,
            std::ptr::null_mut::<__list_node_base_Bracket_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_Bracket_void_ptr>(),
            __x,
        );
        let nl = __list_node_Bracket_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_Lookaround_ptr_fa1f {
    pub unsafe fn push_back(this: *mut Self, __x: *const *mut Lookaround) {
        let node = __list_imp_Lookaround_ptr_f2d3::__create_node_Lookaround_ptr_ref(
            this as *mut __list_imp_Lookaround_ptr_f2d3,
            std::ptr::null_mut::<__list_node_base_Lookaround_ptr_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_Lookaround_ptr_void_ptr>(),
            __x,
        );
        let nl = __list_node_Lookaround_ptr_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_shared_ptr_AsyncStackTrace {
    pub unsafe fn push_back(this: *mut Self, __x: *mut shared_ptr_AsyncStackTrace) {
        let node = __list_imp_ba95::__create_node_shared_ptr_AsyncStackTrace(
            this as *mut __list_imp_ba95,
            std::ptr::null_mut::<__list_node_base_4327>(),
            std::ptr::null_mut::<__list_node_base_4327>(),
            __x,
        );
        let nl = __list_node_d1f4::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_d9b3 {
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_BasicBlockProfilerData) {
        let node = __list_imp_a14b::__create_node_3143(
            this as *mut __list_imp_a14b,
            std::ptr::null_mut::<__list_node_base_75da>(),
            std::ptr::null_mut::<__list_node_base_75da>(),
            __x,
        );
        let nl = __list_node_2e71::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_u32_ZoneAllocator_u32 {
    pub unsafe fn push_back(this: *mut Self, __x: *mut u32) {
        let node = __list_imp_u32_ZoneAllocator_u32::__create_node_u32(
            this as *mut __list_imp_u32_ZoneAllocator_u32,
            std::ptr::null_mut::<__list_node_base_u32_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_u32_void_ptr>(),
            __x,
        );
        let nl = __list_node_u32_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_Request {
    pub unsafe fn push_back(this: *mut Self, __x: *mut MemoryMeasurement_Request) {
        let node = __list_imp_Request_allocator_Request::__create_node_Request(
            this as *mut __list_imp_Request_allocator_Request,
            std::ptr::null_mut::<__list_node_base_Request_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_Request_void_ptr>(),
            __x,
        );
        let nl = __list_node_Request_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_BytecodeLabel_bafd {
    pub unsafe fn emplace_back_BytecodeLabel(this: *mut Self, __args: *mut BytecodeLabel) -> *mut BytecodeLabel {
        let node = __list_imp_BytecodeLabel_94ee::__create_node_BytecodeLabel(
            this as *mut __list_imp_BytecodeLabel_94ee,
            std::ptr::null_mut::<__list_node_base_BytecodeLabel_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_BytecodeLabel_void_ptr>(),
            __args,
        );
        let nl = __list_node_BytecodeLabel_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_BytecodeLabel_void_ptr::__get_value(node)
    }
}

impl list_BFEntry_ZoneAllocator_BFEntry {
    pub unsafe fn emplace_back_Capture_ptr_ref(
        this: *mut Self,
        __args: *mut *mut Capture,
    ) -> *mut FilterGroupsCompileVisitor_BFEntry {
        let node = __list_imp_BFEntry_ZoneAllocator_BFEntry::__create_node_Capture_ptr_ref(
            this as *mut __list_imp_BFEntry_ZoneAllocator_BFEntry,
            std::ptr::null_mut::<__list_node_base_BFEntry_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_BFEntry_void_ptr>(),
            __args,
        );
        let nl = __list_node_BFEntry_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_BFEntry_void_ptr::__get_value(node)
    }

    pub unsafe fn emplace_back_Lookaround_ptr_ref(
        this: *mut Self,
        __args: *mut *mut Lookaround,
    ) -> *mut FilterGroupsCompileVisitor_BFEntry {
        let node = __list_imp_BFEntry_ZoneAllocator_BFEntry::__create_node_Lookaround_ptr_ref(
            this as *mut __list_imp_BFEntry_ZoneAllocator_BFEntry,
            std::ptr::null_mut::<__list_node_base_BFEntry_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_BFEntry_void_ptr>(),
            __args,
        );
        let nl = __list_node_BFEntry_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_BFEntry_void_ptr::__get_value(node)
    }

    pub unsafe fn emplace_back_Quantifier_ptr_ref(
        this: *mut Self,
        __args: *mut *mut Quantifier,
    ) -> *mut FilterGroupsCompileVisitor_BFEntry {
        let node = __list_imp_BFEntry_ZoneAllocator_BFEntry::__create_node_Quantifier_ptr_ref(
            this as *mut __list_imp_BFEntry_ZoneAllocator_BFEntry,
            std::ptr::null_mut::<__list_node_base_BFEntry_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_BFEntry_void_ptr>(),
            __args,
        );
        let nl = __list_node_BFEntry_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_BFEntry_void_ptr::__get_value(node)
    }
}

impl list_EntryBuilder {
    pub unsafe fn emplace_back_i32_ref_i32_vector_Value(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut i32,
        __args_3: *mut vector_Value,
    ) -> *mut DebugSideTableBuilder_EntryBuilder {
        let node = __list_imp_EntryBuilder_9422::__create_node_i32_ref_i32_vector_Value(
            this as *mut __list_imp_EntryBuilder_9422,
            std::ptr::null_mut::<__list_node_base_EntryBuilder_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_EntryBuilder_void_ptr>(),
            __args,
            __args_2,
            __args_3,
        );
        let nl = __list_node_EntryBuilder_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_EntryBuilder_void_ptr::__get_value(node)
    }
}

impl list_shared_ptr_AsyncStackTrace {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end_.__next_;
        __list_imp_ba95::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_ba95::__delete_node(this as *mut __list_imp_ba95, __list_node_base_4327::__as_node(n));
    }
}

impl list_Request {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end_.__next_;
        __list_imp_Request_allocator_Request::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_Request_allocator_Request::__delete_node(
            this as *mut __list_imp_Request_allocator_Request,
            __list_node_base_Request_void_ptr::__as_node(n),
        );
    }
}

impl list_BFEntry_ZoneAllocator_BFEntry {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end_.__next_;
        __list_imp_BFEntry_ZoneAllocator_BFEntry::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_BFEntry_ZoneAllocator_BFEntry::__delete_node(
            this as *mut __list_imp_BFEntry_ZoneAllocator_BFEntry,
            __list_node_base_BFEntry_void_ptr::__as_node(n),
        );
    }
}

impl list_Lookaround_ptr_fa1f {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end_.__next_;
        __list_imp_Lookaround_ptr_f2d3::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    pub unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator_Bracket_void_ptr,
    ) -> __list_iterator_Bracket_void_ptr {
        rt::check!(op_ne___list_const_iterator_Bracket_void_ptr_ref(__p, __list_const_iterator_Bracket_void_ptr::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_Bracket_ZoneAllocator_Bracket::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_iterator_Bracket_void_ptr::new(r)
    }
}

impl list_Request {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_Request_void_ptr, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_Request_allocator_Request::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_Bracket_void_ptr, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_Bracket_ZoneAllocator_Bracket::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}
