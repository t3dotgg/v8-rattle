// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/bytecode-analysis-unittest.cc

use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{
    UniquePtrBytecodeAnalysisTestDiamondInLoopTest, UniquePtrBytecodeAnalysisTestDiamondLoadTest,
    UniquePtrBytecodeAnalysisTestDiamondLookupsAndBindsTest, UniquePtrBytecodeAnalysisTestEmptyBlockTest,
    UniquePtrBytecodeAnalysisTestJumpIfToBooleanTryCatchTest, UniquePtrBytecodeAnalysisTestKillingLoopInsideLoopTest,
    UniquePtrBytecodeAnalysisTestSimpleLoadTest, UniquePtrBytecodeAnalysisTestSimpleLoopTest,
    UniquePtrBytecodeAnalysisTestStoreThenLoadTest, UniquePtrBytecodeAnalysisTestSuspendPointTest,
    UniquePtrBytecodeAnalysisTestTryCatchTest, allocator, make_unique,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::VectorStringPairString;
use crate::src::ast::ast::{AstNode, TryCatchStatement};
use crate::src::base::logging::check_null;
use crate::src::codegen::handler_table::CatchPrediction;
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis;
use crate::src::compiler::bytecode_liveness_map::to_string;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::interpreter::block_coverage_builder::BlockCoverageBuilder;
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, ToBooleanMode};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLabels};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::control_flow_builders::{BreakableControlFlowBuilder, LoopBuilder, TryCatchBuilder};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_analysis_test;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest {
    pub base: TestWithIsolateAndZone,
}

