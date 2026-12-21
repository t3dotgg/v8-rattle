// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/bytecode-analysis-unittest.cc

use std::ptr;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    UniquePtrBytecodeAnalysisTestDiamondInLoopTest, UniquePtrBytecodeAnalysisTestDiamondLoadTest,
    UniquePtrBytecodeAnalysisTestDiamondLookupsAndBindsTest, UniquePtrBytecodeAnalysisTestEmptyBlockTest,
    UniquePtrBytecodeAnalysisTestJumpIfToBooleanTryCatchTest, UniquePtrBytecodeAnalysisTestKillingLoopInsideLoopTest,
    UniquePtrBytecodeAnalysisTestSimpleLoadTest, UniquePtrBytecodeAnalysisTestSimpleLoopTest,
    UniquePtrBytecodeAnalysisTestStoreThenLoadTest, UniquePtrBytecodeAnalysisTestSuspendPointTest,
    UniquePtrBytecodeAnalysisTestTryCatchTest, allocator, make_unique,
};
use crate::lib::ostream::print_str;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::VectorStringPairString;
use crate::src::base::logging::check_null;
use crate::src::codegen::handler_table::CatchPrediction;
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis;
use crate::src::compiler::bytecode_liveness_map::to_string;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::Handle_2;
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, ToBooleanMode};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_label::BytecodeLabel;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::control_flow_builders::{LoopBuilder, TryCatchBuilder};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_analysis_test;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeAnalysisTest, base: TestWithIsolateAndZone);

