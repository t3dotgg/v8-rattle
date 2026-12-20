// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-exceptions-unittest.cc

use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2b01_42b01, __Cr_unique_ptr_2d5b_c2d5b, __Cr_unique_ptr_33c9_b33c9, __Cr_unique_ptr_5e30_95e30,
    __Cr_unique_ptr_8508_e8508, __Cr_unique_ptr_c4be_9c4be, __Cr_unique_ptr_d4b9_0d4b9, __Cr_unique_ptr_e01e_ae01e,
    __Cr_unique_ptr_f10a_ef10a, make_unique_T_712, unique_ptr_005e, unique_ptr_0373, unique_ptr_0959, unique_ptr_0e12,
    unique_ptr_178e, unique_ptr_182c, unique_ptr_2450, unique_ptr_2e8b, unique_ptr_399d, unique_ptr_3c7b,
    unique_ptr_40fe, unique_ptr_4d26, unique_ptr_5cad, unique_ptr_5ed0, unique_ptr_6277, unique_ptr_6531,
    unique_ptr_7656, unique_ptr_7ec8, unique_ptr_87fe, unique_ptr_8897, unique_ptr_939a, unique_ptr_9780,
    unique_ptr_9980, unique_ptr_9b74, unique_ptr_a767, unique_ptr_bc57, unique_ptr_bcc5, unique_ptr_c17e,
    unique_ptr_c6b5, unique_ptr_cbe4, unique_ptr_ce2e, unique_ptr_d1c4, unique_ptr_f016, unique_ptr_f02d,
    unique_ptr_fe7f,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::api::api::Utils;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_VectorOf_T_usize_249_a1b3f;
