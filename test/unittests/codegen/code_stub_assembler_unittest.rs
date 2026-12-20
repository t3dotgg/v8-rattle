// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-stub-assembler-unittest.cc, test/unittests/codegen/code-stub-assembler-unittest.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{kSmiShiftSize, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_a44ef;
use crate::src::builtins::copies::src::compiler::code_assembler::CodeAssembler_CheckedNode_MaybeObject_1;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::VoidDescriptor;
use crate::src::codegen::tnode::{TNode_BoolT, TNode_HeapObject, TNode_MaybeObject, TNode_Object, TNode_Word32T};
use crate::src::common::globals::{JSParameterCount, allocation_type};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::handles::handles::{DirectHandle_ArrayList, DirectHandle_Code};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::{
    ArrayList, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::oddball_predicates::IsTrue_Tagged_HeapObject;
use crate::src::objects::smi::Smi;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::node_test_utils::{IsBitcastWordToTaggedSigned, IsIntPtrConstant};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_efe7_5e7ae927b22aefe7, make_unique_0b4b, make_unique_18af, make_unique_3b55, make_unique_3ea7,
    make_unique_7967, make_unique_a36d, make_unique_be8d, unique_ptr_0ffd, unique_ptr_5602, unique_ptr_5c89,
    unique_ptr_71b2, unique_ptr_c12e, unique_ptr_e0a7,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_00356, __Cr_source_location___impl_value_63e26,
    __Cr_source_location___impl_value_dd2aa, __Cr_source_location___impl_value_dd35e,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MakePredicateFormatterFromMatcher_Matcher_Node_ptr, PredicateFormatterFromMatcher_Matcher_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_CodeStubAssemblerTest, SuiteApiResolver_CodeStubAssemblerTest,
};
use crate::test_::unittests::test_utils::{TestWithContextAndZone, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

impl CodeStubAssemblerTestState {
    pub unsafe fn ctor(this: *mut Self, test: *mut CodeStubAssemblerTest) {
        CodeAssemblerState::ctor_CallInterfaceDescriptor_ref(
            this as *mut CodeAssemblerState,
            v8_TestWithIsolate::i_isolate(test as *const v8_TestWithIsolate),
            TestWithContextAndZone::zone(test as *mut TestWithContextAndZone),
            &VoidDescriptor::new().base.base,
            code_kind::FOR_TESTING,
            c"test".as_ptr(),
            builtin::NoBuiltinId,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_SmiTag_Test {
    pub base: CodeStubAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_SmiTag_Test_vtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTest_SmiTag_Test),
    pub delete: unsafe fn(*mut CodeStubAssemblerTest_SmiTag_Test),
    pub SetUp: unsafe fn(*mut CodeStubAssemblerTest_SmiTag_Test),
    pub TearDown: unsafe fn(*mut CodeStubAssemblerTest_SmiTag_Test),
    pub TestBody: unsafe fn(*mut CodeStubAssemblerTest_SmiTag_Test),
    pub Setup: unsafe fn(*mut CodeStubAssemblerTest_SmiTag_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeStubAssemblerTest_SmiTag_Test_VTABLE: rt::Const<
    (rt::VTable<CodeStubAssemblerTest_SmiTag_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTest_SmiTag_Test_vtable {
        destroy: CodeStubAssemblerTest_SmiTag_Test::dtor,
        delete: |p0| unsafe {
            CodeStubAssemblerTest_SmiTag_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeStubAssemblerTest_SmiTag_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeStubAssemblerTest_SmiTag_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeStubAssemblerTest::ctor(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeStubAssemblerTest_SmiTag_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(state, CodeStubAssemblerTestState);
        CodeStubAssemblerTestState::ctor(state, this as *mut CodeStubAssemblerTest);
        let _state = rt::guard(state);
        let mut m = rt::room!(CodeStubAssemblerForTest);
        CodeStubAssemblerForTest::ctor(&raw mut m, state);
        let _m = rt::guard(&raw mut m);
        let value = CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 44);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher_Node_ptr);
                rt::temp!(t_2, Matcher_Node_ptr);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBitcastWordToTaggedSigned(t_2.p(), {
                        IsIntPtrConstant(t_3.p(), 44 << (kSmiShiftSize + kSmiTagSize));
                        t_3.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Smi(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"m.SmiTag(value)".as_ptr(),
                    &CodeStubAssembler::SmiTag(&raw mut m.base, value),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, Matcher_Node_ptr);
                rt::temp!(t_7, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_7.p(), {
                    IsIntPtrConstant(t_8.p(), 44 >> (kSmiShiftSize + kSmiTagSize));
                    t_8.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_IntPtrT(
                    &raw mut gtest_ar,
                    t_7.live(),
                    c"m.SmiUntag(m.ReinterpretCast<Smi>(value))".as_ptr(),
                    &CodeStubAssembler::SmiUntag(
                        &raw mut m.base,
                        CodeAssembler::ReinterpretCast_Smi(&raw mut m.base.base_CodeAssembler, value.to_Node_ptr()),
                    ),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static CodeStubAssemblerTest_SmiTag_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeStubAssemblerTest_SmiTag_Test_test_info_() {
    *CodeStubAssemblerTest_SmiTag_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c89);
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmiTag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver_CodeStubAssemblerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver_CodeStubAssemblerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_5c89::release({
                *t_4.p() = make_unique_18af();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTest_SmiTag_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssemblerTest::dtor(this as *mut CodeStubAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_IntPtrMax_Test {
    pub base: CodeStubAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_IntPtrMax_Test_vtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMax_Test),
    pub delete: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMax_Test),
    pub SetUp: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMax_Test),
    pub TearDown: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMax_Test),
    pub TestBody: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMax_Test),
    pub Setup: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeStubAssemblerTest_IntPtrMax_Test_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTest_IntPtrMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTest_IntPtrMax_Test_vtable {
        destroy: CodeStubAssemblerTest_IntPtrMax_Test::dtor,
        delete: |p0| unsafe {
            CodeStubAssemblerTest_IntPtrMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeStubAssemblerTest_IntPtrMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeStubAssemblerTest_IntPtrMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeStubAssemblerTest::ctor(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeStubAssemblerTest_IntPtrMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(state, CodeStubAssemblerTestState);
        CodeStubAssemblerTestState::ctor(state, this as *mut CodeStubAssemblerTest);
        let _state = rt::guard(state);
        let mut m = rt::room!(CodeStubAssemblerForTest);
        CodeStubAssemblerForTest::ctor(&raw mut m, state);
        let _m = rt::guard(&raw mut m);
        let a = CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 100);
        let b = CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 1);
        let z = CodeStubAssembler::IntPtrMax(&raw mut m.base, a, b);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Node_ptr);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsIntPtrConstant(t_2.p(), 100);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_IntPtrT(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"z".as_ptr(),
                    &raw const z,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static CodeStubAssemblerTest_IntPtrMax_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeStubAssemblerTest_IntPtrMax_Test_test_info_() {
    *CodeStubAssemblerTest_IntPtrMax_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0a7);
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntPtrMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver_CodeStubAssemblerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver_CodeStubAssemblerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                39,
            ),
            unique_ptr_e0a7::release({
                *t_4.p() = make_unique_be8d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTest_IntPtrMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssemblerTest::dtor(this as *mut CodeStubAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_IntPtrMin_Test {
    pub base: CodeStubAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_IntPtrMin_Test_vtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMin_Test),
    pub delete: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMin_Test),
    pub SetUp: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMin_Test),
    pub TearDown: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMin_Test),
    pub TestBody: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMin_Test),
    pub Setup: unsafe fn(*mut CodeStubAssemblerTest_IntPtrMin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeStubAssemblerTest_IntPtrMin_Test_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTest_IntPtrMin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTest_IntPtrMin_Test_vtable {
        destroy: CodeStubAssemblerTest_IntPtrMin_Test::dtor,
        delete: |p0| unsafe {
            CodeStubAssemblerTest_IntPtrMin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeStubAssemblerTest_IntPtrMin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeStubAssemblerTest_IntPtrMin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeStubAssemblerTest::ctor(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeStubAssemblerTest_IntPtrMin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(state, CodeStubAssemblerTestState);
        CodeStubAssemblerTestState::ctor(state, this as *mut CodeStubAssemblerTest);
        let _state = rt::guard(state);
        let mut m = rt::room!(CodeStubAssemblerForTest);
        CodeStubAssemblerForTest::ctor(&raw mut m, state);
        let _m = rt::guard(&raw mut m);
        let a = CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 100);
        let b = CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 1);
        let z = CodeStubAssembler::IntPtrMin(&raw mut m.base, a, b);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher_Node_ptr);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsIntPtrConstant(t_2.p(), 1);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_IntPtrT(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"z".as_ptr(),
                    &raw const z,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static CodeStubAssemblerTest_IntPtrMin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeStubAssemblerTest_IntPtrMin_Test_test_info_() {
    *CodeStubAssemblerTest_IntPtrMin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c12e);
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntPtrMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver_CodeStubAssemblerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver_CodeStubAssemblerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_c12e::release({
                *t_4.p() = make_unique_a36d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTest_IntPtrMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssemblerTest::dtor(this as *mut CodeStubAssemblerTest); }
}

pub unsafe fn ExpectArrayListsEqual(array1: DirectHandle_ArrayList, array2: DirectHandle_ArrayList) {
    let array1_len =
        *SafeHeapObjectSize::base_value_a903e(&mut ArrayList::ulength(array1.op_arrow().op_arrow().op_arrow()));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_2b9b(
            &raw mut gtest_ar,
            c"array1->capacity()".as_ptr(),
            c"array2->capacity()".as_ptr(),
            &TaggedArrayBase_ArrayList_Object_HeapObject::capacity(
                array1.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject
            ),
            &TaggedArrayBase_ArrayList_Object_HeapObject::capacity(
                array2.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject
            ),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                    68,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_u32(
            &raw mut gtest_ar,
            c"array1_len".as_ptr(),
            c"array2->ulength().value()".as_ptr(),
            &raw const array1_len,
            SafeHeapObjectSize::base_value_a903e(&mut ArrayList::ulength(array2.op_arrow().op_arrow().op_arrow())),
        );
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_4, Message);
                rt::temp!(t_6, AssertHelper);
                Message::ctor(t_4.p());
                let a_5 = t_4.live() as *const Message;
                AssertHelper::ctor(
                    t_6.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                    69,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    for i in 0..array1_len {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"array1->get(i)".as_ptr(),
                c"array2->get(i)".as_ptr(),
                &TaggedArrayBase_ArrayList_Object_HeapObject::get(
                    array1.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i,
                ),
                &TaggedArrayBase_ArrayList_Object_HeapObject::get(
                    array2.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i,
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test {
    pub base: CodeStubAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test_vtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test),
    pub delete: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test),
    pub SetUp: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test),
    pub TearDown: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test),
    pub TestBody: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test),
    pub Setup: unsafe fn(
        *mut CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test_vtable {
        destroy: CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test::dtor,
        delete: |p0| unsafe {
            CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeStubAssemblerTest::ctor(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let L: u32 = 1;
        // Tests that the CSA implementation of ArrayList behave the same as the C++
        // implementation.
        let mut allocate_arraylist_in_csa = DirectHandle_Code::new();
        {
            let mut tester = rt::room!(CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(
                &raw mut tester,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                JSParameterCount(0),
                c"test".as_ptr(),
            );
            let _tester = rt::guard(&raw mut tester);
            let mut assembler = rt::room!(CodeStubAssembler);
            CodeStubAssembler::ctor(&raw mut assembler, CodeAssemblerTester::state(&raw mut tester));
            let _assembler = rt::guard(&raw mut assembler);
            let array = CodeStubAssembler::AllocateArrayList(
                &raw mut assembler,
                CodeAssembler::Uint32Constant(&raw mut assembler.base_CodeAssembler, L),
            );
            CodeStubAssembler::ArrayListSet(
                &raw mut assembler,
                array,
                CodeAssembler::Uint32Constant(&raw mut assembler.base_CodeAssembler, 0),
                TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut assembler)),
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut assembler.base_CodeAssembler,
                TNode_Object::new_ArrayList(array),
            );
            allocate_arraylist_in_csa =
                DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut tester));
        }
        let array1 = ArrayList::New_Isolate(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            L,
            allocation_type::kYoung,
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            allocate_arraylist_in_csa,
            0,
        );
        let array2 = FunctionTester::CallChecked_ArrayList(&raw mut ft);
        ExpectArrayListsEqual(array1, array2);
    }
}

pub static CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test_test_info_() {
    *CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5602);
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayListAllocateEquivalent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver_CodeStubAssemblerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver_CodeStubAssemblerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_5602::release({
                *t_4.p() = make_unique_0b4b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssemblerTest::dtor(this as *mut CodeStubAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ArrayListAddEquivalent_Test {
    pub base: CodeStubAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ArrayListAddEquivalent_Test_vtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAddEquivalent_Test),
    pub delete: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAddEquivalent_Test),
    pub SetUp: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAddEquivalent_Test),
    pub TearDown: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAddEquivalent_Test),
    pub TestBody: unsafe fn(*mut CodeStubAssemblerTest_ArrayListAddEquivalent_Test),
    pub Setup:
        unsafe fn(*mut CodeStubAssemblerTest_ArrayListAddEquivalent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeStubAssemblerTest_ArrayListAddEquivalent_Test_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTest_ArrayListAddEquivalent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTest_ArrayListAddEquivalent_Test_vtable {
        destroy: CodeStubAssemblerTest_ArrayListAddEquivalent_Test::dtor,
        delete: |p0| unsafe {
            CodeStubAssemblerTest_ArrayListAddEquivalent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeStubAssemblerTest_ArrayListAddEquivalent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeStubAssemblerTest_ArrayListAddEquivalent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeStubAssemblerTest::ctor(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeStubAssemblerTest_ArrayListAddEquivalent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let L: u32 = 1;
        // Tests that the CSA implementation of ArrayList behave the same as the C++
        // implementation.
        let mut allocate_arraylist_in_csa = DirectHandle_Code::new();
        {
            let mut tester = rt::room!(CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(
                &raw mut tester,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                JSParameterCount(0),
                c"test".as_ptr(),
            );
            let _tester = rt::guard(&raw mut tester);
            let mut assembler = rt::room!(CodeStubAssembler);
            CodeStubAssembler::ctor(&raw mut assembler, CodeAssemblerTester::state(&raw mut tester));
            let _assembler = rt::guard(&raw mut assembler);
            let mut array = CodeStubAssembler::AllocateArrayList(
                &raw mut assembler,
                CodeAssembler::Uint32Constant(&raw mut assembler.base_CodeAssembler, L),
            );
            array = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                array,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 0)),
            );
            array = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                array,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 1)),
            );
            array = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                array,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 2)),
            );
            array = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                array,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 3)),
            );
            array = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                array,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 4)),
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut assembler.base_CodeAssembler,
                TNode_Object::new_ArrayList(array),
            );
            allocate_arraylist_in_csa =
                DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut tester));
        }
        let mut array1 = ArrayList::New_Isolate(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            L,
            allocation_type::kYoung,
        );
        for i in 0..5i32 {
            array1 = ArrayList::Add(
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                array1,
                Smi::FromInt(i),
                allocation_type::kYoung,
            );
        }
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            allocate_arraylist_in_csa,
            0,
        );
        let list2 = FunctionTester::CallChecked_ArrayList(&raw mut ft);
        ExpectArrayListsEqual(array1, list2);
    }
}

