// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/bytecode-analysis-unittest.cc

use crate::lib::__iterator::wrap_iter::__wrap_iter_const_pair_string_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_pair_string_string;
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::ast::ast::{AstNode, TryCatchStatement};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis;
use crate::src::compiler::bytecode_liveness_map::ToString;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_const_pair_string_string_ptr_ref;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::Handle_BytecodeArray;
use crate::src::interpreter::block_coverage_builder::BlockCoverageBuilder;
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, bytecode_array_builder_to_boolean_mode};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLabels};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::control_flow_builders::{BreakableControlFlowBuilder, LoopBuilder, TryCatchBuilder};
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::runtime::runtime::Runtime;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5530_f5530, __Cr_unique_ptr_abe6_7abe6, __Cr_unique_ptr_ebf3_aebf3, make_unique_0ba2,
    make_unique_11db, make_unique_1525, make_unique_6444, make_unique_82a9, make_unique_8320, make_unique_8375,
    make_unique_987f, make_unique_9daf, make_unique_c88f, make_unique_f9ab, unique_ptr_1af8, unique_ptr_2503,
    unique_ptr_3042, unique_ptr_8f51, unique_ptr_a661, unique_ptr_db3f, unique_ptr_ddf1, unique_ptr_f30d,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_BytecodeAnalysisTest, SuiteApiResolver_BytecodeAnalysisTest,
};
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{TestWithIsolateAndZone, internal_TestWithIsolate};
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest),
    pub Setup: unsafe fn(*mut BytecodeAnalysisTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_VTABLE: rt::Const<(rt::VTable<BytecodeAnalysisTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeAnalysisTest_vtable {
            destroy: BytecodeAnalysisTest::dtor,
            delete: |p0| unsafe {
                BytecodeAnalysisTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytecodeAnalysisTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const BytecodeAnalysisTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        rt::check!((*BytecodeAnalysisTest_save_flags_.p()).is_null(), V8_Fatal, c"(save_flags_) == nullptr");
        let p_1 = rt::operator_new(size_of::<SaveFlags>()) as *mut SaveFlags;
        SaveFlags::ctor(p_1);
        *BytecodeAnalysisTest_save_flags_.p() = p_1;
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).ignition_elide_noneffectful_bytecodes, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).ignition_reo, false);
    }

    #[inline]
    pub unsafe fn TearDownTestSuite() {
        let p_1 = *BytecodeAnalysisTest_save_flags_.p();
        if !p_1.is_null() {
            SaveFlags::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        *BytecodeAnalysisTest_save_flags_.p() = std::ptr::null_mut::<SaveFlags>();
    }

    #[inline]
    pub unsafe fn EnsureLivenessMatches(
        this: *mut Self,
        bytecode: Handle_BytecodeArray,
        expected_liveness: *const vector_pair_string_string,
    ) {
        let mut analysis = rt::room!(BytecodeAnalysis);
        BytecodeAnalysis::ctor(
            &raw mut analysis,
            bytecode,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            BytecodeOffset::None_(),
            true,
        );
        let _analysis = rt::guard(&raw mut analysis);
        let mut iterator = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(&raw mut iterator, bytecode, 0);
        let _iterator = rt::guard(&raw mut iterator);
        let mut begin_1 = vector_pair_string_string::__Cr_begin_const_1b934(expected_liveness);
        let end_1 = vector_pair_string_string::__Cr_end_const_406a8(expected_liveness);
        while !op_eq___wrap_iter_const_pair_string_string_ptr_ref(begin_1, end_1) {
            {
                let mut liveness = rt::room!(pair_string_string);
                pair_string_string::__Cr_ctor_pair_string_string_ref_60edb(&raw mut liveness, begin_1.op_deref());
                let _liveness = rt::guard(&raw mut liveness);
                rt::large!(ss, stringstream);
                stringstream::ctor(ss);
                let _ss = rt::guard(ss);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_i8_char_traits_i8((ss as *mut u8).add(16) as *mut ostream, setw(4)),
                        BytecodeArrayIterator::current_offset(&raw const iterator),
                    ),
                    c" : ".as_ptr(),
                );
                BytecodeArrayIterator::PrintCurrentBytecodeTo(
                    &raw const iterator,
                    (ss as *mut u8).add(16) as *mut ostream,
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t_1, string);
                        EqHelper::Compare_string_string(
                            &raw mut gtest_ar,
                            c"liveness.first".as_ptr(),
                            c"ToString(*analysis.GetInLivenessFor(iterator.current_offset()))".as_ptr(),
                            &raw const liveness.first,
                            {
                                ToString(
                                    t_1.p(),
                                    BytecodeAnalysis::GetInLivenessFor(
                                        &raw const analysis,
                                        BytecodeArrayIterator::current_offset(&raw const iterator),
                                    ),
                                );
                                t_1.live()
                            },
                        );
                    }
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_4 = Message::op_shl_string(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_2df3b(
                                    t_2.live(),
                                    c" at bytecode ".as_ptr() as *const [i8; 14],
                                ),
                                {
                                    stringstream::str__const(t_3.p(), ss);
                                    t_3.live()
                                },
                            ) as *const Message;
                            AssertHelper::ctor(
                                t_5.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                                59,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_5.live(), a_4);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t_6, string);
                        EqHelper::Compare_string_string(
                            &raw mut gtest_ar,
                            c"liveness.second".as_ptr(),
                            c"ToString(*analysis.GetOutLivenessFor(iterator.current_offset()))".as_ptr(),
                            &raw const liveness.second,
                            {
                                ToString(
                                    t_6.p(),
                                    BytecodeAnalysis::GetOutLivenessFor(
                                        &raw const analysis,
                                        BytecodeArrayIterator::current_offset(&raw const iterator),
                                    ),
                                );
                                t_6.live()
                            },
                        );
                    }
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_8, string);
                            rt::temp!(t_10, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_9 = Message::op_shl_string(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_2df3b(
                                    t_7.live(),
                                    c" at bytecode ".as_ptr() as *const [i8; 14],
                                ),
                                {
                                    stringstream::str__const(t_8.p(), ss);
                                    t_8.live()
                                },
                            ) as *const Message;
                            AssertHelper::ctor(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                                64,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
                BytecodeArrayIterator::Advance(&raw mut iterator);
            }
            __wrap_iter_const_pair_string_string_ptr::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayIterator::done(&raw const iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        70,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.done()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static BytecodeAnalysisTest_save_flags_: rt::Global<*mut SaveFlags> =
    rt::Global::new(std::ptr::null_mut::<SaveFlags>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_EmptyBlock_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_EmptyBlock_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_EmptyBlock_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_EmptyBlock_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_EmptyBlock_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_EmptyBlock_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_EmptyBlock_Test),
    pub Setup: unsafe fn(*mut BytecodeAnalysisTest_EmptyBlock_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_EmptyBlock_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_EmptyBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_EmptyBlock_Test_vtable {
        destroy: BytecodeAnalysisTest_EmptyBlock_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_EmptyBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_EmptyBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_EmptyBlock_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_EmptyBlock_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_EmptyBlock_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_EmptyBlock_Test_test_info_() {
    *BytecodeAnalysisTest_EmptyBlock_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ebf3_aebf3);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                79,
            ),
            __Cr_unique_ptr_ebf3_aebf3::release({
                *t_4.p() = make_unique_f9ab();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_EmptyBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_SimpleLoad_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_SimpleLoad_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoad_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoad_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoad_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoad_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoad_Test),
    pub Setup: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_SimpleLoad_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_SimpleLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_SimpleLoad_Test_vtable {
        destroy: BytecodeAnalysisTest_SimpleLoad_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_SimpleLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_SimpleLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_SimpleLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_SimpleLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_0 = Register::new(0);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"L...".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_SimpleLoad_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_SimpleLoad_Test_test_info_() {
    *BytecodeAnalysisTest_SimpleLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ddf1);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_ddf1::release({
                *t_4.p() = make_unique_11db();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_SimpleLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_StoreThenLoad_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_StoreThenLoad_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_StoreThenLoad_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_StoreThenLoad_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_StoreThenLoad_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_StoreThenLoad_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_StoreThenLoad_Test),
    pub Setup: unsafe fn(*mut BytecodeAnalysisTest_StoreThenLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_StoreThenLoad_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_StoreThenLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_StoreThenLoad_Test_vtable {
        destroy: BytecodeAnalysisTest_StoreThenLoad_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_StoreThenLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_StoreThenLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_StoreThenLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_StoreThenLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_0 = Register::new(0);
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"L...".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"L...".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_StoreThenLoad_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_StoreThenLoad_Test_test_info_() {
    *BytecodeAnalysisTest_StoreThenLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2503);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreThenLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                108,
            ),
            unique_ptr_2503::release({
                *t_4.p() = make_unique_8320();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_StoreThenLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_DiamondLoad_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_DiamondLoad_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_DiamondLoad_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_DiamondLoad_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_DiamondLoad_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_DiamondLoad_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_DiamondLoad_Test),
    pub Setup: unsafe fn(*mut BytecodeAnalysisTest_DiamondLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_DiamondLoad_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_DiamondLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_DiamondLoad_Test_vtable {
        destroy: BytecodeAnalysisTest_DiamondLoad_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_DiamondLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_DiamondLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_DiamondLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_DiamondLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_2 = Register::new(2);
        let mut ld1_label = BytecodeLabel::new();
        let mut end_label = BytecodeLabel::new();
        BytecodeArrayBuilder::JumpIfTrue(
            builder,
            bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
            &raw mut ld1_label,
        );
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"LLLL".as_ptr() as *const [i8; 5],
            c"LLL.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"L.L.".as_ptr() as *const [i8; 5],
            c"..L.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Jump(builder, &raw mut end_label);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"..L.".as_ptr() as *const [i8; 5],
            c"..L.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Bind(builder, &raw mut ld1_label);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_1);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c".LL.".as_ptr() as *const [i8; 5],
            c"..L.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Bind(builder, &raw mut end_label);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_2);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"..L.".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_DiamondLoad_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_DiamondLoad_Test_test_info_() {
    *BytecodeAnalysisTest_DiamondLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_db3f);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                128,
            ),
            unique_ptr_db3f::release({
                *t_4.p() = make_unique_1525();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_DiamondLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_DiamondLookupsAndBinds_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_DiamondLookupsAndBinds_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_DiamondLookupsAndBinds_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_DiamondLookupsAndBinds_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_DiamondLookupsAndBinds_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_DiamondLookupsAndBinds_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_DiamondLookupsAndBinds_Test),
    pub Setup:
        unsafe fn(*mut BytecodeAnalysisTest_DiamondLookupsAndBinds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_DiamondLookupsAndBinds_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_DiamondLookupsAndBinds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_DiamondLookupsAndBinds_Test_vtable {
        destroy: BytecodeAnalysisTest_DiamondLookupsAndBinds_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_DiamondLookupsAndBinds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_DiamondLookupsAndBinds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_DiamondLookupsAndBinds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_DiamondLookupsAndBinds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_2 = Register::new(2);
        let mut ld1_label = BytecodeLabel::new();
        let mut end_label = BytecodeLabel::new();
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c".LLL".as_ptr() as *const [i8; 5],
            c"LLLL".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::JumpIfTrue(
            builder,
            bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
            &raw mut ld1_label,
        );
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"LLLL".as_ptr() as *const [i8; 5],
            c"LLL.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"L...".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_2);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"..L.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Jump(builder, &raw mut end_label);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"..L.".as_ptr() as *const [i8; 5],
            c"..L.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Bind(builder, &raw mut ld1_label);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_1);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c".LL.".as_ptr() as *const [i8; 5],
            c"..L.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Bind(builder, &raw mut end_label);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_2);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"..L.".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_DiamondLookupsAndBinds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_DiamondLookupsAndBinds_Test_test_info_() {
    *BytecodeAnalysisTest_DiamondLookupsAndBinds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f51);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondLookupsAndBinds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                165,
            ),
            unique_ptr_8f51::release({
                *t_4.p() = make_unique_c88f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_DiamondLookupsAndBinds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_SimpleLoop_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_SimpleLoop_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoop_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoop_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoop_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoop_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoop_Test),
    pub Setup: unsafe fn(*mut BytecodeAnalysisTest_SimpleLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_SimpleLoop_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_SimpleLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_SimpleLoop_Test_vtable {
        destroy: BytecodeAnalysisTest_SimpleLoop_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_SimpleLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_SimpleLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_SimpleLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_SimpleLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut spec_ = rt::room!(FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(&raw mut spec_, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_0 = Register::new(0);
        let reg_2 = Register::new(2);
        // Kill r0.
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"..LL".as_ptr() as *const [i8; 5],
            c"L.L.".as_ptr() as *const [i8; 5],
        );
        {
            rt::large!(loop_builder, LoopBuilder);
            LoopBuilder::ctor(
                loop_builder,
                builder,
                std::ptr::null_mut::<BlockCoverageBuilder>(),
                std::ptr::null_mut::<AstNode>(),
                &raw mut spec_,
            );
            let _loop_builder = rt::guard(loop_builder);
            LoopBuilder::LoopHeader(loop_builder);
            BytecodeArrayBuilder::LoadUndefined(builder);
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L.L.".as_ptr() as *const [i8; 5],
                c"L.LL".as_ptr() as *const [i8; 5],
            );
            BytecodeArrayBuilder::JumpIfTrue(
                builder,
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                BytecodeLabels::New(BreakableControlFlowBuilder::break_labels(
                    loop_builder as *mut BreakableControlFlowBuilder,
                )),
            );
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L.LL".as_ptr() as *const [i8; 5],
                c"L.L.".as_ptr() as *const [i8; 5],
            );
            // Gen r0.
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_0);
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L...".as_ptr() as *const [i8; 5],
                c"L..L".as_ptr() as *const [i8; 5],
            );
            // Kill r2.
            BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_2);
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L..L".as_ptr() as *const [i8; 5],
                c"L.L.".as_ptr() as *const [i8; 5],
            );
            LoopBuilder::BindContinueTarget(loop_builder);
            LoopBuilder::JumpToHeader(loop_builder, 0, std::ptr::null_mut::<LoopBuilder>());
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L.L.".as_ptr() as *const [i8; 5],
                c"L.L.".as_ptr() as *const [i8; 5],
            );
        }
        // Gen r2.
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_2);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"..L.".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_SimpleLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_SimpleLoop_Test_test_info_() {
    *BytecodeAnalysisTest_SimpleLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_abe6_7abe6);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    212,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                212,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                212,
            ),
            __Cr_unique_ptr_abe6_7abe6::release({
                *t_4.p() = make_unique_82a9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_SimpleLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_TryCatch_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_TryCatch_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_TryCatch_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_TryCatch_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_TryCatch_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_TryCatch_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_TryCatch_Test),
    pub Setup: unsafe fn(*mut BytecodeAnalysisTest_TryCatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_TryCatch_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_TryCatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_TryCatch_Test_vtable {
        destroy: BytecodeAnalysisTest_TryCatch_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_TryCatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_TryCatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_TryCatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_TryCatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_context = Register::new(2);
        // Kill r0.
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c".LLL".as_ptr() as *const [i8; 5],
            c"LLL.".as_ptr() as *const [i8; 5],
        );
        let mut try_builder = TryCatchBuilder::new(
            builder,
            std::ptr::null_mut::<BlockCoverageBuilder>(),
            std::ptr::null_mut::<TryCatchStatement>(),
            HandlerTable::CAUGHT,
        );
        let _try_builder = rt::guard(&raw mut try_builder);
        TryCatchBuilder::BeginTry(&raw mut try_builder, reg_context);
        // Gen r0.
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"LLL.".as_ptr() as *const [i8; 5],
            c".LLL".as_ptr() as *const [i8; 5],
        );
        // Kill r0.
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c".LLL".as_ptr() as *const [i8; 5],
            c".LL.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::CallRuntime(builder, Runtime::kThrow);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c".LL.".as_ptr() as *const [i8; 5],
            c".LLL".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_0);
        // Star can't throw, so doesn't take handler liveness
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        TryCatchBuilder::EndTry(&raw mut try_builder, true);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        // Catch
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_1);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c".L..".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        TryCatchBuilder::EndCatch(&raw mut try_builder);
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_TryCatch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_TryCatch_Test_test_info_() {
    *BytecodeAnalysisTest_TryCatch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f30d);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryCatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    260,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                260,
            ),
            unique_ptr_f30d::release({
                *t_4.p() = make_unique_8375();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_TryCatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_DiamondInLoop_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_DiamondInLoop_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_DiamondInLoop_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_DiamondInLoop_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_DiamondInLoop_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_DiamondInLoop_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_DiamondInLoop_Test),
    pub Setup: unsafe fn(*mut BytecodeAnalysisTest_DiamondInLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_DiamondInLoop_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_DiamondInLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_DiamondInLoop_Test_vtable {
        destroy: BytecodeAnalysisTest_DiamondInLoop_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_DiamondInLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_DiamondInLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_DiamondInLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_DiamondInLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut spec_ = rt::room!(FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(&raw mut spec_, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_0 = Register::new(0);
        {
            rt::large!(loop_builder, LoopBuilder);
            LoopBuilder::ctor(
                loop_builder,
                builder,
                std::ptr::null_mut::<BlockCoverageBuilder>(),
                std::ptr::null_mut::<AstNode>(),
                &raw mut spec_,
            );
            let _loop_builder = rt::guard(loop_builder);
            LoopBuilder::LoopHeader(loop_builder);
            BytecodeArrayBuilder::LoadUndefined(builder);
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L...".as_ptr() as *const [i8; 5],
                c"L..L".as_ptr() as *const [i8; 5],
            );
            BytecodeArrayBuilder::JumpIfTrue(
                builder,
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                BytecodeLabels::New(BreakableControlFlowBuilder::break_labels(
                    loop_builder as *mut BreakableControlFlowBuilder,
                )),
            );
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L..L".as_ptr() as *const [i8; 5],
                c"L..L".as_ptr() as *const [i8; 5],
            );
            let mut ld1_label = BytecodeLabel::new();
            let mut end_label = BytecodeLabel::new();
            BytecodeArrayBuilder::JumpIfTrue(
                builder,
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                &raw mut ld1_label,
            );
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L..L".as_ptr() as *const [i8; 5],
                c"L...".as_ptr() as *const [i8; 5],
            );
            BytecodeArrayBuilder::Jump(builder, &raw mut end_label);
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L...".as_ptr() as *const [i8; 5],
                c"L...".as_ptr() as *const [i8; 5],
            );
            BytecodeArrayBuilder::Bind(builder, &raw mut ld1_label);
            // Gen r0.
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_0);
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L...".as_ptr() as *const [i8; 5],
                c"L...".as_ptr() as *const [i8; 5],
            );
            BytecodeArrayBuilder::Bind(builder, &raw mut end_label);
            LoopBuilder::BindContinueTarget(loop_builder);
            LoopBuilder::JumpToHeader(loop_builder, 0, std::ptr::null_mut::<LoopBuilder>());
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"L...".as_ptr() as *const [i8; 5],
                c"L...".as_ptr() as *const [i8; 5],
            );
        }
        BytecodeArrayBuilder::LoadUndefined(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"....".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_DiamondInLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_DiamondInLoop_Test_test_info_() {
    *BytecodeAnalysisTest_DiamondInLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1af8);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondInLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                309,
            ),
            unique_ptr_1af8::release({
                *t_4.p() = make_unique_987f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_DiamondInLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_KillingLoopInsideLoop_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_KillingLoopInsideLoop_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_KillingLoopInsideLoop_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_KillingLoopInsideLoop_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_KillingLoopInsideLoop_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_KillingLoopInsideLoop_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_KillingLoopInsideLoop_Test),
    pub Setup:
        unsafe fn(*mut BytecodeAnalysisTest_KillingLoopInsideLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_KillingLoopInsideLoop_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_KillingLoopInsideLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_KillingLoopInsideLoop_Test_vtable {
        destroy: BytecodeAnalysisTest_KillingLoopInsideLoop_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_KillingLoopInsideLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_KillingLoopInsideLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_KillingLoopInsideLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_KillingLoopInsideLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut spec_ = rt::room!(FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(&raw mut spec_, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        {
            rt::large!(loop_builder, LoopBuilder);
            LoopBuilder::ctor(
                loop_builder,
                builder,
                std::ptr::null_mut::<BlockCoverageBuilder>(),
                std::ptr::null_mut::<AstNode>(),
                &raw mut spec_,
            );
            let _loop_builder = rt::guard(loop_builder);
            LoopBuilder::LoopHeader(loop_builder);
            // Gen r0.
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_0);
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"LL..".as_ptr() as *const [i8; 5],
                c".L..".as_ptr() as *const [i8; 5],
            );
            // Gen r1.
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_1);
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c".L..".as_ptr() as *const [i8; 5],
                c".L.L".as_ptr() as *const [i8; 5],
            );
            BytecodeArrayBuilder::JumpIfTrue(
                builder,
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                BytecodeLabels::New(BreakableControlFlowBuilder::break_labels(
                    loop_builder as *mut BreakableControlFlowBuilder,
                )),
            );
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c".L.L".as_ptr() as *const [i8; 5],
                c".L..".as_ptr() as *const [i8; 5],
            );
            {
                rt::large!(inner_loop_builder, LoopBuilder);
                LoopBuilder::ctor(
                    inner_loop_builder,
                    builder,
                    std::ptr::null_mut::<BlockCoverageBuilder>(),
                    std::ptr::null_mut::<AstNode>(),
                    &raw mut spec_,
                );
                let _inner_loop_builder = rt::guard(inner_loop_builder);
                LoopBuilder::LoopHeader(inner_loop_builder);
                // Kill r0.
                BytecodeArrayBuilder::LoadUndefined(builder);
                vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(&raw mut expected_liveness, c".L..".as_ptr() as *const [i8; 5], c".L.L".as_ptr() as *const [i8; 5]);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_0);
                vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(&raw mut expected_liveness, c".L.L".as_ptr() as *const [i8; 5], c"LL.L".as_ptr() as *const [i8; 5]);
                BytecodeArrayBuilder::JumpIfTrue(
                    builder,
                    bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                    BytecodeLabels::New(BreakableControlFlowBuilder::break_labels(
                        inner_loop_builder as *mut BreakableControlFlowBuilder,
                    )),
                );
                vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(&raw mut expected_liveness, c"LL.L".as_ptr() as *const [i8; 5], c"LL..".as_ptr() as *const [i8; 5]);
                LoopBuilder::BindContinueTarget(inner_loop_builder);
                LoopBuilder::JumpToHeader(inner_loop_builder, 1, loop_builder);
                vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(&raw mut expected_liveness, c".L..".as_ptr() as *const [i8; 5], c".L..".as_ptr() as *const [i8; 5]);
            }
            LoopBuilder::BindContinueTarget(loop_builder);
            LoopBuilder::JumpToHeader(loop_builder, 0, std::ptr::null_mut::<LoopBuilder>());
            vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
                &raw mut expected_liveness,
                c"LL..".as_ptr() as *const [i8; 5],
                c"LL..".as_ptr() as *const [i8; 5],
            );
        }
        BytecodeArrayBuilder::LoadUndefined(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"....".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_KillingLoopInsideLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_KillingLoopInsideLoop_Test_test_info_() {
    *BytecodeAnalysisTest_KillingLoopInsideLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3042);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KillingLoopInsideLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    364,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                364,
            ),
            unique_ptr_3042::release({
                *t_4.p() = make_unique_6444();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_KillingLoopInsideLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_SuspendPoint_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_SuspendPoint_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_SuspendPoint_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_SuspendPoint_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_SuspendPoint_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_SuspendPoint_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_SuspendPoint_Test),
    pub Setup: unsafe fn(*mut BytecodeAnalysisTest_SuspendPoint_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_SuspendPoint_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_SuspendPoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_SuspendPoint_Test_vtable {
        destroy: BytecodeAnalysisTest_SuspendPoint_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_SuspendPoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_SuspendPoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_SuspendPoint_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_SuspendPoint_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_gen = Register::new(2);
        let gen_jump_table = BytecodeArrayBuilder::AllocateJumpTable(builder, 1, 0);
        BytecodeArrayBuilder::SwitchOnGeneratorState(builder, reg_gen, gen_jump_table);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"..L.".as_ptr() as *const [i8; 5],
            c"..L.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::LoadUndefined(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"....".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        // Store some arbitrary value into the generator register so that this
        // register is dead by the time we reach SwitchOnGeneratorState (this matches
        // real generator bytecode and is DCHECKed in the bytecode analysis).
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_gen);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"..L.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::LoadUndefined(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"..L.".as_ptr() as *const [i8; 5],
            c"..LL".as_ptr() as *const [i8; 5],
        );
        // Reg 0 is read after the resume, so should be live up to here (and is killed
        // here).
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"..LL".as_ptr() as *const [i8; 5],
            c"L.LL".as_ptr() as *const [i8; 5],
        );
        // Reg 1 is never read, so should be dead already and this store shouldn't
        // change it.
        BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, reg_1);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"L.LL".as_ptr() as *const [i8; 5],
            c"L.LL".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::SuspendGenerator(builder, reg_gen, BytecodeUtils::NewRegisterList(0, 3), 0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"L.LL".as_ptr() as *const [i8; 5],
            c"L.L.".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(builder, gen_jump_table, 0);
        BytecodeArrayBuilder::ResumeGenerator(builder, reg_gen, BytecodeUtils::NewRegisterList(0, 1));
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"L.L.".as_ptr() as *const [i8; 5],
            c"L...".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_0);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"L...".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_SuspendPoint_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_SuspendPoint_Test_test_info_() {
    *BytecodeAnalysisTest_SuspendPoint_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5530_f5530);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SuspendPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    443,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                443,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                443,
            ),
            __Cr_unique_ptr_5530_f5530::release({
                *t_4.p() = make_unique_0ba2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_SuspendPoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test {
    pub base: BytecodeAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test),
    pub SetUp: unsafe fn(*mut BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test),
    pub TearDown: unsafe fn(*mut BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test),
    pub TestBody: unsafe fn(*mut BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test),
    pub Setup:
        unsafe fn(*mut BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test_vtable {
        destroy: BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test::dtor,
        delete: |p0| unsafe {
            BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeAnalysisTest::ctor(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            3,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut expected_liveness = vector_pair_string_string::new();
        let _expected_liveness = rt::guard(&raw mut expected_liveness);
        let reg_1 = Register::new(1);
        let reg_context = Register::new(2);
        let mut try_builder = TryCatchBuilder::new(
            builder,
            std::ptr::null_mut::<BlockCoverageBuilder>(),
            std::ptr::null_mut::<TryCatchStatement>(),
            HandlerTable::CAUGHT,
        );
        let _try_builder = rt::guard(&raw mut try_builder);
        TryCatchBuilder::BeginTry(&raw mut try_builder, reg_context);
        let mut label = BytecodeLabel::new();
        BytecodeArrayBuilder::JumpIfTrue(
            builder,
            bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
            &raw mut label,
        );
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        BytecodeArrayBuilder::Bind(builder, &raw mut label);
        TryCatchBuilder::EndTry(&raw mut try_builder, true);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        // Catch
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, reg_1);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c".L..".as_ptr() as *const [i8; 5],
            c"...L".as_ptr() as *const [i8; 5],
        );
        TryCatchBuilder::EndCatch(&raw mut try_builder);
        BytecodeArrayBuilder::Return(builder);
        vector_pair_string_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_1084_0ebb2(
            &raw mut expected_liveness,
            c"...L".as_ptr() as *const [i8; 5],
            c"....".as_ptr() as *const [i8; 5],
        );
        let bytecode = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        BytecodeAnalysisTest::EnsureLivenessMatches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test_test_info_() {
    *BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a661);
        string::ctor_0(t_1.p(), c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpIfToBooleanTryCatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    499,
                );
                t_2.live()
            },
            GetTypeId_BytecodeAnalysisTest(),
            SuiteApiResolver_BytecodeAnalysisTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                499,
            ),
            SuiteApiResolver_BytecodeAnalysisTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                499,
            ),
            unique_ptr_a661::release({
                *t_4.p() = make_unique_9daf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTest_JumpIfToBooleanTryCatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeAnalysisTest::dtor(this as *mut BytecodeAnalysisTest); }
}