use crate::src::codegen::machine_type::MachineType;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::wasm::value_type::{ValueTypeBase, kWasmFuncRef, kWasmI32_};
use crate::src::wasm::wasm_constants::{kFuncRefCode, kVoidCode, kWasmPageSize};
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{
    kExprCallFunction, kExprCallIndirect, kExprCatch, kExprCatchAll, kExprDelegate, kExprDrop, kExprElse, kExprEnd,
    kExprI32Const, kExprI32DivS, kExprI32Eq, kExprI32Eqz, kExprI32RemS, kExprIf, kExprLocalGet, kExprNop, kExprRefNull,
    kExprRethrow, kExprTableFill, kExprThrow, kExprTry, kExprUnreachable, kNumericPrefix,
};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{LoadStoreOpcodeOf, ToByte_ModuleTypeIndex, ToByte_ValueTypeCode};
use crate::test_::common::wasm::wasm_run_utils::{
    ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase,
    test_execution_tier, wasm_CommonWasmRunner_43501, wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, GetTypeId_WasmUninitializedTestBase,
};
use crate::test_::unittests::test_utils::{IsolateWithContextWrapper, WithDefaultPlatformMixin};
use crate::test_::unittests::wasm::wasm_runner::{
    CompileRun, WasmExecutionTestBase, WithWasmTrapHandlerMixin, wasm_WasmRunner_2f23b, wasm_WasmRunner_97b6d,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_WasmUninitializedTestBase, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchThrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a767);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                18,
            ),
            unique_ptr_a767::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test>>(
                    TestFactoryImpl::<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test>::internal_new_01ce0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchThrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9780);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                18,
            ),
            unique_ptr_9780::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test>>(
                    TestFactoryImpl::<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test>::internal_new_932ff(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchThrow(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprThrow as u8,
                except,
                kExprEnd as u8,
                kExprCatch as u8,
                except,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchThrowWithValue(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2450);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchThrowWithValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                37,
            ),
            unique_ptr_2450::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test,
                >::internal_new_179dd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchThrowWithValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchThrowWithValue(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ec8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchThrowWithValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                37,
            ),
            unique_ptr_7ec8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test,
                >::internal_new_4e0e2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchThrowWithValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchThrowWithValue(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_i())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprThrow as u8,
                except,
                kExprEnd as u8,
                kExprCatch as u8,
                except,
                kExprNop as u8,
                kExprEnd as u8,
            ] as *const [u8; 26] as *const u8,
            __size_: 26,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryMultiCatchThrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_40fe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryMultiCatchThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_40fe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test,
                >::internal_new_73770());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryMultiCatchThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryMultiCatchThrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_178e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryMultiCatchThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_178e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test,
                >::internal_new_7ef44());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryMultiCatchThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryMultiCatchThrow(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except1 =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let except2 =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    let kResult2: u32 = 51;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (51 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((51i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((51i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprThrow as u8,
                except1,
                kExprEnd as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Eq as u8,
                kExprIf as u8,
                kVoidCode,
                kExprThrow as u8,
                except2,
                kExprEnd as u8,
                kExprCatch as u8,
                except1,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCatch as u8,
                except2,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 47] as *const u8,
            __size_: 47,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult2 as f64,
        2,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchAllThrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9980);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchAllThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_9980::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test,
                >::internal_new_521e3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchAllThrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_399d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchAllThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_399d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test,
                >::internal_new_6e173());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchAllThrow(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprThrow as u8,
                except,
                kExprEnd as u8,
                kExprCatchAll as u8,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 24] as *const u8,
            __size_: 24,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchCatchAllThrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2d5b_c2d5b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchCatchAllThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                101,
            ),
            __Cr_unique_ptr_2d5b_c2d5b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test,
                >::internal_new_a0ff9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCatchAllThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchCatchAllThrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bcc5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchCatchAllThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_bcc5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test,
                >::internal_new_515bd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCatchAllThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchCatchAllThrow(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except1 =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let except2 =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    let kResult2: u32 = 51;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (51 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((51i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((51i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprThrow as u8,
                except1,
                kExprEnd as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Eq as u8,
                kExprIf as u8,
                kVoidCode,
                kExprThrow as u8,
                except2,
                kExprEnd as u8,
                kExprCatch as u8,
                except1,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCatchAll as u8,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 46] as *const u8,
            __size_: 46,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult2 as f64,
        2,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryImplicitRethrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe7f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryImplicitRethrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                126,
            ),
            unique_ptr_fe7f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test,
                >::internal_new_42359());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryImplicitRethrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryImplicitRethrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5e30_95e30);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryImplicitRethrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                126,
            ),
            __Cr_unique_ptr_5e30_95e30::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test,
                >::internal_new_51ad9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryImplicitRethrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryImplicitRethrow(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except1 =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let except2 =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprThrow as u8,
                except2,
                kExprEnd as u8,
                kExprCatch as u8,
                except1,
                kExprI32Const as u8,
                (51 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((51i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((51i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
                kExprCatch as u8,
                except2,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 36] as *const u8,
            __size_: 36,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryDelegate(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f016);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryDelegate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_f016::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test>>(
                    TestFactoryImpl::<RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test>::internal_new_aa3a3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryDelegate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryDelegate(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6531);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryDelegate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_6531::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test>>(
                    TestFactoryImpl::<RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test>::internal_new_10c61(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryDelegate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryDelegate(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprThrow as u8,
                except,
                kExprEnd as u8,
                kExprDelegate as u8,
                0u8,
                kExprCatch as u8,
                except,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 29] as *const u8,
            __size_: 29,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TestCatchlessTry(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_939a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TestCatchlessTry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                172,
            ),
            unique_ptr_939a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test,
                >::internal_new_21922602c85e19f9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TestCatchlessTry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TestCatchlessTry(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce2e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TestCatchlessTry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                172,
            ),
            unique_ptr_ce2e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test,
                >::internal_new_e21c9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TestCatchlessTry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TestCatchlessTry(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_i())
            as u8;
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprThrow as u8,
                except,
                kExprEnd as u8,
                kExprCatch as u8,
                except,
                kExprNop as u8,
                kExprEnd as u8,
            ] as *const [u8; 17] as *const u8,
            __size_: 17,
        },
    );
    wasm_CommonWasmRunner_43501::<u32>::CheckCallViaJS(r as *mut wasm_CommonWasmRunner_43501<u32>, 0.0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchRethrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2b01_42b01);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchRethrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                183,
            ),
            __Cr_unique_ptr_2b01_42b01::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test,
                >::internal_new_75759());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchRethrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchRethrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e12);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchRethrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_0e12::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test,
                >::internal_new_51a93());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchRethrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchRethrow(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except1 =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let except2 =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprThrow as u8,
                except2,
                kExprCatch as u8,
                except2,
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprThrow as u8,
                except1,
                kExprCatch as u8,
                except1,
                kExprI32Const as u8,
                (51 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((51i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((51i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprRethrow as u8,
                1u8,
                kExprElse as u8,
                kExprRethrow as u8,
                2u8,
                kExprEnd as u8,
                kExprEnd as u8,
                kExprEnd as u8,
                kExprCatch as u8,
                except1,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCatch as u8,
                except2,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 50] as *const u8,
            __size_: 50,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryDelegateToCaller(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8897);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryDelegateToCaller".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                211,
            ),
            unique_ptr_8897::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test,
                >::internal_new_00658());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryDelegateToCaller_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryDelegateToCaller(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8508_e8508);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryDelegateToCaller".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                211,
            ),
            __Cr_unique_ptr_8508_e8508::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test,
                >::internal_new_56ea4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryDelegateToCaller_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryDelegateToCaller(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprThrow as u8,
                except,
                kExprEnd as u8,
                kExprDelegate as u8,
                1u8,
                kExprCatch as u8,
                except,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 29] as *const u8,
            __size_: 29,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    let trap: isize = 0xDEADBEEF;
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        trap as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchCallDirect(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5cad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchCallDirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_5cad::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test,
                >::internal_new_2d91b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallDirect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchCallDirect(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f02d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchCallDirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_f02d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test,
                >::internal_new_cc682());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallDirect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchCallDirect(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build a throwing helper function.
    let throw_func =
        WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_ii(), std::ptr::null::<i8>());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        throw_func,
        initializer_list::<u8> { __begin_: &[kExprThrow as u8, except] as *const [u8; 2] as *const u8, __size_: 2 },
    );
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                WasmFunctionCompiler::function_index(throw_func) as u8,
                kExprDrop as u8,
                kExprEnd as u8,
                kExprCatch as u8,
                except,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 38] as *const u8,
            __size_: 38,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchAllCallDirect(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6277);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchAllCallDirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                261,
            ),
            unique_ptr_6277::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test,
                >::internal_new_70115());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallDirect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchAllCallDirect(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7656);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchAllCallDirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                261,
            ),
            unique_ptr_7656::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test,
                >::internal_new_d1ed8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallDirect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchAllCallDirect(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build a throwing helper function.
    let throw_func =
        WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_ii(), std::ptr::null::<i8>());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        throw_func,
        initializer_list::<u8> { __begin_: &[kExprThrow as u8, except] as *const [u8; 2] as *const u8, __size_: 2 },
    );
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                WasmFunctionCompiler::function_index(throw_func) as u8,
                kExprDrop as u8,
                kExprEnd as u8,
                kExprCatchAll as u8,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 37] as *const u8,
            __size_: 37,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchCallIndirect(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc57);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchCallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    288,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                288,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                288,
            ),
            unique_ptr_bc57::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test,
                >::internal_new_e4eb1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallIndirect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchCallIndirect(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c4be_9c4be);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchCallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    288,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                288,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                288,
            ),
            __Cr_unique_ptr_c4be_9c4be::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test,
                >::internal_new_f0517());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallIndirect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchCallIndirect(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build a throwing helper function.
    let throw_func =
        WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_ii(), std::ptr::null::<i8>());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        throw_func,
        initializer_list::<u8> { __begin_: &[kExprThrow as u8, except] as *const [u8; 2] as *const u8, __size_: 2 },
    );
    // Add an indirect function table.
    let mut indirect_function_table: [u16; 1] = [WasmFunctionCompiler::function_index(throw_func) as u16];
    TestingModuleBuilder::AddIndirectFunctionTable(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        &raw mut indirect_function_table as *const u16,
        rt::len(&raw const indirect_function_table) as u32,
        kWasmFuncRef.base.to_ValueType(),
    );
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprCallIndirect as u8,
                ToByte_ModuleTypeIndex(WasmFunctionCompiler::sig_index(throw_func)),
                0u8,
                kExprDrop as u8,
                kExprEnd as u8,
                kExprCatch as u8,
                except,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 41] as *const u8,
            __size_: 41,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchAllCallIndirect(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_87fe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchAllCallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                321,
            ),
            unique_ptr_87fe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test,
                >::internal_new_af77f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallIndirect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchAllCallIndirect(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b74);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchAllCallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                321,
            ),
            unique_ptr_9b74::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test,
                >::internal_new_f1ae8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallIndirect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchAllCallIndirect(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_TestExecutionTier_91_83b1c(r, execution_tier);
    let _r = rt::guard(r);
    let except =
        TestingModuleBuilder::AddException(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    // Build a throwing helper function.
    let throw_func =
        WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_ii(), std::ptr::null::<i8>());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        throw_func,
        initializer_list::<u8> { __begin_: &[kExprThrow as u8, except] as *const [u8; 2] as *const u8, __size_: 2 },
    );
    // Add an indirect function table.
    let mut indirect_function_table: [u16; 1] = [WasmFunctionCompiler::function_index(throw_func) as u16];
    TestingModuleBuilder::AddIndirectFunctionTable(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        &raw mut indirect_function_table as *const u16,
        rt::len(&raw const indirect_function_table) as u32,
        kWasmFuncRef.base.to_ValueType(),
    );
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprCallIndirect as u8,
                ToByte_ModuleTypeIndex(WasmFunctionCompiler::sig_index(throw_func)),
                0u8,
                kExprDrop as u8,
                kExprEnd as u8,
                kExprCatchAll as u8,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 40] as *const u8,
            __size_: 40,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchCallExternal(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e01e_ae01e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchCallExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    354,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                354,
            ),
            __Cr_unique_ptr_e01e_ae01e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test,
                >::internal_new_88af2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchCallExternal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchCallExternal(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d26);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchCallExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    354,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                354,
            ),
            unique_ptr_4d26::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test,
                >::internal_new_bfca0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchCallExternal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchCallExternal(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::InitIsolateOnce()));
    let source: *const i8 = c"(function() { throw 'ball'; })".as_ptr();
    let js_function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(source))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_ii(), js_function };
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_ManuallyImportedJSFunction_ptr_TestExecutionTier_ManuallyImportedJSFunction_pt_a2b2c(r, execution_tier, &mut &raw mut import);
    let _r = rt::guard(r);
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    let kJSFunc: u32 = 0;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                kJSFunc as u8,
                kExprDrop as u8,
                kExprEnd as u8,
                kExprCatchAll as u8,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 37] as *const u8,
            __size_: 37,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchAllCallExternal(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c17e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchAllCallExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                382,
            ),
            unique_ptr_c17e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test,
                >::internal_new_9b07c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchAllCallExternal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchAllCallExternal(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cbe4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchAllCallExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                382,
            ),
            unique_ptr_cbe4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test,
                >::internal_new_c7ee4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchAllCallExternal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchAllCallExternal(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::InitIsolateOnce()));
    let source: *const i8 = c"(function() { throw 'ball'; })".as_ptr();
    let js_function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(source))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_ii(), js_function };
    rt::local!(r, wasm_WasmRunner_97b6d<u32, u32>);
    wasm_WasmRunner_97b6d::<u32, u32>::wasm_ctor_ManuallyImportedJSFunction_ptr_TestExecutionTier_ManuallyImportedJSFunction_pt_a2b2c(r, execution_tier, &mut &raw mut import);
    let _r = rt::guard(r);
    let kResult0: u32 = 23;
    let kResult1: u32 = 42;
    let kJSFunc: u32 = 0;
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                kJSFunc as u8,
                kExprDrop as u8,
                kExprEnd as u8,
                kExprCatchAll as u8,
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 37] as *const u8,
            __size_: 37,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult0 as f64,
        0,
    );
    wasm_CommonWasmRunner_ed68f::<u32, u32>::CheckCallViaJS_u32(
        r as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        kResult1 as f64,
        1,
    );
}

