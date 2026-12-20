// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-sign-extension-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test,
    UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test,
    UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test,
    UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test,
    UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test,
    UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test,
    UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test,
    UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test,
    UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test,
    UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check_eq, v8_fatal};
use crate::src::copies::base::logging::cmp_eq_impl_isize_3;
use crate::src::wasm::wasm_opcodes::{
    EXPR_I32_S_EXTEND_I16, EXPR_I32_S_EXTEND_I8, EXPR_I64_S_EXTEND_I16, EXPR_I64_S_EXTEND_I32, EXPR_I64_S_EXTEND_I8,
    EXPR_LOCAL_GET,
};
use crate::test_::common::wasm::wasm_run_utils::{CommonWasmRunner, TestExecutionTier, WasmRunnerBase, test_execution_tier};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_isize_i64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_s_extend_i8(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I32SExtendI8".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 15)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 15), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 15), UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test>, UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test>::new_run_wasm_sign_extension_test_run_wasm_liftoff_i32_s_extend_i8_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_s_extend_i8(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I32_S_EXTEND_I8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_sign_extension_test_run_wasm_turbofan_i32_s_extend_i8_test_test_info() {
    *RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I32_S_EXTEND_I8_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I32SExtendI8".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 15)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 15), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 15), UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test>, UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test>::new_run_wasm_sign_extension_test_run_wasm_turbofan_i32_s_extend_i8_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i32_s_extend_i8(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_I32_S_EXTEND_I8 as u8]),
    );
    check_eq!(0, CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, 0), c"0 == r.Call(0)");
    check_eq!(1, CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, 1), c"1 == r.Call(1)");
    check_eq!(-1, CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, -1), c"-1 == r.Call(-1)");
    check_eq!(
        0x7a,
        CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, 0x7a),
        c"0x7a == r.Call(0x7a)"
    );
    check_eq!(
        -0x80,
        CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, 0x80),
        c"-0x80 == r.Call(0x80)"
    );
}

impl RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I32_S_EXTEND_I8_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I32_S_EXTEND_I8_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I32_S_EXTEND_I8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I32_S_EXTEND_I8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_s_extend_i16(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I32_S_EXTEND_I16_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_sign_extension_test_run_wasm_liftoff_i32_s_extend_i16_test_test_info() {
    *RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I32_S_EXTEND_I16_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I32SExtendI16".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 25)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 25), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 25), UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test>, UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test>::new_run_wasm_sign_extension_test_run_wasm_liftoff_i32_s_extend_i16_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_s_extend_i16(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I32_S_EXTEND_I16_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_sign_extension_test_run_wasm_turbofan_i32_s_extend_i16_test_test_info() {
    *RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I32_S_EXTEND_I16_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I32SExtendI16".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 25)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 25), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 25), UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test>, UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test>::new_run_wasm_sign_extension_test_run_wasm_turbofan_i32_s_extend_i16_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i32_s_extend_i16(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_I32_S_EXTEND_I16 as u8]),
    );
    check_eq!(0, CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, 0), c"0 == r.Call(0)");
    check_eq!(1, CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, 1), c"1 == r.Call(1)");
    check_eq!(-1, CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, -1), c"-1 == r.Call(-1)");
    check_eq!(
        0x7afa,
        CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, 0x7afa),
        c"0x7afa == r.Call(0x7afa)"
    );
    check_eq!(
        -0x8000,
        CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, 0x8000),
        c"-0x8000 == r.Call(0x8000)"
    );
}

impl RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I32_S_EXTEND_I16_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I32_S_EXTEND_I16_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I32_S_EXTEND_I16_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmLiftoffI32SExtendI16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I32_S_EXTEND_I16_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmTurbofanI32SExtendI16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_extend_i8(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_sign_extension_test_run_wasm_liftoff_i64_s_extend_i8_test_test_info() {
    *RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I8_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64SExtendI8".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 35)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 35), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 35), UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test>, UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test>::new_run_wasm_sign_extension_test_run_wasm_liftoff_i64_s_extend_i8_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_extend_i8(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_sign_extension_test_run_wasm_turbofan_i64_s_extend_i8_test_test_info() {
    *RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I8_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64SExtendI8".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 35)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 35), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 35), UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test>, UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test>::new_run_wasm_sign_extension_test_run_wasm_turbofan_i64_s_extend_i8_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_s_extend_i8(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_I64_S_EXTEND_I8 as u8]),
    );
    let _cmp =
        cmp_eq_impl_isize_3(0, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 0));
    rt::check!(_cmp, v8_fatal, c"0 == r.Call(0)");
    let _cmp =
        cmp_eq_impl_isize_3(1, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 1));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call(1)");
    let _cmp =
        cmp_eq_impl_isize_3(-1, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, -1));
    rt::check!(_cmp, v8_fatal, c"-1 == r.Call(-1)");
    let _cmp = cmp_eq_impl_isize_3(
        0x7a,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 0x7a),
    );
    rt::check!(_cmp, v8_fatal, c"0x7a == r.Call(0x7a)");
    let _cmp = cmp_eq_impl_isize_3(
        -0x80,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 0x80),
    );
    rt::check!(_cmp, v8_fatal, c"-0x80 == r.Call(0x80)");
}