impl BytecodeAnalysisTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        check_null!(*SAVE_FLAGS.p(), c"(save_flags_) == nullptr");
        let p = rt::operator_new(size_of::<SaveFlags>()) as *mut SaveFlags;
        SaveFlags::construct(p);
        *SAVE_FLAGS.p() = p;
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).ignition_elide_noneffectful_bytecodes, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).ignition_reo, false);
    }

    #[inline]
    pub unsafe fn tear_down_test_suite() {
        let p = *SAVE_FLAGS.p();
        if !p.is_null() {
            SaveFlags::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
        *SAVE_FLAGS.p() = std::ptr::null_mut::<SaveFlags>();
    }

    #[inline]
    pub unsafe fn ensure_liveness_matches(
        this: *mut Self,
        bytecode: Handle<BytecodeArray>,
        expected_liveness: *const VectorStringPairString,
    ) {
        rt::object!(
            analysis = BytecodeAnalysis::construct(
                bytecode,
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                BytecodeOffset::none(),
                true
            )
        );
        rt::object!(iterator = BytecodeArrayIterator::construct(bytecode, 0));
        let mut begin = VectorStringPairString::begin(expected_liveness);
        let end = VectorStringPairString::end(expected_liveness);
        while !eq_wrap_iter_wrap_iter::<pair<string, string>>(begin, end) {
            {
                rt::scoped!(pair<string, string>, liveness = pair::<string, string>::new_copy(begin.deref()));
                rt::object!(ss = stringstream::construct());
                print_str(
                    ostream::shl_i32(
                        print___iom_t6((ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, setw(4)),
                        BytecodeArrayIterator::current_offset(iterator),
                    ),
                    c" : ".as_ptr(),
                );
                BytecodeArrayIterator::print_current_bytecode_to(
                    iterator,
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, string);
                        EqHelper::compare_3::<string, i8, CharTraitsI8, ()>(
                            &raw mut gtest_ar,
                            c"liveness.first".as_ptr(),
                            c"ToString(*analysis.GetInLivenessFor(iterator.current_offset()))".as_ptr(),
                            &raw const liveness.first,
                            {
                                to_string(
                                    t.p(),
                                    BytecodeAnalysis::get_in_liveness_for(
                                        analysis,
                                        BytecodeArrayIterator::current_offset(iterator),
                                    ),
                                );
                                t.live()
                            },
                        );
                    }
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl_string(
                                Message::shl_i8_array::<14>(t.live(), rt::literal(b" at bytecode \0")),
                                {
                                    stringstream::str(t_2.p(), ss);
                                    t_2.live()
                                },
                            ) as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                                59,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, string);
                        EqHelper::compare_3::<string, i8, CharTraitsI8, ()>(
                            &raw mut gtest_ar,
                            c"liveness.second".as_ptr(),
                            c"ToString(*analysis.GetOutLivenessFor(iterator.current_offset()))".as_ptr(),
                            &raw const liveness.second,
                            {
                                to_string(
                                    t.p(),
                                    BytecodeAnalysis::get_out_liveness_for(
                                        analysis,
                                        BytecodeArrayIterator::current_offset(iterator),
                                    ),
                                );
                                t.live()
                            },
                        );
                    }
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl_string(
                                Message::shl_i8_array::<14>(t.live(), rt::literal(b" at bytecode \0")),
                                {
                                    stringstream::str(t_2.p(), ss);
                                    t_2.live()
                                },
                            ) as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                                64,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                BytecodeArrayIterator::advance(iterator);
            }
            __wrap_iter::<*const pair<string, string>>::inc(&raw mut begin);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayIterator::done(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc"),
                        70,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.done()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_VTABLE: rt::Const<(rt::VTable<BytecodeAnalysisTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeAnalysisTestVtable {
            destroy: BytecodeAnalysisTest::destroy,
            delete: |p0| unsafe {
                BytecodeAnalysisTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static SAVE_FLAGS: rt::Global<*mut SaveFlags> = rt::Global::new(std::ptr::null_mut::<SaveFlags>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestEmptyBlockTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestEmptyBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"EmptyBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                79,
            ))
            .0,
            get_type_id_bytecode_analysis_test(),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrBytecodeAnalysisTestEmptyBlockTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BytecodeAnalysisTestEmptyBlockTest>,
                    UniquePtrBytecodeAnalysisTestEmptyBlockTest,
                >(
                    TestFactoryImpl::<BytecodeAnalysisTestEmptyBlockTest>::new_bytecode_analysis_test_empty_block_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTestEmptyBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_EMPTY_BLOCK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestEmptyBlockTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestEmptyBlockTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestEmptyBlockTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestEmptyBlockTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestEmptyBlockTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestEmptyBlockTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestEmptyBlockTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_EMPTY_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestEmptyBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestEmptyBlockTestVtable {
        destroy: BytecodeAnalysisTestEmptyBlockTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestEmptyBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestEmptyBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestSimpleLoadTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestSimpleLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        BytecodeArrayBuilder::load_accumulator_with_register(builder, Register::new(0));
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"L...\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_SIMPLE_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_simple_load_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_SIMPLE_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SimpleLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                91,
            ))
            .0,
            get_type_id_bytecode_analysis_test(),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrBytecodeAnalysisTestSimpleLoadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BytecodeAnalysisTestSimpleLoadTest>,
                    UniquePtrBytecodeAnalysisTestSimpleLoadTest,
                >(
                    TestFactoryImpl::<BytecodeAnalysisTestSimpleLoadTest>::new_bytecode_analysis_test_simple_load_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTestSimpleLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_SIMPLE_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestSimpleLoadTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestSimpleLoadTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestSimpleLoadTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestSimpleLoadTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestSimpleLoadTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestSimpleLoadTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestSimpleLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_SIMPLE_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestSimpleLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestSimpleLoadTestVtable {
        destroy: BytecodeAnalysisTestSimpleLoadTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestSimpleLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestSimpleLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestStoreThenLoadTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestStoreThenLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"L...\0"),
        );
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"L...\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_STORE_THEN_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_store_then_load_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_STORE_THEN_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StoreThenLoad".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 108)).0, get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 108), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 108), UniquePtrBytecodeAnalysisTestStoreThenLoadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeAnalysisTestStoreThenLoadTest>, UniquePtrBytecodeAnalysisTestStoreThenLoadTest>(TestFactoryImpl::<BytecodeAnalysisTestStoreThenLoadTest>::new_bytecode_analysis_test_store_then_load_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeAnalysisTestStoreThenLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_STORE_THEN_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestStoreThenLoadTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestStoreThenLoadTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestStoreThenLoadTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestStoreThenLoadTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestStoreThenLoadTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestStoreThenLoadTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestStoreThenLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_STORE_THEN_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestStoreThenLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestStoreThenLoadTestVtable {
        destroy: BytecodeAnalysisTestStoreThenLoadTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestStoreThenLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestStoreThenLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestDiamondLoadTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestDiamondLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_2 = Register::new(2);
        let mut ld1_label = BytecodeLabel::new();
        let mut end_label = BytecodeLabel::new();
        BytecodeArrayBuilder::jump_if_true(builder, ToBooleanMode::ConvertToBoolean, &raw mut ld1_label);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"LLLL\0"),
            rt::literal(b"LLL.\0"),
        );
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"L.L.\0"),
            rt::literal(b"..L.\0"),
        );
        BytecodeArrayBuilder::jump(builder, &raw mut end_label);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"..L.\0"),
            rt::literal(b"..L.\0"),
        );
        BytecodeArrayBuilder::bind(builder, &raw mut ld1_label);
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_1);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b".LL.\0"),
            rt::literal(b"..L.\0"),
        );
        BytecodeArrayBuilder::bind(builder, &raw mut end_label);
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_2);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"..L.\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_DIAMOND_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_diamond_load_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_DIAMOND_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DiamondLoad".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 128)).0, get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 128), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 128), UniquePtrBytecodeAnalysisTestDiamondLoadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeAnalysisTestDiamondLoadTest>, UniquePtrBytecodeAnalysisTestDiamondLoadTest>(TestFactoryImpl::<BytecodeAnalysisTestDiamondLoadTest>::new_bytecode_analysis_test_diamond_load_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeAnalysisTestDiamondLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_DIAMOND_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestDiamondLoadTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestDiamondLoadTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestDiamondLoadTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestDiamondLoadTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestDiamondLoadTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestDiamondLoadTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestDiamondLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_DIAMOND_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestDiamondLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestDiamondLoadTestVtable {
        destroy: BytecodeAnalysisTestDiamondLoadTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestDiamondLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestDiamondLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestDiamondLookupsAndBindsTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestDiamondLookupsAndBindsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_2 = Register::new(2);
        let mut ld1_label = BytecodeLabel::new();
        let mut end_label = BytecodeLabel::new();
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b".LLL\0"),
            rt::literal(b"LLLL\0"),
        );
        BytecodeArrayBuilder::jump_if_true(builder, ToBooleanMode::ConvertToBoolean, &raw mut ld1_label);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"LLLL\0"),
            rt::literal(b"LLL.\0"),
        );
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"L...\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_2);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"..L.\0"),
        );
        BytecodeArrayBuilder::jump(builder, &raw mut end_label);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"..L.\0"),
            rt::literal(b"..L.\0"),
        );
        BytecodeArrayBuilder::bind(builder, &raw mut ld1_label);
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_1);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b".LL.\0"),
            rt::literal(b"..L.\0"),
        );
        BytecodeArrayBuilder::bind(builder, &raw mut end_label);
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_2);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"..L.\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_DIAMOND_LOOKUPS_AND_BINDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_diamond_lookups_and_binds_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_DIAMOND_LOOKUPS_AND_BINDS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DiamondLookupsAndBinds".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 165)).0, get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 165), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 165), UniquePtrBytecodeAnalysisTestDiamondLookupsAndBindsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeAnalysisTestDiamondLookupsAndBindsTest>, UniquePtrBytecodeAnalysisTestDiamondLookupsAndBindsTest>(TestFactoryImpl::<BytecodeAnalysisTestDiamondLookupsAndBindsTest>::new_bytecode_analysis_test_diamond_lookups_and_binds_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeAnalysisTestDiamondLookupsAndBindsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_DIAMOND_LOOKUPS_AND_BINDS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestDiamondLookupsAndBindsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestDiamondLookupsAndBindsTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestDiamondLookupsAndBindsTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestDiamondLookupsAndBindsTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestDiamondLookupsAndBindsTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestDiamondLookupsAndBindsTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestDiamondLookupsAndBindsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_DIAMOND_LOOKUPS_AND_BINDS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestDiamondLookupsAndBindsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestDiamondLookupsAndBindsTestVtable {
        destroy: BytecodeAnalysisTestDiamondLookupsAndBindsTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestDiamondLookupsAndBindsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestDiamondLookupsAndBindsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestSimpleLoopTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestSimpleLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::local!(
            spec_ = FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_2 = Register::new(2);
        // Kill r0.
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"..LL\0"),
            rt::literal(b"L.L.\0"),
        );
        {
            rt::object!(
                loop_builder = LoopBuilder::construct(
                    builder,
                    std::ptr::null_mut::<BlockCoverageBuilder>(),
                    std::ptr::null_mut::<AstNode>(),
                    spec_
                )
            );
            LoopBuilder::loop_header(loop_builder);
            BytecodeArrayBuilder::load_undefined(builder);
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L.L.\0"),
                rt::literal(b"L.LL\0"),
            );
            BytecodeArrayBuilder::jump_if_true(
                builder,
                ToBooleanMode::ConvertToBoolean,
                BytecodeLabels::make(BreakableControlFlowBuilder::break_labels(
                    loop_builder as *mut BreakableControlFlowBuilder,
                )),
            );
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L.LL\0"),
                rt::literal(b"L.L.\0"),
            );
            // Gen r0.
            BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_0);
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L...\0"),
                rt::literal(b"L..L\0"),
            );
            // Kill r2.
            BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_2);
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L..L\0"),
                rt::literal(b"L.L.\0"),
            );
            LoopBuilder::bind_continue_target(loop_builder);
            LoopBuilder::jump_to_header(loop_builder, 0, std::ptr::null_mut::<LoopBuilder>());
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L.L.\0"),
                rt::literal(b"L.L.\0"),
            );
        }
        // Gen r2.
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_2);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"..L.\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_SIMPLE_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_simple_loop_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_SIMPLE_LOOP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SimpleLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                212,
            ))
            .0,
            get_type_id_bytecode_analysis_test(),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                212,
            ),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                212,
            ),
            UniquePtrBytecodeAnalysisTestSimpleLoopTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BytecodeAnalysisTestSimpleLoopTest>,
                    UniquePtrBytecodeAnalysisTestSimpleLoopTest,
                >(
                    TestFactoryImpl::<BytecodeAnalysisTestSimpleLoopTest>::new_bytecode_analysis_test_simple_loop_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTestSimpleLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_SIMPLE_LOOP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestSimpleLoopTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestSimpleLoopTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestSimpleLoopTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestSimpleLoopTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestSimpleLoopTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestSimpleLoopTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestSimpleLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_SIMPLE_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestSimpleLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestSimpleLoopTestVtable {
        destroy: BytecodeAnalysisTestSimpleLoopTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestSimpleLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestSimpleLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestTryCatchTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestTryCatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_context = Register::new(2);
        // Kill r0.
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b".LLL\0"),
            rt::literal(b"LLL.\0"),
        );
        rt::scoped!(
            TryCatchBuilder,
            try_builder = TryCatchBuilder::new(
                builder,
                std::ptr::null_mut::<BlockCoverageBuilder>(),
                std::ptr::null_mut::<TryCatchStatement>(),
                CatchPrediction::CAUGHT
            )
        );
        TryCatchBuilder::begin_try(&raw mut try_builder, reg_context);
        // Gen r0.
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"LLL.\0"),
            rt::literal(b".LLL\0"),
        );
        // Kill r0.
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b".LLL\0"),
            rt::literal(b".LL.\0"),
        );
        BytecodeArrayBuilder::call_runtime(builder, FunctionId::Throw);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b".LL.\0"),
            rt::literal(b".LLL\0"),
        );
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_0);
        // Star can't throw, so doesn't take handler liveness
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"...L\0"),
        );
        TryCatchBuilder::end_try(&raw mut try_builder, true);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"...L\0"),
        );
        // Catch
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_1);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b".L..\0"),
            rt::literal(b"...L\0"),
        );
        TryCatchBuilder::end_catch(&raw mut try_builder);
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_TRY_CATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_try_catch_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_TRY_CATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TryCatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                260,
            ))
            .0,
            get_type_id_bytecode_analysis_test(),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(),
                260,
            ),
            UniquePtrBytecodeAnalysisTestTryCatchTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BytecodeAnalysisTestTryCatchTest>,
                    UniquePtrBytecodeAnalysisTestTryCatchTest,
                >(
                    TestFactoryImpl::<BytecodeAnalysisTestTryCatchTest>::new_bytecode_analysis_test_try_catch_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeAnalysisTestTryCatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_TRY_CATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestTryCatchTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestTryCatchTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestTryCatchTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestTryCatchTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestTryCatchTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestTryCatchTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestTryCatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_TRY_CATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestTryCatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestTryCatchTestVtable {
        destroy: BytecodeAnalysisTestTryCatchTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestTryCatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestTryCatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestDiamondInLoopTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestDiamondInLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        // For a logic diamond inside a loop, the liveness down one path of the
        // diamond should eventually propagate up the other path when the loop is
        // reprocessed.

        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::local!(
            spec_ = FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        {
            rt::object!(
                loop_builder = LoopBuilder::construct(
                    builder,
                    std::ptr::null_mut::<BlockCoverageBuilder>(),
                    std::ptr::null_mut::<AstNode>(),
                    spec_
                )
            );
            LoopBuilder::loop_header(loop_builder);
            BytecodeArrayBuilder::load_undefined(builder);
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L...\0"),
                rt::literal(b"L..L\0"),
            );
            BytecodeArrayBuilder::jump_if_true(
                builder,
                ToBooleanMode::ConvertToBoolean,
                BytecodeLabels::make(BreakableControlFlowBuilder::break_labels(
                    loop_builder as *mut BreakableControlFlowBuilder,
                )),
            );
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L..L\0"),
                rt::literal(b"L..L\0"),
            );
            let mut ld1_label = BytecodeLabel::new();
            let mut end_label = BytecodeLabel::new();
            BytecodeArrayBuilder::jump_if_true(builder, ToBooleanMode::ConvertToBoolean, &raw mut ld1_label);
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L..L\0"),
                rt::literal(b"L...\0"),
            );
            BytecodeArrayBuilder::jump(builder, &raw mut end_label);
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L...\0"),
                rt::literal(b"L...\0"),
            );
            BytecodeArrayBuilder::bind(builder, &raw mut ld1_label);
            // Gen r0.
            BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_0);
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L...\0"),
                rt::literal(b"L...\0"),
            );
            BytecodeArrayBuilder::bind(builder, &raw mut end_label);
            LoopBuilder::bind_continue_target(loop_builder);
            LoopBuilder::jump_to_header(loop_builder, 0, std::ptr::null_mut::<LoopBuilder>());
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"L...\0"),
                rt::literal(b"L...\0"),
            );
        }
        BytecodeArrayBuilder::load_undefined(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"....\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_DIAMOND_IN_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_diamond_in_loop_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_DIAMOND_IN_LOOP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DiamondInLoop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 309)).0, get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 309), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 309), UniquePtrBytecodeAnalysisTestDiamondInLoopTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeAnalysisTestDiamondInLoopTest>, UniquePtrBytecodeAnalysisTestDiamondInLoopTest>(TestFactoryImpl::<BytecodeAnalysisTestDiamondInLoopTest>::new_bytecode_analysis_test_diamond_in_loop_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeAnalysisTestDiamondInLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_DIAMOND_IN_LOOP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestDiamondInLoopTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestDiamondInLoopTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestDiamondInLoopTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestDiamondInLoopTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestDiamondInLoopTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestDiamondInLoopTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestDiamondInLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_DIAMOND_IN_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestDiamondInLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestDiamondInLoopTestVtable {
        destroy: BytecodeAnalysisTestDiamondInLoopTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestDiamondInLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestDiamondInLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestKillingLoopInsideLoopTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestKillingLoopInsideLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        // For a loop inside a loop, the inner loop has to be processed after the
        // outer loop has been processed, to ensure that it can propagate the
        // information in its header. Consider
        //
        //     0: do {
        //     1:   acc = r0;
        //     2:   acc = r1;
        //     3:   do {
        //     4:     r0 = acc;
        //     5:     break;
        //     6:   } while(true);
        //     7: } while(true);
        //
        // r0 should should be dead at 3 and 6, while r1 is live throughout. On the
        // initial pass, r1 is dead from 3-7. On the outer loop pass, it becomes live
        // in 3 and 7 (but not 4-6 because 6 only reads liveness from 3). Only after
        // the inner loop pass does it become live in 4-6. It's necessary, however, to
        // still process the inner loop when processing the outer loop, to ensure that
        // r1 becomes live in 3 (via 5), but r0 stays dead (because of 4).

        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::local!(
            spec_ = FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        {
            rt::object!(
                loop_builder = LoopBuilder::construct(
                    builder,
                    std::ptr::null_mut::<BlockCoverageBuilder>(),
                    std::ptr::null_mut::<AstNode>(),
                    spec_
                )
            );
            LoopBuilder::loop_header(loop_builder);
            // Gen r0.
            BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_0);
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"LL..\0"),
                rt::literal(b".L..\0"),
            );
            // Gen r1.
            BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_1);
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b".L..\0"),
                rt::literal(b".L.L\0"),
            );
            BytecodeArrayBuilder::jump_if_true(
                builder,
                ToBooleanMode::ConvertToBoolean,
                BytecodeLabels::make(BreakableControlFlowBuilder::break_labels(
                    loop_builder as *mut BreakableControlFlowBuilder,
                )),
            );
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b".L.L\0"),
                rt::literal(b".L..\0"),
            );
            {
                rt::object!(
                    inner_loop_builder = LoopBuilder::construct(
                        builder,
                        std::ptr::null_mut::<BlockCoverageBuilder>(),
                        std::ptr::null_mut::<AstNode>(),
                        spec_
                    )
                );
                LoopBuilder::loop_header(inner_loop_builder);
                // Kill r0.
                BytecodeArrayBuilder::load_undefined(builder);
                VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                    &raw mut expected_liveness,
                    rt::literal(b".L..\0"),
                    rt::literal(b".L.L\0"),
                );
                BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_0);
                VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                    &raw mut expected_liveness,
                    rt::literal(b".L.L\0"),
                    rt::literal(b"LL.L\0"),
                );
                BytecodeArrayBuilder::jump_if_true(
                    builder,
                    ToBooleanMode::ConvertToBoolean,
                    BytecodeLabels::make(BreakableControlFlowBuilder::break_labels(
                        inner_loop_builder as *mut BreakableControlFlowBuilder,
                    )),
                );
                VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                    &raw mut expected_liveness,
                    rt::literal(b"LL.L\0"),
                    rt::literal(b"LL..\0"),
                );
                LoopBuilder::bind_continue_target(inner_loop_builder);
                LoopBuilder::jump_to_header(inner_loop_builder, 1, loop_builder);
                VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                    &raw mut expected_liveness,
                    rt::literal(b".L..\0"),
                    rt::literal(b".L..\0"),
                );
            }
            LoopBuilder::bind_continue_target(loop_builder);
            LoopBuilder::jump_to_header(loop_builder, 0, std::ptr::null_mut::<LoopBuilder>());
            VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
                &raw mut expected_liveness,
                rt::literal(b"LL..\0"),
                rt::literal(b"LL..\0"),
            );
        }
        BytecodeArrayBuilder::load_undefined(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"....\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_KILLING_LOOP_INSIDE_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_killing_loop_inside_loop_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_KILLING_LOOP_INSIDE_LOOP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"KillingLoopInsideLoop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 364)).0, get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 364), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 364), UniquePtrBytecodeAnalysisTestKillingLoopInsideLoopTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeAnalysisTestKillingLoopInsideLoopTest>, UniquePtrBytecodeAnalysisTestKillingLoopInsideLoopTest>(TestFactoryImpl::<BytecodeAnalysisTestKillingLoopInsideLoopTest>::new_bytecode_analysis_test_killing_loop_inside_loop_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeAnalysisTestKillingLoopInsideLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_KILLING_LOOP_INSIDE_LOOP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestKillingLoopInsideLoopTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestKillingLoopInsideLoopTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestKillingLoopInsideLoopTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestKillingLoopInsideLoopTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestKillingLoopInsideLoopTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestKillingLoopInsideLoopTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestKillingLoopInsideLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_KILLING_LOOP_INSIDE_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestKillingLoopInsideLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestKillingLoopInsideLoopTestVtable {
        destroy: BytecodeAnalysisTestKillingLoopInsideLoopTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestKillingLoopInsideLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestKillingLoopInsideLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestSuspendPointTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestSuspendPointTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_gen = Register::new(2);
        let gen_jump_table = BytecodeArrayBuilder::allocate_jump_table(builder, 1, 0);
        BytecodeArrayBuilder::switch_on_generator_state(builder, reg_gen, gen_jump_table);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"..L.\0"),
            rt::literal(b"..L.\0"),
        );
        BytecodeArrayBuilder::load_undefined(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"....\0"),
            rt::literal(b"...L\0"),
        );
        // Store some arbitrary value into the generator register so that this
        // register is dead by the time we reach switch_on_generator_state (this matches
        // real generator bytecode and is DCHECKed in the bytecode analysis).
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_gen);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"..L.\0"),
        );
        BytecodeArrayBuilder::load_undefined(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"..L.\0"),
            rt::literal(b"..LL\0"),
        );
        // Reg 0 is read after the resume, so should be live up to here (and is killed
        // here).
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"..LL\0"),
            rt::literal(b"L.LL\0"),
        );
        // Reg 1 is never read, so should be dead already and this store shouldn't
        // change it.
        BytecodeArrayBuilder::store_accumulator_in_register(builder, reg_1);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"L.LL\0"),
            rt::literal(b"L.LL\0"),
        );
        BytecodeArrayBuilder::suspend_generator(builder, reg_gen, BytecodeUtils::new_register_list(0, 3), 0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"L.LL\0"),
            rt::literal(b"L.L.\0"),
        );
        BytecodeArrayBuilder::bind_bytecode_jump_table(builder, gen_jump_table, 0);
        BytecodeArrayBuilder::resume_generator(builder, reg_gen, BytecodeUtils::new_register_list(0, 1));
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"L.L.\0"),
            rt::literal(b"L...\0"),
        );
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_0);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"L...\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_SUSPEND_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_suspend_point_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_SUSPEND_POINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SuspendPoint".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 443)).0, get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 443), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 443), UniquePtrBytecodeAnalysisTestSuspendPointTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeAnalysisTestSuspendPointTest>, UniquePtrBytecodeAnalysisTestSuspendPointTest>(TestFactoryImpl::<BytecodeAnalysisTestSuspendPointTest>::new_bytecode_analysis_test_suspend_point_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeAnalysisTestSuspendPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_SUSPEND_POINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestSuspendPointTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestSuspendPointTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestSuspendPointTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestSuspendPointTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestSuspendPointTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestSuspendPointTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestSuspendPointTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_SUSPEND_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestSuspendPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestSuspendPointTestVtable {
        destroy: BytecodeAnalysisTestSuspendPointTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestSuspendPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestSuspendPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestJumpIfToBooleanTryCatchTest {
    pub base: BytecodeAnalysisTest,
}

impl BytecodeAnalysisTestJumpIfToBooleanTryCatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                3,
                3,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_1 = Register::new(1);
        let reg_context = Register::new(2);
        rt::scoped!(
            TryCatchBuilder,
            try_builder = TryCatchBuilder::new(
                builder,
                std::ptr::null_mut::<BlockCoverageBuilder>(),
                std::ptr::null_mut::<TryCatchStatement>(),
                CatchPrediction::CAUGHT
            )
        );
        TryCatchBuilder::begin_try(&raw mut try_builder, reg_context);
        let mut label = BytecodeLabel::new();
        BytecodeArrayBuilder::jump_if_true(builder, ToBooleanMode::ConvertToBoolean, &raw mut label);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"...L\0"),
        );
        BytecodeArrayBuilder::bind(builder, &raw mut label);
        TryCatchBuilder::end_try(&raw mut try_builder, true);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"...L\0"),
        );
        // Catch
        BytecodeArrayBuilder::load_accumulator_with_register(builder, reg_1);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b".L..\0"),
            rt::literal(b"...L\0"),
        );
        TryCatchBuilder::end_catch(&raw mut try_builder);
        BytecodeArrayBuilder::return_(builder);
        VectorStringPairString::emplace_back::<*const [i8; 5], *const [i8; 5], *const [i8; 5], *const [i8; 5]>(
            &raw mut expected_liveness,
            rt::literal(b"...L\0"),
            rt::literal(b"....\0"),
        );
        let bytecode = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        BytecodeAnalysisTest::ensure_liveness_matches(
            this as *mut BytecodeAnalysisTest,
            bytecode,
            &raw const expected_liveness,
        );
    }
}

