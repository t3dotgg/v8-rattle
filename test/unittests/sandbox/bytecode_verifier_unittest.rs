// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/bytecode-verifier-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrBytecodeVerifierTestConstantPoolAccessOutOfBoundsTest,
    UniquePtrBytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest,
    UniquePtrBytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest,
    UniquePtrBytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest,
    UniquePtrBytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest,
    UniquePtrBytecodeVerifierTestForwardJumpToCurrentInstructionTest,
    UniquePtrBytecodeVerifierTestGeneratorRegisterInParameterRegistersTest,
    UniquePtrBytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest,
    UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidDataTest,
    UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest,
    UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest,
    UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest,
    UniquePtrBytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest,
    UniquePtrBytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest,
    UniquePtrBytecodeVerifierTestInvalidExtraWideBytecodeTest,
    UniquePtrBytecodeVerifierTestInvalidFinalInstructionTest,
    UniquePtrBytecodeVerifierTestInvalidIncomingNewTargetRegisterTest,
    UniquePtrBytecodeVerifierTestInvalidWideBytecodeTest, UniquePtrBytecodeVerifierTestJumpConstantToInvalidIndexTest,
    UniquePtrBytecodeVerifierTestJumpConstantToNonSmiTest, UniquePtrBytecodeVerifierTestJumpToInvalidOffsetTest,
    UniquePtrBytecodeVerifierTestJumpToMisalignedOffsetTest, UniquePtrBytecodeVerifierTestJumpToNegativeOffsetTest,
    UniquePtrBytecodeVerifierTestParameterLoadOutOfBoundsTest,
    UniquePtrBytecodeVerifierTestParameterLoadSpecialRegisterTest,
    UniquePtrBytecodeVerifierTestRegisterListInParameterRegistersTest,
    UniquePtrBytecodeVerifierTestRegisterLoadOutOfBoundsTest,
    UniquePtrBytecodeVerifierTestSpecialRegistersAreNegativeTest,
    UniquePtrBytecodeVerifierTestStackStoreOutOfBoundsTest, UniquePtrBytecodeVerifierTestSwitchToInvalidIndexTest,
    UniquePtrBytecodeVerifierTestSwitchToInvalidOffsetTest, UniquePtrBytecodeVerifierTestSwitchToMisalignedOffsetTest,
    UniquePtrBytecodeVerifierTestSwitchToNonSmiTest, UniquePtrBytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest,
    UniquePtrBytecodeVerifierTestWritingToSpecialRegisterTest, UniquePtrDeathTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorWasmType;
use crate::src::base::logging::check;
use crate::src::codegen::handler_table::{CatchPrediction, HandlerTable};
use crate::src::common::globals::{AllocationHint, AllocationType, kJSArgcReceiverSlots};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array::{DEFAULT_MODE, TaggedArrayBaseTrustedFixedArray, TrustedFixedArray};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_verifier_test;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterface_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_5;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoVtable, ParameterizedTestSuiteRegistry, TestMetaFactoryBase,
    TestMetaFactoryVtable, TestParamInfo, ValueArray_2, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::offset_of;

