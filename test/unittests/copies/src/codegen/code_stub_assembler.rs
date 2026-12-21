// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler.h

use crate::lib::functional::function_3;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{BoolT, TNode};
use crate::test_::unittests::codegen::code_stub_assembler_unittest::{
    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2,
    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3,
};
use rt::{Place as _, Ptr, Text as _};

impl CodeStubAssembler {
    /// Variadic version of logical_or. Callable arguments are short-circuited.
    #[inline]
    pub unsafe fn logical_any_test_body_closure(
        &self,
        first: TNode<BoolT>,
        second: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3>,
        rest: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2>,
        rest_2: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>,
    ) -> TNode<BoolT> {
        let first_node = first;
        rt::object!(
            function_3<TNode<BoolT>>,
            t = function_3::<TNode<BoolT>>::construct::<LogicalAnyClosureTestBodyClosure>(
                LogicalAnyClosureTestBodyClosure { second, rest_1: rest, rest_2, this_: self.p() }
            )
        );
        self.logical_or(first_node, t)
    }

    #[inline]
    pub unsafe fn logical_any_bool_t(
        &self,
        first: TNode<BoolT>,
        second: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2>,
        rest: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>,
    ) -> TNode<BoolT> {
        let first_node = first;
        rt::object!(
            function_3<TNode<BoolT>>,
            t = function_3::<TNode<BoolT>>::construct::<LogicalAnyClosureBoolT>(LogicalAnyClosureBoolT {
                second,
                rest,
                this_: self.p()
            })
        );
        self.logical_or(first_node, t)
    }

    #[inline]
    pub unsafe fn logical_any_test_body_closure_move(
        &self,
        first: TNode<BoolT>,
        second: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>,
    ) -> TNode<BoolT> {
        let first_node = first;
        rt::object!(
            function_3<TNode<BoolT>>,
            t = function_3::<TNode<BoolT>>::construct::<LogicalAnyClosure>(LogicalAnyClosure { second })
        );
        self.logical_or(first_node, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAnyClosure {
    pub second: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAnyClosureBoolT {
    pub second: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2>,
    pub rest: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>,
    pub this_: Ptr<CodeStubAssembler>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAnyClosureTestBodyClosure {
    pub second: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3>,
    pub rest_1: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2>,
    pub rest_2: Ptr<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure>,
    pub this_: Ptr<CodeStubAssembler>,
}

impl LogicalAnyClosureTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<BoolT> {
        self.this_.logical_any_bool_t(self.second.call(), self.rest_1, self.rest_2)
    }
}

impl LogicalAnyClosureBoolT {
    #[inline]
    pub unsafe fn call(&self) -> TNode<BoolT> {
        self.this_.logical_any_test_body_closure_move(self.second.call(), self.rest)
    }
}

impl LogicalAnyClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<BoolT> { self.second.call() }
}
