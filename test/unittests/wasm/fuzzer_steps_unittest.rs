// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/fuzzer-steps-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::base::logging::CmpEQImpl_i32_u32;
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{kExprDrop, kExprI32Const, kExprMemoryCopy, kExprMemoryGrow, kNumericPrefix};
use crate::test_::common::wasm::wasm_run_utils::{TestingModuleBuilder, WasmRunnerBase, test_execution_tier};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_44ba, make_unique_4b68, unique_ptr_b704, unique_ptr_d2fc,
};
use crate::test_::unittests::copies::test_::common::wasm::wasm_run_utils::CommonWasmRunner_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, SuiteApiResolver_WasmExecutionTestBase,
};
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner_u32};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_vtable {
    pub destroy: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test),
    pub delete: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test),
    pub SetUp: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test),
    pub TearDown: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test),
    pub TestBody: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test),
    pub Setup:
        unsafe fn(*mut FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_VTABLE: rt::Const<(
    rt::VTable<FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_vtable {
        destroy: FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test::dtor,
        delete: |p0| unsafe {
            FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, WasmRunner_u32);
        WasmRunner_u32::ctor(r, test_execution_tier::kLiftoffForFuzzing);
        let _r = rt::guard(r);
        // Entry: 16. MemoryCopy: 1000. Constant: 1. Total: 1017.
        TestingModuleBuilder::AddMemory(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmPageSize as u32,
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type::kI32,
            optional_usize::new(),
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list_const_u8 {
                __begin_: &[
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kNumericPrefix as u8,
                    kExprMemoryCopy as u8,
                    0,
                    0,
                    kExprI32Const as u8,
                    (42i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 12] as *const u8,
                __size_: 12,
            },
        );
        // 1. Run which does not trap.
        CommonWasmRunner_u32::SetMaxSteps(r as *mut CommonWasmRunner_u32, 2000);
        let _cmp = CmpEQImpl_i32_u32(42, CommonWasmRunner_u32::Call(r as *mut CommonWasmRunner_u32));
        rt::check!(_cmp, V8_Fatal, c"42 == r.Call()");
        // 2. Run which should trap.
        CommonWasmRunner_u32::SetMaxSteps(r as *mut CommonWasmRunner_u32, 500);
        CommonWasmRunner_u32::CheckCallViaJSTraps(r as *mut CommonWasmRunner_u32);
    }
}

pub static FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_test_info_() {
    *FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b704);
        string::ctor_0(t_1.p(), c"FuzzerStepsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzerStepsPrefixedOpcode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_b704::release({
                *t_4.p() = make_unique_44ba();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_vtable {
    pub destroy: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test),
    pub delete: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test),
    pub SetUp: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test),
    pub TearDown: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test),
    pub TestBody: unsafe fn(*mut FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test),
    pub Setup:
        unsafe fn(*mut FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_VTABLE: rt::Const<(
    rt::VTable<FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_vtable {
        destroy: FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test::dtor,
        delete: |p0| unsafe {
            FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, WasmRunner_u32);
        WasmRunner_u32::ctor(r, test_execution_tier::kLiftoffForFuzzing);
        let _r = rt::guard(r);
        // Entry: 16. MemoryGrow: 10000. Constant: 1. Total: 10017.
        TestingModuleBuilder::AddMemory(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmPageSize as u32,
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type::kI32,
            optional_usize::new(),
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list_const_u8 {
                __begin_: &[
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kExprMemoryGrow as u8,
                    0,
                    kExprDrop as u8,
                    kExprI32Const as u8,
                    (42i32 & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        // 1. Run which does not trap.
        CommonWasmRunner_u32::SetMaxSteps(r as *mut CommonWasmRunner_u32, 20000);
        let _cmp = CmpEQImpl_i32_u32(42, CommonWasmRunner_u32::Call(r as *mut CommonWasmRunner_u32));
        rt::check!(_cmp, V8_Fatal, c"42 == r.Call()");
        // 2. Run which should trap.
        CommonWasmRunner_u32::SetMaxSteps(r as *mut CommonWasmRunner_u32, 5000);
        CommonWasmRunner_u32::CheckCallViaJSTraps(r as *mut CommonWasmRunner_u32);
    }
}

pub static FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_test_info_() {
    *FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d2fc);
        string::ctor_0(t_1.p(), c"FuzzerStepsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzerStepsNonPrefixedOpcode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                31,
            ),
            unique_ptr_d2fc::release({
                *t_4.p() = make_unique_4b68();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