pub unsafe fn TestTrapNotCaught(code: *mut u8, code_size: usize, execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_6d3be(r, execution_tier, &mut std::ptr::null_mut::<rt::c_void>(), rt::literal(b"main\0"));
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    // Add an indirect function table.
    let kTableSize: i32 = 2;
    TestingModuleBuilder::AddIndirectFunctionTable(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        std::ptr::null::<u16>(),
        kTableSize as u32,
        kWasmFuncRef.base.to_ValueType(),
    );
    // Build a trapping helper function.
    let trap_func =
        WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_ii(), std::ptr::null::<i8>());
    WasmFunctionCompiler::Build(
        trap_func,
        base_VectorOf_T_usize_249_a1b3f::<u8>(code, code_size).to_Vector_const_u8_u8(),
    );
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                WasmFunctionCompiler::function_index(trap_func) as u8,
                kExprDrop as u8,
                kExprCatchAll as u8,
                kExprI32Const as u8,
                (47 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((47i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((47i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((47i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((47i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 31] as *const u8,
            __size_: 31,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_43501::<u32>::CheckCallViaJSTraps(r as *mut wasm_CommonWasmRunner_43501<u32>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapUnreachable(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ed0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchTrapUnreachable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    443,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                443,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                443,
            ),
            unique_ptr_5ed0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test,
                >::internal_new_3852b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapUnreachable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapUnreachable(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d1c4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchTrapUnreachable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    443,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                443,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                443,
            ),
            unique_ptr_d1c4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test,
                >::internal_new_47dff());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapUnreachable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchTrapUnreachable(execution_tier: TestExecutionTier) {
    let mut code: [u8; 1] = [kExprUnreachable as u8];
    TestTrapNotCaught(&raw mut code as *mut u8, rt::len(&raw const code), execution_tier);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapMemOutOfBounds(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f10a_ef10a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchTrapMemOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    448,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                448,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                448,
            ),
            __Cr_unique_ptr_f10a_ef10a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test,
                >::internal_new_43b0f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapMemOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapMemOutOfBounds(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_33c9_b33c9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchTrapMemOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    448,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                448,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                448,
            ),
            __Cr_unique_ptr_33c9_b33c9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test,
                >::internal_new_00d4e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapMemOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchTrapMemOutOfBounds(execution_tier: TestExecutionTier) {
    let mut code: [u8; 5] = [
        kExprI32Const as u8,
        255 & (1u8 << 7).wrapping_sub(1),
        LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
        0,
        0,
    ];
    TestTrapNotCaught(&raw mut code as *mut u8, rt::len(&raw const code), execution_tier);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapDivByZero(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0373);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchTrapDivByZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    453,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                453,
            ),
            unique_ptr_0373::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test,
                >::internal_new_486c4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapDivByZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapDivByZero(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d4b9_0d4b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchTrapDivByZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    453,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                453,
            ),
            __Cr_unique_ptr_d4b9_0d4b9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test,
                >::internal_new_820d8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapDivByZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchTrapDivByZero(execution_tier: TestExecutionTier) {
    let mut code: [u8; 5] =
        [kExprLocalGet as u8, 0, kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32DivS as u8];
    TestTrapNotCaught(&raw mut code as *mut u8, rt::len(&raw const code), execution_tier);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapRemByZero(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0959);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchTrapRemByZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                458,
            ),
            unique_ptr_0959::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test,
                >::internal_new_b309a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapRemByZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapRemByZero(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6b5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchTrapRemByZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                458,
            ),
            unique_ptr_c6b5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test,
                >::internal_new_e0a07());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapRemByZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchTrapRemByZero(execution_tier: TestExecutionTier) {
    let mut code: [u8; 5] =
        [kExprLocalGet as u8, 0, kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32RemS as u8];
    TestTrapNotCaught(&raw mut code as *mut u8, rt::len(&raw const code), execution_tier);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapTableFill(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_005e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TryCatchTrapTableFill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                463,
            ),
            unique_ptr_005e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test,
                >::internal_new_d20fd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmLiftoff_TryCatchTrapTableFill_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test_vtable {
        destroy: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TryCatchTrapTableFill(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test_test_info_() {
    *RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c7b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TryCatchTrapTableFill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                463,
            ),
            unique_ptr_3c7b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test,
                >::internal_new_d0fb1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsTest_RunWasmTurbofan_TryCatchTrapTableFill_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TryCatchTrapTableFill(execution_tier: TestExecutionTier) {
    let table_index: i32 = 0;
    let length: i32 = 10; // OOB.
    let start: i32 = 10; // OOB.
    let mut code: [u8; 19] = [
        kExprI32Const as u8,
        ((length & ((1 << 7) - 1)) | 0x80) as u8,
        (((length >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        (((length >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
        (((length >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
        ((length >> 28) & ((1 << 7) - 1)) as u8,
        kExprRefNull as u8,
        ToByte_ValueTypeCode(kFuncRefCode),
        kExprI32Const as u8,
        ((start & ((1 << 7) - 1)) | 0x80) as u8,
        (((start >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        (((start >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
        (((start >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
        ((start >> 28) & ((1 << 7) - 1)) as u8,
        kNumericPrefix as u8,
        kExprTableFill as u8,
        table_index as u8,
        kExprI32Const as u8,
        42 & (1u8 << 7).wrapping_sub(1),
    ];
    TestTrapNotCaught(&raw mut code as *mut u8, rt::len(&raw const code), execution_tier);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test_vtable {
        destroy: RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_ctor_2f5f6(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TestStackOverflowNotCaught(test_execution_tier::kLiftoff); }
}

pub static RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test_test_info_() {
    *RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e8b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TestStackOverflowNotCaught".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                474,
            ),
            unique_ptr_2e8b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test,
                >::internal_new_41d41());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsUninitializedTest_RunWasmLiftoff_TestStackOverflowNotCaught_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_dtor_6a151(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test),
    pub delete: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test),
    pub SetUp: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test),
    pub TearDown: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test),
    pub TestBody: unsafe fn(*mut RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test),
    pub Setup: unsafe fn(
        *mut RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test_vtable {
        destroy: RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test::dtor,
        delete: |p0| unsafe {
            RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_ctor_2f5f6(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TestStackOverflowNotCaught(test_execution_tier::kTurbofan); }
}

pub static RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test_test_info_() {
    *RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_182c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmExceptionsUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TestStackOverflowNotCaught".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                474,
            ),
            unique_ptr_182c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test>,
                >(TestFactoryImpl::<
                    RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test,
                >::internal_new_10905());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmExceptionsUninitializedTest_RunWasmTurbofan_TestStackOverflowNotCaught_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_dtor_6a151(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

pub unsafe fn RunWasm_TestStackOverflowNotCaught(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    // v8_flags.stack_size must be set before isolate initialization.
    rt::local!(stack_size, FlagScope<i32>);
    FlagScope::<i32>::ctor(stack_size, &raw mut (*v8_flags.p()).stack_size, 8);
    let _stack_size = rt::guard(stack_size);
    rt::local!(isolate_scope, IsolateWithContextWrapper);
    IsolateWithContextWrapper::ctor(isolate_scope);
    let _isolate_scope = rt::guard(isolate_scope);
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::ctor_TestExecutionTier_ref(
        r,
        IsolateWithContextWrapper::isolate(isolate_scope),
        execution_tier,
    );
    let _r = rt::guard(r);
    // Build a function that calls itself until stack overflow.
    let stack_overflow =
        WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::v_v(), std::ptr::null::<i8>());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        stack_overflow,
        initializer_list::<u8> {
            __begin_: &[kExprCallFunction as u8, WasmFunctionCompiler::function_index(stack_overflow) as u8]
                as *const [u8; 2] as *const u8,
            __size_: 2,
        },
    );
    // Build the main test function.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprTry as u8,
                ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                WasmFunctionCompiler::function_index(stack_overflow) as u8,
                kExprCatchAll as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 18] as *const u8,
            __size_: 18,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    wasm_CommonWasmRunner_43501::<u32>::CheckCallViaJSTraps(r as *mut wasm_CommonWasmRunner_43501<u32>);
}
