// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-stub-assembler-unittest.cc, test/unittests/codegen/code-stub-assembler-unittest.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{kSmiShiftSize, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_efe7_5e7ae927b22aefe7, make_unique_T_712, unique_ptr_0ffd, unique_ptr_5602, unique_ptr_5c89,
    unique_ptr_71b2, unique_ptr_c12e, unique_ptr_e0a7,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::VoidDescriptor;
use crate::src::codegen::tnode::{BoolT, TNode, Word32T};
use crate::src::common::globals::{JSParameterCount, allocation_type};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState, CodeAssembler_CheckedNode_MaybeObject_1};
use crate::src::compiler::node::Node;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Oddball, Undefined};
use crate::src::objects::oddball_predicates::IsTrue_Tagged_HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{ReadOnly, Weak};
use crate::src::objects::union::MaybeObject;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::node_test_utils::{IsBitcastWordToTaggedSigned, IsIntPtrConstant};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_00356, __Cr_source_location___impl_value_63e26,
    __Cr_source_location___impl_value_dd2aa, __Cr_source_location___impl_value_dd35e,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CodeStubAssemblerTest;
use crate::test_::unittests::test_utils::{
    TestWithContextAndZone, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

impl CodeStubAssemblerTestState {
    pub unsafe fn ctor(this: *mut Self, test: *mut CodeStubAssemblerTest) {
        CodeAssemblerState::ctor_CallInterfaceDescriptor_ref(
            this as *mut CodeAssemblerState,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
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
        rt::local!(state, CodeStubAssemblerTestState);
        CodeStubAssemblerTestState::ctor(state, this as *mut CodeStubAssemblerTest);
        let _state = rt::guard(state);
        rt::local!(m, CodeStubAssemblerForTest);
        CodeStubAssemblerForTest::ctor(m, state);
        let _m = rt::guard(m);
        let value = CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 44);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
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
                    &CodeStubAssembler::SmiTag(m as *mut CodeStubAssembler, value),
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
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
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
                        m as *mut CodeStubAssembler,
                        CodeAssembler::ReinterpretCast::<Smi>(
                            &raw mut (*m).base.base_CodeAssembler,
                            value.to_Node_ptr(),
                        ),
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
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_5c89::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeStubAssemblerTest_SmiTag_Test>>(TestFactoryImpl::<
                    CodeStubAssemblerTest_SmiTag_Test,
                >::internal_new_77d59(
                ));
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
        rt::local!(state, CodeStubAssemblerTestState);
        CodeStubAssemblerTestState::ctor(state, this as *mut CodeStubAssemblerTest);
        let _state = rt::guard(state);
        rt::local!(m, CodeStubAssemblerForTest);
        CodeStubAssemblerForTest::ctor(m, state);
        let _m = rt::guard(m);
        let a = CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 100);
        let b = CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 1);
        let z = CodeStubAssembler::IntPtrMax(m as *mut CodeStubAssembler, a, b);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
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
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                39,
            ),
            unique_ptr_e0a7::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeStubAssemblerTest_IntPtrMax_Test>>(TestFactoryImpl::<
                        CodeStubAssemblerTest_IntPtrMax_Test,
                    >::internal_new_c8ab9(
                    ));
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
        rt::local!(state, CodeStubAssemblerTestState);
        CodeStubAssemblerTestState::ctor(state, this as *mut CodeStubAssemblerTest);
        let _state = rt::guard(state);
        rt::local!(m, CodeStubAssemblerForTest);
        CodeStubAssemblerForTest::ctor(m, state);
        let _m = rt::guard(m);
        let a = CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 100);
        let b = CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 1);
        let z = CodeStubAssembler::IntPtrMin(m as *mut CodeStubAssembler, a, b);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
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
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_c12e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeStubAssemblerTest_IntPtrMin_Test>>(TestFactoryImpl::<
                        CodeStubAssemblerTest_IntPtrMin_Test,
                    >::internal_new_b0b4a(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTest_IntPtrMin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssemblerTest::dtor(this as *mut CodeStubAssemblerTest); }
}

