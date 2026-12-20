// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-for-fuzzing-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrLiftoffForFuzzingTestMaxStepsTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_opcodes::{EXPR_BR, EXPR_END, EXPR_I32_CONST, EXPR_LOOP};
use crate::test_::common::wasm::wasm_run_utils::{CommonWasmRunner_3, WasmRunnerBase, test_execution_tier};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner_2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffForFuzzingTestMaxStepsTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffForFuzzingTestMaxStepsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = WasmRunner_2::<u32>::construct(test_execution_tier::LIFTOFF_FOR_FUZZING));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOOP as u8,
                    VOID_CODE,
                    EXPR_BR as u8,
                    0,
                    EXPR_END as u8,
                    EXPR_I32_CONST as u8,
                    (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 11] as *const u8,
                __size: 11,
            },
        );
        CommonWasmRunner_3::<u32>::set_max_steps(r as *mut CommonWasmRunner_3<u32>, 10);
        CommonWasmRunner_3::<u32>::check_call_via_js_traps(r as *mut CommonWasmRunner_3<u32>);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffForFuzzingTestMaxStepsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffForFuzzingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MaxSteps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-for-fuzzing-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-for-fuzzing-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrLiftoffForFuzzingTestMaxStepsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffForFuzzingTestMaxStepsTest>>(TestFactoryImplVtable::<LiftoffForFuzzingTestMaxStepsTest>::new_liftoff_for_fuzzing_test_max_steps_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffForFuzzingTestMaxStepsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_FOR_FUZZING_TEST_MAX_STEPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffForFuzzingTestMaxStepsTestVtable {
    pub destroy: unsafe fn(*mut LiftoffForFuzzingTestMaxStepsTest),
    pub delete: unsafe fn(*mut LiftoffForFuzzingTestMaxStepsTest),
    pub set_up: unsafe fn(*mut LiftoffForFuzzingTestMaxStepsTest),
    pub tear_down: unsafe fn(*mut LiftoffForFuzzingTestMaxStepsTest),
    pub test_body: unsafe fn(*mut LiftoffForFuzzingTestMaxStepsTest),
    pub setup: unsafe fn(*mut LiftoffForFuzzingTestMaxStepsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_FOR_FUZZING_TEST_MAX_STEPS_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffForFuzzingTestMaxStepsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffForFuzzingTestMaxStepsTestVtable {
        destroy: LiftoffForFuzzingTestMaxStepsTest::destroy,
        delete: |p0| unsafe {
            LiftoffForFuzzingTestMaxStepsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffForFuzzingTestMaxStepsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
