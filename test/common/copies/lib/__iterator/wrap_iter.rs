// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::__utility::pair::{pair_i32_i32, pair_usize_usize};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_V8URLBreakpoint_ptr, __wrap_iter_const_f64_ptr, __wrap_iter_i32_ptr, __wrap_iter_isize_ptr,
    __wrap_iter_pair_i32_i32_ptr, __wrap_iter_pair_u32_u32_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{__to_address_pair_i32_i32, __to_address_pair_u32_u32};
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::src::wasm::wasm_module::TypeDefinition;
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    __to_address_Entry, __to_address_Global_Context, __to_address_TestInfo_ptr, __to_address_TestProperty,
    __to_address_const_pair_usize_usize, __to_address_const_shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_isize_ptr {
    pub __i_: *const isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_usize_usize_ptr {
    pub __i_: *const pair_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7f91 {
    pub __i_: *const shared_ptr_ExpectationBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TestPartResult_ptr {
    pub __i_: *const TestPartResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_ExpectationBase_ptr_ptr_93d6c {
    pub __i_: *mut *const ExpectationBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_EditType_ptr {
    pub __i_: *const EditType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Global_Context_ptr {
    pub __i_: *const Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TypeDefinition_ptr {
    pub __i_: *const TypeDefinition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_path_ptr {
    pub __i_: *mut path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_WasmValue_WasmValue_ptr {
    pub __i_: *mut pair_WasmValue_WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_shared_ptr_ExpectationBase_ptr {
    pub __i_: *mut shared_ptr_ExpectationBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_SetupGlobalTask_ptr {
    pub __i_: *mut unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_013b {
    pub __i_: *mut variant_WasmValue_PrintSymbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Environment_ptr_ptr {
    pub __i_: *mut *mut Environment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Environment_ptr_ptr {
    pub __i_: *const *mut Environment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TestEventListener_ptr_ptr {
    pub __i_: *mut *mut TestEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TestEventListener_ptr_ptr {
    pub __i_: *const *mut TestEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TestInfo_ptr_ptr {
    pub __i_: *mut *mut TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TestInfo_ptr_ptr {
    pub __i_: *const *mut TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TestPartResult_ptr {
    pub __i_: *mut TestPartResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TestProperty_ptr {
    pub __i_: *mut TestProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TestSuite_ptr_ptr {
    pub __i_: *mut *mut TestSuite,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TestSuite_ptr_ptr {
    pub __i_: *const *mut TestSuite,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_ExpectationBase_ptr_ptr_84665 {
    pub __i_: *mut *mut ExpectationBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_55e8 {
    pub __i_: *mut *mut ParameterizedTestSuiteInfoBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TraceInfo_ptr {
    pub __i_: *mut TraceInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EditType_ptr {
    pub __i_: *mut EditType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Global_Context_ptr {
    pub __i_: *mut Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Entry_ptr {
    pub __i_: *mut InstructionStatistics_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TypeDefinition_ptr {
    pub __i_: *mut TypeDefinition,
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null_mut::<*mut TestInfo>() } }
}

impl __wrap_iter_7f91 {
    #[inline]
    pub unsafe fn new_shared_ptr_ExpectationBase_ptr_0(__u: __wrap_iter_shared_ptr_ExpectationBase_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_Global_Context_ptr {
    #[inline]
    pub unsafe fn new_Global_Context_ptr_0(__u: __wrap_iter_Global_Context_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_TestEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn new_TestEventListener_ptr_ptr_0(__u: __wrap_iter_TestEventListener_ptr_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn new_TestSuite_ptr_ptr_0(__u: __wrap_iter_TestSuite_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_f64_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const f64 { self.__i_ }
}

impl __wrap_iter_7f91 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const shared_ptr_ExpectationBase { self.__i_ }
}

impl __wrap_iter_const_TestPartResult_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const TestPartResult { self.__i_ }
}

impl __wrap_iter_const_EditType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const EditType { self.__i_ }
}

impl __wrap_iter_unique_ptr_SetupGlobalTask_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_SetupGlobalTask { self.__i_ }
}

impl __wrap_iter_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Environment { self.__i_ }
}

impl __wrap_iter_const_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Environment { self.__i_ }
}

impl __wrap_iter_const_TestEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut TestEventListener { self.__i_ }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut TestInfo { self.__i_ }
}

impl __wrap_iter_const_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut TestInfo { self.__i_ }
}

impl __wrap_iter_TestProperty_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut TestProperty { self.__i_ }
}

impl __wrap_iter_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut TestSuite { self.__i_ }
}

impl __wrap_iter_const_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut TestSuite { self.__i_ }
}

impl __wrap_iter_EditType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut EditType { self.__i_ }
}

impl __wrap_iter_Global_Context_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Global_Context { self.__i_ }
}

impl __wrap_iter_const_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_usize_usize { __to_address_const_pair_usize_usize(self.__i_) }
}

impl __wrap_iter_7f91 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const shared_ptr_ExpectationBase {
        __to_address_const_shared_ptr_ExpectationBase(self.__i_)
    }
}

impl __wrap_iter_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_i32_i32 { __to_address_pair_i32_i32(self.__i_) }
}

impl __wrap_iter_pair_u32_u32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_u32_u32 { __to_address_pair_u32_u32(self.__i_) }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut TestInfo { __to_address_TestInfo_ptr(self.__i_) }
}

impl __wrap_iter_TestProperty_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TestProperty { __to_address_TestProperty(self.__i_) }
}

impl __wrap_iter_Global_Context_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Global_Context { __to_address_Global_Context(self.__i_) }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut InstructionStatistics_Entry { __to_address_Entry(self.__i_) }
}

impl __wrap_iter_const_f64_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_7f91 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_TestPartResult_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_EditType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_isize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_unique_ptr_SetupGlobalTask_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_TestEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_TestProperty_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_EditType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Global_Context_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::__Cr_op_inc_da4c3(this);
        tmp
    }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::__Cr_op_inc_3af31(this);
        tmp
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_EditType_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_const_EditType_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_TestEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Global_Context_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_EditType_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_TestEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Global_Context_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __Cr___wrap_iter_ExpectationBase_ptr_ptr_93d6c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const ExpectationBase { self.__i_.offset(__n) }
}

impl __wrap_iter_path_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut path { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_WasmValue_WasmValue_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_WasmValue_WasmValue { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_SetupGlobalTask_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_SetupGlobalTask { self.__i_.offset(__n) }
}

impl __wrap_iter_013b {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_WasmValue_PrintSymbol { self.__i_.offset(__n) }
}

impl __wrap_iter_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Environment { self.__i_.offset(__n) }
}

impl __wrap_iter_TestEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TestEventListener { self.__i_.offset(__n) }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TestInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_TestPartResult_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TestPartResult { self.__i_.offset(__n) }
}

impl __wrap_iter_TestProperty_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TestProperty { self.__i_.offset(__n) }
}

impl __wrap_iter_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TestSuite { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_ExpectationBase_ptr_ptr_84665 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut ExpectationBase { self.__i_.offset(__n) }
}

impl __wrap_iter_TraceInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TraceInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_EditType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut EditType { self.__i_.offset(__n) }
}

impl __wrap_iter_Global_Context_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Global_Context { self.__i_.offset(__n) }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut InstructionStatistics_Entry { self.__i_.offset(__n) }
}

impl __wrap_iter_TypeDefinition_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TypeDefinition { self.__i_.offset(__n) }
}

impl __wrap_iter_V8URLBreakpoint_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut V8URLBreakpoint { self.__i_.offset(__n) }
}

impl __wrap_iter_const_isize_ptr {
    #[inline]
    pub unsafe fn new(__x: *const isize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_usize_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_usize_usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TestPartResult_ptr {
    #[inline]
    pub unsafe fn new(__x: *const TestPartResult) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_ExpectationBase_ptr_ptr_93d6c {
    #[inline]
    pub unsafe fn new(__x: *mut *const ExpectationBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_EditType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const EditType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TypeDefinition_ptr {
    #[inline]
    pub unsafe fn new(__x: *const TypeDefinition) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_path_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut path) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_WasmValue_WasmValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_WasmValue_WasmValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_shared_ptr_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut shared_ptr_ExpectationBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_SetupGlobalTask_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_SetupGlobalTask) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_013b {
    #[inline]
    pub unsafe fn new(__x: *mut variant_WasmValue_PrintSymbol) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Environment) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Environment) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TestEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TestEventListener) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TestEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut TestEventListener) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new_TestInfo_ptr_ptr(__x: *mut *mut TestInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut TestInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TestPartResult_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TestPartResult) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TestProperty_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TestProperty) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TestSuite) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut TestSuite) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_ExpectationBase_ptr_ptr_84665 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ExpectationBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_55e8 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ParameterizedTestSuiteInfoBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TraceInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TraceInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EditType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EditType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Global_Context_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Global_Context) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut InstructionStatistics_Entry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TypeDefinition_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TypeDefinition) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_isize_ptr, p2: __wrap_iter_isize_ptr) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_TestSuite_ptr_ptr_ref(
    p1: __wrap_iter_const_TestSuite_ptr_ptr,
    p2: __wrap_iter_const_TestSuite_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Environment_ptr_ptr_ref(
    p1: __wrap_iter_Environment_ptr_ptr,
    p2: __wrap_iter_Environment_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_usize_usize_ptr_ref(
    p1: __wrap_iter_const_pair_usize_usize_ptr,
    p2: __wrap_iter_const_pair_usize_usize_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Environment_ptr_ptr_ref(
    p1: __wrap_iter_const_Environment_ptr_ptr,
    p2: __wrap_iter_const_Environment_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_TestPartResult_ptr_ref(
    p1: __wrap_iter_const_TestPartResult_ptr,
    p2: __wrap_iter_const_TestPartResult_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_unique_ptr_SetupGlobalTask_ptr_ref(
    p1: __wrap_iter_unique_ptr_SetupGlobalTask_ptr,
    p2: __wrap_iter_unique_ptr_SetupGlobalTask_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Global_Context_ptr_ref(
    p1: __wrap_iter_const_Global_Context_ptr,
    p2: __wrap_iter_const_Global_Context_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_TestEventListener_ptr_ptr_ref(
    p1: __wrap_iter_const_TestEventListener_ptr_ptr,
    p2: __wrap_iter_const_TestEventListener_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_EditType_ptr_ref(
    p1: __wrap_iter_const_EditType_ptr,
    p2: __wrap_iter_const_EditType_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_TestInfo_ptr_ptr_ref(
    p1: __wrap_iter_const_TestInfo_ptr_ptr,
    p2: __wrap_iter_const_TestInfo_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Global_Context_ptr_ref(
    p1: __wrap_iter_Global_Context_ptr,
    p2: __wrap_iter_Global_Context_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_EditType_ptr_ref(p1: __wrap_iter_EditType_ptr, p2: __wrap_iter_EditType_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_TestInfo_ptr_ptr_ref(
    p1: __wrap_iter_TestInfo_ptr_ptr,
    p2: __wrap_iter_TestInfo_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_TestProperty_ptr_ref(
    p1: __wrap_iter_TestProperty_ptr,
    p2: __wrap_iter_TestProperty_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq_i8_ptr(__x: __wrap_iter_const_i8_ptr, __y: __wrap_iter_i8_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const i8
}

#[inline]
pub unsafe fn op_eq_shared_ptr_ExpectationBase_ptr(
    __x: __wrap_iter_7f91,
    __y: __wrap_iter_shared_ptr_ExpectationBase_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const shared_ptr_ExpectationBase
}

#[inline]
pub unsafe fn op_eq_TestEventListener_ptr_ptr(
    __x: __wrap_iter_const_TestEventListener_ptr_ptr,
    __y: __wrap_iter_TestEventListener_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut TestEventListener
}

#[inline]
pub unsafe fn op_cmp_const_Global_Context_ptr(
    __x: __wrap_iter_const_Global_Context_ptr,
    __y: __wrap_iter_const_Global_Context_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_i32_ptr(__x: __wrap_iter_i32_ptr, __y: __wrap_iter_i32_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_EditType_ptr(__x: __wrap_iter_EditType_ptr, __y: __wrap_iter_EditType_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_sub_const_EditType_ptr(
    __x: __wrap_iter_const_EditType_ptr,
    __y: __wrap_iter_const_EditType_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Global_Context_ptr(
    __x: __wrap_iter_const_Global_Context_ptr,
    __y: __wrap_iter_const_Global_Context_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_TestEventListener_ptr_ptr(
    __x: __wrap_iter_const_TestEventListener_ptr_ptr,
    __y: __wrap_iter_const_TestEventListener_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_TestInfo_ptr_ptr(__x: __wrap_iter_TestInfo_ptr_ptr, __y: __wrap_iter_TestInfo_ptr_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_TestSuite_ptr_ptr(
    __x: __wrap_iter_const_TestSuite_ptr_ptr,
    __y: __wrap_iter_TestSuite_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Global_Context_ptr(
    __x: __wrap_iter_const_Global_Context_ptr,
    __y: __wrap_iter_Global_Context_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}