impl BytecodeAnalysisTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        check_null!(*SAVE_FLAGS.p(), c"(save_flags_) == nullptr");
        let p = rt::operator_new(size_of::<SaveFlags>()).cast::<SaveFlags>();
        p.construct();
        *SAVE_FLAGS.p().m() = p;
        V8_FLAGS.ignition_elide_noneffectful_bytecodes.set(false);
        V8_FLAGS.ignition_reo.set(false);
    }

    #[inline]
    pub unsafe fn tear_down_test_suite() {
        let p = *SAVE_FLAGS.p();
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
        *SAVE_FLAGS.p().m() = Ptr::null();
    }

    #[inline]
    pub unsafe fn ensure_liveness_matches(
        &self,
        bytecode: Handle_2<BytecodeArray>,
        expected_liveness: Ptr<VectorStringPairString>,
    ) {
        rt::object!(analysis = BytecodeAnalysis::construct(bytecode, self.zone(), BytecodeOffset::none(), true));
        rt::object!(iterator = BytecodeArrayIterator::construct(bytecode, 0));
        let begin = expected_liveness.begin();
        let end = expected_liveness.end();
        while !eq_wrap_iter(begin, end) {
            {
                rt::scoped!(pair<string, string>, liveness = pair::new_copy_string_pair(begin.deref()));
                rt::object!(ss = stringstream::construct());
                print_str(
                    print___iom_t6(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setw(4))
                        .shl_i32(iterator.current_offset()),
                    c" : ".p(),
                );
                iterator.print_current_bytecode_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, string);
                        to_string(t.p(), analysis.get_in_liveness_for(iterator.current_offset()));
                        EqHelper::compare_string(
                            gtest_ar.p(),
                            c"liveness.first".p(),
                            c"ToString(*analysis.GetInLivenessFor(iterator.current_offset()))".p(),
                            liveness.first.p(),
                            t.live(),
                        );
                    }
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::temp!(t_2, string);
                        let a = t.shl_i8_array::<14>(Ptr::new(rt::literal(b" at bytecode \0"))).shl_string({
                            ss.str(t_2.p());
                            t_2.live()
                        });
                        rt::object!(
                            t_3 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                                59,
                                gtest_ar.failure_message()
                            )
                        );
                        t_3.assign(a);
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, string);
                        to_string(t.p(), analysis.get_out_liveness_for(iterator.current_offset()));
                        EqHelper::compare_string(
                            gtest_ar.p(),
                            c"liveness.second".p(),
                            c"ToString(*analysis.GetOutLivenessFor(iterator.current_offset()))".p(),
                            liveness.second.p(),
                            t.live(),
                        );
                    }
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::temp!(t_2, string);
                        let a = t.shl_i8_array::<14>(Ptr::new(rt::literal(b" at bytecode \0"))).shl_string({
                            ss.str(t_2.p());
                            t_2.live()
                        });
                        rt::object!(
                            t_3 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                                64,
                                gtest_ar.failure_message()
                            )
                        );
                        t_3.assign(a);
                    }
                }
                iterator.advance();
            }
            begin.inc();
        }
        expect_true_2!(
            iterator.done(),
            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc",
            c"iterator.done()",
            70
        );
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
        type_info: ptr::null(),
        slots: BytecodeAnalysisTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub static SAVE_FLAGS: rt::Global<Ptr<SaveFlags>> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestEmptyBlockTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestEmptyBlockTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestEmptyBlockTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyBlock".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    79,
                ))
                .0,
            ),
            get_type_id_bytecode_analysis_test(),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                79,
            ),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                79,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestEmptyBlockTest>(
                    TestFactoryImpl::<BytecodeAnalysisTestEmptyBlockTest>::new_bytecode_analysis_test_empty_block_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeAnalysisTestEmptyBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_EMPTY_BLOCK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestEmptyBlockTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestSimpleLoadTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestSimpleLoadTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestSimpleLoadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        builder.load_accumulator_with_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"L...\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_SIMPLE_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_simple_load_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_SIMPLE_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SimpleLoad".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    91,
                ))
                .0,
            ),
            get_type_id_bytecode_analysis_test(),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                91,
            ),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                91,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestSimpleLoadTest>(
                    TestFactoryImpl::<BytecodeAnalysisTestSimpleLoadTest>::new_bytecode_analysis_test_simple_load_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeAnalysisTestSimpleLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_SIMPLE_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestSimpleLoadTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestStoreThenLoadTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestStoreThenLoadTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestStoreThenLoadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        builder.store_accumulator_in_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"L...\0")),
        );
        builder.load_accumulator_with_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"L...\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_STORE_THEN_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_store_then_load_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_STORE_THEN_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreThenLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 108)).0), get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 108), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 108), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestStoreThenLoadTest>(TestFactoryImpl::<BytecodeAnalysisTestStoreThenLoadTest>::new_bytecode_analysis_test_store_then_load_test())).0).release().cast())
    };
}

impl BytecodeAnalysisTestStoreThenLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_STORE_THEN_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestStoreThenLoadTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestDiamondLoadTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestDiamondLoadTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestDiamondLoadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_2 = Register::new(2);
        let mut ld1_label = BytecodeLabel::new();
        let mut end_label = BytecodeLabel::new();
        builder.jump_if_true(ToBooleanMode::ConvertToBoolean, ld1_label.p());
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"LLLL\0")),
            Ptr::new(rt::literal(b"LLL.\0")),
        );
        builder.load_accumulator_with_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"L.L.\0")),
            Ptr::new(rt::literal(b"..L.\0")),
        );
        builder.jump(end_label.p());
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"..L.\0")),
            Ptr::new(rt::literal(b"..L.\0")),
        );
        builder.bind(ld1_label.p());
        builder.load_accumulator_with_register(reg_1);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b".LL.\0")),
            Ptr::new(rt::literal(b"..L.\0")),
        );
        builder.bind(end_label.p());
        builder.load_accumulator_with_register(reg_2);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"..L.\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_DIAMOND_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_diamond_load_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_DIAMOND_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiamondLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 128)).0), get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 128), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 128), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestDiamondLoadTest>(TestFactoryImpl::<BytecodeAnalysisTestDiamondLoadTest>::new_bytecode_analysis_test_diamond_load_test())).0).release().cast())
    };
}

impl BytecodeAnalysisTestDiamondLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_DIAMOND_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestDiamondLoadTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestDiamondLookupsAndBindsTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestDiamondLookupsAndBindsTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestDiamondLookupsAndBindsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_2 = Register::new(2);
        let mut ld1_label = BytecodeLabel::new();
        let mut end_label = BytecodeLabel::new();
        builder.store_accumulator_in_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b".LLL\0")),
            Ptr::new(rt::literal(b"LLLL\0")),
        );
        builder.jump_if_true(ToBooleanMode::ConvertToBoolean, ld1_label.p());
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"LLLL\0")),
            Ptr::new(rt::literal(b"LLL.\0")),
        );
        builder.load_accumulator_with_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"L...\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.store_accumulator_in_register(reg_2);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"..L.\0")),
        );
        builder.jump(end_label.p());
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"..L.\0")),
            Ptr::new(rt::literal(b"..L.\0")),
        );
        builder.bind(ld1_label.p());
        builder.load_accumulator_with_register(reg_1);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b".LL.\0")),
            Ptr::new(rt::literal(b"..L.\0")),
        );
        builder.bind(end_label.p());
        builder.load_accumulator_with_register(reg_2);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"..L.\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_DIAMOND_LOOKUPS_AND_BINDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_diamond_lookups_and_binds_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_DIAMOND_LOOKUPS_AND_BINDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiamondLookupsAndBinds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 165)).0), get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 165), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 165), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestDiamondLookupsAndBindsTest>(TestFactoryImpl::<BytecodeAnalysisTestDiamondLookupsAndBindsTest>::new_bytecode_analysis_test_diamond_lookups_and_binds_test())).0).release().cast())
    };
}