pub static CodeStubAssemblerTest_ArrayListAddEquivalent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeStubAssemblerTest_ArrayListAddEquivalent_Test_test_info_() {
    *CodeStubAssemblerTest_ArrayListAddEquivalent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ffd);
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayListAddEquivalent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver_CodeStubAssemblerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver_CodeStubAssemblerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_0ffd::release({
                *t_4.p() = make_unique_3ea7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTest_ArrayListAddEquivalent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssemblerTest::dtor(this as *mut CodeStubAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ArrayListElementsEquivalent_Test {
    pub base: CodeStubAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ArrayListElementsEquivalent_Test_vtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTest_ArrayListElementsEquivalent_Test),
    pub delete: unsafe fn(*mut CodeStubAssemblerTest_ArrayListElementsEquivalent_Test),
    pub SetUp: unsafe fn(*mut CodeStubAssemblerTest_ArrayListElementsEquivalent_Test),
    pub TearDown: unsafe fn(*mut CodeStubAssemblerTest_ArrayListElementsEquivalent_Test),
    pub TestBody: unsafe fn(*mut CodeStubAssemblerTest_ArrayListElementsEquivalent_Test),
    pub Setup: unsafe fn(
        *mut CodeStubAssemblerTest_ArrayListElementsEquivalent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeStubAssemblerTest_ArrayListElementsEquivalent_Test_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTest_ArrayListElementsEquivalent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTest_ArrayListElementsEquivalent_Test_vtable {
        destroy: CodeStubAssemblerTest_ArrayListElementsEquivalent_Test::dtor,
        delete: |p0| unsafe {
            CodeStubAssemblerTest_ArrayListElementsEquivalent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeStubAssemblerTest_ArrayListElementsEquivalent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeStubAssemblerTest_ArrayListElementsEquivalent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeStubAssemblerTest::ctor(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeStubAssemblerTest_ArrayListElementsEquivalent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let L: u32 = 1;
        // Tests that the CSA implementation of ArrayList behave the same as the C++
        // implementation.
        let mut allocate_arraylist_in_csa = DirectHandle_Code::new();
        {
            let mut tester = rt::room!(CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(
                &raw mut tester,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                JSParameterCount(0),
                c"test".as_ptr(),
            );
            let _tester = rt::guard(&raw mut tester);
            let mut assembler = rt::room!(CodeStubAssembler);
            CodeStubAssembler::ctor(&raw mut assembler, CodeAssemblerTester::state(&raw mut tester));
            let _assembler = rt::guard(&raw mut assembler);
            let mut list = CodeStubAssembler::AllocateArrayList(
                &raw mut assembler,
                CodeAssembler::Uint32Constant(&raw mut assembler.base_CodeAssembler, L),
            );
            list = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                list,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 0)),
            );
            list = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                list,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 1)),
            );
            list = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                list,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 2)),
            );
            list = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                list,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 3)),
            );
            list = CodeStubAssembler::ArrayListAdd(
                &raw mut assembler,
                list,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut assembler.base_CodeAssembler, 4)),
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut assembler.base_CodeAssembler,
                TNode_Object::new_FixedArray(CodeStubAssembler::ArrayListElements(&raw mut assembler, list)),
            );
            allocate_arraylist_in_csa =
                DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut tester));
        }
        let mut array1 = ArrayList::New_Isolate(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            L,
            allocation_type::kYoung,
        );
        for i in 0..5i32 {
            array1 = ArrayList::Add(
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                array1,
                Smi::FromInt(i),
                allocation_type::kYoung,
            );
        }
        let elements1 = ArrayList::ToFixedArray(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            array1,
            allocation_type::kYoung,
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            allocate_arraylist_in_csa,
            0,
        );
        let elements2 = FunctionTester::CallChecked_FixedArray(&raw mut ft);
        let elements1_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*elements1.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let elements2_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*elements2.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"elements1_len".as_ptr(),
                c"elements2_len".as_ptr(),
                &raw const elements1_len,
                &raw const elements2_len,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        for i in 0..elements1_len {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Tagged_Object_Tagged_Object(
                    &raw mut gtest_ar,
                    c"elements1->get(i)".as_ptr(),
                    c"elements2->get(i)".as_ptr(),
                    &TaggedArrayBase_FixedArray_Object::get(
                        elements1.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    &TaggedArrayBase_FixedArray_Object::get(
                        elements2.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            157,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

pub static CodeStubAssemblerTest_ArrayListElementsEquivalent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeStubAssemblerTest_ArrayListElementsEquivalent_Test_test_info_() {
    *CodeStubAssemblerTest_ArrayListElementsEquivalent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_efe7_5e7ae927b22aefe7);
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayListElementsEquivalent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver_CodeStubAssemblerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver_CodeStubAssemblerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                126,
            ),
            __Cr_unique_ptr_efe7_5e7ae927b22aefe7::release({
                *t_4.p() = make_unique_3b55();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTest_ArrayListElementsEquivalent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssemblerTest::dtor(this as *mut CodeStubAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ShortCircuitLogicalOps_Test {
    pub base: CodeStubAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_vtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test),
    pub delete: unsafe fn(*mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test),
    pub SetUp: unsafe fn(*mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test),
    pub TearDown: unsafe fn(*mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test),
    pub TestBody: unsafe fn(*mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test),
    pub Setup:
        unsafe fn(*mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_vtable {
        destroy: CodeStubAssemblerTest_ShortCircuitLogicalOps_Test::dtor,
        delete: |p0| unsafe {
            CodeStubAssemblerTest_ShortCircuitLogicalOps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeStubAssemblerTest_ShortCircuitLogicalOps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeStubAssemblerTest::ctor(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut code = DirectHandle_Code::new();
        {
            let mut tester = rt::room!(CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(
                &raw mut tester,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                JSParameterCount(0),
                c"test".as_ptr(),
            );
            let _tester = rt::guard(&raw mut tester);
            let mut assembler = rt::room!(CodeStubAssembler);
            CodeStubAssembler::ctor(&raw mut assembler, CodeAssemblerTester::state(&raw mut tester));
            let _assembler = rt::guard(&raw mut assembler);
            let mut weak_undef = TNode_MaybeObject::new_Weak_HeapObject(CodeStubAssembler::MakeWeak(
                &raw mut assembler,
                TNode_HeapObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut assembler)),
            ));
            // Without short-circuiting, CAST(weak_undef) in the un-taken branches would
            // fail the CSA_DCHECK in CAST(MaybeObject).
            let and_false: TNode_BoolT = {
                rt::large_temp!(t_1, __Cr_function_fn_a44ef);
                CodeStubAssembler::LogicalAnd_function_fn_ref(
                    &raw mut assembler,
                    CodeStubAssembler::IsStrong(&raw mut assembler, weak_undef),
                    {
                        __Cr_function_fn_a44ef::__Cr_ctor_Lambda_void_Lambda_647_1ec8a(
                            t_1.p(),
                            CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170 {
                                assembler: &raw mut assembler,
                                weak_undef: &raw mut weak_undef,
                            },
                        );
                        t_1.live()
                    },
                )
            };
            let or_true: TNode_BoolT = {
                rt::large_temp!(t_2, __Cr_function_fn_a44ef);
                CodeStubAssembler::LogicalOr(
                    &raw mut assembler,
                    CodeStubAssembler::IsWeakOrCleared(&raw mut assembler, weak_undef),
                    {
                        __Cr_function_fn_a44ef::__Cr_ctor_Lambda_void_Lambda_647_648c1(
                            t_2.p(),
                            CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173 {
                                assembler: &raw mut assembler,
                                weak_undef: &raw mut weak_undef,
                            },
                        );
                        t_2.live()
                    },
                )
            };
            let any_true = CodeStubAssembler::LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda(
                &raw mut assembler,
                CodeStubAssembler::IsStrong(&raw mut assembler, weak_undef),
                &mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_178 {
                    assembler: &raw mut assembler,
                    weak_undef: &raw mut weak_undef,
                },
                &mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183 {
                    assembler: &raw mut assembler,
                    weak_undef: &raw mut weak_undef,
                },
                &mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184 {
                    assembler: &raw mut assembler,
                    weak_undef: &raw mut weak_undef,
                },
            );
            let ok = CodeStubAssembler::LogicalAnd(
                &raw mut assembler,
                CodeAssembler::Word32BinaryNot(
                    &raw mut assembler.base_CodeAssembler,
                    TNode_Word32T::new_BoolT(and_false),
                ),
                CodeStubAssembler::LogicalAnd(&raw mut assembler, or_true, any_true),
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut assembler.base_CodeAssembler,
                TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(&raw mut assembler, ok)),
            );
            code = DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut tester));
        }
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            code,
            0,
        );
        let result = FunctionTester::CallChecked_Oddball(&raw mut ft);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsTrue_Tagged_HeapObject(result.op_deref().base)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        194,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsTrue(*result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_test_info_() {
    *CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_71b2);
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShortCircuitLogicalOps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver_CodeStubAssemblerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver_CodeStubAssemblerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                161,
            ),
            unique_ptr_71b2::release({
                *t_4.p() = make_unique_7967();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssemblerTest::dtor(this as *mut CodeStubAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode_MaybeObject,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeStubAssembler::IsUndefined(
            (*this).assembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                (*this).assembler as *mut CodeAssembler,
                *(*this).weak_undef,
                rt::EMPTY.as_ptr(),
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dd35e.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode_MaybeObject,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeStubAssembler::IsUndefined(
            (*this).assembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                (*this).assembler as *mut CodeAssembler,
                *(*this).weak_undef,
                rt::EMPTY.as_ptr(),
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_63e26.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_178 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode_MaybeObject,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_178 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        rt::large_temp!(t_1, __Cr_function_fn_a44ef);
        CodeStubAssembler::LogicalAnd_function_fn_ref(
            (*this).assembler,
            CodeStubAssembler::IsStrong((*this).assembler, *(*this).weak_undef),
            {
                __Cr_function_fn_a44ef::__Cr_ctor_Lambda_void_Lambda_647_8b828(
                    t_1.p(),
                    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_call_Lambda {
                        assembler: (*this).assembler,
                        weak_undef: (*this).weak_undef,
                    },
                );
                t_1.live()
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_call_Lambda {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode_MaybeObject,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeStubAssembler::IsUndefined(
            (*this).assembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                (*this).assembler as *mut CodeAssembler,
                *(*this).weak_undef,
                rt::EMPTY.as_ptr(),
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00356.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode_MaybeObject,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeStubAssembler::IsWeakOrCleared((*this).assembler, *(*this).weak_undef)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode_MaybeObject,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeStubAssembler::IsUndefined(
            (*this).assembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                (*this).assembler as *mut CodeAssembler,
                *(*this).weak_undef,
                rt::EMPTY.as_ptr(),
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dd2aa.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest {
    pub base: TestWithContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_vtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTest),
    pub delete: unsafe fn(*mut CodeStubAssemblerTest),
    pub SetUp: unsafe fn(*mut CodeStubAssemblerTest),
    pub TearDown: unsafe fn(*mut CodeStubAssemblerTest),
    pub TestBody: unsafe fn(*mut CodeStubAssemblerTest),
    pub Setup: unsafe fn(*mut CodeStubAssemblerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeStubAssemblerTest_VTABLE: rt::Const<(rt::VTable<CodeStubAssemblerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeStubAssemblerTest_vtable {
            destroy: CodeStubAssemblerTest::dtor,
            delete: |p0| unsafe {
                CodeStubAssemblerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeStubAssemblerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContextAndZone::ctor(this as *mut TestWithContextAndZone);
        *(this as *mut *const rt::Table) = &raw const CodeStubAssemblerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContextAndZone::dtor(this as *mut TestWithContextAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestState {
    pub base: CodeAssemblerState,
}

impl rt::Destroy for CodeStubAssemblerTestState {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeStubAssemblerTestState) { CodeStubAssemblerTestState::dtor(this) }
}

impl CodeStubAssemblerTestState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeAssemblerState::dtor(this as *mut CodeAssemblerState); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerForTest {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for CodeStubAssemblerForTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeStubAssemblerForTest) { CodeStubAssemblerForTest::dtor(this) }
}

impl CodeStubAssemblerForTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeStubAssemblerTestState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state as *mut CodeAssemblerState);
    }
}
