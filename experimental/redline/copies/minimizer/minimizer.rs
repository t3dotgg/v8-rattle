// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/minimizer/minimizer.cc

use crate::experimental::redline::fast::ast::{Expression, Node};
use crate::experimental::redline::minimizer::minimizer::{
    DataflowReducerReduceClosure, ExpressionSimplifier, ExpressionSimplifierCollectSlotsClosure,
    ExpressionSimplifierCollectSlotsClosure_3, ExpressionSimplifierSlot, MinimizationHelper,
};
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorExpressionPtrAllocator, VectorExpressionSimplifierSlot,
};

/// Removes trailing elements one at a time until the oracle objects.
pub unsafe fn trim_trailing(
    list: *mut VectorExpressionPtrAllocator,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32 {
    let mut accepted: i32 = 0;
    while VectorExpressionPtrAllocator::size(list) > min_size && !MinimizationHelper::budget_exhausted(helper) {
        let last = *VectorExpressionPtrAllocator::back(list);
        VectorExpressionPtrAllocator::pop_back(list);
        if MinimizationHelper::test(helper) {
            accepted = accepted.wrapping_add(1);
        } else {
            VectorExpressionPtrAllocator::push_back(list, last);
            break;
        }
    }
    accepted
}

impl DataflowReducerReduceClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        a: *const VectorElementOfImplCorpusTypeAllocator,
        b: *const VectorElementOfImplCorpusTypeAllocator,
    ) -> bool {
        *VectorElementOfImplCorpusTypeAllocator::back_const(a) > *VectorElementOfImplCorpusTypeAllocator::back_const(b)
    }
}

impl ExpressionSimplifierCollectSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, field: *mut *mut Expression) {
        if ExpressionSimplifier::is_value_operand(*field) {
            VectorExpressionSimplifierSlot::push_back_move_move(
                (*this).slots,
                ExpressionSimplifierSlot { field: field as *mut *mut Node, loop_test: false },
            );
        }
    }
}

impl ExpressionSimplifierCollectSlotsClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, field: *mut *mut Expression) {
        if ExpressionSimplifier::is_value_operand(*field) {
            VectorExpressionSimplifierSlot::push_back_move_move(
                (*this).slots,
                ExpressionSimplifierSlot { field: field as *mut *mut Node, loop_test: true },
            );
        }
    }
}
