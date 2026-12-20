// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler.h

use crate::lib::functional::function_2;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{BoolT, TNode};
use crate::test_::unittests::codegen::code_stub_assembler_unittest::{
    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4,
    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_5,
    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_6,
};

impl CodeStubAssembler {
    /// Variadic version of logical_or. Callable arguments are short-circuited.
    #[inline]
    pub unsafe fn logical_any_test_body_closure(
        this: *mut Self,
        first: TNode<BoolT>,
        second: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_6,
        rest: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_5,
        rest_4: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4,
    ) -> TNode<BoolT> {
        let first_node = first;
        {
            rt::temp!(t, function_2<TNode<BoolT>>);
            Self::logical_or(this, first_node, {
                function_2::<TNode<BoolT>>::construct::<LogicalAnyClosureTestBodyClosure>(
                    t.p(),
                    LogicalAnyClosureTestBodyClosure { second, rest_1: rest, rest_2: rest_4, this_: this },
                );
                t.live()
            })
        }
    }

    #[inline]
    pub unsafe fn logical_any_bool_t(
        this: *mut Self,
        first: TNode<BoolT>,
        second: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_5,
        rest: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4,
    ) -> TNode<BoolT> {
        let first_node = first;
        {
            rt::temp!(t, function_2<TNode<BoolT>>);
            Self::logical_or(this, first_node, {
                function_2::<TNode<BoolT>>::construct::<LogicalAnyClosureBoolT>(
                    t.p(),
                    LogicalAnyClosureBoolT { second, rest, this_: this },
                );
                t.live()
            })
        }
    }

    #[inline]
    pub unsafe fn logical_any_test_body_closure_move(
        this: *mut Self,
        first: TNode<BoolT>,
        second: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4,
    ) -> TNode<BoolT> {
        let first_node = first;
        {
            rt::temp!(t, function_2<TNode<BoolT>>);
            Self::logical_or(this, first_node, {
                function_2::<TNode<BoolT>>::construct::<LogicalAnyClosure>(t.p(), LogicalAnyClosure { second });
                t.live()
            })
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAnyClosure {
    pub second: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAnyClosureBoolT {
    pub second: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_5,
    pub rest: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4,
    pub this_: *mut CodeStubAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAnyClosureTestBodyClosure {
    pub second: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_6,
    pub rest_1: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_5,
    pub rest_2: *mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4,
    pub this_: *mut CodeStubAssembler,
}

impl LogicalAnyClosureTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::logical_any_bool_t(
            (*this).this_,
            CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_6::call((*this).second),
            (*this).rest_1,
            (*this).rest_2,
        )
    }
}

impl LogicalAnyClosureBoolT {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::logical_any_test_body_closure_move(
            (*this).this_,
            CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_5::call((*this).second),
            (*this).rest,
        )
    }
}

impl LogicalAnyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4::call((*this).second)
    }
}
