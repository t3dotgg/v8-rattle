// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-for-fuzzing-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_61aa_261aa, make_unique_T_712};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::wasm::wasm_constants::kVoidCode;
use crate::src::wasm::wasm_opcodes::{kExprBr, kExprEnd, kExprI32Const, kExprLoop};
use crate::test_::common::wasm::wasm_run_utils::{WasmRunnerBase, test_execution_tier, wasm_CommonWasmRunner_43501};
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
pub struct LiftoffForFuzzingTest_MaxSteps_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffForFuzzingTest_MaxSteps_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffForFuzzingTest_MaxSteps_Test),
    pub delete: unsafe fn(*mut LiftoffForFuzzingTest_MaxSteps_Test),
    pub SetUp: unsafe fn(*mut LiftoffForFuzzingTest_MaxSteps_Test),
    pub TearDown: unsafe fn(*mut LiftoffForFuzzingTest_MaxSteps_Test),
    pub TestBody: unsafe fn(*mut LiftoffForFuzzingTest_MaxSteps_Test),
    pub Setup: unsafe fn(*mut LiftoffForFuzzingTest_MaxSteps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffForFuzzingTest_MaxSteps_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffForFuzzingTest_MaxSteps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffForFuzzingTest_MaxSteps_Test_vtable {
        destroy: LiftoffForFuzzingTest_MaxSteps_Test::dtor,
        delete: |p0| unsafe {
            LiftoffForFuzzingTest_MaxSteps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffForFuzzingTest_MaxSteps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffForFuzzingTest_MaxSteps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffForFuzzingTest_MaxSteps_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, wasm_WasmRunner_2f23b<u32>);
        wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, test_execution_tier::kLiftoffForFuzzing);
        let _r = rt::guard(r);
        WasmRunnerBase::Build_initializer_list_const_u8(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin_: &[
                    kExprLoop as u8,
                    kVoidCode,
                    kExprBr as u8,
                    0,
                    kExprEnd as u8,
                    kExprI32Const as u8,
                    (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 11] as *const u8,
                __size_: 11,
            },
        );
        wasm_CommonWasmRunner_43501::<u32>::SetMaxSteps(r as *mut wasm_CommonWasmRunner_43501<u32>, 10);
        wasm_CommonWasmRunner_43501::<u32>::CheckCallViaJSTraps(r as *mut wasm_CommonWasmRunner_43501<u32>);
    }
}

pub static LiftoffForFuzzingTest_MaxSteps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LiftoffForFuzzingTest_MaxSteps_Test_test_info_() {
    *LiftoffForFuzzingTest_MaxSteps_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_61aa_261aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffForFuzzingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaxSteps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-for-fuzzing-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/liftoff-for-fuzzing-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-for-fuzzing-unittest.cc".as_ptr(),
                14,
            ),
            __Cr_unique_ptr_61aa_261aa::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LiftoffForFuzzingTest_MaxSteps_Test>>(TestFactoryImpl::<
                        LiftoffForFuzzingTest_MaxSteps_Test,
                    >::internal_new_9202e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffForFuzzingTest_MaxSteps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
