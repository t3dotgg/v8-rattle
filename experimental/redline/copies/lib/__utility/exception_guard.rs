//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::experimental::redline::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_1067, _AllocatorDestroyRangeReverse_12e7, _AllocatorDestroyRangeReverse_4647,
    _AllocatorDestroyRangeReverse_4a8e, _AllocatorDestroyRangeReverse_54aa, _AllocatorDestroyRangeReverse_56d6,
    _AllocatorDestroyRangeReverse_5dd3, _AllocatorDestroyRangeReverse_5fb6, _AllocatorDestroyRangeReverse_6b5a,
    _AllocatorDestroyRangeReverse_6b80, _AllocatorDestroyRangeReverse_7114,
    _AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr, _AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr,
    _AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr,
    _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr, _AllocatorDestroyRangeReverse_allocator_thread_thread_ptr,
    _AllocatorDestroyRangeReverse_b088, _AllocatorDestroyRangeReverse_bae3, _AllocatorDestroyRangeReverse_c3c1,
    _AllocatorDestroyRangeReverse_c6fb, _AllocatorDestroyRangeReverse_e3d9, _AllocatorDestroyRangeReverse_ea8d,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_AmplifyStrategyInfo___destroy_vector, vector_ApiGenerator___destroy_vector, vector_ArgSpec___destroy_vector,
    vector_BuiltinFunction___destroy_vector, vector_CaptureTrigger___destroy_vector,
    vector_Expression_ptr___destroy_vector, vector_FakeComponent_ptr___destroy_vector,
    vector_FileResult___destroy_vector, vector_Generator_ptr___destroy_vector, vector_JsonValue___destroy_vector,
    vector_KnownKey___destroy_vector, vector_Node_ptr___destroy_vector, vector_OptionKey___destroy_vector,
    vector_ParamSpec___destroy_vector, vector_Param___destroy_vector, vector_PrivateName___destroy_vector,
    vector_ProgramPtr___destroy_vector, vector_Rule___destroy_vector, vector_ShapesGenerator___destroy_vector,
    vector_Statement_ptr___destroy_vector, vector_SwitchCase_ptr___destroy_vector,
    vector_TemplateElement_ptr___destroy_vector, vector_VariableDeclarator_ptr___destroy_vector,
    vector_Variable___destroy_vector, vector_WasmType___destroy_vector, vector_const_Component_ptr___destroy_vector,
    vector_const_Tunable_ptr___destroy_vector, vector_pair_string_JsonValue___destroy_vector,
    vector_pair_u32_f64___destroy_vector,
};
use crate::src::copies::lib::__vector::vector::vector_string_view___destroy_vector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1dfd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_63ae {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_92d8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c72c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f114 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a6c8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9a6f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_22dd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b3c2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_be96 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4b68 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1def {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_86ca {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_980b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1f7b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1f0b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_dab9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e04f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_af21 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_8872 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_04b0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6a18 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3cf38 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e18b5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b9a83 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1bd80 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f5388 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_2ca8c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b6ab6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_2ef82 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_48cfc {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_de672 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_aef69 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_5db77 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_4c08f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_0a22f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_19dd7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b435f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ffdd2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9561d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_970de {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_dd3db {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9e01c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_acbae {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_57d07 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_cc1e7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_571ee {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7d526 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_40cc2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c04e6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e028d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_be68e {
    pub __completed_: bool,
}

impl __exception_guard_noexceptions_1dfd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_6b80) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_63ae {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_92d8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_c72c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_4647) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f114 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_6b5a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a6c8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_4a8e) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_9a6f {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_ea8d) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_22dd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_b3c2 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_c6fb) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_be96 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_bae3) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4b68 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5dd3) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1def {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_56d6) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_86ca {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_12e7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_980b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_7114) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1f7b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_c3c1) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1f0b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_dab9 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e3d9) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e04f {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5fb6) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_af21 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_1067) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_8872 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b088) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_04b0 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_54aa) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6a18 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_thread_thread_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3cf38 {
    #[inline]
    pub unsafe fn new(p1: vector_const_Component_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e18b5 {
    #[inline]
    pub unsafe fn new(p1: vector_const_Tunable_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b9a83 {
    #[inline]
    pub unsafe fn new(p1: vector_FakeComponent_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1bd80 {
    #[inline]
    pub unsafe fn new(p1: vector_FileResult___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f5388 {
    #[inline]
    pub unsafe fn new(p1: vector_Param___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2ca8c {
    #[inline]
    pub unsafe fn new(p1: vector_Rule___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b6ab6 {
    #[inline]
    pub unsafe fn new(p1: vector_AmplifyStrategyInfo___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2ef82 {
    #[inline]
    pub unsafe fn new(p1: vector_ApiGenerator___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_48cfc {
    #[inline]
    pub unsafe fn new(p1: vector_ArgSpec___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_de672 {
    #[inline]
    pub unsafe fn new(p1: vector_BuiltinFunction___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_aef69 {
    #[inline]
    pub unsafe fn new(p1: vector_CaptureTrigger___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5db77 {
    #[inline]
    pub unsafe fn new(p1: vector_Generator_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4c08f {
    #[inline]
    pub unsafe fn new(p1: vector_JsonValue___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0a22f {
    #[inline]
    pub unsafe fn new(p1: vector_KnownKey___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_19dd7 {
    #[inline]
    pub unsafe fn new(p1: vector_OptionKey___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b435f {
    #[inline]
    pub unsafe fn new(p1: vector_ParamSpec___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ffdd2 {
    #[inline]
    pub unsafe fn new(p1: vector_PrivateName___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9561d {
    #[inline]
    pub unsafe fn new(p1: vector_ShapesGenerator___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_970de {
    #[inline]
    pub unsafe fn new(p1: vector_Variable___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dd3db {
    #[inline]
    pub unsafe fn new(p1: vector_WasmType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9e01c {
    #[inline]
    pub unsafe fn new(p1: vector_Expression_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_acbae {
    #[inline]
    pub unsafe fn new(p1: vector_Node_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_57d07 {
    #[inline]
    pub unsafe fn new(p1: vector_Statement_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_cc1e7 {
    #[inline]
    pub unsafe fn new(p1: vector_SwitchCase_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_571ee {
    #[inline]
    pub unsafe fn new(p1: vector_TemplateElement_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7d526 {
    #[inline]
    pub unsafe fn new(p1: vector_VariableDeclarator_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_40cc2 {
    #[inline]
    pub unsafe fn new(p1: vector_pair_string_JsonValue___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c04e6 {
    #[inline]
    pub unsafe fn new(p1: vector_pair_u32_f64___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e028d {
    #[inline]
    pub unsafe fn new(p1: vector_ProgramPtr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_be68e {
    #[inline]
    pub unsafe fn new(p1: vector_string_view___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1dfd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_63ae {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_92d8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c72c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f114 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a6c8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9a6f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_22dd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b3c2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_be96 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4b68 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1def {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_86ca {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_980b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1f7b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1f0b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_dab9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e04f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_af21 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_8872 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_04b0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6a18 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3cf38 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e18b5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b9a83 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1bd80 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f5388 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2ca8c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b6ab6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2ef82 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_48cfc {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_de672 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_aef69 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5db77 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4c08f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0a22f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_19dd7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b435f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ffdd2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9561d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_970de {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dd3db {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9e01c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_acbae {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_57d07 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_cc1e7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_571ee {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7d526 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_40cc2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c04e6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e028d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_be68e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __make_exception_guard_6ea0(
    ret: *mut __exception_guard_noexceptions_1dfd,
    __rollback: _AllocatorDestroyRangeReverse_6b80,
) {
    *ret = __exception_guard_noexceptions_1dfd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f0cf(
    ret: *mut __exception_guard_noexceptions_63ae,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr,
) {
    *ret = __exception_guard_noexceptions_63ae::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_454a(
    ret: *mut __exception_guard_noexceptions_92d8,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr,
) {
    *ret = __exception_guard_noexceptions_92d8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9429(
    ret: *mut __exception_guard_noexceptions_c72c,
    __rollback: _AllocatorDestroyRangeReverse_4647,
) {
    *ret = __exception_guard_noexceptions_c72c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1525(
    ret: *mut __exception_guard_noexceptions_f114,
    __rollback: _AllocatorDestroyRangeReverse_6b5a,
) {
    *ret = __exception_guard_noexceptions_f114::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3a15(
    ret: *mut __exception_guard_noexceptions_a6c8,
    __rollback: _AllocatorDestroyRangeReverse_4a8e,
) {
    *ret = __exception_guard_noexceptions_a6c8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6428(
    ret: *mut __exception_guard_noexceptions_9a6f,
    __rollback: _AllocatorDestroyRangeReverse_ea8d,
) {
    *ret = __exception_guard_noexceptions_9a6f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f9c9(
    ret: *mut __exception_guard_noexceptions_22dd,
    __rollback: _AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr,
) {
    *ret = __exception_guard_noexceptions_22dd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ad88(
    ret: *mut __exception_guard_noexceptions_b3c2,
    __rollback: _AllocatorDestroyRangeReverse_c6fb,
) {
    *ret = __exception_guard_noexceptions_b3c2::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_eeb5(
    ret: *mut __exception_guard_noexceptions_be96,
    __rollback: _AllocatorDestroyRangeReverse_bae3,
) {
    *ret = __exception_guard_noexceptions_be96::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e05f(
    ret: *mut __exception_guard_noexceptions_4b68,
    __rollback: _AllocatorDestroyRangeReverse_5dd3,
) {
    *ret = __exception_guard_noexceptions_4b68::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cde6(
    ret: *mut __exception_guard_noexceptions_1def,
    __rollback: _AllocatorDestroyRangeReverse_56d6,
) {
    *ret = __exception_guard_noexceptions_1def::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_434f(
    ret: *mut __exception_guard_noexceptions_86ca,
    __rollback: _AllocatorDestroyRangeReverse_12e7,
) {
    *ret = __exception_guard_noexceptions_86ca::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_579e(
    ret: *mut __exception_guard_noexceptions_980b,
    __rollback: _AllocatorDestroyRangeReverse_7114,
) {
    *ret = __exception_guard_noexceptions_980b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_838a(
    ret: *mut __exception_guard_noexceptions_1f7b,
    __rollback: _AllocatorDestroyRangeReverse_c3c1,
) {
    *ret = __exception_guard_noexceptions_1f7b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b702(
    ret: *mut __exception_guard_noexceptions_1f0b,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr,
) {
    *ret = __exception_guard_noexceptions_1f0b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f062(
    ret: *mut __exception_guard_noexceptions_dab9,
    __rollback: _AllocatorDestroyRangeReverse_e3d9,
) {
    *ret = __exception_guard_noexceptions_dab9::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_7c74(
    ret: *mut __exception_guard_noexceptions_e04f,
    __rollback: _AllocatorDestroyRangeReverse_5fb6,
) {
    *ret = __exception_guard_noexceptions_e04f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9414(
    ret: *mut __exception_guard_noexceptions_af21,
    __rollback: _AllocatorDestroyRangeReverse_1067,
) {
    *ret = __exception_guard_noexceptions_af21::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b771(
    ret: *mut __exception_guard_noexceptions_8872,
    __rollback: _AllocatorDestroyRangeReverse_b088,
) {
    *ret = __exception_guard_noexceptions_8872::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_33d8(
    ret: *mut __exception_guard_noexceptions_04b0,
    __rollback: _AllocatorDestroyRangeReverse_54aa,
) {
    *ret = __exception_guard_noexceptions_04b0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ee6c(
    ret: *mut __exception_guard_noexceptions_6a18,
    __rollback: _AllocatorDestroyRangeReverse_allocator_thread_thread_ptr,
) {
    *ret = __exception_guard_noexceptions_6a18::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f8d5f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3cf38,
    __rollback: vector_const_Component_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3cf38::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ecd17(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e18b5,
    __rollback: vector_const_Tunable_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e18b5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_bf323(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b9a83,
    __rollback: vector_FakeComponent_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b9a83::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_dfd47(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1bd80,
    __rollback: vector_FileResult___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1bd80::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_802c4(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f5388,
    __rollback: vector_Param___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f5388::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f54e3(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_2ca8c,
    __rollback: vector_Rule___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_2ca8c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7816f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b6ab6,
    __rollback: vector_AmplifyStrategyInfo___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b6ab6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_52352(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_2ef82,
    __rollback: vector_ApiGenerator___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_2ef82::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_922ac(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_48cfc,
    __rollback: vector_ArgSpec___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_48cfc::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_76818(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_de672,
    __rollback: vector_BuiltinFunction___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_de672::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_edbf2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_aef69,
    __rollback: vector_CaptureTrigger___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_aef69::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_28b6e(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_5db77,
    __rollback: vector_Generator_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_5db77::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_28357(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_4c08f,
    __rollback: vector_JsonValue___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_4c08f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c573a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_0a22f,
    __rollback: vector_KnownKey___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_0a22f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_de3be(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_19dd7,
    __rollback: vector_OptionKey___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_19dd7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_18015(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b435f,
    __rollback: vector_ParamSpec___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b435f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_038b7(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ffdd2,
    __rollback: vector_PrivateName___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ffdd2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5d07f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9561d,
    __rollback: vector_ShapesGenerator___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9561d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9c8be(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_970de,
    __rollback: vector_Variable___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_970de::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ae43d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_dd3db,
    __rollback: vector_WasmType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_dd3db::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_18d55(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9e01c,
    __rollback: vector_Expression_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9e01c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e4206(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_acbae,
    __rollback: vector_Node_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_acbae::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_dd57b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_57d07,
    __rollback: vector_Statement_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_57d07::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7dce6(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_cc1e7,
    __rollback: vector_SwitchCase_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_cc1e7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4098b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_571ee,
    __rollback: vector_TemplateElement_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_571ee::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5f69a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7d526,
    __rollback: vector_VariableDeclarator_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7d526::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_26f17(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_40cc2,
    __rollback: vector_pair_string_JsonValue___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_40cc2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c010e(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c04e6,
    __rollback: vector_pair_u32_f64___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c04e6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a723a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e028d,
    __rollback: vector_ProgramPtr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e028d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4b722(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_be68e,
    __rollback: vector_string_view___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_be68e::new(__rollback);
}
