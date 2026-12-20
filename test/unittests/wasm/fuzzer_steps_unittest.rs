// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/fuzzer-steps-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_b704, unique_ptr_d2fc};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_i32_T_443_64a3b};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{kExprDrop, kExprI32Const, kExprMemoryCopy, kExprMemoryGrow, kNumericPrefix};
use crate::test_::common::wasm::wasm_run_utils::{
    TestingModuleBuilder, WasmRunnerBase, test_execution_tier, wasm_CommonWasmRunner_43501,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, wasm_WasmRunner_2f23b};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
        rt::local!(r, wasm_WasmRunner_2f23b<u32>);
        wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, test_execution_tier::kLiftoffForFuzzing);
        let _r = rt::guard(r);
        // Entry: 16. MemoryCopy: 1000. Constant: 1. Total: 1017.
        TestingModuleBuilder::AddMemory(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmPageSize as u32,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            address_type::kI32,
            __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    kNumericPrefix as u8,
                    kExprMemoryCopy as u8,
                    0,
                    0,
                    kExprI32Const as u8,
                    42 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 12] as *const u8,
                __size_: 12,
            },
        );
        // 1. Run which does not trap.
        wasm_CommonWasmRunner_43501::<u32>::SetMaxSteps(r as *mut wasm_CommonWasmRunner_43501<u32>, 2000);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            42,
            wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
        );
        rt::check!(_cmp, V8_Fatal, c"42 == r.Call()");
        // 2. Run which should trap.
        wasm_CommonWasmRunner_43501::<u32>::SetMaxSteps(r as *mut wasm_CommonWasmRunner_43501<u32>, 500);
        wasm_CommonWasmRunner_43501::<u32>::CheckCallViaJSTraps(r as *mut wasm_CommonWasmRunner_43501<u32>);
    }
}

pub static FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_test_info_() {
    *FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b704);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuzzerStepsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzerStepsPrefixedOpcode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_b704::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test>>(
                    TestFactoryImpl::<FuzzerStepsTest_FuzzerStepsPrefixedOpcode_Test>::internal_new_1acc7(),
                );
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
        rt::local!(r, wasm_WasmRunner_2f23b<u32>);
        wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, test_execution_tier::kLiftoffForFuzzing);
        let _r = rt::guard(r);
        // Entry: 16. MemoryGrow: 10000. Constant: 1. Total: 10017.
        TestingModuleBuilder::AddMemory(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            kWasmPageSize as u32,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            address_type::kI32,
            __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
        );
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    kExprMemoryGrow as u8,
                    0,
                    kExprDrop as u8,
                    kExprI32Const as u8,
                    42 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        // 1. Run which does not trap.
        wasm_CommonWasmRunner_43501::<u32>::SetMaxSteps(r as *mut wasm_CommonWasmRunner_43501<u32>, 20000);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            42,
            wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
        );
        rt::check!(_cmp, V8_Fatal, c"42 == r.Call()");
        // 2. Run which should trap.
        wasm_CommonWasmRunner_43501::<u32>::SetMaxSteps(r as *mut wasm_CommonWasmRunner_43501<u32>, 5000);
        wasm_CommonWasmRunner_43501::<u32>::CheckCallViaJSTraps(r as *mut wasm_CommonWasmRunner_43501<u32>);
    }
}

pub static FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_test_info_() {
    *FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d2fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuzzerStepsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzerStepsNonPrefixedOpcode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(),
                31,
            ),
            unique_ptr_d2fc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test>>(
                    TestFactoryImpl::<FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test>::internal_new_13f3d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuzzerStepsTest_FuzzerStepsNonPrefixedOpcode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
