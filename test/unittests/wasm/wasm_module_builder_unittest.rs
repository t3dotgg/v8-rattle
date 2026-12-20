// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-module-builder-unittest.cc

use crate::lib::memory::{UniquePtrWasmModuleBuilderTestRegression647329Test, allocator, make_unique};
use crate::lib::string::string;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_module_builder_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderTest {
    pub base: TestWithZone,
}

impl WasmModuleBuilderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(WASM_MODULE_BUILDER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderTestVtable {
    pub destroy: unsafe fn(*mut WasmModuleBuilderTest),
    pub delete: unsafe fn(*mut WasmModuleBuilderTest),
    pub set_up: unsafe fn(*mut WasmModuleBuilderTest),
    pub tear_down: unsafe fn(*mut WasmModuleBuilderTest),
    pub test_body: unsafe fn(*mut WasmModuleBuilderTest),
    pub setup: unsafe fn(*mut WasmModuleBuilderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MODULE_BUILDER_TEST_VTABLE: rt::Const<(rt::VTable<WasmModuleBuilderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmModuleBuilderTestVtable {
            destroy: WasmModuleBuilderTest::destroy,
            delete: |p0| unsafe {
                WasmModuleBuilderTest::destroy(p0);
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
pub struct WasmModuleBuilderTestRegression647329Test {
    pub base: WasmModuleBuilderTest,
}

impl WasmModuleBuilderTestRegression647329Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test crashed with asan.
        let mut buffer = ZoneBuffer::new(TestWithZone::zone(this as *mut TestWithZone), ZoneBuffer::INITIAL_SIZE);
        let size = ZoneBuffer::INITIAL_SIZE * 3 + 4096 + 100;
        let mut data: [u8; 7268] = [0; 7268];
        ZoneBuffer::write(&raw mut buffer, &raw mut data as *const u8, size);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmModuleBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Regression_647329".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-module-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 27)).0, get_type_id_wasm_module_builder_test(), SuiteApiResolver::<WasmModuleBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-module-builder-unittest.cc".as_ptr(), 27), SuiteApiResolver::<WasmModuleBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-module-builder-unittest.cc".as_ptr(), 27), UniquePtrWasmModuleBuilderTestRegression647329Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmModuleBuilderTestRegression647329Test>, UniquePtrWasmModuleBuilderTestRegression647329Test>(TestFactoryImpl::<WasmModuleBuilderTestRegression647329Test>::new_wasm_module_builder_test_regression_647329_test())).0) as *mut TestFactoryBase)
    };
}

impl WasmModuleBuilderTestRegression647329Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmModuleBuilderTest::construct(this as *mut WasmModuleBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(WASM_MODULE_BUILDER_TEST_REGRESSION647329_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmModuleBuilderTest::destroy(this as *mut WasmModuleBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderTestRegression647329TestVtable {
    pub destroy: unsafe fn(*mut WasmModuleBuilderTestRegression647329Test),
    pub delete: unsafe fn(*mut WasmModuleBuilderTestRegression647329Test),
    pub set_up: unsafe fn(*mut WasmModuleBuilderTestRegression647329Test),
    pub tear_down: unsafe fn(*mut WasmModuleBuilderTestRegression647329Test),
    pub test_body: unsafe fn(*mut WasmModuleBuilderTestRegression647329Test),
    pub setup: unsafe fn(*mut WasmModuleBuilderTestRegression647329Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MODULE_BUILDER_TEST_REGRESSION647329_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmModuleBuilderTestRegression647329TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmModuleBuilderTestRegression647329TestVtable {
        destroy: WasmModuleBuilderTestRegression647329Test::destroy,
        delete: |p0| unsafe {
            WasmModuleBuilderTestRegression647329Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmModuleBuilderTestRegression647329Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
