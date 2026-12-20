// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/bytecode-verifier-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1863_d1863, __Cr_unique_ptr_a4bc_ba4bc, __Cr_unique_ptr_c225_ec225, __Cr_unique_ptr_f9e2_bf9e2,
    make_unique_T_712, unique_ptr_0212, unique_ptr_0503, unique_ptr_18ce, unique_ptr_190a, unique_ptr_211d,
    unique_ptr_275a, unique_ptr_27e8, unique_ptr_3263, unique_ptr_3371, unique_ptr_5d83, unique_ptr_5ea7,
    unique_ptr_5ee3, unique_ptr_5f71, unique_ptr_6d3e, unique_ptr_71a3, unique_ptr_7213, unique_ptr_73b5,
    unique_ptr_8005, unique_ptr_80d1, unique_ptr_8841, unique_ptr_DeathTest, unique_ptr_a267, unique_ptr_ac6d,
    unique_ptr_ba78, unique_ptr_d4c4, unique_ptr_d5b7, unique_ptr_dd19, unique_ptr_e0ed, unique_ptr_e77a,
    unique_ptr_e858, unique_ptr_e885, unique_ptr_ea96,
};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::common::globals::{AllocationHint, allocation_type, kJSArgcReceiverSlots};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array::{TaggedArrayBase_bb52, TrustedFixedArray, kDefaultMode};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTupleBase_563e, GetTypeId_BytecodeVerifierTest,
};
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::Values_FunctionId_FunctionId_FunctionId;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    AlwaysFalse, CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, internal_DefaultParamName_T_384_a79d7, internal_ValueArray_cb361,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