// In official builds we drop the message in CHECK_WITH_MSG so we cannot check
// for it in these tests.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeVerifierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const BYTECODE_VERIFIER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn verify_light(this: *mut Self, isolate: IsolateForSandbox, bytecode: Handle<BytecodeArray>) {
        BytecodeVerifier::verify_light(
            isolate,
            bytecode,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
    }

    #[inline]
    pub unsafe fn verify_full(this: *mut Self, isolate: IsolateForSandbox, bytecode: Handle<BytecodeArray>) {
        BytecodeVerifier::verify_full(
            isolate,
            bytecode,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
    }

    #[inline]
    pub unsafe fn make_bytecode_array(
        this: *mut Self,
        isolate: *mut Isolate,
        raw_bytes: *mut VectorWasmType,
        constant_pool: Handle<TrustedFixedArray>,
        handler_table: Handle<TrustedByteArray>,
        frame_size: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) -> Handle<BytecodeArray> {
        FactoryBase::<Factory>::new_bytecode_array::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            VectorWasmType::size(raw_bytes) as i32,
            VectorWasmType::data(raw_bytes),
            frame_size,
            parameter_count,
            max_arguments,
            DirectHandle::<TrustedFixedArray>::from_handle(constant_pool),
            DirectHandle::<TrustedByteArray>::from_handle(handler_table),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_VTABLE: rt::Const<(rt::VTable<BytecodeVerifierTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeVerifierTestVtable {
            destroy: BytecodeVerifierTest::destroy,
            delete: |p0| unsafe {
                BytecodeVerifierTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Return as u8] as *const [u8; 1] as *const u8,
                __size: 1
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        check!(
            !ExposedTrustedObject::is_published(
                bc.arrow().arrow() as *const ExposedTrustedObject,
                IsolateForSandbox::new::<Isolate>(isolate)
            ),
            c"!bc->IsPublished(isolate)"
        );
        BytecodeVerifier::verify(
            IsolateForSandbox::new::<Isolate>(isolate),
            bc,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
        check!(
            ExposedTrustedObject::is_published(
                bc.arrow().arrow() as *const ExposedTrustedObject,
                IsolateForSandbox::new::<Isolate>(isolate)
            ),
            c"bc->IsPublished(isolate)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnverifiedBytecodeIsUnsusable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrBytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest>>(TestFactoryImplVtable::<BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest>::new_bytecode_verifier_test_unverified_bytecode_is_unsusable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_UNVERIFIED_BYTECODE_IS_UNSUSABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_UNVERIFIED_BYTECODE_IS_UNSUSABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTestVtable {
        destroy: BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpToInvalidOffsetTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestJumpToInvalidOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Jump as u8, 0xff] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid jump offset".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        81,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        81,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_TO_INVALID_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_to_invalid_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_TO_INVALID_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestJumpToInvalidOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JumpToInvalidOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                69,
            ),
            UniquePtrBytecodeVerifierTestJumpToInvalidOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestJumpToInvalidOffsetTest>>(TestFactoryImplVtable::<BytecodeVerifierTestJumpToInvalidOffsetTest>::new_bytecode_verifier_test_jump_to_invalid_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestJumpToInvalidOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_JUMP_TO_INVALID_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpToInvalidOffsetTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestJumpToInvalidOffsetTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestJumpToInvalidOffsetTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestJumpToInvalidOffsetTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestJumpToInvalidOffsetTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestJumpToInvalidOffsetTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestJumpToInvalidOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_JUMP_TO_INVALID_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestJumpToInvalidOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestJumpToInvalidOffsetTestVtable {
        destroy: BytecodeVerifierTestJumpToInvalidOffsetTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestJumpToInvalidOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestJumpToInvalidOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpToNegativeOffsetTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestJumpToNegativeOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // JumpLoop takes an unsigned operand, but the jump is backwards.
        // JumpLoop 0x80 -> target = current - 0x80.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::JumpLoop as u8, 0x80] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid jump offset".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        98,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        98,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_TO_NEGATIVE_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_to_negative_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_TO_NEGATIVE_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestJumpToNegativeOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JumpToNegativeOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrBytecodeVerifierTestJumpToNegativeOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestJumpToNegativeOffsetTest>>(TestFactoryImplVtable::<BytecodeVerifierTestJumpToNegativeOffsetTest>::new_bytecode_verifier_test_jump_to_negative_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestJumpToNegativeOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_JUMP_TO_NEGATIVE_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpToNegativeOffsetTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestJumpToNegativeOffsetTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestJumpToNegativeOffsetTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestJumpToNegativeOffsetTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestJumpToNegativeOffsetTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestJumpToNegativeOffsetTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestJumpToNegativeOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_JUMP_TO_NEGATIVE_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestJumpToNegativeOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestJumpToNegativeOffsetTestVtable {
        destroy: BytecodeVerifierTestJumpToNegativeOffsetTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestJumpToNegativeOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestJumpToNegativeOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpToMisalignedOffsetTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestJumpToMisalignedOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Jump as u8, 1, Bytecode::Return as u8] as *const [u8; 3] as *const u8,
                __size: 3
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid control-flow".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        114,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        114,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_TO_MISALIGNED_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_to_misaligned_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_TO_MISALIGNED_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestJumpToMisalignedOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JumpToMisalignedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrBytecodeVerifierTestJumpToMisalignedOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestJumpToMisalignedOffsetTest>>(TestFactoryImplVtable::<BytecodeVerifierTestJumpToMisalignedOffsetTest>::new_bytecode_verifier_test_jump_to_misaligned_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestJumpToMisalignedOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_JUMP_TO_MISALIGNED_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpToMisalignedOffsetTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestJumpToMisalignedOffsetTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestJumpToMisalignedOffsetTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestJumpToMisalignedOffsetTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestJumpToMisalignedOffsetTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestJumpToMisalignedOffsetTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestJumpToMisalignedOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_JUMP_TO_MISALIGNED_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestJumpToMisalignedOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestJumpToMisalignedOffsetTestVtable {
        destroy: BytecodeVerifierTestJumpToMisalignedOffsetTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestJumpToMisalignedOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestJumpToMisalignedOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestForwardJumpToCurrentInstructionTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestForwardJumpToCurrentInstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // We assume that forward jumps go forward and not (back) to the current
        // instruction. Some of our compilers (e.g. the baseline compiler) may get
        // confused if they ever see such jumps as they will initially emit a
        // placeholder jump instruction (assuming the instruction will be patched
        // again later on), but then fail to update the instruction as they never
        // bind the label (as it's for an instruction that has already been
        // processed). This would then lead to invalid machine code. As such, we rely
        // on the bytecode verifier to forbid such jumps.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Jump as u8, 0, Bytecode::Return as u8] as *const [u8; 3] as *const u8,
                __size: 3
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid jump offset".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        138,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        138,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_FORWARD_JUMP_TO_CURRENT_INSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_forward_jump_to_current_instruction_test_test_info() {
    *BYTECODE_VERIFIER_TEST_FORWARD_JUMP_TO_CURRENT_INSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestForwardJumpToCurrentInstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ForwardJumpToCurrentInstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                117,
            ),
            UniquePtrBytecodeVerifierTestForwardJumpToCurrentInstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestForwardJumpToCurrentInstructionTest>>(TestFactoryImplVtable::<BytecodeVerifierTestForwardJumpToCurrentInstructionTest>::new_bytecode_verifier_test_forward_jump_to_current_instruction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestForwardJumpToCurrentInstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_FORWARD_JUMP_TO_CURRENT_INSTRUCTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestForwardJumpToCurrentInstructionTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestForwardJumpToCurrentInstructionTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestForwardJumpToCurrentInstructionTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestForwardJumpToCurrentInstructionTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestForwardJumpToCurrentInstructionTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestForwardJumpToCurrentInstructionTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierTestForwardJumpToCurrentInstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_FORWARD_JUMP_TO_CURRENT_INSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestForwardJumpToCurrentInstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestForwardJumpToCurrentInstructionTestVtable {
        destroy: BytecodeVerifierTestForwardJumpToCurrentInstructionTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestForwardJumpToCurrentInstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestForwardJumpToCurrentInstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSwitchToInvalidOffsetTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestSwitchToInvalidOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            2,
            AllocationType::Trusted,
        );
        TaggedArrayBaseTrustedFixedArray::set(
            constant_pool.arrow().arrow() as *mut TaggedArrayBaseTrustedFixedArray,
            0,
            Smi::from_int(0),
        );
        TaggedArrayBaseTrustedFixedArray::set(
            constant_pool.arrow().arrow() as *mut TaggedArrayBaseTrustedFixedArray,
            1,
            Smi::from_int(0xff),
        ); // Invalid target
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    Bytecode::SwitchOnSmiNoFeedback as u8,
                    /* jump_table_index */ 0,
                    /* jump_table_size */ 2,
                    /* case_value_base */ 0,
                    Bytecode::Return as u8
                ] as *const [u8; 5] as *const u8,
                __size: 5
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid switch offset".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        161,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        161,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_switch_to_invalid_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestSwitchToInvalidOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SwitchToInvalidOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                141,
            ),
            UniquePtrBytecodeVerifierTestSwitchToInvalidOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestSwitchToInvalidOffsetTest>>(TestFactoryImplVtable::<BytecodeVerifierTestSwitchToInvalidOffsetTest>::new_bytecode_verifier_test_switch_to_invalid_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestSwitchToInvalidOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSwitchToInvalidOffsetTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidOffsetTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidOffsetTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidOffsetTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidOffsetTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidOffsetTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestSwitchToInvalidOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestSwitchToInvalidOffsetTestVtable {
        destroy: BytecodeVerifierTestSwitchToInvalidOffsetTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestSwitchToInvalidOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestSwitchToInvalidOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSwitchToMisalignedOffsetTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestSwitchToMisalignedOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Trusted,
        );
        TaggedArrayBaseTrustedFixedArray::set(
            constant_pool.arrow().arrow() as *mut TaggedArrayBaseTrustedFixedArray,
            0,
            Smi::from_int(1),
        ); // Misaligned target
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    Bytecode::SwitchOnSmiNoFeedback as u8,
                    /* jump_table_index */ 0,
                    /* jump_table_size */ 1,
                    /* case_value_base */ 0,
                    Bytecode::Return as u8
                ] as *const [u8; 5] as *const u8,
                __size: 5
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid control-flow".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        183,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        183,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_MISALIGNED_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_switch_to_misaligned_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SWITCH_TO_MISALIGNED_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestSwitchToMisalignedOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SwitchToMisalignedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                164,
            ),
            UniquePtrBytecodeVerifierTestSwitchToMisalignedOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestSwitchToMisalignedOffsetTest>>(TestFactoryImplVtable::<BytecodeVerifierTestSwitchToMisalignedOffsetTest>::new_bytecode_verifier_test_switch_to_misaligned_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestSwitchToMisalignedOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_SWITCH_TO_MISALIGNED_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSwitchToMisalignedOffsetTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestSwitchToMisalignedOffsetTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestSwitchToMisalignedOffsetTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestSwitchToMisalignedOffsetTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestSwitchToMisalignedOffsetTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestSwitchToMisalignedOffsetTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestSwitchToMisalignedOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_MISALIGNED_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestSwitchToMisalignedOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestSwitchToMisalignedOffsetTestVtable {
        destroy: BytecodeVerifierTestSwitchToMisalignedOffsetTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestSwitchToMisalignedOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestSwitchToMisalignedOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpConstantToInvalidIndexTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestJumpConstantToInvalidIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::JumpConstant as u8, 0xff] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Constant pool index out of bounds".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        200,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        200,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_INVALID_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_constant_to_invalid_index_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_INVALID_INDEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestJumpConstantToInvalidIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JumpConstantToInvalidIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    186,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                186,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                186,
            ),
            UniquePtrBytecodeVerifierTestJumpConstantToInvalidIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestJumpConstantToInvalidIndexTest>>(TestFactoryImplVtable::<BytecodeVerifierTestJumpConstantToInvalidIndexTest>::new_bytecode_verifier_test_jump_constant_to_invalid_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestJumpConstantToInvalidIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_INVALID_INDEX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpConstantToInvalidIndexTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestJumpConstantToInvalidIndexTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestJumpConstantToInvalidIndexTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestJumpConstantToInvalidIndexTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestJumpConstantToInvalidIndexTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestJumpConstantToInvalidIndexTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestJumpConstantToInvalidIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_INVALID_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestJumpConstantToInvalidIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestJumpConstantToInvalidIndexTestVtable {
        destroy: BytecodeVerifierTestJumpConstantToInvalidIndexTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestJumpConstantToInvalidIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestJumpConstantToInvalidIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpConstantToNonSmiTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestJumpConstantToNonSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Trusted,
        );
        TaggedArrayBaseTrustedFixedArray::set_value(
            constant_pool.arrow().arrow() as *mut TaggedArrayBaseTrustedFixedArray,
            0,
            TaggedObject::from_tagged_impl(
                FactoryBase::<Factory>::new_fixed_array(
                    factory as *mut FactoryBase<Factory>,
                    0,
                    AllocationType::Young,
                    AllocationHint::new(),
                )
                .deref()
                .base
                .base,
            ),
            DEFAULT_MODE,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::JumpConstant as u8, 0] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Constant pool entry is not a Smi".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        219,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        219,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_NON_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_constant_to_non_smi_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_NON_SMI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestJumpConstantToNonSmiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JumpConstantToNonSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    203,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                203,
            ),
            UniquePtrBytecodeVerifierTestJumpConstantToNonSmiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestJumpConstantToNonSmiTest>>(TestFactoryImplVtable::<BytecodeVerifierTestJumpConstantToNonSmiTest>::new_bytecode_verifier_test_jump_constant_to_non_smi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestJumpConstantToNonSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_NON_SMI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestJumpConstantToNonSmiTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestJumpConstantToNonSmiTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestJumpConstantToNonSmiTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestJumpConstantToNonSmiTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestJumpConstantToNonSmiTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestJumpConstantToNonSmiTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestJumpConstantToNonSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_NON_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestJumpConstantToNonSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestJumpConstantToNonSmiTestVtable {
        destroy: BytecodeVerifierTestJumpConstantToNonSmiTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestJumpConstantToNonSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestJumpConstantToNonSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSwitchToInvalidIndexTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestSwitchToInvalidIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    Bytecode::SwitchOnSmiNoFeedback as u8,
                    /* jump_table_index */ 0,
                    /* jump_table_size */ 0xff,
                    /* case_value_base */ 0,
                    Bytecode::Return as u8
                ] as *const [u8; 5] as *const u8,
                __size: 5
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Constant pool index out of bounds".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        241,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        241,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_switch_to_invalid_index_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_INDEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestSwitchToInvalidIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SwitchToInvalidIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                222,
            ),
            UniquePtrBytecodeVerifierTestSwitchToInvalidIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestSwitchToInvalidIndexTest>>(TestFactoryImplVtable::<BytecodeVerifierTestSwitchToInvalidIndexTest>::new_bytecode_verifier_test_switch_to_invalid_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestSwitchToInvalidIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_INDEX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSwitchToInvalidIndexTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidIndexTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidIndexTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidIndexTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidIndexTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidIndexTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestSwitchToInvalidIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestSwitchToInvalidIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestSwitchToInvalidIndexTestVtable {
        destroy: BytecodeVerifierTestSwitchToInvalidIndexTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestSwitchToInvalidIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestSwitchToInvalidIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSwitchToNonSmiTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestSwitchToNonSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Trusted,
        );
        TaggedArrayBaseTrustedFixedArray::set_value(
            constant_pool.arrow().arrow() as *mut TaggedArrayBaseTrustedFixedArray,
            0,
            TaggedObject::from_tagged_impl(
                FactoryBase::<Factory>::new_fixed_array(
                    factory as *mut FactoryBase<Factory>,
                    0,
                    AllocationType::Young,
                    AllocationHint::new(),
                )
                .deref()
                .base
                .base,
            ),
            DEFAULT_MODE,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    Bytecode::SwitchOnSmiNoFeedback as u8,
                    /* jump_table_index */ 0,
                    /* jump_table_size */ 1,
                    /* case_value_base */ 0,
                    Bytecode::Return as u8
                ] as *const [u8; 5] as *const u8,
                __size: 5
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Constant pool entry is not a Smi".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        265,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        265,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_NON_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_switch_to_non_smi_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SWITCH_TO_NON_SMI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestSwitchToNonSmiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SwitchToNonSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrBytecodeVerifierTestSwitchToNonSmiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestSwitchToNonSmiTest>>(TestFactoryImplVtable::<BytecodeVerifierTestSwitchToNonSmiTest>::new_bytecode_verifier_test_switch_to_non_smi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestSwitchToNonSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_SWITCH_TO_NON_SMI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSwitchToNonSmiTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestSwitchToNonSmiTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestSwitchToNonSmiTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestSwitchToNonSmiTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestSwitchToNonSmiTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestSwitchToNonSmiTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestSwitchToNonSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_NON_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestSwitchToNonSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestSwitchToNonSmiTestVtable {
        destroy: BytecodeVerifierTestSwitchToNonSmiTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestSwitchToNonSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestSwitchToNonSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::length_for_range(1),
            AllocationType::Trusted,
        );
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            HandlerTable::set_range_start(table, 0, 1);
            HandlerTable::set_range_end(table, 0, 0); // Invalid range: start > end
            HandlerTable::set_range_handler(table, 0, 0, CatchPrediction::CAUGHT);
            HandlerTable::set_range_data(table, 0, 0);
        }
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Return as u8] as *const [u8; 1] as *const u8,
                __size: 1
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid exception handler range".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        291,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        291,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_invalid_range_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlerTableEntryWithInvalidRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                268,
            ),
            UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest>,
                >(TestFactoryImplVtable::<
                    BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest,
                >::new_bytecode_verifier_test_handler_table_entry_with_invalid_range_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_RANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTestVtable {
        destroy: BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::LdaZero as u8, Bytecode::Return as u8] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        let lda_zero_offset: i32 = 0;
        let return_offset: i32 = 1;
        let bytecode_size = VectorWasmType::size(raw_bytes) as i32;
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::length_for_range(1),
            AllocationType::Trusted,
        );
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            HandlerTable::set_range_start(table, 0, lda_zero_offset);
            HandlerTable::set_range_end(table, 0, bytecode_size);
            HandlerTable::set_range_handler(table, 0, return_offset, CatchPrediction::CAUGHT); // handler < end
            HandlerTable::set_range_data(table, 0, 0);
        }
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Exception handler must be after the try-range".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        323,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        323,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_HANDLER_BEFORE_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_handler_before_end_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_HANDLER_BEFORE_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlerTableEntryWithHandlerBeforeEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                294,
            ),
            UniquePtrBytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest>>(TestFactoryImplVtable::<BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest>::new_bytecode_verifier_test_handler_table_entry_with_handler_before_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_HANDLER_BEFORE_END_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_HANDLER_BEFORE_END_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTestVtable {
        destroy: BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::LdaZero as u8, Bytecode::Return as u8] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        let lda_zero_offset: i32 = 0;
        let return_offset: i32 = 1;
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::length_for_range(1),
            AllocationType::Trusted,
        );
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            HandlerTable::set_range_start(table, 0, lda_zero_offset);
            HandlerTable::set_range_end(table, 0, return_offset);
            HandlerTable::set_range_handler(table, 0, return_offset, CatchPrediction::CAUGHT);
            HandlerTable::set_range_data(table, 0, 1000); // Invalid data (register 1000)
        }
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid exception handler data".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        353,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        353,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_DATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_invalid_data_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_DATA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidDataTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlerTableEntryWithInvalidData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    326,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                326,
            ),
            UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidDataTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest>>(TestFactoryImplVtable::<BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest>::new_bytecode_verifier_test_handler_table_entry_with_invalid_data_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_DATA_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidDataTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestHandlerTableEntryWithInvalidDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithInvalidDataTestVtable {
        destroy: BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::LdaZero as u8, Bytecode::Return as u8] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        let lda_zero_offset: i32 = 0;
        let return_offset: i32 = 1;
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::length_for_range(1),
            AllocationType::Trusted,
        );
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            HandlerTable::set_range_start(table, 0, lda_zero_offset);
            HandlerTable::set_range_end(table, 0, return_offset);
            HandlerTable::set_range_handler(table, 0, return_offset, CatchPrediction::CAUGHT);
            HandlerTable::set_range_data(table, 0, Register::invalid_value().index());
        }
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid exception handler data".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        383,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        383,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_VALUE_DATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_invalid_value_data_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_VALUE_DATA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlerTableEntryWithInvalidValueData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest>>(TestFactoryImplVtable::<BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest>::new_bytecode_verifier_test_handler_table_entry_with_invalid_value_data_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_VALUE_DATA_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_VALUE_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTestVtable {
        destroy: BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::length_for_range(1),
            AllocationType::Trusted,
        );
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            HandlerTable::set_range_start(table, 0, -1);
            HandlerTable::set_range_end(table, 0, 0);
            HandlerTable::set_range_handler(table, 0, 0, CatchPrediction::CAUGHT);
            HandlerTable::set_range_data(table, 0, 0);
        }
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Return as u8] as *const [u8; 1] as *const u8,
                __size: 1
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid exception handler range".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        409,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        409,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_NEGATIVE_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_negative_range_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_NEGATIVE_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlerTableEntryWithNegativeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    386,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                386,
            ),
            UniquePtrBytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest>,
                >(TestFactoryImplVtable::<
                    BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest,
                >::new_bytecode_verifier_test_handler_table_entry_with_negative_range_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_NEGATIVE_RANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_NEGATIVE_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTestVtable {
        destroy: BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::length_for_range(1),
            AllocationType::Trusted,
        );
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            HandlerTable::set_range_start(table, 0, 0);
            HandlerTable::set_range_end(table, 0, 1);
            HandlerTable::set_range_handler(table, 0, 0xff, CatchPrediction::CAUGHT); // Invalid handler
            HandlerTable::set_range_data(table, 0, 0);
        }
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Return as u8] as *const [u8; 1] as *const u8,
                __size: 1
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid exception handler offset".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        435,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        435,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_HANDLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_invalid_handler_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_HANDLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlerTableEntryWithInvalidHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    412,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                412,
            ),
            UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest>,
                >(TestFactoryImplVtable::<
                    BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest,
                >::new_bytecode_verifier_test_handler_table_entry_with_invalid_handler_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_HANDLER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTestVtable {
        destroy: BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::length_for_range(1),
            AllocationType::Trusted,
        );
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            HandlerTable::set_range_start(table, 0, 0);
            HandlerTable::set_range_end(table, 0, 1);
            HandlerTable::set_range_handler(table, 0, 1, CatchPrediction::CAUGHT); // Misaligned handler
            HandlerTable::set_range_data(table, 0, 0);
        }
        // LdaConstant takes 1 operand (1 byte), so it is 2 bytes long.
        // Offset 1 is inside the instruction.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::LdaConstant as u8, 0, Bytecode::Return as u8] as *const [u8; 3] as *const u8,
                __size: 3
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid exception handler offset".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        464,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        464,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_MISALIGNED_HANDLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_misaligned_handler_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_MISALIGNED_HANDLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlerTableEntryWithMisalignedHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    438,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                438,
            ),
            UniquePtrBytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest>>(TestFactoryImplVtable::<BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest>::new_bytecode_verifier_test_handler_table_entry_with_misaligned_handler_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_MISALIGNED_HANDLER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_MISALIGNED_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTestVtable {
        destroy: BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestStackStoreOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestStackStoreOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // Star0 writes to register 0.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Star0 as u8, Bytecode::Return as u8] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        // Frame size 0 means 0 locals. Register 0 is out of bounds.
        let frame_size: i32 = 0;
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                frame_size,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Register index out of bounds".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        484,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        484,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_STACK_STORE_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_stack_store_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_STACK_STORE_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestStackStoreOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackStoreOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    467,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                467,
            ),
            UniquePtrBytecodeVerifierTestStackStoreOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestStackStoreOutOfBoundsTest>>(TestFactoryImplVtable::<BytecodeVerifierTestStackStoreOutOfBoundsTest>::new_bytecode_verifier_test_stack_store_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestStackStoreOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_STACK_STORE_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestStackStoreOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestStackStoreOutOfBoundsTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestStackStoreOutOfBoundsTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestStackStoreOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestStackStoreOutOfBoundsTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestStackStoreOutOfBoundsTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestStackStoreOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_STACK_STORE_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestStackStoreOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestStackStoreOutOfBoundsTestVtable {
        destroy: BytecodeVerifierTestStackStoreOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestStackStoreOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestStackStoreOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestRegisterLoadOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestRegisterLoadOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // Ldar register 100. (Frame size 0 means 0 registers).
        let reg_operand = Register::new(100).to_operand() as u8;
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Ldar as u8, reg_operand, Bytecode::Return as u8] as *const [u8; 3] as *const u8,
                __size: 3
            })
        );
        let frame_size: i32 = 0;
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                frame_size,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Register index out of bounds".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        505,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        505,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_REGISTER_LOAD_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_register_load_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_REGISTER_LOAD_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestRegisterLoadOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegisterLoadOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    487,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                487,
            ),
            UniquePtrBytecodeVerifierTestRegisterLoadOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestRegisterLoadOutOfBoundsTest>>(TestFactoryImplVtable::<BytecodeVerifierTestRegisterLoadOutOfBoundsTest>::new_bytecode_verifier_test_register_load_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestRegisterLoadOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_REGISTER_LOAD_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestRegisterLoadOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestRegisterLoadOutOfBoundsTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestRegisterLoadOutOfBoundsTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestRegisterLoadOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestRegisterLoadOutOfBoundsTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestRegisterLoadOutOfBoundsTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestRegisterLoadOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_REGISTER_LOAD_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestRegisterLoadOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestRegisterLoadOutOfBoundsTestVtable {
        destroy: BytecodeVerifierTestRegisterLoadOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestRegisterLoadOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestRegisterLoadOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestParameterLoadOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestParameterLoadOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // Ldar parameter 2. (Parameter count 2 means 0,1 valid).
        let param_operand = Register::from_parameter_index(2).to_operand() as u8;
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Ldar as u8, param_operand, Bytecode::Return as u8] as *const [u8; 3] as *const u8,
                __size: 3
            })
        );
        let frame_size: i32 = 32;
        let parameter_count = kJSArgcReceiverSlots;
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                frame_size,
                parameter_count as u16,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Parameter index out of bounds".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        528,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        528,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_parameter_load_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestParameterLoadOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParameterLoadOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    508,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                508,
            ),
            UniquePtrBytecodeVerifierTestParameterLoadOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestParameterLoadOutOfBoundsTest>>(TestFactoryImplVtable::<BytecodeVerifierTestParameterLoadOutOfBoundsTest>::new_bytecode_verifier_test_parameter_load_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestParameterLoadOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestParameterLoadOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestParameterLoadOutOfBoundsTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestParameterLoadOutOfBoundsTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestParameterLoadOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestParameterLoadOutOfBoundsTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestParameterLoadOutOfBoundsTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestParameterLoadOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestParameterLoadOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestParameterLoadOutOfBoundsTestVtable {
        destroy: BytecodeVerifierTestParameterLoadOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestParameterLoadOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestParameterLoadOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestParameterLoadSpecialRegisterTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestParameterLoadSpecialRegisterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // 1. Reading current_context should succeed.
        {
            let reg_operand = Register::current_context().to_operand() as u8;
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[Bytecode::Ldar as u8, reg_operand, Bytecode::Return as u8] as *const [u8; 3]
                            as *const u8,
                        __size: 3
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    32,
                    2,
                    0,
                )
            };
            BytecodeVerifierTest::verify_full(
                this as *mut BytecodeVerifierTest,
                IsolateForSandbox::new::<Isolate>(isolate),
                bc,
            );
        }
        // 2. Reading an arbitrary negative register (that is not context/closure)
        // should fail. We use Register(-1) (feedback_vector).
        {
            let reg_operand = Register::feedback_vector().to_operand() as u8;
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[Bytecode::Ldar as u8, reg_operand, Bytecode::Return as u8] as *const [u8; 3]
                            as *const u8,
                        __size: 3
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    32,
                    2,
                    0,
                )
            };
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                make_death_test_matcher(t.p(), c"Parameter index out of bounds".as_ptr());
                                t.live()
                            },
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            561,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    BytecodeVerifierTest::verify_full(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new::<Isolate>(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            561,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_SPECIAL_REGISTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_parameter_load_special_register_test_test_info() {
    *BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_SPECIAL_REGISTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestParameterLoadSpecialRegisterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParameterLoadSpecialRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                531,
            ),
            UniquePtrBytecodeVerifierTestParameterLoadSpecialRegisterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestParameterLoadSpecialRegisterTest>>(TestFactoryImplVtable::<BytecodeVerifierTestParameterLoadSpecialRegisterTest>::new_bytecode_verifier_test_parameter_load_special_register_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestParameterLoadSpecialRegisterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_SPECIAL_REGISTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestParameterLoadSpecialRegisterTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestParameterLoadSpecialRegisterTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestParameterLoadSpecialRegisterTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestParameterLoadSpecialRegisterTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestParameterLoadSpecialRegisterTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestParameterLoadSpecialRegisterTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierTestParameterLoadSpecialRegisterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_SPECIAL_REGISTER_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestParameterLoadSpecialRegisterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestParameterLoadSpecialRegisterTestVtable {
        destroy: BytecodeVerifierTestParameterLoadSpecialRegisterTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestParameterLoadSpecialRegisterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestParameterLoadSpecialRegisterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestInvalidWideBytecodeTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestInvalidWideBytecodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // Star0 cannot be scaled.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Wide as u8, Bytecode::Star0 as u8, Bytecode::Return as u8] as *const [u8; 3]
                    as *const u8,
                __size: 3
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid scaled bytecode".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        580,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        580,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_INVALID_WIDE_BYTECODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_invalid_wide_bytecode_test_test_info() {
    *BYTECODE_VERIFIER_TEST_INVALID_WIDE_BYTECODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestInvalidWideBytecodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidWideBytecode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    565,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                565,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                565,
            ),
            UniquePtrBytecodeVerifierTestInvalidWideBytecodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestInvalidWideBytecodeTest>>(TestFactoryImplVtable::<BytecodeVerifierTestInvalidWideBytecodeTest>::new_bytecode_verifier_test_invalid_wide_bytecode_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestInvalidWideBytecodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_INVALID_WIDE_BYTECODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestInvalidWideBytecodeTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestInvalidWideBytecodeTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestInvalidWideBytecodeTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestInvalidWideBytecodeTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestInvalidWideBytecodeTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestInvalidWideBytecodeTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestInvalidWideBytecodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_INVALID_WIDE_BYTECODE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestInvalidWideBytecodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestInvalidWideBytecodeTestVtable {
        destroy: BytecodeVerifierTestInvalidWideBytecodeTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestInvalidWideBytecodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestInvalidWideBytecodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestInvalidExtraWideBytecodeTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestInvalidExtraWideBytecodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // Star0 cannot be scaled.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::ExtraWide as u8, Bytecode::Star0 as u8, Bytecode::Return as u8] as *const [u8; 3]
                    as *const u8,
                __size: 3
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid scaled bytecode".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        598,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        598,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_INVALID_EXTRA_WIDE_BYTECODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_invalid_extra_wide_bytecode_test_test_info() {
    *BYTECODE_VERIFIER_TEST_INVALID_EXTRA_WIDE_BYTECODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestInvalidExtraWideBytecodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidExtraWideBytecode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    583,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                583,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                583,
            ),
            UniquePtrBytecodeVerifierTestInvalidExtraWideBytecodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestInvalidExtraWideBytecodeTest>>(TestFactoryImplVtable::<BytecodeVerifierTestInvalidExtraWideBytecodeTest>::new_bytecode_verifier_test_invalid_extra_wide_bytecode_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestInvalidExtraWideBytecodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_INVALID_EXTRA_WIDE_BYTECODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestInvalidExtraWideBytecodeTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestInvalidExtraWideBytecodeTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestInvalidExtraWideBytecodeTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestInvalidExtraWideBytecodeTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestInvalidExtraWideBytecodeTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestInvalidExtraWideBytecodeTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestInvalidExtraWideBytecodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_INVALID_EXTRA_WIDE_BYTECODE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestInvalidExtraWideBytecodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestInvalidExtraWideBytecodeTestVtable {
        destroy: BytecodeVerifierTestInvalidExtraWideBytecodeTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestInvalidExtraWideBytecodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestInvalidExtraWideBytecodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // StaGlobal, index 0, slot 0.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    Bytecode::StaGlobal as u8,
                    /* Name Index (OOB for size 0) */ 0,
                    /* Slot Index */ 0,
                    Bytecode::Return as u8
                ] as *const [u8; 4] as *const u8,
                __size: 4
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Constant pool index out of bounds".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        619,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        619,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_CONSTANT_POOL_ACCESS_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_constant_pool_access_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_CONSTANT_POOL_ACCESS_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestConstantPoolAccessOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstantPoolAccessOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    601,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                601,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                601,
            ),
            UniquePtrBytecodeVerifierTestConstantPoolAccessOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest>>(TestFactoryImplVtable::<BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest>::new_bytecode_verifier_test_constant_pool_access_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_CONSTANT_POOL_ACCESS_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestConstantPoolAccessOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_CONSTANT_POOL_ACCESS_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestConstantPoolAccessOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestConstantPoolAccessOutOfBoundsTestVtable {
        destroy: BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // Jump offset being read out-of-bounds.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Jump as u8] as *const [u8; 1] as *const u8,
                __size: 1
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Final instruction does not end at the end of the bytecode array".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        637,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        637,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_FINAL_INSTRUCTION_PARTIALLY_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_final_instruction_partially_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_FINAL_INSTRUCTION_PARTIALLY_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FinalInstructionPartiallyOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    622,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                622,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                622,
            ),
            UniquePtrBytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest>,
                >(TestFactoryImplVtable::<
                    BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest,
                >::new_bytecode_verifier_test_final_instruction_partially_out_of_bounds_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_FINAL_INSTRUCTION_PARTIALLY_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_FINAL_INSTRUCTION_PARTIALLY_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTestVtable {
        destroy: BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestInvalidFinalInstructionTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestInvalidFinalInstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::LdaZero as u8] as *const [u8; 1] as *const u8,
                __size: 1
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Bytecode does not end with a control-flow terminating instruction".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        654,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        654,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_INVALID_FINAL_INSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_invalid_final_instruction_test_test_info() {
    *BYTECODE_VERIFIER_TEST_INVALID_FINAL_INSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestInvalidFinalInstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidFinalInstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    640,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                640,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                640,
            ),
            UniquePtrBytecodeVerifierTestInvalidFinalInstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestInvalidFinalInstructionTest>>(TestFactoryImplVtable::<BytecodeVerifierTestInvalidFinalInstructionTest>::new_bytecode_verifier_test_invalid_final_instruction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestInvalidFinalInstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_INVALID_FINAL_INSTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestInvalidFinalInstructionTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestInvalidFinalInstructionTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestInvalidFinalInstructionTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestInvalidFinalInstructionTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestInvalidFinalInstructionTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestInvalidFinalInstructionTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestInvalidFinalInstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_INVALID_FINAL_INSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestInvalidFinalInstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestInvalidFinalInstructionTestVtable {
        destroy: BytecodeVerifierTestInvalidFinalInstructionTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestInvalidFinalInstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestInvalidFinalInstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestWritingToSpecialRegisterTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestWritingToSpecialRegisterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // Test writing to a special register (context).
        let reg_operand = Register::current_context().to_operand() as u8;
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::LdaZero as u8, Bytecode::Star as u8, reg_operand, Bytecode::Return as u8]
                    as *const [u8; 4] as *const u8,
                __size: 4
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid write to special register".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        676,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        676,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_WRITING_TO_SPECIAL_REGISTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_writing_to_special_register_test_test_info() {
    *BYTECODE_VERIFIER_TEST_WRITING_TO_SPECIAL_REGISTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestWritingToSpecialRegisterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WritingToSpecialRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    657,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                657,
            ),
            UniquePtrBytecodeVerifierTestWritingToSpecialRegisterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestWritingToSpecialRegisterTest>>(TestFactoryImplVtable::<BytecodeVerifierTestWritingToSpecialRegisterTest>::new_bytecode_verifier_test_writing_to_special_register_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestWritingToSpecialRegisterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_WRITING_TO_SPECIAL_REGISTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestWritingToSpecialRegisterTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestWritingToSpecialRegisterTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestWritingToSpecialRegisterTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestWritingToSpecialRegisterTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestWritingToSpecialRegisterTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestWritingToSpecialRegisterTest),
    pub setup: unsafe fn(*mut BytecodeVerifierTestWritingToSpecialRegisterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_WRITING_TO_SPECIAL_REGISTER_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestWritingToSpecialRegisterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestWritingToSpecialRegisterTestVtable {
        destroy: BytecodeVerifierTestWritingToSpecialRegisterTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestWritingToSpecialRegisterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestWritingToSpecialRegisterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierForbiddenRuntimeFunctionTest {
    pub base_bytecode_verifier_test: BytecodeVerifierTest,
    pub base_with_param_interface: WithParamInterface_2<FunctionId>,
}

impl BytecodeVerifierForbiddenRuntimeFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        (*this).base_with_param_interface = WithParamInterface_2::<FunctionId>::new();
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<FunctionId>::destroy(&raw mut (*this).base_with_param_interface);
        BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierForbiddenRuntimeFunctionTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub delete: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub setup: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierForbiddenRuntimeFunctionTestVtable>,
    rt::VTable<WithParamInterface<FunctionId>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeVerifierForbiddenRuntimeFunctionTestVtable {
            destroy: BytecodeVerifierForbiddenRuntimeFunctionTest::destroy,
            delete: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeVerifierForbiddenRuntimeFunctionTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<FunctionId> {
            destroy: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(BytecodeVerifierForbiddenRuntimeFunctionTest, base_with_param_interface))
                        as *mut BytecodeVerifierForbiddenRuntimeFunctionTest,
                )
            },
            delete: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(BytecodeVerifierForbiddenRuntimeFunctionTest, base_with_param_interface))
                        as *mut BytecodeVerifierForbiddenRuntimeFunctionTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(BytecodeVerifierForbiddenRuntimeFunctionTest, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest {
    pub base: BytecodeVerifierForbiddenRuntimeFunctionTest,
}

impl BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(f = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fuzzing, true));
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // Test that disallowed runtime functions are blocked by the verifier.
        let runtime_id = *WithParamInterface_2::<FunctionId>::get_param();
        let function = Runtime::function_for_id(runtime_id);
        let mut nargs = (*function).nargs;
        if nargs < 0 {
            nargs = 0;
        }
        let runtime_id_val = runtime_id as u16;
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    Bytecode::CallRuntime as u8,
                    (runtime_id_val & 0xFF) as u8,
                    ((runtime_id_val as i32 >> 8) & 0xFF) as u8,
                    Register::new(0).to_operand() as u8,
                    nargs as u8,
                    Bytecode::Return as u8
                ] as *const [u8; 6] as *const u8,
                __size: 6
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Disallowed runtime function".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        710,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        710,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest::add_to_registry();
}

impl BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeVerifierForbiddenRuntimeFunctionTest::destroy(
            this as *mut BytecodeVerifierForbiddenRuntimeFunctionTest,
        );
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>::add_test_pattern(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_bytecode_verifier_forbidden_runtime_function_test(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
                <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierForbiddenRuntimeFunctionTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }, {
                CodeLocation::construct(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 683);
                t_2.live()
            }), c"BytecodeVerifierForbiddenRuntimeFunctionTest".as_ptr(), c"Basic".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactoryVtable<Self, FunctionId>>()) as *mut TestMetaFactoryVtable<Self, FunctionId>, TestMetaFactoryVtable::<Self, FunctionId>::new()) as *mut TestMetaFactoryBase<FunctionId>, {
                CodeLocation::construct(t_5.p(), {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                }, 683);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierForbiddenRuntimeFunctionTest::construct(
            this as *mut BytecodeVerifierForbiddenRuntimeFunctionTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_BASIC_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_BASIC_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierForbiddenRuntimeFunctionTestBasicTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest),
    pub delete: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTestVtable>,
    rt::VTable<WithParamInterface<FunctionId>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeVerifierForbiddenRuntimeFunctionTestBasicTestVtable {
            destroy: BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest::destroy,
            delete: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<FunctionId> {
            destroy: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
                    base.base_with_param_interface
                ))
                    as *mut BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest)
            },
            delete: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
                    base.base_with_param_interface
                ))
                    as *mut BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<FunctionId>,
) {
    always_false();
    default_param_name_2::<FunctionId>(ret, *info);
}