impl BytecodeAnalysisTestDiamondLookupsAndBindsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_DIAMOND_LOOKUPS_AND_BINDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestDiamondLookupsAndBindsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestSimpleLoopTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestSimpleLoopTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestSimpleLoopTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::local!(spec_ = FeedbackVectorSpec::construct(self.zone()));
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_2 = Register::new(2);
        // Kill r0.
        builder.store_accumulator_in_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"..LL\0")),
            Ptr::new(rt::literal(b"L.L.\0")),
        );
        {
            rt::object!(loop_builder = LoopBuilder::construct(builder, Ptr::null(), Ptr::null(), spec_));
            loop_builder.loop_header();
            builder.load_undefined();
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L.L.\0")),
                Ptr::new(rt::literal(b"L.LL\0")),
            );
            builder.jump_if_true(ToBooleanMode::ConvertToBoolean, loop_builder.break_labels().make());
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L.LL\0")),
                Ptr::new(rt::literal(b"L.L.\0")),
            );
            // Gen r0.
            builder.load_accumulator_with_register(reg_0);
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L...\0")),
                Ptr::new(rt::literal(b"L..L\0")),
            );
            // Kill r2.
            builder.store_accumulator_in_register(reg_2);
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L..L\0")),
                Ptr::new(rt::literal(b"L.L.\0")),
            );
            loop_builder.bind_continue_target();
            loop_builder.jump_to_header(0, Ptr::null());
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L.L.\0")),
                Ptr::new(rt::literal(b"L.L.\0")),
            );
        }
        // Gen r2.
        builder.load_accumulator_with_register(reg_2);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"..L.\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_SIMPLE_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_simple_loop_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_SIMPLE_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SimpleLoop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    212,
                ))
                .0,
            ),
            get_type_id_bytecode_analysis_test(),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                212,
            ),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                212,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestSimpleLoopTest>(
                    TestFactoryImpl::<BytecodeAnalysisTestSimpleLoopTest>::new_bytecode_analysis_test_simple_loop_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeAnalysisTestSimpleLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_SIMPLE_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestSimpleLoopTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestTryCatchTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestTryCatchTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestTryCatchTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_context = Register::new(2);
        // Kill r0.
        builder.store_accumulator_in_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b".LLL\0")),
            Ptr::new(rt::literal(b"LLL.\0")),
        );
        rt::scoped!(
            TryCatchBuilder,
            try_builder = TryCatchBuilder::new(builder, Ptr::null(), Ptr::null(), CatchPrediction::CAUGHT)
        );
        try_builder.begin_try(reg_context);
        // Gen r0.
        builder.load_accumulator_with_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"LLL.\0")),
            Ptr::new(rt::literal(b".LLL\0")),
        );
        // Kill r0.
        builder.store_accumulator_in_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b".LLL\0")),
            Ptr::new(rt::literal(b".LL.\0")),
        );
        builder.call_runtime(FunctionId::Throw);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b".LL.\0")),
            Ptr::new(rt::literal(b".LLL\0")),
        );
        builder.store_accumulator_in_register(reg_0);
        // Star can't throw, so doesn't take handler liveness
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        try_builder.end_try(true);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        // Catch
        builder.load_accumulator_with_register(reg_1);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b".L..\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        try_builder.end_catch();
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_TRY_CATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_try_catch_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_TRY_CATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TryCatch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    260,
                ))
                .0,
            ),
            get_type_id_bytecode_analysis_test(),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                260,
            ),
            SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(
                c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(),
                260,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestTryCatchTest>(
                    TestFactoryImpl::<BytecodeAnalysisTestTryCatchTest>::new_bytecode_analysis_test_try_catch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeAnalysisTestTryCatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_TRY_CATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestTryCatchTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestDiamondInLoopTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestDiamondInLoopTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestDiamondInLoopTest {
    pub unsafe fn test_body(&self) {
        // For a logic diamond inside a loop, the liveness down one path of the
        // diamond should eventually propagate up the other path when the loop is
        // reprocessed.

        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::local!(spec_ = FeedbackVectorSpec::construct(self.zone()));
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        {
            rt::object!(loop_builder = LoopBuilder::construct(builder, Ptr::null(), Ptr::null(), spec_));
            loop_builder.loop_header();
            builder.load_undefined();
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L...\0")),
                Ptr::new(rt::literal(b"L..L\0")),
            );
            builder.jump_if_true(ToBooleanMode::ConvertToBoolean, loop_builder.break_labels().make());
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L..L\0")),
                Ptr::new(rt::literal(b"L..L\0")),
            );
            let mut ld1_label = BytecodeLabel::new();
            let mut end_label = BytecodeLabel::new();
            builder.jump_if_true(ToBooleanMode::ConvertToBoolean, ld1_label.p());
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L..L\0")),
                Ptr::new(rt::literal(b"L...\0")),
            );
            builder.jump(end_label.p());
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L...\0")),
                Ptr::new(rt::literal(b"L...\0")),
            );
            builder.bind(ld1_label.p());
            // Gen r0.
            builder.load_accumulator_with_register(reg_0);
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L...\0")),
                Ptr::new(rt::literal(b"L...\0")),
            );
            builder.bind(end_label.p());
            loop_builder.bind_continue_target();
            loop_builder.jump_to_header(0, Ptr::null());
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"L...\0")),
                Ptr::new(rt::literal(b"L...\0")),
            );
        }
        builder.load_undefined();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"....\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_DIAMOND_IN_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_diamond_in_loop_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_DIAMOND_IN_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiamondInLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 309)).0), get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 309), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 309), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestDiamondInLoopTest>(TestFactoryImpl::<BytecodeAnalysisTestDiamondInLoopTest>::new_bytecode_analysis_test_diamond_in_loop_test())).0).release().cast())
    };
}

impl BytecodeAnalysisTestDiamondInLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_DIAMOND_IN_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestDiamondInLoopTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestKillingLoopInsideLoopTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestKillingLoopInsideLoopTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestKillingLoopInsideLoopTest {
    pub unsafe fn test_body(&self) {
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
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::local!(spec_ = FeedbackVectorSpec::construct(self.zone()));
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        {
            rt::object!(loop_builder = LoopBuilder::construct(builder, Ptr::null(), Ptr::null(), spec_));
            loop_builder.loop_header();
            // Gen r0.
            builder.load_accumulator_with_register(reg_0);
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"LL..\0")),
                Ptr::new(rt::literal(b".L..\0")),
            );
            // Gen r1.
            builder.load_accumulator_with_register(reg_1);
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b".L..\0")),
                Ptr::new(rt::literal(b".L.L\0")),
            );
            builder.jump_if_true(ToBooleanMode::ConvertToBoolean, loop_builder.break_labels().make());
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b".L.L\0")),
                Ptr::new(rt::literal(b".L..\0")),
            );
            {
                rt::object!(inner_loop_builder = LoopBuilder::construct(builder, Ptr::null(), Ptr::null(), spec_));
                inner_loop_builder.loop_header();
                // Kill r0.
                builder.load_undefined();
                expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                    Ptr::new(rt::literal(b".L..\0")),
                    Ptr::new(rt::literal(b".L.L\0")),
                );
                builder.store_accumulator_in_register(reg_0);
                expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                    Ptr::new(rt::literal(b".L.L\0")),
                    Ptr::new(rt::literal(b"LL.L\0")),
                );
                builder.jump_if_true(ToBooleanMode::ConvertToBoolean, inner_loop_builder.break_labels().make());
                expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                    Ptr::new(rt::literal(b"LL.L\0")),
                    Ptr::new(rt::literal(b"LL..\0")),
                );
                inner_loop_builder.bind_continue_target();
                inner_loop_builder.jump_to_header(1, loop_builder);
                expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                    Ptr::new(rt::literal(b".L..\0")),
                    Ptr::new(rt::literal(b".L..\0")),
                );
            }
            loop_builder.bind_continue_target();
            loop_builder.jump_to_header(0, Ptr::null());
            expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
                Ptr::new(rt::literal(b"LL..\0")),
                Ptr::new(rt::literal(b"LL..\0")),
            );
        }
        builder.load_undefined();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"....\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_KILLING_LOOP_INSIDE_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_killing_loop_inside_loop_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_KILLING_LOOP_INSIDE_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"KillingLoopInsideLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 364)).0), get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 364), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 364), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestKillingLoopInsideLoopTest>(TestFactoryImpl::<BytecodeAnalysisTestKillingLoopInsideLoopTest>::new_bytecode_analysis_test_killing_loop_inside_loop_test())).0).release().cast())
    };
}

impl BytecodeAnalysisTestKillingLoopInsideLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_KILLING_LOOP_INSIDE_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestKillingLoopInsideLoopTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestSuspendPointTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestSuspendPointTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestSuspendPointTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let reg_gen = Register::new(2);
        let gen_jump_table = builder.allocate_jump_table(1, 0);
        builder.switch_on_generator_state(reg_gen, gen_jump_table);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"..L.\0")),
            Ptr::new(rt::literal(b"..L.\0")),
        );
        builder.load_undefined();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"....\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        // Store some arbitrary value into the generator register so that this
        // register is dead by the time we reach switch_on_generator_state (this matches
        // real generator bytecode and is DCHECKed in the bytecode analysis).
        builder.store_accumulator_in_register(reg_gen);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"..L.\0")),
        );
        builder.load_undefined();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"..L.\0")),
            Ptr::new(rt::literal(b"..LL\0")),
        );
        // Reg 0 is read after the resume, so should be live up to here (and is killed
        // here).
        builder.store_accumulator_in_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"..LL\0")),
            Ptr::new(rt::literal(b"L.LL\0")),
        );
        // Reg 1 is never read, so should be dead already and this store shouldn't
        // change it.
        builder.store_accumulator_in_register(reg_1);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"L.LL\0")),
            Ptr::new(rt::literal(b"L.LL\0")),
        );
        builder.suspend_generator(reg_gen, BytecodeUtils::new_register_list(0, 3), 0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"L.LL\0")),
            Ptr::new(rt::literal(b"L.L.\0")),
        );
        builder.bind_bytecode_jump_table(gen_jump_table, 0);
        builder.resume_generator(reg_gen, BytecodeUtils::new_register_list(0, 1));
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"L.L.\0")),
            Ptr::new(rt::literal(b"L...\0")),
        );
        builder.load_accumulator_with_register(reg_0);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"L...\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_SUSPEND_POINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_suspend_point_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_SUSPEND_POINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"SuspendPoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 443)).0), get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 443), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 443), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestSuspendPointTest>(TestFactoryImpl::<BytecodeAnalysisTestSuspendPointTest>::new_bytecode_analysis_test_suspend_point_test())).0).release().cast())
    };
}

impl BytecodeAnalysisTestSuspendPointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_SUSPEND_POINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestSuspendPointTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisTestJumpIfToBooleanTryCatchTest {
    pub base: BytecodeAnalysisTest,
}

rt::derives!(BytecodeAnalysisTestJumpIfToBooleanTryCatchTest, base: BytecodeAnalysisTest);

impl BytecodeAnalysisTestJumpIfToBooleanTryCatchTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::scoped!(VectorStringPairString, expected_liveness = VectorStringPairString::new());
        let reg_1 = Register::new(1);
        let reg_context = Register::new(2);
        rt::scoped!(
            TryCatchBuilder,
            try_builder = TryCatchBuilder::new(builder, Ptr::null(), Ptr::null(), CatchPrediction::CAUGHT)
        );
        try_builder.begin_try(reg_context);
        let mut label = BytecodeLabel::new();
        builder.jump_if_true(ToBooleanMode::ConvertToBoolean, label.p());
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        builder.bind(label.p());
        try_builder.end_try(true);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        // Catch
        builder.load_accumulator_with_register(reg_1);
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b".L..\0")),
            Ptr::new(rt::literal(b"...L\0")),
        );
        try_builder.end_catch();
        builder.return_();
        expected_liveness.emplace_back_with_2_args::<Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>, Ptr<[i8; 5]>>(
            Ptr::new(rt::literal(b"...L\0")),
            Ptr::new(rt::literal(b"....\0")),
        );
        let bytecode = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        self.ensure_liveness_matches(bytecode, expected_liveness.p());
    }
}

pub static BYTECODE_ANALYSIS_TEST_JUMP_IF_TO_BOOLEAN_TRY_CATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_analysis_test_jump_if_to_boolean_try_catch_test_test_info() {
    *BYTECODE_ANALYSIS_TEST_JUMP_IF_TO_BOOLEAN_TRY_CATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"JumpIfToBooleanTryCatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 499)).0), get_type_id_bytecode_analysis_test(), SuiteApiResolver::<BytecodeAnalysisTest>::get_set_up_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 499), SuiteApiResolver::<BytecodeAnalysisTest>::get_tear_down_case_or_suite_bytecode_analysis_test(c"../../test/unittests/compiler/bytecode-analysis-unittest.cc".p(), 499), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeAnalysisTestJumpIfToBooleanTryCatchTest>(TestFactoryImpl::<BytecodeAnalysisTestJumpIfToBooleanTryCatchTest>::new_bytecode_analysis_test_jump_if_to_boolean_try_catch_test())).0).release().cast())
    };
}

impl BytecodeAnalysisTestJumpIfToBooleanTryCatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ANALYSIS_TEST_JUMP_IF_TO_BOOLEAN_TRY_CATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeAnalysisTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeAnalysisTestJumpIfToBooleanTryCatchTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