impl RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I8_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I8_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_extend_i16(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I16_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_sign_extension_test_run_wasm_liftoff_i64_s_extend_i16_test_test_info() {
    *RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I16_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64SExtendI16".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 45)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 45), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 45), UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test>, UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test>::new_run_wasm_sign_extension_test_run_wasm_liftoff_i64_s_extend_i16_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_extend_i16(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I16_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_sign_extension_test_run_wasm_turbofan_i64_s_extend_i16_test_test_info() {
    *RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I16_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64SExtendI16".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 45)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 45), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 45), UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test>, UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test>::new_run_wasm_sign_extension_test_run_wasm_turbofan_i64_s_extend_i16_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_s_extend_i16(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_I64_S_EXTEND_I16 as u8]),
    );
    let _cmp =
        cmp_eq_impl_isize_3(0, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 0));
    rt::check!(_cmp, v8_fatal, c"0 == r.Call(0)");
    let _cmp =
        cmp_eq_impl_isize_3(1, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 1));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call(1)");
    let _cmp =
        cmp_eq_impl_isize_3(-1, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, -1));
    rt::check!(_cmp, v8_fatal, c"-1 == r.Call(-1)");
    let _cmp = cmp_eq_impl_isize_3(
        0x7afa,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 0x7afa),
    );
    rt::check!(_cmp, v8_fatal, c"0x7afa == r.Call(0x7afa)");
    let _cmp = cmp_eq_impl_isize_3(
        -0x8000,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 0x8000),
    );
    rt::check!(_cmp, v8_fatal, c"-0x8000 == r.Call(0x8000)");
}

impl RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I16_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I16_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I16_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I16_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_extend_i32(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_sign_extension_test_run_wasm_liftoff_i64_s_extend_i32_test_test_info() {
    *RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I32_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64SExtendI32".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 55)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 55), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 55), UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test>, UniquePtrRunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test>::new_run_wasm_sign_extension_test_run_wasm_liftoff_i64_s_extend_i32_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_extend_i32(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_sign_extension_test_run_wasm_turbofan_i64_s_extend_i32_test_test_info() {
    *RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I32_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64SExtendI32".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 55)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 55), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(), 55), UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test>, UniquePtrRunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test>(TestFactoryImpl::<RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test>::new_run_wasm_sign_extension_test_run_wasm_turbofan_i64_s_extend_i32_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_s_extend_i32(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_I64_S_EXTEND_I32 as u8]),
    );
    let _cmp =
        cmp_eq_impl_isize_3(0, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 0));
    rt::check!(_cmp, v8_fatal, c"0 == r.Call(0)");
    let _cmp =
        cmp_eq_impl_isize_3(1, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 1));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call(1)");
    let _cmp =
        cmp_eq_impl_isize_3(-1, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, -1));
    rt::check!(_cmp, v8_fatal, c"-1 == r.Call(-1)");
    let _cmp = cmp_eq_impl_isize_3(
        0x7fffffff,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 0x7fffffff),
    );
    rt::check!(_cmp, v8_fatal, c"0x7fffffff == r.Call(0x7fffffff)");
    let _cmp = cmp_eq_impl_isize_i64(
        -0x80000000,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 0x80000000),
    );
    rt::check!(_cmp, v8_fatal, c"-0x80000000LL == r.Call(0x80000000)");
}

impl RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I32_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I32_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_LIFTOFF_I64_S_EXTEND_I32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmLiftoffI64SExtendI32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32TestVtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test),
    pub set_up: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test),
    pub tear_down: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test),
    pub test_body: unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test),
    pub setup:
        unsafe fn(*mut RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_SIGN_EXTENSION_TEST_RUN_WASM_TURBOFAN_I64_S_EXTEND_I32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32TestVtable {
        destroy: RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test::destroy,
        delete: |p0| unsafe {
            RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmSignExtensionTestRunWasmTurbofanI64SExtendI32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