// In official builds we drop the message in CHECK_WITH_MSG so we cannot check
// for it in these tests.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest),
    pub delete: unsafe fn(*mut BytecodeVerifierTest),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest),
    pub Setup: unsafe fn(*mut BytecodeVerifierTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_VTABLE: rt::Const<(rt::VTable<BytecodeVerifierTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeVerifierTest_vtable {
            destroy: BytecodeVerifierTest::dtor,
            delete: |p0| unsafe {
                BytecodeVerifierTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytecodeVerifierTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const BytecodeVerifierTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }

    #[inline]
    pub unsafe fn VerifyLight(this: *mut Self, isolate: IsolateForSandbox, bytecode: Handle<BytecodeArray>) {
        BytecodeVerifier::VerifyLight(
            isolate,
            bytecode,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
    }

    #[inline]
    pub unsafe fn VerifyFull(this: *mut Self, isolate: IsolateForSandbox, bytecode: Handle<BytecodeArray>) {
        BytecodeVerifier::VerifyFull(
            isolate,
            bytecode,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
    }

    #[inline]
    pub unsafe fn MakeBytecodeArray(
        this: *mut Self,
        isolate: *mut Isolate,
        raw_bytes: *mut vector_JsType,
        constant_pool: Handle<TrustedFixedArray>,
        handler_table: Handle<TrustedByteArray>,
        frame_size: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) -> Handle<BytecodeArray> {
        FactoryBase::<Factory>::internal_NewBytecodeArray_i32_u8_ptr_i32_u16_u16_DirectHandle_TrustedFixe_d8286(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            vector_JsType::size(raw_bytes) as i32,
            vector_JsType::data(raw_bytes),
            frame_size,
            parameter_count,
            max_arguments,
            DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(constant_pool),
            DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(handler_table),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test_vtable {
        destroy: BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> { __begin_: &[bytecode::kReturn] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        rt::check!(
            !ExposedTrustedObject::IsPublished(
                bc.internal_op_arrow_const_e867b().op_arrow() as *const ExposedTrustedObject,
                IsolateForSandbox::new_Isolate(isolate)
            ),
            V8_Fatal,
            c"!bc->IsPublished(isolate)"
        );
        BytecodeVerifier::Verify(
            IsolateForSandbox::new_Isolate(isolate),
            bc,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        rt::check!(
            ExposedTrustedObject::IsPublished(
                bc.internal_op_arrow_const_e867b().op_arrow() as *const ExposedTrustedObject,
                IsolateForSandbox::new_Isolate(isolate)
            ),
            V8_Fatal,
            c"bc->IsPublished(isolate)"
        );
    }
}

pub static BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test_test_info_() {
    *BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_18ce);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnverifiedBytecodeIsUnsusable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                49,
            ),
            unique_ptr_18ce::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test>::internal_new_9debc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_UnverifiedBytecodeIsUnsusable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpToInvalidOffset_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpToInvalidOffset_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_JumpToInvalidOffset_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_JumpToInvalidOffset_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_JumpToInvalidOffset_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_JumpToInvalidOffset_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_JumpToInvalidOffset_Test),
    pub Setup: unsafe fn(*mut BytecodeVerifierTest_JumpToInvalidOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_JumpToInvalidOffset_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_JumpToInvalidOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_JumpToInvalidOffset_Test_vtable {
        destroy: BytecodeVerifierTest_JumpToInvalidOffset_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_JumpToInvalidOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_JumpToInvalidOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_JumpToInvalidOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_JumpToInvalidOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> { __begin_: &[bytecode::kJump, 0xff] as *const [u8; 2] as *const u8, __size_: 2 },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid jump offset".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        81,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_JumpToInvalidOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_JumpToInvalidOffset_Test_test_info_() {
    *BytecodeVerifierTest_JumpToInvalidOffset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a4bc_ba4bc);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpToInvalidOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                69,
            ),
            __Cr_unique_ptr_a4bc_ba4bc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_JumpToInvalidOffset_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_JumpToInvalidOffset_Test>::internal_new_71804(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_JumpToInvalidOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpToNegativeOffset_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpToNegativeOffset_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_JumpToNegativeOffset_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_JumpToNegativeOffset_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_JumpToNegativeOffset_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_JumpToNegativeOffset_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_JumpToNegativeOffset_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_JumpToNegativeOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_JumpToNegativeOffset_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_JumpToNegativeOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_JumpToNegativeOffset_Test_vtable {
        destroy: BytecodeVerifierTest_JumpToNegativeOffset_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_JumpToNegativeOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_JumpToNegativeOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_JumpToNegativeOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_JumpToNegativeOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // kJumpLoop takes an unsigned operand, but the jump is backwards.
        // JumpLoop 0x80 -> target = current - 0x80.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kJumpLoop, 0x80] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid jump offset".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        98,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_JumpToNegativeOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_JumpToNegativeOffset_Test_test_info_() {
    *BytecodeVerifierTest_JumpToNegativeOffset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_211d);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpToNegativeOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                84,
            ),
            unique_ptr_211d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_JumpToNegativeOffset_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_JumpToNegativeOffset_Test>::internal_new_63251(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_JumpToNegativeOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpToMisalignedOffset_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpToMisalignedOffset_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_JumpToMisalignedOffset_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_JumpToMisalignedOffset_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_JumpToMisalignedOffset_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_JumpToMisalignedOffset_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_JumpToMisalignedOffset_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_JumpToMisalignedOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_JumpToMisalignedOffset_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_JumpToMisalignedOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_JumpToMisalignedOffset_Test_vtable {
        destroy: BytecodeVerifierTest_JumpToMisalignedOffset_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_JumpToMisalignedOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_JumpToMisalignedOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_JumpToMisalignedOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_JumpToMisalignedOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kJump, 1, bytecode::kReturn] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid control-flow".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        114,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_JumpToMisalignedOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_JumpToMisalignedOffset_Test_test_info_() {
    *BytecodeVerifierTest_JumpToMisalignedOffset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73b5);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpToMisalignedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_73b5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_JumpToMisalignedOffset_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_JumpToMisalignedOffset_Test>::internal_new_9eef4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_JumpToMisalignedOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test_vtable {
        destroy: BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // We assume that forward jumps go forward and not (back) to the current
        // instruction. Some of our compilers (e.g. the baseline compiler) may get
        // confused if they ever see such jumps as they will initially emit a
        // placeholder jump instruction (assuming the instruction will be patched
        // again later on), but then fail to update the instruction as they never
        // bind the label (as it's for an instruction that has already been
        // processed). This would then lead to invalid machine code. As such, we rely
        // on the bytecode verifier to forbid such jumps.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kJump, 0, bytecode::kReturn] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid jump offset".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        138,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test_test_info_() {
    *BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d83);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ForwardJumpToCurrentInstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                117,
            ),
            unique_ptr_5d83::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test,
                >::internal_new_0add7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_ForwardJumpToCurrentInstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SwitchToInvalidOffset_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SwitchToInvalidOffset_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidOffset_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidOffset_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidOffset_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidOffset_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidOffset_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_SwitchToInvalidOffset_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_SwitchToInvalidOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_SwitchToInvalidOffset_Test_vtable {
        destroy: BytecodeVerifierTest_SwitchToInvalidOffset_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_SwitchToInvalidOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_SwitchToInvalidOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_SwitchToInvalidOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_SwitchToInvalidOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            2,
            allocation_type::kTrusted,
        );
        TaggedArrayBase_bb52::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_3384f(
            constant_pool.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
            0,
            Smi::FromInt(0),
        );
        TaggedArrayBase_bb52::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_3384f(
            constant_pool.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
            1,
            Smi::FromInt(0xff),
        ); // Invalid target
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[
                    bytecode::kSwitchOnSmiNoFeedback,
                    /* jump_table_index */ 0,
                    /* jump_table_size */ 2,
                    /* case_value_base */ 0,
                    bytecode::kReturn,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid switch offset".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        161,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_SwitchToInvalidOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_SwitchToInvalidOffset_Test_test_info_() {
    *BytecodeVerifierTest_SwitchToInvalidOffset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd19);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SwitchToInvalidOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                141,
            ),
            unique_ptr_dd19::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_SwitchToInvalidOffset_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_SwitchToInvalidOffset_Test>::internal_new_9da79(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_SwitchToInvalidOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SwitchToMisalignedOffset_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SwitchToMisalignedOffset_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_SwitchToMisalignedOffset_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_SwitchToMisalignedOffset_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_SwitchToMisalignedOffset_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_SwitchToMisalignedOffset_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_SwitchToMisalignedOffset_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_SwitchToMisalignedOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_SwitchToMisalignedOffset_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_SwitchToMisalignedOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_SwitchToMisalignedOffset_Test_vtable {
        destroy: BytecodeVerifierTest_SwitchToMisalignedOffset_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_SwitchToMisalignedOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_SwitchToMisalignedOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_SwitchToMisalignedOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_SwitchToMisalignedOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            1,
            allocation_type::kTrusted,
        );
        TaggedArrayBase_bb52::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_3384f(
            constant_pool.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
            0,
            Smi::FromInt(1),
        ); // Misaligned target
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[
                    bytecode::kSwitchOnSmiNoFeedback,
                    /* jump_table_index */ 0,
                    /* jump_table_size */ 1,
                    /* case_value_base */ 0,
                    bytecode::kReturn,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid control-flow".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        183,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_SwitchToMisalignedOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_SwitchToMisalignedOffset_Test_test_info_() {
    *BytecodeVerifierTest_SwitchToMisalignedOffset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ee3);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SwitchToMisalignedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                164,
            ),
            unique_ptr_5ee3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_SwitchToMisalignedOffset_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_SwitchToMisalignedOffset_Test>::internal_new_2993c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_SwitchToMisalignedOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpConstantToInvalidIndex_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpConstantToInvalidIndex_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToInvalidIndex_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToInvalidIndex_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToInvalidIndex_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToInvalidIndex_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToInvalidIndex_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_JumpConstantToInvalidIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_JumpConstantToInvalidIndex_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_JumpConstantToInvalidIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_JumpConstantToInvalidIndex_Test_vtable {
        destroy: BytecodeVerifierTest_JumpConstantToInvalidIndex_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_JumpConstantToInvalidIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_JumpConstantToInvalidIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_JumpConstantToInvalidIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_JumpConstantToInvalidIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kJumpConstant, 0xff] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Constant pool index out of bounds".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        200,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_JumpConstantToInvalidIndex_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_JumpConstantToInvalidIndex_Test_test_info_() {
    *BytecodeVerifierTest_JumpConstantToInvalidIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e77a);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpConstantToInvalidIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                186,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                186,
            ),
            unique_ptr_e77a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_JumpConstantToInvalidIndex_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_JumpConstantToInvalidIndex_Test>::internal_new_674ca(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_JumpConstantToInvalidIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpConstantToNonSmi_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_JumpConstantToNonSmi_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToNonSmi_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToNonSmi_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToNonSmi_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToNonSmi_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_JumpConstantToNonSmi_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_JumpConstantToNonSmi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_JumpConstantToNonSmi_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_JumpConstantToNonSmi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_JumpConstantToNonSmi_Test_vtable {
        destroy: BytecodeVerifierTest_JumpConstantToNonSmi_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_JumpConstantToNonSmi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_JumpConstantToNonSmi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_JumpConstantToNonSmi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_JumpConstantToNonSmi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            1,
            allocation_type::kTrusted,
        );
        TaggedArrayBase_bb52::internal_set_u32_Tagged_Object_WriteBarrierMode_c304f(
            constant_pool.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    factory as *mut FactoryBase<Factory>,
                    0,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            kDefaultMode,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kJumpConstant, 0] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Constant pool entry is not a Smi".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        219,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_JumpConstantToNonSmi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_JumpConstantToNonSmi_Test_test_info_() {
    *BytecodeVerifierTest_JumpConstantToNonSmi_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_71a3);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpConstantToNonSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                203,
            ),
            unique_ptr_71a3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_JumpConstantToNonSmi_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_JumpConstantToNonSmi_Test>::internal_new_74f30(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_JumpConstantToNonSmi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SwitchToInvalidIndex_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SwitchToInvalidIndex_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidIndex_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidIndex_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidIndex_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidIndex_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidIndex_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_SwitchToInvalidIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_SwitchToInvalidIndex_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_SwitchToInvalidIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_SwitchToInvalidIndex_Test_vtable {
        destroy: BytecodeVerifierTest_SwitchToInvalidIndex_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_SwitchToInvalidIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_SwitchToInvalidIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_SwitchToInvalidIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_SwitchToInvalidIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[
                    bytecode::kSwitchOnSmiNoFeedback,
                    /* jump_table_index */ 0,
                    /* jump_table_size */ 0xff,
                    /* case_value_base */ 0,
                    bytecode::kReturn,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Constant pool index out of bounds".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        241,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_SwitchToInvalidIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_SwitchToInvalidIndex_Test_test_info_() {
    *BytecodeVerifierTest_SwitchToInvalidIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d4c4);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SwitchToInvalidIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                222,
            ),
            unique_ptr_d4c4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_SwitchToInvalidIndex_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_SwitchToInvalidIndex_Test>::internal_new_32e61(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_SwitchToInvalidIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SwitchToNonSmi_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SwitchToNonSmi_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_SwitchToNonSmi_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_SwitchToNonSmi_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_SwitchToNonSmi_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_SwitchToNonSmi_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_SwitchToNonSmi_Test),
    pub Setup: unsafe fn(*mut BytecodeVerifierTest_SwitchToNonSmi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_SwitchToNonSmi_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_SwitchToNonSmi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_SwitchToNonSmi_Test_vtable {
        destroy: BytecodeVerifierTest_SwitchToNonSmi_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_SwitchToNonSmi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_SwitchToNonSmi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_SwitchToNonSmi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_SwitchToNonSmi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            1,
            allocation_type::kTrusted,
        );
        TaggedArrayBase_bb52::internal_set_u32_Tagged_Object_WriteBarrierMode_c304f(
            constant_pool.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    factory as *mut FactoryBase<Factory>,
                    0,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            kDefaultMode,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[
                    bytecode::kSwitchOnSmiNoFeedback,
                    /* jump_table_index */ 0,
                    /* jump_table_size */ 1,
                    /* case_value_base */ 0,
                    bytecode::kReturn,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Constant pool entry is not a Smi".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        265,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_SwitchToNonSmi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_SwitchToNonSmi_Test_test_info_() {
    *BytecodeVerifierTest_SwitchToNonSmi_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ac6d);
            string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SwitchToNonSmi".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_BytecodeVerifierTest(),
                SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                    244,
                ),
                SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                    244,
                ),
                unique_ptr_ac6d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_SwitchToNonSmi_Test>>(
                        TestFactoryImpl::<BytecodeVerifierTest_SwitchToNonSmi_Test>::internal_new_c4c62(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BytecodeVerifierTest_SwitchToNonSmi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test_vtable {
        destroy: BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::LengthForRange(1),
            allocation_type::kTrusted,
        );
        {
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_Tagged_TrustedByteArray(table, handler_table.internal_op_deref_const_a21ff());
            HandlerTable::SetRangeStart(table, 0, 1);
            HandlerTable::SetRangeEnd(table, 0, 0); // Invalid range: start > end
            HandlerTable::SetRangeHandler(table, 0, 0, HandlerTable::CAUGHT);
            HandlerTable::SetRangeData(table, 0, 0);
        }
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> { __begin_: &[bytecode::kReturn] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid exception handler range".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        291,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test_test_info_() {
    *BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0ed);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlerTableEntryWithInvalidRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                268,
            ),
            unique_ptr_e0ed::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test,
                >::internal_new_84b0c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_HandlerTableEntryWithInvalidRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test_vtable {
        destroy: BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kLdaZero, bytecode::kReturn] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let kLdaZeroOffset: i32 = 0;
        let kReturnOffset: i32 = 1;
        let kBytecodeSize = vector_JsType::size(kRawBytes) as i32;
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::LengthForRange(1),
            allocation_type::kTrusted,
        );
        {
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_Tagged_TrustedByteArray(table, handler_table.internal_op_deref_const_a21ff());
            HandlerTable::SetRangeStart(table, 0, kLdaZeroOffset);
            HandlerTable::SetRangeEnd(table, 0, kBytecodeSize);
            HandlerTable::SetRangeHandler(table, 0, kReturnOffset, HandlerTable::CAUGHT); // handler < end
            HandlerTable::SetRangeData(table, 0, 0);
        }
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Exception handler must be after the try-range".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        323,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test_test_info_() {
    *BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_190a);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlerTableEntryWithHandlerBeforeEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_190a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test,
                >::internal_new_2b82f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_HandlerTableEntryWithHandlerBeforeEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test_vtable {
        destroy: BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kLdaZero, bytecode::kReturn] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let kLdaZeroOffset: i32 = 0;
        let kReturnOffset: i32 = 1;
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::LengthForRange(1),
            allocation_type::kTrusted,
        );
        {
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_Tagged_TrustedByteArray(table, handler_table.internal_op_deref_const_a21ff());
            HandlerTable::SetRangeStart(table, 0, kLdaZeroOffset);
            HandlerTable::SetRangeEnd(table, 0, kReturnOffset);
            HandlerTable::SetRangeHandler(table, 0, kReturnOffset, HandlerTable::CAUGHT);
            HandlerTable::SetRangeData(table, 0, 1000); // Invalid data (register 1000)
        }
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid exception handler data".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        353,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test_test_info_() {
    *BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e885);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlerTableEntryWithInvalidData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                326,
            ),
            unique_ptr_e885::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test,
                >::internal_new_38b01());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_HandlerTableEntryWithInvalidData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test_vtable {
        destroy: BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kLdaZero, bytecode::kReturn] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let kLdaZeroOffset: i32 = 0;
        let kReturnOffset: i32 = 1;
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::LengthForRange(1),
            allocation_type::kTrusted,
        );
        {
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_Tagged_TrustedByteArray(table, handler_table.internal_op_deref_const_a21ff());
            HandlerTable::SetRangeStart(table, 0, kLdaZeroOffset);
            HandlerTable::SetRangeEnd(table, 0, kReturnOffset);
            HandlerTable::SetRangeHandler(table, 0, kReturnOffset, HandlerTable::CAUGHT);
            HandlerTable::SetRangeData(table, 0, Register::invalid_value().index());
        }
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid exception handler data".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        383,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test_test_info_() {
    *BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f9e2_bf9e2);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlerTableEntryWithInvalidValueData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                356,
            ),
            __Cr_unique_ptr_f9e2_bf9e2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test,
                >::internal_new_a22de());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_HandlerTableEntryWithInvalidValueData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test_vtable {
        destroy: BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::LengthForRange(1),
            allocation_type::kTrusted,
        );
        {
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_Tagged_TrustedByteArray(table, handler_table.internal_op_deref_const_a21ff());
            HandlerTable::SetRangeStart(table, 0, -1);
            HandlerTable::SetRangeEnd(table, 0, 0);
            HandlerTable::SetRangeHandler(table, 0, 0, HandlerTable::CAUGHT);
            HandlerTable::SetRangeData(table, 0, 0);
        }
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> { __begin_: &[bytecode::kReturn] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid exception handler range".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        409,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test_test_info_() {
    *BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d5b7);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlerTableEntryWithNegativeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                386,
            ),
            unique_ptr_d5b7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test,
                >::internal_new_bba95());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_HandlerTableEntryWithNegativeRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test_vtable {
        destroy: BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::LengthForRange(1),
            allocation_type::kTrusted,
        );
        {
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_Tagged_TrustedByteArray(table, handler_table.internal_op_deref_const_a21ff());
            HandlerTable::SetRangeStart(table, 0, 0);
            HandlerTable::SetRangeEnd(table, 0, 1);
            HandlerTable::SetRangeHandler(table, 0, 0xff, HandlerTable::CAUGHT); // Invalid handler
            HandlerTable::SetRangeData(table, 0, 0);
        }
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> { __begin_: &[bytecode::kReturn] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid exception handler offset".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        435,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test_test_info_() {
    *BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea96);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlerTableEntryWithInvalidHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                412,
            ),
            unique_ptr_ea96::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test,
                >::internal_new_1d674());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_HandlerTableEntryWithInvalidHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test_vtable {
        destroy: BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            HandlerTable::LengthForRange(1),
            allocation_type::kTrusted,
        );
        {
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_Tagged_TrustedByteArray(table, handler_table.internal_op_deref_const_a21ff());
            HandlerTable::SetRangeStart(table, 0, 0);
            HandlerTable::SetRangeEnd(table, 0, 1);
            HandlerTable::SetRangeHandler(table, 0, 1, HandlerTable::CAUGHT); // Misaligned handler
            HandlerTable::SetRangeData(table, 0, 0);
        }
        // kLdaConstant takes 1 operand (1 byte), so it is 2 bytes long.
        // Offset 1 is inside the instruction.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kLdaConstant, 0, bytecode::kReturn] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid exception handler offset".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        464,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test_test_info_() {
    *BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0212);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlerTableEntryWithMisalignedHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                438,
            ),
            unique_ptr_0212::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test,
                >::internal_new_5c594());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_HandlerTableEntryWithMisalignedHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_StackStoreOutOfBounds_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_StackStoreOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_StackStoreOutOfBounds_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_StackStoreOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_StackStoreOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_StackStoreOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_StackStoreOutOfBounds_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_StackStoreOutOfBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_StackStoreOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_StackStoreOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_StackStoreOutOfBounds_Test_vtable {
        destroy: BytecodeVerifierTest_StackStoreOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_StackStoreOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_StackStoreOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_StackStoreOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_StackStoreOutOfBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // Star0 writes to register 0.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kStar0, bytecode::kReturn] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        // Frame size 0 means 0 locals. Register 0 is out of bounds.
        let kFrameSize: i32 = 0;
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                kFrameSize,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Register index out of bounds".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        484,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_StackStoreOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_StackStoreOutOfBounds_Test_test_info_() {
    *BytecodeVerifierTest_StackStoreOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c225_ec225);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackStoreOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                467,
            ),
            __Cr_unique_ptr_c225_ec225::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_StackStoreOutOfBounds_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_StackStoreOutOfBounds_Test>::internal_new_ea224(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_StackStoreOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_RegisterLoadOutOfBounds_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_RegisterLoadOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_RegisterLoadOutOfBounds_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_RegisterLoadOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_RegisterLoadOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_RegisterLoadOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_RegisterLoadOutOfBounds_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_RegisterLoadOutOfBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_RegisterLoadOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_RegisterLoadOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_RegisterLoadOutOfBounds_Test_vtable {
        destroy: BytecodeVerifierTest_RegisterLoadOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_RegisterLoadOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_RegisterLoadOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_RegisterLoadOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_RegisterLoadOutOfBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // Ldar register 100. (Frame size 0 means 0 registers).
        let reg_operand = Register::new(100).ToOperand() as u8;
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kLdar, reg_operand, bytecode::kReturn] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let kFrameSize: i32 = 0;
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                kFrameSize,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Register index out of bounds".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        505,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_RegisterLoadOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_RegisterLoadOutOfBounds_Test_test_info_() {
    *BytecodeVerifierTest_RegisterLoadOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_80d1);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterLoadOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                487,
            ),
            unique_ptr_80d1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_RegisterLoadOutOfBounds_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_RegisterLoadOutOfBounds_Test>::internal_new_1b773(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_RegisterLoadOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ParameterLoadOutOfBounds_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ParameterLoadOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadOutOfBounds_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadOutOfBounds_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_ParameterLoadOutOfBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_ParameterLoadOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_ParameterLoadOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_ParameterLoadOutOfBounds_Test_vtable {
        destroy: BytecodeVerifierTest_ParameterLoadOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_ParameterLoadOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_ParameterLoadOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_ParameterLoadOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_ParameterLoadOutOfBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // Ldar parameter 2. (Parameter count 2 means 0,1 valid).
        let param_operand = Register::FromParameterIndex(2).ToOperand() as u8;
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kLdar, param_operand, bytecode::kReturn] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let kFrameSize: i32 = 32;
        let kParameterCount = kJSArgcReceiverSlots;
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                kFrameSize,
                kParameterCount as u16,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Parameter index out of bounds".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        528,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_ParameterLoadOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_ParameterLoadOutOfBounds_Test_test_info_() {
    *BytecodeVerifierTest_ParameterLoadOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_275a);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParameterLoadOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                508,
            ),
            unique_ptr_275a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_ParameterLoadOutOfBounds_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_ParameterLoadOutOfBounds_Test>::internal_new_e2b3d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_ParameterLoadOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ParameterLoadSpecialRegister_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ParameterLoadSpecialRegister_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadSpecialRegister_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadSpecialRegister_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadSpecialRegister_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadSpecialRegister_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_ParameterLoadSpecialRegister_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_ParameterLoadSpecialRegister_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_ParameterLoadSpecialRegister_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_ParameterLoadSpecialRegister_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_ParameterLoadSpecialRegister_Test_vtable {
        destroy: BytecodeVerifierTest_ParameterLoadSpecialRegister_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_ParameterLoadSpecialRegister_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_ParameterLoadSpecialRegister_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_ParameterLoadSpecialRegister_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_ParameterLoadSpecialRegister_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // 1. Reading current_context should succeed.
        {
            let reg_operand = Register::current_context().ToOperand() as u8;
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[bytecode::kLdar, reg_operand, bytecode::kReturn] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            let _kRawBytes = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_1, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_1.live(),
                    constant_pool,
                    handler_table,
                    32,
                    2,
                    0,
                )
            };
            BytecodeVerifierTest::VerifyFull(
                this as *mut BytecodeVerifierTest,
                IsolateForSandbox::new_Isolate(isolate),
                bc,
            );
        }
        // 2. Reading an arbitrary negative register (that is not context/closure)
        // should fail. We use Register(-1) (feedback_vector).
        {
            let reg_operand = Register::feedback_vector().ToOperand() as u8;
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[bytecode::kLdar, reg_operand, bytecode::kReturn] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            let _kRawBytes_2 = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_2, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_2.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_2.live(),
                    constant_pool,
                    handler_table,
                    32,
                    2,
                    0,
                )
            };
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_3, Matcher_string_ref);
                        !DeathTest::Create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                MakeDeathTestMatcher(t_3.p(), c"Parameter index out of bounds".as_ptr());
                                t_3.live()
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
                        let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    BytecodeVerifierTest::VerifyFull(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new_Isolate(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            561,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
                break;
            }
        }
    }
}

