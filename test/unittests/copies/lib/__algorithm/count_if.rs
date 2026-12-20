// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/count_if.h

use crate::lib::__functional::identity::__identity;
use crate::src::compiler::turboshaft::graph::Graph_OperationIterator_Operation_Graph;
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CountOp_Lambda;
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_Operation_ref, __invoke___identity_ref_Operation_ref,
};

#[inline]
pub unsafe fn __count_if_1162(
    mut __first: Graph_OperationIterator_Operation_Graph,
    __last: Graph_OperationIterator_Operation_Graph,
    __pred: *mut TestInstance_CountOp_Lambda,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while __first.op_ne(__last) {
        if __invoke_Lambda_ref_Operation_ref(
            __pred,
            __invoke___identity_ref_Operation_ref(
                __proj,
                Graph_OperationIterator_Operation_Graph::op_deref(&raw mut __first),
            ),
        ) {
            counter = counter.wrapping_add(1);
        }
        Graph_OperationIterator_Operation_Graph::op_inc(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if_68a1(
    __first: Graph_OperationIterator_Operation_Graph,
    __last: Graph_OperationIterator_Operation_Graph,
    mut __pred: TestInstance_CountOp_Lambda,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if_1162(__first, __last, &raw mut __pred, proj)
}
