// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-for-fuzzing-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrLiftoffForFuzzingTestMaxStepsTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_opcodes::{EXPR_BR, EXPR_END, EXPR_I32_CONST, EXPR_LOOP};
use crate::test_::common::wasm::wasm_run_utils::test_execution_tier;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner0};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffForFuzzingTestMaxStepsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffForFuzzingTestMaxStepsTest, base: WasmExecutionTestBase);

impl LiftoffForFuzzingTestMaxStepsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = WasmRunner0::<u32>::construct(test_execution_tier::LIFTOFF_FOR_FUZZING));
        r.build(initializer_list::of(&[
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
        ]));
        r.set_max_steps(10);
        r.check_call_via_js_traps();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffForFuzzingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MaxSteps".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/liftoff-for-fuzzing-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    14,
                ))
                .0,
            ),
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-for-fuzzing-unittest.cc".p(),
                14,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-for-fuzzing-unittest.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLiftoffForFuzzingTestMaxStepsTest>(
                    TestFactoryImpl::<LiftoffForFuzzingTestMaxStepsTest>::new_liftoff_for_fuzzing_test_max_steps_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LiftoffForFuzzingTestMaxStepsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LIFTOFF_FOR_FUZZING_TEST_MAX_STEPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffForFuzzingTestMaxStepsTestVtable {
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
