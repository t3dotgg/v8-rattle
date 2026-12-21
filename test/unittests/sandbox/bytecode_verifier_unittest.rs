// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/bytecode-verifier-unittest.cc

use std::marker::PhantomData;
use std::ptr;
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
    UniquePtrBytecodeVerifierTestWritingToSpecialRegisterTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::check;
use crate::src::codegen::handler_table::{CatchPrediction, HandlerTable};
use crate::src::common::globals::{AllocationHint, AllocationType, kJSArgcReceiverSlots};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array::{DEFAULT_MODE, TrustedFixedArray};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_verifier_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterfaceVtable, expect_lt_2, expect_lt_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::{
    assert_death_if_supported, assert_death_if_supported_2, assert_death_if_supported_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_with_3_args;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// In official builds we drop the message in CHECK_WITH_MSG so we cannot check
// for it in these tests.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeVerifierTest, base: TestWithIsolateAndZone);

impl BytecodeVerifierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn verify_light(&self, isolate: IsolateForSandbox, bytecode: Handle_2<BytecodeArray>) {
        BytecodeVerifier::verify_light(isolate, bytecode, self.zone());
    }

    #[inline]
    pub unsafe fn verify_full(&self, isolate: IsolateForSandbox, bytecode: Handle_2<BytecodeArray>) {
        BytecodeVerifier::verify_full(isolate, bytecode, self.zone());
    }

    #[inline]
    pub unsafe fn make_bytecode_array(
        &self,
        isolate: Ptr<Isolate>,
        raw_bytes: Ptr<vector<u8, allocator<u8>>>,
        constant_pool: Handle_2<TrustedFixedArray>,
        handler_table: Handle_2<TrustedByteArray>,
        frame_size: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) -> Handle_2<BytecodeArray> {
        isolate.factory().new_bytecode_array::<Isolate>(
            raw_bytes.size() as i32,
            raw_bytes.data_mut(),
            frame_size,
            parameter_count,
            max_arguments,
            DirectHandle::from_handle(constant_pool),
            DirectHandle::from_handle(handler_table),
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
        type_info: ptr::null(),
        slots: BytecodeVerifierTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        check!(!bc.is_published(IsolateForSandbox::from_isolate(isolate)), c"!bc->IsPublished(isolate)");
        BytecodeVerifier::verify(IsolateForSandbox::from_isolate(isolate), bc, self.zone());
        check!(bc.is_published(IsolateForSandbox::from_isolate(isolate)), c"bc->IsPublished(isolate)");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnverifiedBytecodeIsUnsusable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 49)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 49), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 49), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest>(TestFactoryImpl::<BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest>::new_bytecode_verifier_test_unverified_bytecode_is_unsusable_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_UNVERIFIED_BYTECODE_IS_UNSUSABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestUnverifiedBytecodeIsUnsusableTestVtable {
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
pub struct BytecodeVerifierTestJumpToInvalidOffsetTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestJumpToInvalidOffsetTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestJumpToInvalidOffsetTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Jump as u8, 0xff])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid jump offset".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            81
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_TO_INVALID_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_to_invalid_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_TO_INVALID_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"JumpToInvalidOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 69)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 69), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 69), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestJumpToInvalidOffsetTest>(TestFactoryImpl::<BytecodeVerifierTestJumpToInvalidOffsetTest>::new_bytecode_verifier_test_jump_to_invalid_offset_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestJumpToInvalidOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_JUMP_TO_INVALID_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestJumpToInvalidOffsetTestVtable {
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
pub struct BytecodeVerifierTestJumpToNegativeOffsetTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestJumpToNegativeOffsetTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestJumpToNegativeOffsetTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // JumpLoop takes an unsigned operand, but the jump is backwards.
        // JumpLoop 0x80 -> target = current - 0x80.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::JumpLoop as u8, 0x80])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid jump offset".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            98
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_TO_NEGATIVE_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_to_negative_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_TO_NEGATIVE_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"JumpToNegativeOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 84)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 84), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 84), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestJumpToNegativeOffsetTest>(TestFactoryImpl::<BytecodeVerifierTestJumpToNegativeOffsetTest>::new_bytecode_verifier_test_jump_to_negative_offset_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestJumpToNegativeOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_JUMP_TO_NEGATIVE_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestJumpToNegativeOffsetTestVtable {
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
pub struct BytecodeVerifierTestJumpToMisalignedOffsetTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestJumpToMisalignedOffsetTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestJumpToMisalignedOffsetTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Jump as u8, 1, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid control-flow".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            114
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_TO_MISALIGNED_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_to_misaligned_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_TO_MISALIGNED_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"JumpToMisalignedOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 101), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestJumpToMisalignedOffsetTest>(TestFactoryImpl::<BytecodeVerifierTestJumpToMisalignedOffsetTest>::new_bytecode_verifier_test_jump_to_misaligned_offset_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestJumpToMisalignedOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_JUMP_TO_MISALIGNED_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestJumpToMisalignedOffsetTestVtable {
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
pub struct BytecodeVerifierTestForwardJumpToCurrentInstructionTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestForwardJumpToCurrentInstructionTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestForwardJumpToCurrentInstructionTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // We assume that forward jumps go forward and not (back) to the current
        // instruction. Some of our compilers (e.g. the baseline compiler) may get
        // confused if they ever see such jumps as they will initially emit a
        // placeholder jump instruction (assuming the instruction will be patched
        // again later on), but then fail to update the instruction as they never
        // bind the label (as it's for an instruction that has already been
        // processed). This would then lead to invalid machine code. As such, we rely
        // on the bytecode verifier to forbid such jumps.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Jump as u8, 0, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid jump offset".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            138
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_FORWARD_JUMP_TO_CURRENT_INSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_forward_jump_to_current_instruction_test_test_info() {
    *BYTECODE_VERIFIER_TEST_FORWARD_JUMP_TO_CURRENT_INSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForwardJumpToCurrentInstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 117)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 117), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 117), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestForwardJumpToCurrentInstructionTest>(TestFactoryImpl::<BytecodeVerifierTestForwardJumpToCurrentInstructionTest>::new_bytecode_verifier_test_forward_jump_to_current_instruction_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestForwardJumpToCurrentInstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_FORWARD_JUMP_TO_CURRENT_INSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestForwardJumpToCurrentInstructionTestVtable {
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
pub struct BytecodeVerifierTestSwitchToInvalidOffsetTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestSwitchToInvalidOffsetTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestSwitchToInvalidOffsetTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(2, AllocationType::Trusted);
        constant_pool.set(0, Smi::from_int(0));
        constant_pool.set(1, Smi::from_int(0xff)); // Invalid target
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::SwitchOnSmiNoFeedback as u8, /* jump_table_index */ 0, /* jump_table_size */ 2, /* case_value_base */ 0, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid switch offset".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            161
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_switch_to_invalid_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"SwitchToInvalidOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 141), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestSwitchToInvalidOffsetTest>(TestFactoryImpl::<BytecodeVerifierTestSwitchToInvalidOffsetTest>::new_bytecode_verifier_test_switch_to_invalid_offset_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestSwitchToInvalidOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestSwitchToInvalidOffsetTestVtable {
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
pub struct BytecodeVerifierTestSwitchToMisalignedOffsetTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestSwitchToMisalignedOffsetTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestSwitchToMisalignedOffsetTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(1, AllocationType::Trusted);
        constant_pool.set(0, Smi::from_int(1)); // Misaligned target
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::SwitchOnSmiNoFeedback as u8, /* jump_table_index */ 0, /* jump_table_size */ 1, /* case_value_base */ 0, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid control-flow".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            183
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_MISALIGNED_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_switch_to_misaligned_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SWITCH_TO_MISALIGNED_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"SwitchToMisalignedOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 164)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 164), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 164), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestSwitchToMisalignedOffsetTest>(TestFactoryImpl::<BytecodeVerifierTestSwitchToMisalignedOffsetTest>::new_bytecode_verifier_test_switch_to_misaligned_offset_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestSwitchToMisalignedOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_SWITCH_TO_MISALIGNED_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestSwitchToMisalignedOffsetTestVtable {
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
pub struct BytecodeVerifierTestJumpConstantToInvalidIndexTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestJumpConstantToInvalidIndexTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestJumpConstantToInvalidIndexTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::JumpConstant as u8, 0xff])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Constant pool index out of bounds".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            200
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_INVALID_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_constant_to_invalid_index_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_INVALID_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"JumpConstantToInvalidIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 186)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 186), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 186), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestJumpConstantToInvalidIndexTest>(TestFactoryImpl::<BytecodeVerifierTestJumpConstantToInvalidIndexTest>::new_bytecode_verifier_test_jump_constant_to_invalid_index_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestJumpConstantToInvalidIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_INVALID_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestJumpConstantToInvalidIndexTestVtable {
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
pub struct BytecodeVerifierTestJumpConstantToNonSmiTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestJumpConstantToNonSmiTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestJumpConstantToNonSmiTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(1, AllocationType::Trusted);
        constant_pool.set_value(
            0,
            TaggedObject::from_tagged_impl(
                factory.new_fixed_array(0, AllocationType::Young, AllocationHint::new()).deref().base.base,
            ),
            DEFAULT_MODE,
        );
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::JumpConstant as u8, 0])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Constant pool entry is not a Smi".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            219
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_NON_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_jump_constant_to_non_smi_test_test_info() {
    *BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_NON_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"JumpConstantToNonSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 203)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 203), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 203), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestJumpConstantToNonSmiTest>(TestFactoryImpl::<BytecodeVerifierTestJumpConstantToNonSmiTest>::new_bytecode_verifier_test_jump_constant_to_non_smi_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestJumpConstantToNonSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_JUMP_CONSTANT_TO_NON_SMI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestJumpConstantToNonSmiTestVtable {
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
pub struct BytecodeVerifierTestSwitchToInvalidIndexTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestSwitchToInvalidIndexTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestSwitchToInvalidIndexTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::SwitchOnSmiNoFeedback as u8, /* jump_table_index */ 0, /* jump_table_size */ 0xff, /* case_value_base */ 0, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Constant pool index out of bounds".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            241
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_switch_to_invalid_index_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"SwitchToInvalidIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 222)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 222), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestSwitchToInvalidIndexTest>(TestFactoryImpl::<BytecodeVerifierTestSwitchToInvalidIndexTest>::new_bytecode_verifier_test_switch_to_invalid_index_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestSwitchToInvalidIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_SWITCH_TO_INVALID_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestSwitchToInvalidIndexTestVtable {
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
pub struct BytecodeVerifierTestSwitchToNonSmiTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestSwitchToNonSmiTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestSwitchToNonSmiTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(1, AllocationType::Trusted);
        constant_pool.set_value(
            0,
            TaggedObject::from_tagged_impl(
                factory.new_fixed_array(0, AllocationType::Young, AllocationHint::new()).deref().base.base,
            ),
            DEFAULT_MODE,
        );
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::SwitchOnSmiNoFeedback as u8, /* jump_table_index */ 0, /* jump_table_size */ 1, /* case_value_base */ 0, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Constant pool entry is not a Smi".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            265
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_SWITCH_TO_NON_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_switch_to_non_smi_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SWITCH_TO_NON_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"SwitchToNonSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 244), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestSwitchToNonSmiTest>(TestFactoryImpl::<BytecodeVerifierTestSwitchToNonSmiTest>::new_bytecode_verifier_test_switch_to_non_smi_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestSwitchToNonSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_SWITCH_TO_NON_SMI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestSwitchToNonSmiTestVtable {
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
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(HandlerTable::length_for_range(1), AllocationType::Trusted);
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            table.set_range_start(0, 1);
            table.set_range_end(0, 0); // Invalid range: start > end
            table.set_range_handler(0, 0, CatchPrediction::CAUGHT);
            table.set_range_data(0, 0);
        }
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid exception handler range".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            291
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_invalid_range_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlerTableEntryWithInvalidRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 268)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 268), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 268), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest>(TestFactoryImpl::<BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest>::new_bytecode_verifier_test_handler_table_entry_with_invalid_range_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithInvalidRangeTestVtable {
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
pub struct BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::LdaZero as u8, Bytecode::Return as u8])));
        let lda_zero_offset: i32 = 0;
        let return_offset: i32 = 1;
        let bytecode_size = raw_bytes.size() as i32;
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(HandlerTable::length_for_range(1), AllocationType::Trusted);
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            table.set_range_start(0, lda_zero_offset);
            table.set_range_end(0, bytecode_size);
            table.set_range_handler(0, return_offset, CatchPrediction::CAUGHT); // handler < end
            table.set_range_data(0, 0);
        }
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Exception handler must be after the try-range".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            323
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_HANDLER_BEFORE_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_handler_before_end_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_HANDLER_BEFORE_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlerTableEntryWithHandlerBeforeEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 294), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest>(TestFactoryImpl::<BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest>::new_bytecode_verifier_test_handler_table_entry_with_handler_before_end_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_HANDLER_BEFORE_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithHandlerBeforeEndTestVtable {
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
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::LdaZero as u8, Bytecode::Return as u8])));
        let lda_zero_offset: i32 = 0;
        let return_offset: i32 = 1;
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(HandlerTable::length_for_range(1), AllocationType::Trusted);
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            table.set_range_start(0, lda_zero_offset);
            table.set_range_end(0, return_offset);
            table.set_range_handler(0, return_offset, CatchPrediction::CAUGHT);
            table.set_range_data(0, 1000); // Invalid data (register 1000)
        }
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid exception handler data".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            353
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_DATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_invalid_data_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlerTableEntryWithInvalidData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 326)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 326), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 326), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidDataTest>(TestFactoryImpl::<BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest>::new_bytecode_verifier_test_handler_table_entry_with_invalid_data_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithInvalidDataTestVtable {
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
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::LdaZero as u8, Bytecode::Return as u8])));
        let lda_zero_offset: i32 = 0;
        let return_offset: i32 = 1;
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(HandlerTable::length_for_range(1), AllocationType::Trusted);
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            table.set_range_start(0, lda_zero_offset);
            table.set_range_end(0, return_offset);
            table.set_range_handler(0, return_offset, CatchPrediction::CAUGHT);
            table.set_range_data(0, Register::invalid_value().index());
        }
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid exception handler data".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            383
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_VALUE_DATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_invalid_value_data_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_VALUE_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlerTableEntryWithInvalidValueData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 356)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 356), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 356), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest>(TestFactoryImpl::<BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest>::new_bytecode_verifier_test_handler_table_entry_with_invalid_value_data_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_VALUE_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithInvalidValueDataTestVtable {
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
pub struct BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(HandlerTable::length_for_range(1), AllocationType::Trusted);
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            table.set_range_start(0, -1);
            table.set_range_end(0, 0);
            table.set_range_handler(0, 0, CatchPrediction::CAUGHT);
            table.set_range_data(0, 0);
        }
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid exception handler range".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            409
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_NEGATIVE_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_negative_range_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_NEGATIVE_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlerTableEntryWithNegativeRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 386)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 386), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 386), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest>(TestFactoryImpl::<BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest>::new_bytecode_verifier_test_handler_table_entry_with_negative_range_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_NEGATIVE_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithNegativeRangeTestVtable {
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
pub struct BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(HandlerTable::length_for_range(1), AllocationType::Trusted);
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            table.set_range_start(0, 0);
            table.set_range_end(0, 1);
            table.set_range_handler(0, 0xff, CatchPrediction::CAUGHT); // Invalid handler
            table.set_range_data(0, 0);
        }
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid exception handler offset".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            435
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_HANDLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_invalid_handler_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlerTableEntryWithInvalidHandler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 412)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 412), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 412), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest>(TestFactoryImpl::<BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest>::new_bytecode_verifier_test_handler_table_entry_with_invalid_handler_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_INVALID_HANDLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithInvalidHandlerTestVtable {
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
pub struct BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(HandlerTable::length_for_range(1), AllocationType::Trusted);
        {
            rt::local!(table = HandlerTable::construct_from_trusted_byte_array(handler_table.deref()));
            table.set_range_start(0, 0);
            table.set_range_end(0, 1);
            table.set_range_handler(0, 1, CatchPrediction::CAUGHT); // Misaligned handler
            table.set_range_data(0, 0);
        }
        // LdaConstant takes 1 operand (1 byte), so it is 2 bytes long.
        // Offset 1 is inside the instruction.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::LdaConstant as u8, 0, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid exception handler offset".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            464
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_MISALIGNED_HANDLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_handler_table_entry_with_misaligned_handler_test_test_info() {
    *BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_MISALIGNED_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlerTableEntryWithMisalignedHandler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 438)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 438), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 438), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest>(TestFactoryImpl::<BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest>::new_bytecode_verifier_test_handler_table_entry_with_misaligned_handler_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_HANDLER_TABLE_ENTRY_WITH_MISALIGNED_HANDLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestHandlerTableEntryWithMisalignedHandlerTestVtable {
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
pub struct BytecodeVerifierTestStackStoreOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestStackStoreOutOfBoundsTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestStackStoreOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // Star0 writes to register 0.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Star0 as u8, Bytecode::Return as u8])));
        // Frame size 0 means 0 locals. Register 0 is out of bounds.
        let frame_size: i32 = 0;
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            frame_size,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Register index out of bounds".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            484
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_STACK_STORE_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_stack_store_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_STACK_STORE_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackStoreOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 467)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 467), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 467), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestStackStoreOutOfBoundsTest>(TestFactoryImpl::<BytecodeVerifierTestStackStoreOutOfBoundsTest>::new_bytecode_verifier_test_stack_store_out_of_bounds_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestStackStoreOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_STACK_STORE_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestStackStoreOutOfBoundsTestVtable {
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
pub struct BytecodeVerifierTestRegisterLoadOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestRegisterLoadOutOfBoundsTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestRegisterLoadOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // Ldar register 100. (Frame size 0 means 0 registers).
        let reg_operand = Register::new(100).to_operand() as u8;
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Ldar as u8, reg_operand, Bytecode::Return as u8])));
        let frame_size: i32 = 0;
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            frame_size,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Register index out of bounds".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            505
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_REGISTER_LOAD_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_register_load_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_REGISTER_LOAD_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterLoadOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 487)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 487), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 487), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestRegisterLoadOutOfBoundsTest>(TestFactoryImpl::<BytecodeVerifierTestRegisterLoadOutOfBoundsTest>::new_bytecode_verifier_test_register_load_out_of_bounds_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestRegisterLoadOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_REGISTER_LOAD_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestRegisterLoadOutOfBoundsTestVtable {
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
pub struct BytecodeVerifierTestParameterLoadOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestParameterLoadOutOfBoundsTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestParameterLoadOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // Ldar parameter 2. (Parameter count 2 means 0,1 valid).
        let param_operand = Register::from_parameter_index(2).to_operand() as u8;
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Ldar as u8, param_operand, Bytecode::Return as u8])));
        let frame_size: i32 = 32;
        let parameter_count = kJSArgcReceiverSlots;
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            frame_size,
            parameter_count as u16,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Parameter index out of bounds".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            528
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_parameter_load_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParameterLoadOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 508)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 508), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 508), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestParameterLoadOutOfBoundsTest>(TestFactoryImpl::<BytecodeVerifierTestParameterLoadOutOfBoundsTest>::new_bytecode_verifier_test_parameter_load_out_of_bounds_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestParameterLoadOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestParameterLoadOutOfBoundsTestVtable {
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
pub struct BytecodeVerifierTestParameterLoadSpecialRegisterTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestParameterLoadSpecialRegisterTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestParameterLoadSpecialRegisterTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // 1. Reading current_context should succeed.
        {
            let reg_operand = Register::current_context().to_operand() as u8;
            rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Ldar as u8, reg_operand, Bytecode::Return as u8])));
            let bc = self.make_bytecode_array(
                isolate,
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            );
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc);
        }
        // 2. Reading an arbitrary negative register (that is not context/closure)
        // should fail. We use Register(-1) (feedback_vector).
        let reg_operand = Register::feedback_vector().to_operand() as u8;
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Ldar as u8, reg_operand, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Parameter index out of bounds".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            561
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_SPECIAL_REGISTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_parameter_load_special_register_test_test_info() {
    *BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_SPECIAL_REGISTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParameterLoadSpecialRegister".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 531)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 531), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 531), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestParameterLoadSpecialRegisterTest>(TestFactoryImpl::<BytecodeVerifierTestParameterLoadSpecialRegisterTest>::new_bytecode_verifier_test_parameter_load_special_register_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestParameterLoadSpecialRegisterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_PARAMETER_LOAD_SPECIAL_REGISTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestParameterLoadSpecialRegisterTestVtable {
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
pub struct BytecodeVerifierTestInvalidWideBytecodeTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestInvalidWideBytecodeTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestInvalidWideBytecodeTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // Star0 cannot be scaled.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Wide as u8, Bytecode::Star0 as u8, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid scaled bytecode".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            580
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_INVALID_WIDE_BYTECODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_invalid_wide_bytecode_test_test_info() {
    *BYTECODE_VERIFIER_TEST_INVALID_WIDE_BYTECODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidWideBytecode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 565)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 565), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 565), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestInvalidWideBytecodeTest>(TestFactoryImpl::<BytecodeVerifierTestInvalidWideBytecodeTest>::new_bytecode_verifier_test_invalid_wide_bytecode_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestInvalidWideBytecodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_INVALID_WIDE_BYTECODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestInvalidWideBytecodeTestVtable {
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
pub struct BytecodeVerifierTestInvalidExtraWideBytecodeTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestInvalidExtraWideBytecodeTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestInvalidExtraWideBytecodeTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // Star0 cannot be scaled.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::ExtraWide as u8, Bytecode::Star0 as u8, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid scaled bytecode".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            598
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_INVALID_EXTRA_WIDE_BYTECODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_invalid_extra_wide_bytecode_test_test_info() {
    *BYTECODE_VERIFIER_TEST_INVALID_EXTRA_WIDE_BYTECODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidExtraWideBytecode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 583)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 583), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 583), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestInvalidExtraWideBytecodeTest>(TestFactoryImpl::<BytecodeVerifierTestInvalidExtraWideBytecodeTest>::new_bytecode_verifier_test_invalid_extra_wide_bytecode_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestInvalidExtraWideBytecodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_INVALID_EXTRA_WIDE_BYTECODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestInvalidExtraWideBytecodeTestVtable {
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
pub struct BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // StaGlobal, index 0, slot 0.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::StaGlobal as u8, /* Name Index (OOB for size 0) */ 0, /* Slot Index */ 0, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Constant pool index out of bounds".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            619
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_CONSTANT_POOL_ACCESS_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_constant_pool_access_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_CONSTANT_POOL_ACCESS_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstantPoolAccessOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 601)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 601), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 601), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestConstantPoolAccessOutOfBoundsTest>(TestFactoryImpl::<BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest>::new_bytecode_verifier_test_constant_pool_access_out_of_bounds_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestConstantPoolAccessOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_CONSTANT_POOL_ACCESS_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestConstantPoolAccessOutOfBoundsTestVtable {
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
pub struct BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // Jump offset being read out-of-bounds.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Jump as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Final instruction does not end at the end of the bytecode array".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            637
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_FINAL_INSTRUCTION_PARTIALLY_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_final_instruction_partially_out_of_bounds_test_test_info() {
    *BYTECODE_VERIFIER_TEST_FINAL_INSTRUCTION_PARTIALLY_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"FinalInstructionPartiallyOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 622)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 622), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 622), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest>(TestFactoryImpl::<BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest>::new_bytecode_verifier_test_final_instruction_partially_out_of_bounds_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_FINAL_INSTRUCTION_PARTIALLY_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestFinalInstructionPartiallyOutOfBoundsTestVtable {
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
pub struct BytecodeVerifierTestInvalidFinalInstructionTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestInvalidFinalInstructionTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestInvalidFinalInstructionTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::LdaZero as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Bytecode does not end with a control-flow terminating instruction".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            654
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_INVALID_FINAL_INSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_invalid_final_instruction_test_test_info() {
    *BYTECODE_VERIFIER_TEST_INVALID_FINAL_INSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidFinalInstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 640)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 640), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 640), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestInvalidFinalInstructionTest>(TestFactoryImpl::<BytecodeVerifierTestInvalidFinalInstructionTest>::new_bytecode_verifier_test_invalid_final_instruction_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestInvalidFinalInstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_INVALID_FINAL_INSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestInvalidFinalInstructionTestVtable {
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
pub struct BytecodeVerifierTestWritingToSpecialRegisterTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestWritingToSpecialRegisterTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestWritingToSpecialRegisterTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // Test writing to a special register (context).
        let reg_operand = Register::current_context().to_operand() as u8;
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::LdaZero as u8, Bytecode::Star as u8, reg_operand, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid write to special register".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            676
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_WRITING_TO_SPECIAL_REGISTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_writing_to_special_register_test_test_info() {
    *BYTECODE_VERIFIER_TEST_WRITING_TO_SPECIAL_REGISTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"WritingToSpecialRegister".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 657)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 657), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 657), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestWritingToSpecialRegisterTest>(TestFactoryImpl::<BytecodeVerifierTestWritingToSpecialRegisterTest>::new_bytecode_verifier_test_writing_to_special_register_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestWritingToSpecialRegisterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_WRITING_TO_SPECIAL_REGISTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestWritingToSpecialRegisterTestVtable {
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
pub struct BytecodeVerifierForbiddenRuntimeFunctionTest {
    pub base_bytecode_verifier_test: BytecodeVerifierTest,
    pub base_with_param_interface: WithParamInterface<FunctionId>,
}

rt::derives!(BytecodeVerifierForbiddenRuntimeFunctionTest, base_bytecode_verifier_test: BytecodeVerifierTest);

impl BytecodeVerifierForbiddenRuntimeFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *rt::base_after!(self.p(), BytecodeVerifierTest, WithParamInterface<FunctionId>).m() =
            WithParamInterface::<FunctionId>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), BytecodeVerifierTest, WithParamInterface<FunctionId>).destroy();
        BytecodeVerifierTest::destroy(self);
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
    rt::VTable<WithParamInterfaceVtable<FunctionId>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeVerifierForbiddenRuntimeFunctionTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeVerifierForbiddenRuntimeFunctionTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<FunctionId> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeVerifierForbiddenRuntimeFunctionTest, base_with_param_interface))
                    .cast::<BytecodeVerifierForbiddenRuntimeFunctionTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeVerifierForbiddenRuntimeFunctionTest, base_with_param_interface))
                    .cast::<BytecodeVerifierForbiddenRuntimeFunctionTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(BytecodeVerifierForbiddenRuntimeFunctionTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest {
    pub base: BytecodeVerifierForbiddenRuntimeFunctionTest,
}

rt::derives!(BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, base: BytecodeVerifierForbiddenRuntimeFunctionTest);

impl BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::object!(f = FlagScope::<bool>::construct(V8_FLAGS.p().fuzzing.p(), true));
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // Test that disallowed runtime functions are blocked by the verifier.
        let runtime_id = *WithParamInterface::<FunctionId>::get_param();
        let function = Runtime::function_for_id(runtime_id);
        let mut nargs = function.nargs;
        if nargs < 0 {
            nargs = 0;
        }
        let runtime_id_val = runtime_id as u16;
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::CallRuntime as u8, (runtime_id_val & 0xFF) as u8, ((runtime_id_val as i32 >> 8) & 0xFF) as u8, Register::new(0).to_operand() as u8, nargs as u8, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Disallowed runtime function".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            710
        );
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest::add_to_registry();
}