pub static BytecodeVerifierTest_ParameterLoadSpecialRegister_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_ParameterLoadSpecialRegister_Test_test_info_() {
    *BytecodeVerifierTest_ParameterLoadSpecialRegister_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ea7);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParameterLoadSpecialRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                531,
            ),
            unique_ptr_5ea7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_ParameterLoadSpecialRegister_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_ParameterLoadSpecialRegister_Test>::internal_new_b127f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_ParameterLoadSpecialRegister_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_InvalidWideBytecode_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_InvalidWideBytecode_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_InvalidWideBytecode_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_InvalidWideBytecode_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_InvalidWideBytecode_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_InvalidWideBytecode_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_InvalidWideBytecode_Test),
    pub Setup: unsafe fn(*mut BytecodeVerifierTest_InvalidWideBytecode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_InvalidWideBytecode_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_InvalidWideBytecode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_InvalidWideBytecode_Test_vtable {
        destroy: BytecodeVerifierTest_InvalidWideBytecode_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_InvalidWideBytecode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_InvalidWideBytecode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_InvalidWideBytecode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_InvalidWideBytecode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // Star0 cannot be scaled.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kWide, bytecode::kStar0, bytecode::kReturn] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid scaled bytecode".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        580,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_InvalidWideBytecode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_InvalidWideBytecode_Test_test_info_() {
    *BytecodeVerifierTest_InvalidWideBytecode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3371);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidWideBytecode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                565,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                565,
            ),
            unique_ptr_3371::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_InvalidWideBytecode_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_InvalidWideBytecode_Test>::internal_new_08e1f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_InvalidWideBytecode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_InvalidExtraWideBytecode_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_InvalidExtraWideBytecode_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_InvalidExtraWideBytecode_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_InvalidExtraWideBytecode_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_InvalidExtraWideBytecode_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_InvalidExtraWideBytecode_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_InvalidExtraWideBytecode_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_InvalidExtraWideBytecode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_InvalidExtraWideBytecode_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_InvalidExtraWideBytecode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_InvalidExtraWideBytecode_Test_vtable {
        destroy: BytecodeVerifierTest_InvalidExtraWideBytecode_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_InvalidExtraWideBytecode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_InvalidExtraWideBytecode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_InvalidExtraWideBytecode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_InvalidExtraWideBytecode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // Star0 cannot be scaled.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kExtraWide, bytecode::kStar0, bytecode::kReturn] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid scaled bytecode".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        598,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_InvalidExtraWideBytecode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_InvalidExtraWideBytecode_Test_test_info_() {
    *BytecodeVerifierTest_InvalidExtraWideBytecode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8841);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidExtraWideBytecode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                583,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                583,
            ),
            unique_ptr_8841::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_InvalidExtraWideBytecode_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_InvalidExtraWideBytecode_Test>::internal_new_14cd8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_InvalidExtraWideBytecode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test_vtable {
        destroy: BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // StaGlobal, index 0, slot 0.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[
                    bytecode::kStaGlobal,
                    /* Name Index (OOB for size 0) */ 0,
                    /* Slot Index */ 0,
                    bytecode::kReturn,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Constant pool index out of bounds".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        619,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test_test_info_() {
    *BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_27e8);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstantPoolAccessOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                601,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                601,
            ),
            unique_ptr_27e8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test>::internal_new_6e843(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_ConstantPoolAccessOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test_vtable {
        destroy: BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // kJump offset being read out-of-bounds.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> { __begin_: &[bytecode::kJump] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_2.p(),
                                c"Final instruction does not end at the end of the bytecode array".as_ptr(),
                            );
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        637,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test_test_info_() {
    *BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0503);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinalInstructionPartiallyOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                622,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                622,
            ),
            unique_ptr_0503::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test,
                >::internal_new_b07ad());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_FinalInstructionPartiallyOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_InvalidFinalInstruction_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_InvalidFinalInstruction_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_InvalidFinalInstruction_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_InvalidFinalInstruction_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_InvalidFinalInstruction_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_InvalidFinalInstruction_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_InvalidFinalInstruction_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_InvalidFinalInstruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_InvalidFinalInstruction_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_InvalidFinalInstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_InvalidFinalInstruction_Test_vtable {
        destroy: BytecodeVerifierTest_InvalidFinalInstruction_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_InvalidFinalInstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_InvalidFinalInstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_InvalidFinalInstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_InvalidFinalInstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> { __begin_: &[bytecode::kLdaZero] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_2.p(),
                                c"Bytecode does not end with a control-flow terminating instruction".as_ptr(),
                            );
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        654,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_InvalidFinalInstruction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_InvalidFinalInstruction_Test_test_info_() {
    *BytecodeVerifierTest_InvalidFinalInstruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba78);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidFinalInstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                640,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                640,
            ),
            unique_ptr_ba78::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_InvalidFinalInstruction_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_InvalidFinalInstruction_Test>::internal_new_e3860(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_InvalidFinalInstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_WritingToSpecialRegister_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_WritingToSpecialRegister_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_WritingToSpecialRegister_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_WritingToSpecialRegister_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_WritingToSpecialRegister_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_WritingToSpecialRegister_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_WritingToSpecialRegister_Test),
    pub Setup:
        unsafe fn(*mut BytecodeVerifierTest_WritingToSpecialRegister_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_WritingToSpecialRegister_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_WritingToSpecialRegister_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_WritingToSpecialRegister_Test_vtable {
        destroy: BytecodeVerifierTest_WritingToSpecialRegister_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_WritingToSpecialRegister_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_WritingToSpecialRegister_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_WritingToSpecialRegister_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_WritingToSpecialRegister_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // Test writing to a special register (context).
        let reg_operand = Register::current_context().ToOperand() as u8;
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[bytecode::kLdaZero, bytecode::kStar, reg_operand, bytecode::kReturn] as *const [u8; 4]
                    as *const u8,
                __size_: 4,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid write to special register".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        676,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_WritingToSpecialRegister_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_WritingToSpecialRegister_Test_test_info_() {
    *BytecodeVerifierTest_WritingToSpecialRegister_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3263);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WritingToSpecialRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                657,
            ),
            unique_ptr_3263::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_WritingToSpecialRegister_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_WritingToSpecialRegister_Test>::internal_new_03e5c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_WritingToSpecialRegister_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierForbiddenRuntimeFunctionTest {
    pub base_BytecodeVerifierTest: BytecodeVerifierTest,
    pub base_WithParamInterface_FunctionId: WithParamInterface<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierForbiddenRuntimeFunctionTest_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub delete: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub SetUp: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub TearDown: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub TestBody: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest),
    pub Setup: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierForbiddenRuntimeFunctionTest_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierForbiddenRuntimeFunctionTest_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeVerifierForbiddenRuntimeFunctionTest_vtable {
            destroy: BytecodeVerifierForbiddenRuntimeFunctionTest::dtor,
            delete: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTest::dtor(
                    (p0 as *mut u8).sub(176) as *mut BytecodeVerifierForbiddenRuntimeFunctionTest
                )
            },
            delete: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTest::dtor(
                    (p0 as *mut u8).sub(176) as *mut BytecodeVerifierForbiddenRuntimeFunctionTest
                );
                rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl BytecodeVerifierForbiddenRuntimeFunctionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        (*this).base_WithParamInterface_FunctionId = WithParamInterface::<i32>::testing_new_cc475();
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierForbiddenRuntimeFunctionTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_FunctionId.vptr =
            &raw const BytecodeVerifierForbiddenRuntimeFunctionTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<i32>::testing_dtor_8e138(&raw mut (*this).base_WithParamInterface_FunctionId);
        BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test {
    pub base: BytecodeVerifierForbiddenRuntimeFunctionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test_vtable {
            destroy: BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test::dtor,
            delete: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test::dtor(
                    (p0 as *mut u8).sub(176) as *mut BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test
                )
            },
            delete: |p0| unsafe {
                BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test::dtor(
                    (p0 as *mut u8).sub(176) as *mut BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>::AddTestPattern_TestMetaFactoryBase_FunctionId_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_b042(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                string::ctor_0(t_1.p(), c"BytecodeVerifierForbiddenRuntimeFunctionTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    string::ctor_0(t_3.p(), c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 683);
                t_2.live()
            }), c"BytecodeVerifierForbiddenRuntimeFunctionTest".as_ptr(), c"Basic".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, Runtime_FunctionId>>()) as *mut TestMetaFactory<Self, Runtime_FunctionId>, TestMetaFactory::<Self, Runtime_FunctionId>::internal_new_ecb8b()) as *mut TestMetaFactoryBase<i32>, {
                CodeLocation::ctor_string(t_5.p(), {
                    string::ctor_0(t_6.p(), c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 683);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierForbiddenRuntimeFunctionTest::ctor(this as *mut BytecodeVerifierForbiddenRuntimeFunctionTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_FunctionId.vptr =
            &raw const BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(f, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(f, &raw mut (*v8_flags.p()).fuzzing, true);
        let _f = rt::guard(f);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // Test that disallowed runtime functions are blocked by the verifier.
        let runtime_id = *WithParamInterface::<i32>::testing_GetParam_c392f();
        let function = Runtime::FunctionForId(runtime_id);
        let mut nargs = (*function).nargs;
        if nargs < 0 {
            nargs = 0;
        }
        let runtime_id_val = runtime_id as u16;
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[
                    bytecode::kCallRuntime,
                    (runtime_id_val & 0xFF) as u8,
                    ((runtime_id_val as i32 >> 8) & 0xFF) as u8,
                    Register::new(0).ToOperand() as u8,
                    nargs as u8,
                    bytecode::kReturn,
                ] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Disallowed runtime function".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        710,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test_gtest_registering_dummy_() {
    *BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test_gtest_registering_dummy_.p() =
        BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test::AddToRegistry();
}

impl BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeVerifierForbiddenRuntimeFunctionTest::dtor(this as *mut BytecodeVerifierForbiddenRuntimeFunctionTest);
    }
}

pub unsafe fn gtest_BytecodeVerifierTestBytecodeVerifierForbiddenRuntimeFunctionTest_EvalGenerateName_(
    ret: *mut string,
    info: *const TestParamInfo<i32>,
) {
    AlwaysFalse();
    internal_DefaultParamName_T_384_a79d7::<Runtime_FunctionId>(ret, *info);
}

pub unsafe fn gtest_BytecodeVerifierTestBytecodeVerifierForbiddenRuntimeFunctionTest_EvalGenerator_(
    ret: *mut ParamGenerator<i32>,
) {
    internal_ValueArray_cb361::<Runtime_FunctionId, FlatTupleBase_563e>::to_ParamGenerator_FunctionId_FunctionId(
        ret,
        &Values_FunctionId_FunctionId_FunctionId(
            Runtime::kThrowWasmError,
            Runtime::kWasmAllocateFeedbackVector,
            Runtime::kLoadLookupSlotForCall_Baseline,
        ),
    );
}

pub static gtest_BytecodeVerifierTestBytecodeVerifierForbiddenRuntimeFunctionTest_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_BytecodeVerifierTestBytecodeVerifierForbiddenRuntimeFunctionTest_dummy_() {
    *gtest_BytecodeVerifierTestBytecodeVerifierForbiddenRuntimeFunctionTest_dummy_.p() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, string);
        ParameterizedTestSuiteInfo::<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>::AddTestSuiteInstantiation(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_b042(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
            string::ctor_0(t_1.p(), c"BytecodeVerifierForbiddenRuntimeFunctionTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        }, {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 720);
            t_2.live()
        }), {
            string::ctor_0(t_4.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_4.live()
        }, Some(gtest_BytecodeVerifierTestBytecodeVerifierForbiddenRuntimeFunctionTest_EvalGenerator_), Some(gtest_BytecodeVerifierTestBytecodeVerifierForbiddenRuntimeFunctionTest_EvalGenerateName_), c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(), 720)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test_vtable {
        destroy: BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        // JumpLoop takes an unsigned operand, however, it can overflow when using the
        // ExtraWide prefix and casting the value to int, resulting in a forward jump:
        // -0xFFFFFFF3 becomes -(-13) and offset 13 is within the bytecode bounds.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[
                    bytecode::kExtraWide,
                    bytecode::kJumpLoop,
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
                    bytecode::kReturn,
                ] as *const [u8; 15] as *const u8,
                __size_: 15,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyLight(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid jump offset".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyLight(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        751,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test_test_info_() {
    *BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8005);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExtraWideJumpLoopToOverflowedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                722,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                722,
            ),
            unique_ptr_8005::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test,
                >::internal_new_a88f4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_ExtraWideJumpLoopToOverflowedOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test_vtable {
        destroy: BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let runtime_id = Runtime::kIsSmi as u16;
        // CallRuntime bytecode with RegCount overflowing signed int range.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[
                    bytecode::kExtraWide,
                    bytecode::kCallRuntime,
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
                    bytecode::kReturn,
                ] as *const [u8; 13] as *const u8,
                __size_: 13,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Parameter index out of bounds".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        783,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test_test_info_() {
    *BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d3e);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExtraWideCallRuntimeRegCountOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                754,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                754,
            ),
            unique_ptr_6d3e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test,
                >::internal_new_fbbf9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_ExtraWideCallRuntimeRegCountOverflow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test_vtable {
        destroy: BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let runtime_id = Runtime::kIsSmi as u16;
        let reg_operand = Register::new(0).ToOperand();
        // CallRuntime bytecode with RegCount range end overflowing signed int range.
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> {
                __begin_: &[
                    bytecode::kExtraWide,
                    bytecode::kCallRuntime,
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
                    bytecode::kReturn,
                ] as *const [u8; 13] as *const u8,
                __size_: 13,
            },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                32,
                2,
                0,
            )
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Register range end overflows".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        816,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test_test_info_() {
    *BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e858);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExtraWideCallRuntimeRegCountRangeEndOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                786,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                786,
            ),
            unique_ptr_e858::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test,
                >::internal_new_30088());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_ExtraWideCallRuntimeRegCountRangeEndOverflow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