pub unsafe fn gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generator_(
    ret: *mut ParamGenerator<FunctionId>,
) {
    ValueArray_2::<FunctionId>::to_function_id_param_generator(
        ret,
        &values_5::<FunctionId>(
            FunctionId::ThrowWasmError,
            FunctionId::WasmAllocateFeedbackVector,
            FunctionId::LoadLookupSlotForCall_Baseline,
        ),
    );
}

pub static GTEST_BYTECODE_VERIFIER_TEST_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_dummy() {
    *GTEST_BYTECODE_VERIFIER_TEST_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>::add_test_suite_instantiation(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_bytecode_verifier_forbidden_runtime_function_test(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
            <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierForbiddenRuntimeFunctionTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        }, {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 720);
            t_2.live()
        }), {
            <basic_string<i8>>::construct_with_s(t_4.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_4.live()
        }, Some(gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generator_), Some(gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generate_name_), c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(), 720)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        // JumpLoop takes an unsigned operand, however, it can overflow when using the
        // ExtraWide prefix and casting the value to int, resulting in a forward jump:
        // -0xFFFFFFF3 becomes -(-13) and offset 13 is within the bytecode bounds.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    Bytecode::ExtraWide as u8,
                    Bytecode::JumpLoop as u8,
                    0xf3,
                    0xff,
                    0xff,
                    0xff,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    Bytecode::Return as u8
                ] as *const [u8; 15] as *const u8,
                __size: 15
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid jump offset".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        751,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_light(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        751,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_EXTRA_WIDE_JUMP_LOOP_TO_OVERFLOWED_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_extra_wide_jump_loop_to_overflowed_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_EXTRA_WIDE_JUMP_LOOP_TO_OVERFLOWED_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExtraWideJumpLoopToOverflowedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    722,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                722,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                722,
            ),
            UniquePtrBytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest>,
                >(TestFactoryImplVtable::<
                    BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest,
                >::new_bytecode_verifier_test_extra_wide_jump_loop_to_overflowed_offset_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_EXTRA_WIDE_JUMP_LOOP_TO_OVERFLOWED_OFFSET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_EXTRA_WIDE_JUMP_LOOP_TO_OVERFLOWED_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTestVtable {
        destroy: BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let runtime_id = FunctionId::IsSmi as u16;
        // CallRuntime bytecode with RegCount overflowing signed int range.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    Bytecode::ExtraWide as u8,
                    Bytecode::CallRuntime as u8,
                    (runtime_id & 0xFF) as u8,
                    ((runtime_id as i32 >> 8) & 0xFF) as u8,
                    0,
                    0,
                    0,
                    /* RegList operand (0x40000000) */ 0x40,
                    0,
                    0,
                    0,
                    /* RegCount operand (0x80000000) */ 0x80,
                    Bytecode::Return as u8
                ] as *const [u8; 13] as *const u8,
                __size: 13
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Parameter index out of bounds".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        783,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        783,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_OVERFLOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_extra_wide_call_runtime_reg_count_overflow_test_test_info() {
    *BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_OVERFLOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExtraWideCallRuntimeRegCountOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    754,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                754,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                754,
            ),
            UniquePtrBytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest>>(TestFactoryImplVtable::<BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest>::new_bytecode_verifier_test_extra_wide_call_runtime_reg_count_overflow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_OVERFLOW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTestVtable {
        destroy: BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let runtime_id = FunctionId::IsSmi as u16;
        let reg_operand = Register::new(0).to_operand();
        // CallRuntime bytecode with RegCount range end overflowing signed int range.
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    Bytecode::ExtraWide as u8,
                    Bytecode::CallRuntime as u8,
                    (runtime_id & 0xFF) as u8,
                    ((runtime_id as i32 >> 8) & 0xFF) as u8,
                    (reg_operand & 0xFF) as u8,
                    ((reg_operand >> 8) & 0xFF) as u8,
                    ((reg_operand >> 16) & 0xFF) as u8,
                    ((reg_operand >> 24) & 0xFF) as u8,
                    1,
                    0,
                    0,
                    /* RegCount operand (0x80000001) */ 0x80,
                    Bytecode::Return as u8
                ] as *const [u8; 13] as *const u8,
                __size: 13
            })
        );
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Register range end overflows".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        816,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        816,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_RANGE_END_OVERFLOW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_extra_wide_call_runtime_reg_count_range_end_overflow_test_test_info() {
    *BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_RANGE_END_OVERFLOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExtraWideCallRuntimeRegCountRangeEndOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    786,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                786,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                786,
            ),
            UniquePtrBytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest>>(TestFactoryImplVtable::<BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest>::new_bytecode_verifier_test_extra_wide_call_runtime_reg_count_range_end_overflow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_RANGE_END_OVERFLOW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_RANGE_END_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTestVtable {
        destroy: BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The incoming new.target or generator register should not be a special
/// register like the current context or the function closure, nor should it
/// be an out-of-bounds parameter. Since these registers are written to during
/// graph building, allowing them would result in out-of-bounds writes in the
/// compiler environment's values vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        rt::object!(
            raw_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[Bytecode::Return as u8] as *const [u8; 1] as *const u8,
                __size: 1
            })
        );
        // 1. Test special register (context).
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 1,
                0,
            )
        };
        BytecodeArray::set_incoming_new_target_or_generator_register(bc.arrow().arrow(), Register::current_context());
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Invalid write to special register".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        842,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        842,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        // 2. Test out-of-bounds parameter.
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
            BytecodeVerifierTest::make_bytecode_array(
                this as *mut BytecodeVerifierTest,
                isolate,
                t.live(),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 1,
                0,
            )
        };
        BytecodeArray::set_incoming_new_target_or_generator_register(
            bc.arrow().arrow(),
            Register::from_parameter_index(1),
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Parameter index out of bounds".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        853,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                BytecodeVerifierTest::verify_full(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new::<Isolate>(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        853,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_INVALID_INCOMING_NEW_TARGET_REGISTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_invalid_incoming_new_target_register_test_test_info() {
    *BYTECODE_VERIFIER_TEST_INVALID_INCOMING_NEW_TARGET_REGISTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestInvalidIncomingNewTargetRegisterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidIncomingNewTargetRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    824,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                824,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                824,
            ),
            UniquePtrBytecodeVerifierTestInvalidIncomingNewTargetRegisterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest>>(TestFactoryImplVtable::<BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest>::new_bytecode_verifier_test_invalid_incoming_new_target_register_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_INVALID_INCOMING_NEW_TARGET_REGISTER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // The incoming new.target or generator register should not be a special
        // register like the current context or the function closure, nor should it
        // be an out-of-bounds parameter. Since these registers are written to during
        // graph building, allowing them would result in out-of-bounds writes in the
        // compiler environment's values vector.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestInvalidIncomingNewTargetRegisterTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_INVALID_INCOMING_NEW_TARGET_REGISTER_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestInvalidIncomingNewTargetRegisterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestInvalidIncomingNewTargetRegisterTestVtable {
        destroy: BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSpecialRegistersAreNegativeTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestSpecialRegistersAreNegativeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // All special registers must have negative indices so they are treated
        // as parameters by the verifier and thus subject to boundary checks.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::current_context().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::current_context().index(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        860,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::function_closure().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::function_closure().index(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        861,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::bytecode_array().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::bytecode_array().index(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        862,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::bytecode_offset().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::bytecode_offset().index(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        863,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::feedback_vector().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::feedback_vector().index(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        864,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::virtual_accumulator().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::virtual_accumulator().index(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        865,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::argument_count().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::argument_count().index(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        866,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_SPECIAL_REGISTERS_ARE_NEGATIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_special_registers_are_negative_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SPECIAL_REGISTERS_ARE_NEGATIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestSpecialRegistersAreNegativeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpecialRegistersAreNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    857,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                857,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                857,
            ),
            UniquePtrBytecodeVerifierTestSpecialRegistersAreNegativeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestSpecialRegistersAreNegativeTest>>(TestFactoryImplVtable::<BytecodeVerifierTestSpecialRegistersAreNegativeTest>::new_bytecode_verifier_test_special_registers_are_negative_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestSpecialRegistersAreNegativeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_SPECIAL_REGISTERS_ARE_NEGATIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestSpecialRegistersAreNegativeTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestSpecialRegistersAreNegativeTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestSpecialRegistersAreNegativeTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestSpecialRegistersAreNegativeTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestSpecialRegistersAreNegativeTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestSpecialRegistersAreNegativeTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierTestSpecialRegistersAreNegativeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_SPECIAL_REGISTERS_ARE_NEGATIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestSpecialRegistersAreNegativeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestSpecialRegistersAreNegativeTestVtable {
        destroy: BytecodeVerifierTestSpecialRegistersAreNegativeTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestSpecialRegistersAreNegativeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestSpecialRegistersAreNegativeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestRegisterListInParameterRegistersTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestRegisterListInParameterRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let param0_operand = Register::from_parameter_index(0).to_operand() as u8;
        let param2_operand = Register::from_parameter_index(2).to_operand() as u8;
        let reg0_operand = Register::new(0).to_operand() as u8;
        let runtime_id = FunctionId::IsSmi as u16;
        // 1. Output register triple (kForInPrepare) in parameter registers fails.
        {
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[Bytecode::ForInPrepare as u8, param2_operand, 0, Bytecode::Return as u8]
                            as *const [u8; 4] as *const u8,
                        __size: 4
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                make_death_test_matcher(
                                    t.p(),
                                    c"Register list cannot use parameter registers".as_ptr(),
                                );
                                t.live()
                            },
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            894,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    BytecodeVerifierTest::verify_full(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new::<Isolate>(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            894,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        }
        // 2. Output register list (kResumeGenerator) in parameter registers fails
        // even with count == 1.
        {
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[
                            Bytecode::ResumeGenerator as u8,
                            reg0_operand,
                            param0_operand,
                            1,
                            Bytecode::Return as u8
                        ] as *const [u8; 5] as *const u8,
                        __size: 5
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                make_death_test_matcher(
                                    t.p(),
                                    c"Register list cannot use parameter registers".as_ptr(),
                                );
                                t.live()
                            },
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            908,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 2;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 2;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    BytecodeVerifierTest::verify_full(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new::<Isolate>(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            908,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        }
        // 3. Input register list (kCallRuntime) with count > 1 in parameter registers
        // fails.
        {
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[
                            Bytecode::CallRuntime as u8,
                            (runtime_id & 0xFF) as u8,
                            ((runtime_id as i32 >> 8) & 0xFF) as u8,
                            param2_operand,
                            2,
                            Bytecode::Return as u8
                        ] as *const [u8; 6] as *const u8,
                        __size: 6
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                make_death_test_matcher(
                                    t.p(),
                                    c"Register list cannot use parameter registers".as_ptr(),
                                );
                                t.live()
                            },
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            925,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 3;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 3;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    BytecodeVerifierTest::verify_full(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new::<Isolate>(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            925,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        }
        // 4. Input register list (kCallRuntime) with count == 1 in parameter
        // registers succeeds.
        {
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[
                            Bytecode::CallRuntime as u8,
                            (runtime_id & 0xFF) as u8,
                            ((runtime_id as i32 >> 8) & 0xFF) as u8,
                            param0_operand,
                            1,
                            Bytecode::Return as u8
                        ] as *const [u8; 6] as *const u8,
                        __size: 6
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            BytecodeVerifierTest::verify_full(
                this as *mut BytecodeVerifierTest,
                IsolateForSandbox::new::<Isolate>(isolate),
                bc,
            );
        }
        // 5. Empty register list with non-zero start register fails.
        {
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[
                            Bytecode::CallRuntime as u8,
                            (runtime_id & 0xFF) as u8,
                            ((runtime_id as i32 >> 8) & 0xFF) as u8,
                            param0_operand,
                            0,
                            Bytecode::Return as u8
                        ] as *const [u8; 6] as *const u8,
                        __size: 6
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                make_death_test_matcher(t.p(), c"Invalid empty register list".as_ptr());
                                t.live()
                            },
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            957,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 4;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 4;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    BytecodeVerifierTest::verify_full(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new::<Isolate>(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            957,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_REGISTER_LIST_IN_PARAMETER_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_register_list_in_parameter_registers_test_test_info() {
    *BYTECODE_VERIFIER_TEST_REGISTER_LIST_IN_PARAMETER_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestRegisterListInParameterRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegisterListInParameterRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    869,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                869,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                869,
            ),
            UniquePtrBytecodeVerifierTestRegisterListInParameterRegistersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeVerifierTestRegisterListInParameterRegistersTest>>(TestFactoryImplVtable::<BytecodeVerifierTestRegisterListInParameterRegistersTest>::new_bytecode_verifier_test_register_list_in_parameter_registers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestRegisterListInParameterRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_REGISTER_LIST_IN_PARAMETER_REGISTERS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestRegisterListInParameterRegistersTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestRegisterListInParameterRegistersTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestRegisterListInParameterRegistersTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestRegisterListInParameterRegistersTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestRegisterListInParameterRegistersTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestRegisterListInParameterRegistersTest),
    pub setup:
        unsafe fn(*mut BytecodeVerifierTestRegisterListInParameterRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_REGISTER_LIST_IN_PARAMETER_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestRegisterListInParameterRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestRegisterListInParameterRegistersTestVtable {
        destroy: BytecodeVerifierTestRegisterListInParameterRegistersTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestRegisterListInParameterRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestRegisterListInParameterRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest {
    pub base: BytecodeVerifierTest,
}

impl BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Trusted,
        );
        TaggedArrayBaseTrustedFixedArray::set(
            constant_pool.arrow().arrow() as *mut TaggedArrayBaseTrustedFixedArray,
            0,
            Smi::from_int(5),
        );
        let handler_table = FactoryBase::<Factory>::new_trusted_byte_array(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Trusted,
        );
        let param0_operand = Register::from_parameter_index(0).to_operand() as u8;
        let context_operand = Register::current_context().to_operand() as u8;
        let reg0_operand = Register::new(0).to_operand() as u8;
        // 1. kSuspendGenerator with parameter generator register fails.
        {
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[
                            Bytecode::SuspendGenerator as u8,
                            param0_operand,
                            reg0_operand,
                            1,
                            0,
                            Bytecode::Return as u8
                        ] as *const [u8; 6] as *const u8,
                        __size: 6
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                make_death_test_matcher(t.p(), c"Generator register cannot be a parameter".as_ptr());
                                t.live()
                            },
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            989,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    BytecodeVerifierTest::verify_full(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new::<Isolate>(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            989,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        }
        // 2. kResumeGenerator with parameter generator register fails.
        {
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[
                            Bytecode::ResumeGenerator as u8,
                            context_operand,
                            reg0_operand,
                            1,
                            Bytecode::Return as u8
                        ] as *const [u8; 5] as *const u8,
                        __size: 5
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                make_death_test_matcher(t.p(), c"Generator register cannot be a parameter".as_ptr());
                                t.live()
                            },
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            1002,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 2;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 2;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    BytecodeVerifierTest::verify_full(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new::<Isolate>(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            1002,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        }
        // 3. kSwitchOnGeneratorState with parameter generator register fails.
        {
            rt::object!(
                raw_bytes =
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                        __begin: &[Bytecode::SwitchOnGeneratorState as u8, param0_operand, 0, 1, Bytecode::Return as u8]
                            as *const [u8; 5] as *const u8,
                        __size: 5
                    })
            );
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_copy_vector(t.p(), raw_bytes);
                BytecodeVerifierTest::make_bytecode_array(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                make_death_test_matcher(t.p(), c"Generator register cannot be a parameter".as_ptr());
                                t.live()
                            },
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            1015,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 3;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 3;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    BytecodeVerifierTest::verify_full(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new::<Isolate>(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            1015,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_GENERATOR_REGISTER_IN_PARAMETER_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_generator_register_in_parameter_registers_test_test_info() {
    *BYTECODE_VERIFIER_TEST_GENERATOR_REGISTER_IN_PARAMETER_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeVerifierTestGeneratorRegisterInParameterRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneratorRegisterInParameterRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    961,
                );
                t_2.live()
            },
            get_type_id_bytecode_verifier_test(),
            SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                961,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                961,
            ),
            UniquePtrBytecodeVerifierTestGeneratorRegisterInParameterRegistersTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest>,
                >(TestFactoryImplVtable::<
                    BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest,
                >::new_bytecode_verifier_test_generator_register_in_parameter_registers_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeVerifierTest::construct(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_VERIFIER_TEST_GENERATOR_REGISTER_IN_PARAMETER_REGISTERS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeVerifierTest::destroy(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestGeneratorRegisterInParameterRegistersTestVtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest),
    pub set_up: unsafe fn(*mut BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest),
    pub tear_down: unsafe fn(*mut BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest),
    pub test_body: unsafe fn(*mut BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest),
    pub setup: unsafe fn(
        *mut BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_VERIFIER_TEST_GENERATOR_REGISTER_IN_PARAMETER_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTestGeneratorRegisterInParameterRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTestGeneratorRegisterInParameterRegistersTestVtable {
        destroy: BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest::destroy,
        delete: |p0| unsafe {
            BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