pub static BYTECODE_ANALYSIS_TEST_JUMP_IF_TO_BOOLEAN_TRY_CATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_jump_if_to_boolean_try_catch_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_JUMP_IF_TO_BOOLEAN_TRY_CATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JumpIfToBooleanTryCatch".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 499)).0, get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 499), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".as_ptr(), 499), UniquePtrBytecodeAnalysisTestJumpIfToBooleanTryCatchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeAnalysisTestJumpIfToBooleanTryCatchTest>, UniquePtrBytecodeAnalysisTestJumpIfToBooleanTryCatchTest>(TestFactoryImpl::<BytecodeAnalysisTestJumpIfToBooleanTryCatchTest>::new_bytecode_analysis_test_jump_if_to_boolean_try_catch_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeAnalysisTestJumpIfToBooleanTryCatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeAnalysisTest::construct(this as *mut BytecodeAnalysisTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ANALYSIS_TEST_JUMP_IF_TO_BOOLEAN_TRY_CATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeAnalysisTest::destroy(this as *mut BytecodeAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestJumpIfToBooleanTryCatchTestVtable {
    pub destroy: unsafe fn(*mut BytecodeAnalysisTestJumpIfToBooleanTryCatchTest),
    pub delete: unsafe fn(*mut BytecodeAnalysisTestJumpIfToBooleanTryCatchTest),
    pub set_up: unsafe fn(*mut BytecodeAnalysisTestJumpIfToBooleanTryCatchTest),
    pub tear_down: unsafe fn(*mut BytecodeAnalysisTestJumpIfToBooleanTryCatchTest),
    pub test_body: unsafe fn(*mut BytecodeAnalysisTestJumpIfToBooleanTryCatchTest),
    pub setup: unsafe fn(*mut BytecodeAnalysisTestJumpIfToBooleanTryCatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ANALYSIS_TEST_JUMP_IF_TO_BOOLEAN_TRY_CATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeAnalysisTestJumpIfToBooleanTryCatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeAnalysisTestJumpIfToBooleanTryCatchTestVtable {
        destroy: BytecodeAnalysisTestJumpIfToBooleanTryCatchTest::destroy,
        delete: |p0| unsafe {
            BytecodeAnalysisTestJumpIfToBooleanTryCatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeAnalysisTestJumpIfToBooleanTryCatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