/// The incoming new.target or generator register should not be a special
/// register like the current context or the function closure, nor should it
/// be an out-of-bounds parameter. Since these registers are written to during
/// graph building, allowing them would result in out-of-bounds writes in the
/// compiler environment's values vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test_vtable {
        destroy: BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test_VTABLE.0.0.slots as *const rt::Table;
        // The incoming new.target or generator register should not be a special
        // register like the current context or the function closure, nor should it
        // be an out-of-bounds parameter. Since these registers are written to during
        // graph building, allowing them would result in out-of-bounds writes in the
        // compiler environment's values vector.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        rt::local!(kRawBytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            kRawBytes,
            initializer_list::<u8> { __begin_: &[bytecode::kReturn] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        let _kRawBytes = rt::guard(kRawBytes);
        // 1. Test special register (context).
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_1.live(),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 1,
                0,
            )
        };
        BytecodeArray::set_incoming_new_target_or_generator_register(
            bc.internal_op_arrow_const_e867b().op_arrow(),
            Register::current_context(),
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"Invalid write to special register".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        842,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
        // 2. Test out-of-bounds parameter.
        let bc: Handle<BytecodeArray> = {
            rt::temp!(t_6, vector_JsType);
            vector_JsType::__Cr_ctor_T_b7b0f(t_6.p(), kRawBytes);
            BytecodeVerifierTest::MakeBytecodeArray(
                this as *mut BytecodeVerifierTest,
                isolate,
                t_6.live(),
                constant_pool,
                handler_table,
                /* frame_size= */ 32,
                /* parameter_count= */ 1,
                0,
            )
        };
        BytecodeArray::set_incoming_new_target_or_generator_register(
            bc.internal_op_arrow_const_e867b().op_arrow(),
            Register::FromParameterIndex(1),
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_7, Matcher_string_ref);
                    !DeathTest::Create(
                        c"VerifyFull(isolate, bc)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_7.p(), c"Parameter index out of bounds".as_ptr());
                            t_7.live()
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
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                BytecodeVerifierTest::VerifyFull(
                                    this as *mut BytecodeVerifierTest,
                                    IsolateForSandbox::new_Isolate(isolate),
                                    bc,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        853,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test_test_info_() {
    *BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1863_d1863);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidIncomingNewTargetRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                824,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                824,
            ),
            __Cr_unique_ptr_1863_d1863::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test,
                >::internal_new_e04ee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_InvalidIncomingNewTargetRegister_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SpecialRegistersAreNegative_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_SpecialRegistersAreNegative_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_SpecialRegistersAreNegative_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_SpecialRegistersAreNegative_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_SpecialRegistersAreNegative_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_SpecialRegistersAreNegative_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_SpecialRegistersAreNegative_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_SpecialRegistersAreNegative_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_SpecialRegistersAreNegative_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_SpecialRegistersAreNegative_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_SpecialRegistersAreNegative_Test_vtable {
        destroy: BytecodeVerifierTest_SpecialRegistersAreNegative_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_SpecialRegistersAreNegative_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_SpecialRegistersAreNegative_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_SpecialRegistersAreNegative_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_SpecialRegistersAreNegative_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // All special registers must have negative indices so they are treated
        // as parameters by the verifier and thus subject to boundary checks.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::current_context().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::current_context().index(),
                &0,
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
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        860,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::function_closure().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::function_closure().index(),
                &0,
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
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        861,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::bytecode_array().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::bytecode_array().index(),
                &0,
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
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        862,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::bytecode_offset().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::bytecode_offset().index(),
                &0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        863,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::feedback_vector().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::feedback_vector().index(),
                &0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        864,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::virtual_accumulator().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::virtual_accumulator().index(),
                &0,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        865,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"interpreter::Register::argument_count().index()".as_ptr(),
                c"0".as_ptr(),
                &Register::argument_count().index(),
                &0,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                        866,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static BytecodeVerifierTest_SpecialRegistersAreNegative_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_SpecialRegistersAreNegative_Test_test_info_() {
    *BytecodeVerifierTest_SpecialRegistersAreNegative_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f71);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpecialRegistersAreNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                857,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                857,
            ),
            unique_ptr_5f71::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeVerifierTest_SpecialRegistersAreNegative_Test>>(
                    TestFactoryImpl::<BytecodeVerifierTest_SpecialRegistersAreNegative_Test>::internal_new_82a15(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_SpecialRegistersAreNegative_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_RegisterListInParameterRegisters_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_RegisterListInParameterRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_RegisterListInParameterRegisters_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_RegisterListInParameterRegisters_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_RegisterListInParameterRegisters_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_RegisterListInParameterRegisters_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_RegisterListInParameterRegisters_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_RegisterListInParameterRegisters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_RegisterListInParameterRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_RegisterListInParameterRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_RegisterListInParameterRegisters_Test_vtable {
        destroy: BytecodeVerifierTest_RegisterListInParameterRegisters_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_RegisterListInParameterRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_RegisterListInParameterRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_RegisterListInParameterRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_RegisterListInParameterRegisters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let param0_operand = Register::FromParameterIndex(0).ToOperand() as u8;
        let param2_operand = Register::FromParameterIndex(2).ToOperand() as u8;
        let reg0_operand = Register::new(0).ToOperand() as u8;
        let runtime_id = Runtime::kIsSmi as u16;
        // 1. Output register triple (kForInPrepare) in parameter registers fails.
        {
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[bytecode::kForInPrepare, param2_operand, 0, bytecode::kReturn] as *const [u8; 4]
                        as *const u8,
                    __size_: 4,
                },
            );
            let _kRawBytes = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_1, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_1.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_2, Matcher_string_ref);
                        !DeathTest::Create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                MakeDeathTestMatcher(t_2.p(), c"Register list cannot use parameter registers".as_ptr());
                                t_2.live()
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
                        let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    BytecodeVerifierTest::VerifyFull(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new_Isolate(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor(
                            t_5.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            894,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                    return;
                }
                break;
            }
        }
        // 2. Output register list (kResumeGenerator) in parameter registers fails
        // even with count == 1.
        {
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[bytecode::kResumeGenerator, reg0_operand, param0_operand, 1, bytecode::kReturn]
                        as *const [u8; 5] as *const u8,
                    __size_: 5,
                },
            );
            let _kRawBytes_2 = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_6, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_6.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_6.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_7, Matcher_string_ref);
                        !DeathTest::Create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                MakeDeathTestMatcher(t_7.p(), c"Register list cannot use parameter registers".as_ptr());
                                t_7.live()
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
                        let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 2;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    BytecodeVerifierTest::VerifyFull(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new_Isolate(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            908,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
                break;
            }
        }
        // 3. Input register list (kCallRuntime) with count > 1 in parameter registers
        // fails.
        {
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[
                        bytecode::kCallRuntime,
                        (runtime_id & 0xFF) as u8,
                        ((runtime_id as i32 >> 8) & 0xFF) as u8,
                        param2_operand,
                        2,
                        bytecode::kReturn,
                    ] as *const [u8; 6] as *const u8,
                    __size_: 6,
                },
            );
            let _kRawBytes_3 = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_11, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_11.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_11.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_12, Matcher_string_ref);
                        !DeathTest::Create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                MakeDeathTestMatcher(
                                    t_12.p(),
                                    c"Register list cannot use parameter registers".as_ptr(),
                                );
                                t_12.live()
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
                        let _gtest_dt_ptr_3 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 3;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel_3 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    BytecodeVerifierTest::VerifyFull(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new_Isolate(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            925,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                    return;
                }
                break;
            }
        }
        // 4. Input register list (kCallRuntime) with count == 1 in parameter
        // registers succeeds.
        {
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[
                        bytecode::kCallRuntime,
                        (runtime_id & 0xFF) as u8,
                        ((runtime_id as i32 >> 8) & 0xFF) as u8,
                        param0_operand,
                        1,
                        bytecode::kReturn,
                    ] as *const [u8; 6] as *const u8,
                    __size_: 6,
                },
            );
            let _kRawBytes_4 = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_16, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_16.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_16.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            BytecodeVerifierTest::VerifyFull(
                this as *mut BytecodeVerifierTest,
                IsolateForSandbox::new_Isolate(isolate),
                bc,
            );
        }
        // 5. Empty register list with non-zero start register fails.
        {
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[
                        bytecode::kCallRuntime,
                        (runtime_id & 0xFF) as u8,
                        ((runtime_id as i32 >> 8) & 0xFF) as u8,
                        param0_operand,
                        0,
                        bytecode::kReturn,
                    ] as *const [u8; 6] as *const u8,
                    __size_: 6,
                },
            );
            let _kRawBytes_5 = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_17, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_17.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_17.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_18, Matcher_string_ref);
                        !DeathTest::Create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                MakeDeathTestMatcher(t_18.p(), c"Invalid empty register list".as_ptr());
                                t_18.live()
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
                        let _gtest_dt_ptr_4 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 4;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel_4 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    BytecodeVerifierTest::VerifyFull(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new_Isolate(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            957,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                    return;
                }
                break;
            }
        }
    }
}

