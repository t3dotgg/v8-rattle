//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/comp.h

use crate::lib::__algorithm::comp::{__equal_to, __less};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::third_party::abseil_cpp::absl::time::time::{Time, op_lt};
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__utility::pair::{op_eq_i32_i32_i32_i32, pair_const_i32_i32, pair_usize_i32};
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::copies::lib::__utility::pair::{
    op_cmp_usize_i32_usize_i32, op_eq_const_Key_Key_const_Key_Key, op_eq_const_i32_i32_const_i32_i32,
    pair_const_Key_Key,
};
use crate::test_::unittests::objects::intl_unittest::op_eq;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;

impl __equal_to {
    #[inline]
    pub unsafe fn call_5057(self, __x: pair_const_i32_i32, __y: pair_const_i32_i32) -> bool {
        op_eq_const_i32_i32_const_i32_i32(__x, __y)
    }

    #[inline]
    pub unsafe fn call_81d5(self, __x: *const pair_const_Key_Key, __y: *const pair_const_Key_Key) -> bool {
        op_eq_const_Key_Key_const_Key_Key(__x, __y)
    }

    #[inline]
    pub unsafe fn call_pair_i32_i32_pair_i32_i32(self, __x: pair_i32_i32, __y: pair_i32_i32) -> bool {
        op_eq_i32_i32_i32_i32(__x, __y)
    }

    #[inline]
    pub unsafe fn call_u8_u8(self, __x: u8, __y: u8) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_TestClass1_TestClass1(self, __x: TestClass1, __y: TestClass1) -> bool { __x.op_eq(__y) }

    #[inline]
    pub unsafe fn call_NumberFormatSpan_8f6c(self, __x: *const NumberFormatSpan, __y: *const NumberFormatSpan) -> bool {
        op_eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call_Tagged_Object_Tagged_Object(self, __x: Tagged_Object, __y: Tagged_Object) -> bool {
        __x.base.op_eq_1_usize(__y.base)
    }

    #[inline]
    pub unsafe fn call_Node_ptr_Node_ptr(self, __x: *mut Node, __y: *mut Node) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_a18d(self, __x: *const DebugSideTableEntry, __y: *const DebugSideTableEntry) -> bool {
        DebugSideTableEntry::op_eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call_Value_Value(
        self,
        __x: *const DebugSideTable_Entry_Value,
        __y: *const DebugSideTable_Entry_Value,
    ) -> bool {
        DebugSideTable_Entry_Value::op_eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call_void_ptr_void_ptr(self, __x: *mut rt::c_void, __y: *mut rt::c_void) -> bool { __x == __y }
}

// The definition is required because __less is part of the ABI, but it's empty
// because all comparisons should be transparent.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_i8 {
    pub _empty: u8,
}

impl __less {
    #[inline]
    pub unsafe fn call_Time_Time(self, __lhs: Time, __rhs: Time) -> bool { op_lt(__lhs, __rhs) }

    #[inline]
    pub unsafe fn call_i32_ptr_const_i32_ptr(self, __lhs: *mut i32, __rhs: *const i32) -> bool {
        (__lhs as *const i32) < __rhs
    }

    #[inline]
    pub unsafe fn call_i32_ptr_i32_ptr(self, __lhs: *mut i32, __rhs: *mut i32) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_pair_usize_i32_pair_usize_i32(self, __lhs: pair_usize_i32, __rhs: pair_usize_i32) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_usize_i32_usize_i32(__lhs, __rhs),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }

    #[inline]
    pub unsafe fn call_SnapshotScopeId_SnapshotScopeId(self, __lhs: SnapshotScopeId, __rhs: SnapshotScopeId) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Tagged_Object_Tagged_Object(self, __lhs: Tagged_Object, __rhs: Tagged_Object) -> bool {
        __lhs.base.op_lt(__rhs.base)
    }

    #[inline]
    pub unsafe fn call_void_ptr_void_ptr(self, __lhs: *mut rt::c_void, __rhs: *mut rt::c_void) -> bool { __lhs < __rhs }
}
