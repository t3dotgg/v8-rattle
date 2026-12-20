// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler.h

use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_a44ef;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::TNode_BoolT;
use crate::test_::unittests::codegen::code_stub_assembler_unittest::{
    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_178,
    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183,
    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184,
};

impl CodeStubAssembler {
    // Variadic version of LogicalOr. Callable arguments are short-circuited.
    #[inline]
    pub unsafe fn LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda(
        this: *mut Self,
        first: TNode_BoolT,
        second: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_178,
        rest: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183,
        rest_4: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184,
    ) -> TNode_BoolT {
        let mut first_node = TNode_BoolT::new();
        first_node = first;
        {
            rt::large_temp!(t_1, __Cr_function_fn_a44ef);
            Self::LogicalOr(this, first_node, {
                __Cr_function_fn_a44ef::__Cr_ctor_Lambda_void_Lambda_647_5305c(
                    t_1.p(),
                    CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda_Lambda {
                        second,
                        rest_1: rest,
                        rest_2: rest_4,
                        this_: this,
                    },
                );
                t_1.live()
            })
        }
    }

    #[inline]
    pub unsafe fn LogicalAny_TNode_BoolT_Lambda_Lambda(
        this: *mut Self,
        first: TNode_BoolT,
        second: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183,
        rest: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184,
    ) -> TNode_BoolT {
        let mut first_node = TNode_BoolT::new();
        first_node = first;
        {
            rt::large_temp!(t_1, __Cr_function_fn_a44ef);
            Self::LogicalOr(this, first_node, {
                __Cr_function_fn_a44ef::__Cr_ctor_Lambda_void_Lambda_647_80d6c(
                    t_1.p(),
                    CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda { second, rest, this_: this },
                );
                t_1.live()
            })
        }
    }

    #[inline]
    pub unsafe fn LogicalAny_TNode_BoolT_Lambda(
        this: *mut Self,
        first: TNode_BoolT,
        second: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184,
    ) -> TNode_BoolT {
        let mut first_node = TNode_BoolT::new();
        first_node = first;
        {
            rt::large_temp!(t_1, __Cr_function_fn_a44ef);
            Self::LogicalOr(this, first_node, {
                __Cr_function_fn_a44ef::__Cr_ctor_Lambda_void_Lambda_647_6cc23(
                    t_1.p(),
                    CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda { second },
                );
                t_1.live()
            })
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda {
    pub second: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda {
    pub second: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183,
    pub rest: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184,
    pub this_: *mut CodeStubAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda_Lambda {
    pub second: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_178,
    pub rest_1: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183,
    pub rest_2: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184,
    pub this_: *mut CodeStubAssembler,
}

impl CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeStubAssembler::LogicalAny_TNode_BoolT_Lambda_Lambda(
            (*this).this_,
            CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_178::call((*this).second),
            (*this).rest_1,
            (*this).rest_2,
        )
    }
}

impl CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeStubAssembler::LogicalAny_TNode_BoolT_Lambda(
            (*this).this_,
            CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183::call((*this).second),
            (*this).rest,
        )
    }
}

impl CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184::call((*this).second)
    }
}