pub static BytecodeVerifierTest_RegisterListInParameterRegisters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_RegisterListInParameterRegisters_Test_test_info_() {
    *BytecodeVerifierTest_RegisterListInParameterRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a267);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterListInParameterRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                869,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                869,
            ),
            unique_ptr_a267::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_RegisterListInParameterRegisters_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_RegisterListInParameterRegisters_Test,
                >::internal_new_05ef2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_RegisterListInParameterRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test {
    pub base: BytecodeVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test),
    pub delete: unsafe fn(*mut BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test),
    pub SetUp: unsafe fn(*mut BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test),
    pub TearDown: unsafe fn(*mut BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test),
    pub TestBody: unsafe fn(*mut BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test),
    pub Setup: unsafe fn(
        *mut BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test_vtable {
        destroy: BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test::dtor,
        delete: |p0| unsafe {
            BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeVerifierTest::ctor(this as *mut BytecodeVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            factory as *mut FactoryBase<Factory>,
            1,
            allocation_type::kTrusted,
        );
        TaggedArrayBase_bb52::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_3384f(
            constant_pool.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
            0,
            Smi::FromInt(5),
        );
        let handler_table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kTrusted,
        );
        let param0_operand = Register::FromParameterIndex(0).ToOperand() as u8;
        let context_operand = Register::current_context().ToOperand() as u8;
        let reg0_operand = Register::new(0).ToOperand() as u8;
        // 1. kSuspendGenerator with parameter generator register fails.
        {
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[bytecode::kSuspendGenerator, param0_operand, reg0_operand, 1, 0, bytecode::kReturn]
                        as *const [u8; 6] as *const u8,
                    __size_: 6,
                },
            );
            let _kRawBytes = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_1, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_1.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_1.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_2, Matcher_string_ref);
                        !DeathTest::Create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                MakeDeathTestMatcher(t_2.p(), c"Generator register cannot be a parameter".as_ptr());
                                t_2.live()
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
                        let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    BytecodeVerifierTest::VerifyFull(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new_Isolate(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor(
                            t_5.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            989,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                    return;
                }
                break;
            }
        }
        // 2. kResumeGenerator with parameter generator register fails.
        {
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[bytecode::kResumeGenerator, context_operand, reg0_operand, 1, bytecode::kReturn]
                        as *const [u8; 5] as *const u8,
                    __size_: 5,
                },
            );
            let _kRawBytes_2 = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_6, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_6.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_6.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_7, Matcher_string_ref);
                        !DeathTest::Create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                MakeDeathTestMatcher(t_7.p(), c"Generator register cannot be a parameter".as_ptr());
                                t_7.live()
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
                        let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 2;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    BytecodeVerifierTest::VerifyFull(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new_Isolate(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            1002,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
                break;
            }
        }
        // 3. kSwitchOnGeneratorState with parameter generator register fails.
        {
            rt::local!(kRawBytes, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                kRawBytes,
                initializer_list::<u8> {
                    __begin_: &[bytecode::kSwitchOnGeneratorState, param0_operand, 0, 1, bytecode::kReturn]
                        as *const [u8; 5] as *const u8,
                    __size_: 5,
                },
            );
            let _kRawBytes_3 = rt::guard(kRawBytes);
            let bc: Handle<BytecodeArray> = {
                rt::temp!(t_11, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(t_11.p(), kRawBytes);
                BytecodeVerifierTest::MakeBytecodeArray(
                    this as *mut BytecodeVerifierTest,
                    isolate,
                    t_11.live(),
                    constant_pool,
                    handler_table,
                    /* frame_size= */ 32,
                    /* parameter_count= */ 3,
                    0,
                )
            };
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_12, Matcher_string_ref);
                        !DeathTest::Create(
                            c"VerifyFull(isolate, bc)".as_ptr(),
                            {
                                MakeDeathTestMatcher(t_12.p(), c"Generator register cannot be a parameter".as_ptr());
                                t_12.live()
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
                        let _gtest_dt_ptr_3 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 3;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel_3 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    BytecodeVerifierTest::VerifyFull(
                                        this as *mut BytecodeVerifierTest,
                                        IsolateForSandbox::new_Isolate(isolate),
                                        bc,
                                    );
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                            1015,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                    return;
                }
                break;
            }
        }
    }
}

pub static BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test_test_info_() {
    *BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7213);
        string::ctor_0(t_1.p(), c"BytecodeVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneratorRegisterInParameterRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeVerifierTest(),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                961,
            ),
            SuiteApiResolver::<BytecodeVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/bytecode-verifier-unittest.cc".as_ptr(),
                961,
            ),
            unique_ptr_7213::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test>,
                >(TestFactoryImpl::<
                    BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test,
                >::internal_new_c0a6c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeVerifierTest_GeneratorRegisterInParameterRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeVerifierTest::dtor(this as *mut BytecodeVerifierTest); }
}