impl BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest {
    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierForbiddenRuntimeFunctionTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_bytecode_verifier_forbidden_runtime_function_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"BytecodeVerifierForbiddenRuntimeFunctionTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        683,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"BytecodeVerifierForbiddenRuntimeFunctionTest".p(),
                c"Basic".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, FunctionId>>())
                        .cast::<TestMetaFactory<Self, FunctionId>>(),
                    TestMetaFactory::<Self, FunctionId>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        683,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierForbiddenRuntimeFunctionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_BASIC_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_BASIC_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<FunctionId>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeVerifierForbiddenRuntimeFunctionTestBasicTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<FunctionId> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
                        base.base_with_param_interface
                    ))
                    .cast::<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
                        base.base_with_param_interface
                    ))
                    .cast::<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<FunctionId>,
) {
    gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generate_name_(
        Ptr::new(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<FunctionId>>,
) {
    always_false();
    default_param_name_2(ret, *info);
}

pub unsafe fn gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generator_plain(
    p0: *mut ParamGenerator<FunctionId>,
) {
    gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generator_(
    ret: Ptr<ParamGenerator<FunctionId>>,
) {
    values_with_3_args(
        FunctionId::ThrowWasmError,
        FunctionId::WasmAllocateFeedbackVector,
        FunctionId::LoadLookupSlotForCall_Baseline,
    )
    .to_param_generator(ret);
}

pub static GTEST_BYTECODE_VERIFIER_TEST_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_dummy() {
    *GTEST_BYTECODE_VERIFIER_TEST_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_DUMMY.p().m() = {
        UnitTest::get_instance().parameterized_test_registry().get_test_suite_pattern_holder_bytecode_verifier_forbidden_runtime_function_test(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierForbiddenRuntimeFunctionTest".p(), rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 720)).0)).add_test_suite_instantiation(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), Some(gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generator_plain), Some(gtest_bytecode_verifier_test_bytecode_verifier_forbidden_runtime_function_test_eval_generate_name_plain), c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 720)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        // JumpLoop takes an unsigned operand, however, it can overflow when using the
        // ExtraWide prefix and casting the value to int, resulting in a forward jump:
        // -0xFFFFFFF3 becomes -(-13) and offset 13 is within the bytecode bounds.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::ExtraWide as u8, Bytecode::JumpLoop as u8, 0xf3, 0xff, 0xff, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_light(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid jump offset".p(),
            jump,
            c"VerifyLight(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            751
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_EXTRA_WIDE_JUMP_LOOP_TO_OVERFLOWED_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_extra_wide_jump_loop_to_overflowed_offset_test_test_info() {
    *BYTECODE_VERIFIER_TEST_EXTRA_WIDE_JUMP_LOOP_TO_OVERFLOWED_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExtraWideJumpLoopToOverflowedOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 722)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 722), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 722), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest>(TestFactoryImpl::<BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest>::new_bytecode_verifier_test_extra_wide_jump_loop_to_overflowed_offset_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_EXTRA_WIDE_JUMP_LOOP_TO_OVERFLOWED_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestExtraWideJumpLoopToOverflowedOffsetTestVtable {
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
pub struct BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        let runtime_id = FunctionId::IsSmi as u16;
        // CallRuntime bytecode with RegCount overflowing signed int range.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::ExtraWide as u8, Bytecode::CallRuntime as u8, (runtime_id & 0xFF) as u8, ((runtime_id as i32 >> 8) & 0xFF) as u8, 0, 0, 0, /* RegList operand (0x40000000) */ 0x40, 0, 0, 0, /* RegCount operand (0x80000000) */ 0x80, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Parameter index out of bounds".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            783
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_OVERFLOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_extra_wide_call_runtime_reg_count_overflow_test_test_info() {
    *BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_OVERFLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExtraWideCallRuntimeRegCountOverflow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 754)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 754), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 754), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest>(TestFactoryImpl::<BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest>::new_bytecode_verifier_test_extra_wide_call_runtime_reg_count_overflow_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_OVERFLOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestExtraWideCallRuntimeRegCountOverflowTestVtable {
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
pub struct BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        let runtime_id = FunctionId::IsSmi as u16;
        let reg_operand = Register::new(0).to_operand();
        // CallRuntime bytecode with RegCount range end overflowing signed int range.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::ExtraWide as u8, Bytecode::CallRuntime as u8, (runtime_id & 0xFF) as u8, ((runtime_id as i32 >> 8) & 0xFF) as u8, (reg_operand & 0xFF) as u8, ((reg_operand >> 8) & 0xFF) as u8, ((reg_operand >> 16) & 0xFF) as u8, ((reg_operand >> 24) & 0xFF) as u8, 1, 0, 0, /* RegCount operand (0x80000001) */ 0x80, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            32,
            2,
            0,
        );
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Register range end overflows".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            816
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_RANGE_END_OVERFLOW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_extra_wide_call_runtime_reg_count_range_end_overflow_test_test_info() {
    *BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_RANGE_END_OVERFLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExtraWideCallRuntimeRegCountRangeEndOverflow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 786)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 786), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 786), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest>(TestFactoryImpl::<BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest>::new_bytecode_verifier_test_extra_wide_call_runtime_reg_count_range_end_overflow_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            BYTECODE_VERIFIER_TEST_EXTRA_WIDE_CALL_RUNTIME_REG_COUNT_RANGE_END_OVERFLOW_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestExtraWideCallRuntimeRegCountRangeEndOverflowTestVtable {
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

rt::derives!(BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::Return as u8])));
        // 1. Test special register (context).
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            /* frame_size= */ 32,
            /* parameter_count= */ 1,
            0,
        );
        bc.set_incoming_new_target_or_generator_register(Register::current_context());
        assert_death_if_supported!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Invalid write to special register".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            842
        );
        // 2. Test out-of-bounds parameter.
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            /* frame_size= */ 32,
            /* parameter_count= */ 1,
            0,
        );
        bc.set_incoming_new_target_or_generator_register(Register::from_parameter_index(1));
        assert_death_if_supported_2!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Parameter index out of bounds".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            853
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_INVALID_INCOMING_NEW_TARGET_REGISTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_invalid_incoming_new_target_register_test_test_info() {
    *BYTECODE_VERIFIER_TEST_INVALID_INCOMING_NEW_TARGET_REGISTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidIncomingNewTargetRegister".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 824)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 824), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 824), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestInvalidIncomingNewTargetRegisterTest>(TestFactoryImpl::<BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest>::new_bytecode_verifier_test_invalid_incoming_new_target_register_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestInvalidIncomingNewTargetRegisterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_INVALID_INCOMING_NEW_TARGET_REGISTER_TEST_VTABLE));
        // The incoming new.target or generator register should not be a special
        // register like the current context or the function closure, nor should it
        // be an out-of-bounds parameter. Since these registers are written to during
        // graph building, allowing them would result in out-of-bounds writes in the
        // compiler environment's values vector.
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestInvalidIncomingNewTargetRegisterTestVtable {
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
pub struct BytecodeVerifierTestSpecialRegistersAreNegativeTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestSpecialRegistersAreNegativeTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestSpecialRegistersAreNegativeTest {
    pub unsafe fn test_body(&self) {
        // All special registers must have negative indices so they are treated
        // as parameters by the verifier and thus subject to boundary checks.
        expect_lt_2!(
            Ptr::to(&mut Register::current_context().index()),
            Ptr::to(&mut 0),
            c"interpreter::Register::current_context().index()",
            c"0",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            860
        );
        expect_lt_2!(
            Ptr::to(&mut Register::function_closure().index()),
            Ptr::to(&mut 0),
            c"interpreter::Register::function_closure().index()",
            c"0",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            861
        );
        expect_lt_2!(
            Ptr::to(&mut Register::bytecode_array().index()),
            Ptr::to(&mut 0),
            c"interpreter::Register::bytecode_array().index()",
            c"0",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            862
        );
        expect_lt_2!(
            Ptr::to(&mut Register::bytecode_offset().index()),
            Ptr::to(&mut 0),
            c"interpreter::Register::bytecode_offset().index()",
            c"0",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            863
        );
        expect_lt_2!(
            Ptr::to(&mut Register::feedback_vector().index()),
            Ptr::to(&mut 0),
            c"interpreter::Register::feedback_vector().index()",
            c"0",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            864
        );
        expect_lt_2!(
            Ptr::to(&mut Register::virtual_accumulator().index()),
            Ptr::to(&mut 0),
            c"interpreter::Register::virtual_accumulator().index()",
            c"0",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            865
        );
        expect_lt_3!(
            Ptr::to(&mut Register::argument_count().index()),
            Ptr::to(&mut 0),
            c"interpreter::Register::argument_count().index()",
            c"0",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            866
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_SPECIAL_REGISTERS_ARE_NEGATIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_special_registers_are_negative_test_test_info() {
    *BYTECODE_VERIFIER_TEST_SPECIAL_REGISTERS_ARE_NEGATIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpecialRegistersAreNegative".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 857)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 857), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 857), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestSpecialRegistersAreNegativeTest>(TestFactoryImpl::<BytecodeVerifierTestSpecialRegistersAreNegativeTest>::new_bytecode_verifier_test_special_registers_are_negative_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestSpecialRegistersAreNegativeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_SPECIAL_REGISTERS_ARE_NEGATIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestSpecialRegistersAreNegativeTestVtable {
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
pub struct BytecodeVerifierTestRegisterListInParameterRegistersTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestRegisterListInParameterRegistersTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestRegisterListInParameterRegistersTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(0, AllocationType::Trusted);
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        let param0_operand = Register::from_parameter_index(0).to_operand() as u8;
        let param2_operand = Register::from_parameter_index(2).to_operand() as u8;
        let reg0_operand = Register::new(0).to_operand() as u8;
        let runtime_id = FunctionId::IsSmi as u16;
        // 1. Output register triple (kForInPrepare) in parameter registers fails.
        {
            rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::ForInPrepare as u8, param2_operand, 0, Bytecode::Return as u8])));
            let bc = self.make_bytecode_array(
                isolate,
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 3,
                0,
            );
            assert_death_if_supported!(
                self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
                c"Register list cannot use parameter registers".p(),
                jump,
                c"VerifyFull(isolate, bc)",
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
                894
            );
        }
        // 2. Output register list (kResumeGenerator) in parameter registers fails
        // even with count == 1.
        {
            rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::ResumeGenerator as u8, reg0_operand, param0_operand, 1, Bytecode::Return as u8])));
            let bc = self.make_bytecode_array(
                isolate,
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 3,
                0,
            );
            assert_death_if_supported_2!(
                self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
                c"Register list cannot use parameter registers".p(),
                jump,
                c"VerifyFull(isolate, bc)",
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
                908
            );
        }
        // 3. Input register list (kCallRuntime) with count > 1 in parameter registers
        // fails.
        {
            rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::CallRuntime as u8, (runtime_id & 0xFF) as u8, ((runtime_id as i32 >> 8) & 0xFF) as u8, param2_operand, 2, Bytecode::Return as u8])));
            let bc = self.make_bytecode_array(
                isolate,
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 3,
                0,
            );
            assert_death_if_supported_3!(
                self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
                c"Register list cannot use parameter registers".p(),
                jump,
                c"VerifyFull(isolate, bc)",
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
                925
            );
        }
        // 4. Input register list (kCallRuntime) with count == 1 in parameter
        // registers succeeds.
        {
            rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::CallRuntime as u8, (runtime_id & 0xFF) as u8, ((runtime_id as i32 >> 8) & 0xFF) as u8, param0_operand, 1, Bytecode::Return as u8])));
            let bc = self.make_bytecode_array(
                isolate,
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 3,
                0,
            );
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc);
        }
        // 5. Empty register list with non-zero start register fails.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::CallRuntime as u8, (runtime_id & 0xFF) as u8, ((runtime_id as i32 >> 8) & 0xFF) as u8, param0_operand, 0, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            /* frame_size= */ 32,
            /* parameter_count= */ 3,
            0,
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(c"Invalid empty register list".p()));
                    !DeathTest::create(
                        c"VerifyFull(isolate, bc)".p(),
                        t,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(),
                        957,
                        gtest_dt.p(),
                    )
                } {
                    jump = 4;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 4;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.verify_full(IsolateForSandbox::from_isolate(isolate), bc);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(),
                            957,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_VERIFIER_TEST_REGISTER_LIST_IN_PARAMETER_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_register_list_in_parameter_registers_test_test_info() {
    *BYTECODE_VERIFIER_TEST_REGISTER_LIST_IN_PARAMETER_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterListInParameterRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 869)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 869), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 869), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestRegisterListInParameterRegistersTest>(TestFactoryImpl::<BytecodeVerifierTestRegisterListInParameterRegistersTest>::new_bytecode_verifier_test_register_list_in_parameter_registers_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestRegisterListInParameterRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_REGISTER_LIST_IN_PARAMETER_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestRegisterListInParameterRegistersTestVtable {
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
pub struct BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest {
    pub base: BytecodeVerifierTest,
}

rt::derives!(BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest, base: BytecodeVerifierTest);

impl BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool = factory.new_trusted_fixed_array(1, AllocationType::Trusted);
        constant_pool.set(0, Smi::from_int(5));
        let handler_table = factory.new_trusted_byte_array(0, AllocationType::Trusted);
        let param0_operand = Register::from_parameter_index(0).to_operand() as u8;
        let context_operand = Register::current_context().to_operand() as u8;
        let reg0_operand = Register::new(0).to_operand() as u8;
        // 1. kSuspendGenerator with parameter generator register fails.
        {
            rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::SuspendGenerator as u8, param0_operand, reg0_operand, 1, 0, Bytecode::Return as u8])));
            let bc = self.make_bytecode_array(
                isolate,
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 3,
                0,
            );
            assert_death_if_supported!(
                self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
                c"Generator register cannot be a parameter".p(),
                jump,
                c"VerifyFull(isolate, bc)",
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
                989
            );
        }
        // 2. kResumeGenerator with parameter generator register fails.
        {
            rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::ResumeGenerator as u8, context_operand, reg0_operand, 1, Bytecode::Return as u8])));
            let bc = self.make_bytecode_array(
                isolate,
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 3,
                0,
            );
            assert_death_if_supported_2!(
                self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
                c"Generator register cannot be a parameter".p(),
                jump,
                c"VerifyFull(isolate, bc)",
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
                1002
            );
        }
        // 3. kSwitchOnGeneratorState with parameter generator register fails.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::from_initializer_list(initializer_list::of(&[Bytecode::SwitchOnGeneratorState as u8, param0_operand, 0, 1, Bytecode::Return as u8])));
        let bc = self.make_bytecode_array(
            isolate,
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_bytes.p())).0),
            constant_pool,
            handler_table,
            /* frame_size= */ 32,
            /* parameter_count= */ 3,
            0,
        );
        assert_death_if_supported_3!(
            self.verify_full(IsolateForSandbox::from_isolate(isolate), bc),
            c"Generator register cannot be a parameter".p(),
            jump,
            c"VerifyFull(isolate, bc)",
            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc",
            1015
        );
    }
}

pub static BYTECODE_VERIFIER_TEST_GENERATOR_REGISTER_IN_PARAMETER_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_verifier_test_generator_register_in_parameter_registers_test_test_info() {
    *BYTECODE_VERIFIER_TEST_GENERATOR_REGISTER_IN_PARAMETER_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneratorRegisterInParameterRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 961)).0), get_type_id_bytecode_verifier_test(), SuiteApiResolver::<BytecodeVerifierTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 961), SuiteApiResolver::<BytecodeVerifierTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".p(), 961), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeVerifierTestGeneratorRegisterInParameterRegistersTest>(TestFactoryImpl::<BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest>::new_bytecode_verifier_test_generator_register_in_parameter_registers_test())).0).release().cast())
    };
}

impl BytecodeVerifierTestGeneratorRegisterInParameterRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_VERIFIER_TEST_GENERATOR_REGISTER_IN_PARAMETER_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeVerifierTestGeneratorRegisterInParameterRegistersTestVtable {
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
