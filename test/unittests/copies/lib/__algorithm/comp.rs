//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/comp.h

use crate::lib::__algorithm::comp::{__Cr___less_9257e, __equal_to};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__utility::pair::pair;
use crate::lib::third_party::abseil_cpp::absl::time::time::{Time, op_lt};
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::copies::lib::__utility::pair::{op_cmp_usize_i32_usize_i32, op_eq_const_Key_Key_const_Key_Key};
use crate::test_::unittests::objects::intl_unittest::op_eq;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;

impl __equal_to {
    #[inline]
    pub unsafe fn call_81d5(
        self,
        __x: *const pair<InterpreterState_Key, InterpreterState_Key>,
        __y: *const pair<InterpreterState_Key, InterpreterState_Key>,
    ) -> bool {
        op_eq_const_Key_Key_const_Key_Key(__x, __y)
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
        __x.base.op_eq::<1>(__y.base)
    }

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
}

impl __Cr___less_9257e {
    #[inline]
    pub unsafe fn call_Time_Time(self, __lhs: Time, __rhs: Time) -> bool { op_lt(__lhs, __rhs) }

    #[inline]
    pub unsafe fn call_pair_usize_i32_pair_usize_i32(self, __lhs: pair<usize, i32>, __rhs: pair<usize, i32>) -> bool {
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
}