pub unsafe fn ExpectArrayListsEqual(array1: DirectHandle<ArrayList>, array2: DirectHandle<ArrayList>) {
    let array1_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
        array1.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    ));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_1e6eb::<HeapObjectSizeTag>(
            &raw mut gtest_ar,
            c"array1->capacity()".as_ptr(),
            c"array2->capacity()".as_ptr(),
            &TaggedArrayBase_ArrayList_Object_HeapObject::internal_capacity_const_1ebd6(
                array1.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            ),
            &TaggedArrayBase_ArrayList_Object_HeapObject::internal_capacity_const_1ebd6(
                array2.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_ArrayList_Object_HeapObject,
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
            StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
                array2.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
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
                &TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    array1.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i,
                ),
                &TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    array2.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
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
        let allocate_arraylist_in_csa: DirectHandle<Code> = {
            rt::local!(tester, CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(
                tester,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                JSParameterCount(0),
                c"test".as_ptr(),
            );
            let _tester = rt::guard(tester);
            rt::local!(assembler, CodeStubAssembler);
            CodeStubAssembler::ctor(assembler, CodeAssemblerTester::state(tester));
            let _assembler = rt::guard(assembler);
            let array = CodeStubAssembler::AllocateArrayList(
                assembler,
                CodeAssembler::Uint32Constant(assembler as *mut CodeAssembler, L),
            );
            CodeStubAssembler::ArrayListSet(
                assembler,
                array,
                CodeAssembler::Uint32Constant(assembler as *mut CodeAssembler, 0),
                TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(assembler)),
            );
            CodeAssembler::Return_TNode_Object(
                assembler as *mut CodeAssembler,
                TNode::<Object>::new_T::<ArrayList>(array),
            );
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(tester))
        };
        let array1 = ArrayList::New_Isolate(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            L,
            allocation_type::kYoung,
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            allocate_arraylist_in_csa,
            0,
        );
        let array2 = FunctionTester::CallChecked::<ArrayList>(ft);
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
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_5602::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test>>(
                    TestFactoryImpl::<CodeStubAssemblerTest_ArrayListAllocateEquivalent_Test>::internal_new_62967(),
                );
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
        let allocate_arraylist_in_csa: DirectHandle<Code> = {
            rt::local!(tester, CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(
                tester,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                JSParameterCount(0),
                c"test".as_ptr(),
            );
            let _tester = rt::guard(tester);
            rt::local!(assembler, CodeStubAssembler);
            CodeStubAssembler::ctor(assembler, CodeAssemblerTester::state(tester));
            let _assembler = rt::guard(assembler);
            let mut array = CodeStubAssembler::AllocateArrayList(
                assembler,
                CodeAssembler::Uint32Constant(assembler as *mut CodeAssembler, L),
            );
            array = CodeStubAssembler::ArrayListAdd(
                assembler,
                array,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 0)),
            );
            array = CodeStubAssembler::ArrayListAdd(
                assembler,
                array,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 1)),
            );
            array = CodeStubAssembler::ArrayListAdd(
                assembler,
                array,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 2)),
            );
            array = CodeStubAssembler::ArrayListAdd(
                assembler,
                array,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 3)),
            );
            array = CodeStubAssembler::ArrayListAdd(
                assembler,
                array,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 4)),
            );
            CodeAssembler::Return_TNode_Object(
                assembler as *mut CodeAssembler,
                TNode::<Object>::new_T::<ArrayList>(array),
            );
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(tester))
        };
        let mut array1 = ArrayList::New_Isolate(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            L,
            allocation_type::kYoung,
        );
        for i in 0..5i32 {
            array1 = ArrayList::Add(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                array1,
                Smi::FromInt(i),
                allocation_type::kYoung,
            );
        }
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            allocate_arraylist_in_csa,
            0,
        );
        let list2 = FunctionTester::CallChecked::<ArrayList>(ft);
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
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_0ffd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeStubAssemblerTest_ArrayListAddEquivalent_Test>>(
                    TestFactoryImpl::<CodeStubAssemblerTest_ArrayListAddEquivalent_Test>::internal_new_4d1f3(),
                );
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
        let allocate_arraylist_in_csa: DirectHandle<Code> = {
            rt::local!(tester, CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(
                tester,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                JSParameterCount(0),
                c"test".as_ptr(),
            );
            let _tester = rt::guard(tester);
            rt::local!(assembler, CodeStubAssembler);
            CodeStubAssembler::ctor(assembler, CodeAssemblerTester::state(tester));
            let _assembler = rt::guard(assembler);
            let mut list = CodeStubAssembler::AllocateArrayList(
                assembler,
                CodeAssembler::Uint32Constant(assembler as *mut CodeAssembler, L),
            );
            list = CodeStubAssembler::ArrayListAdd(
                assembler,
                list,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 0)),
            );
            list = CodeStubAssembler::ArrayListAdd(
                assembler,
                list,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 1)),
            );
            list = CodeStubAssembler::ArrayListAdd(
                assembler,
                list,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 2)),
            );
            list = CodeStubAssembler::ArrayListAdd(
                assembler,
                list,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 3)),
            );
            list = CodeStubAssembler::ArrayListAdd(
                assembler,
                list,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(assembler as *mut CodeAssembler, 4)),
            );
            CodeAssembler::Return_TNode_Object(
                assembler as *mut CodeAssembler,
                TNode::<Object>::new_T::<FixedArray>(CodeStubAssembler::ArrayListElements(assembler, list)),
            );
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(tester))
        };
        let mut array1 = ArrayList::New_Isolate(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            L,
            allocation_type::kYoung,
        );
        for i in 0..5i32 {
            array1 = ArrayList::Add(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                array1,
                Smi::FromInt(i),
                allocation_type::kYoung,
            );
        }
        let elements1 = ArrayList::ToFixedArray(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            array1,
            allocation_type::kYoung,
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            allocate_arraylist_in_csa,
            0,
        );
        let elements2 = FunctionTester::CallChecked::<FixedArray>(ft);
        let elements1_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            elements1.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let elements2_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            elements2.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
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
                    &TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        elements1.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    &TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        elements2.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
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
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                126,
            ),
            __Cr_unique_ptr_efe7_5e7ae927b22aefe7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeStubAssemblerTest_ArrayListElementsEquivalent_Test>>(
                    TestFactoryImpl::<CodeStubAssemblerTest_ArrayListElementsEquivalent_Test>::internal_new_1197d(),
                );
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
        let code: DirectHandle<Code> = {
            rt::local!(tester, CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(
                tester,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                JSParameterCount(0),
                c"test".as_ptr(),
            );
            let _tester = rt::guard(tester);
            rt::local!(assembler, CodeStubAssembler);
            CodeStubAssembler::ctor(assembler, CodeAssemblerTester::state(tester));
            let _assembler = rt::guard(assembler);
            let mut weak_undef = TNode::<MaybeObject>::new_T::<Weak<HeapObject>>(CodeStubAssembler::MakeWeak(
                assembler,
                TNode::<HeapObject>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(assembler)),
            ));
            // Without short-circuiting, CAST(weak_undef) in the un-taken branches would
            // fail the CSA_DCHECK in CAST(MaybeObject).
            let and_false: TNode<BoolT> = {
                rt::temp!(t_1, __Cr_function_7c2b3<TNode<BoolT>>);
                CodeStubAssembler::LogicalAnd_function_fn_ref(
                    assembler,
                    CodeStubAssembler::IsStrong(assembler, weak_undef),
                    {
                        __Cr_function_7c2b3::<TNode<BoolT>>::__Cr_ctor_Lambda_void_Lambda_647_1ec8a(
                            t_1.p(),
                            CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170 {
                                assembler,
                                weak_undef: &raw mut weak_undef,
                            },
                        );
                        t_1.live()
                    },
                )
            };
            let or_true: TNode<BoolT> = {
                rt::temp!(t_2, __Cr_function_7c2b3<TNode<BoolT>>);
                CodeStubAssembler::LogicalOr(assembler, CodeStubAssembler::IsWeakOrCleared(assembler, weak_undef), {
                    __Cr_function_7c2b3::<TNode<BoolT>>::__Cr_ctor_Lambda_void_Lambda_647_648c1(
                        t_2.p(),
                        CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173 {
                            assembler,
                            weak_undef: &raw mut weak_undef,
                        },
                    );
                    t_2.live()
                })
            };
            let any_true = CodeStubAssembler::LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda(
                assembler,
                CodeStubAssembler::IsStrong(assembler, weak_undef),
                &mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_178 {
                    assembler,
                    weak_undef: &raw mut weak_undef,
                },
                &mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183 {
                    assembler,
                    weak_undef: &raw mut weak_undef,
                },
                &mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184 {
                    assembler,
                    weak_undef: &raw mut weak_undef,
                },
            );
            let ok = CodeStubAssembler::LogicalAnd(
                assembler,
                CodeAssembler::Word32BinaryNot(
                    assembler as *mut CodeAssembler,
                    TNode::<Word32T>::new_T::<BoolT>(and_false),
                ),
                CodeStubAssembler::LogicalAnd(assembler, or_true, any_true),
            );
            CodeAssembler::Return_TNode_Object(
                assembler as *mut CodeAssembler,
                TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::SelectBooleanConstant(assembler, ok)),
            );
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(tester))
        };
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            code,
            0,
        );
        let result = FunctionTester::CallChecked::<Oddball>(ft);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsTrue_Tagged_HeapObject(
                    result.internal_op_deref_const_6bcd5().base,
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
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
        string::ctor_0(t_1.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            GetTypeId_CodeStubAssemblerTest(),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                161,
            ),
            unique_ptr_71b2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeStubAssemblerTest_ShortCircuitLogicalOps_Test>>(
                    TestFactoryImpl::<CodeStubAssemblerTest_ShortCircuitLogicalOps_Test>::internal_new_87b9f(),
                );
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
    pub weak_undef: *mut TNode<MaybeObject>,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::IsUndefined(
            (*this).assembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object(&mut CodeAssembler::Cast_T::<MaybeObject>(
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
    pub weak_undef: *mut TNode<MaybeObject>,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::IsUndefined(
            (*this).assembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object(&mut CodeAssembler::Cast_T::<MaybeObject>(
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
    pub weak_undef: *mut TNode<MaybeObject>,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_178 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        rt::temp!(t_1, __Cr_function_7c2b3<TNode<BoolT>>);
        CodeStubAssembler::LogicalAnd_function_fn_ref(
            (*this).assembler,
            CodeStubAssembler::IsStrong((*this).assembler, *(*this).weak_undef),
            {
                __Cr_function_7c2b3::<TNode<BoolT>>::__Cr_ctor_Lambda_void_Lambda_647_8b828(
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
    pub weak_undef: *mut TNode<MaybeObject>,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::IsUndefined(
            (*this).assembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object(&mut CodeAssembler::Cast_T::<MaybeObject>(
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
    pub weak_undef: *mut TNode<MaybeObject>,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_183 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::IsWeakOrCleared((*this).assembler, *(*this).weak_undef)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode<MaybeObject>,
}

impl CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_184 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::IsUndefined(
            (*this).assembler,
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object(&mut CodeAssembler::Cast_T::<MaybeObject>(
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
        TestWithContextAndZone::internal_ctor_b9332(this as *mut TestWithContextAndZone);
        *(this as *mut *const rt::Table) = &raw const CodeStubAssemblerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithContextAndZone::internal_dtor_1aaf9(this as *mut TestWithContextAndZone);
    }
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
