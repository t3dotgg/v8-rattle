// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-module-builder-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrWasmModuleBuilderTestRegression647329Test, allocator, make_unique};
use crate::lib::string::string;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_module_builder_test;
use crate::test_::unittests::test_utils::TestWithZone;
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
pub struct WasmModuleBuilderTest {
    pub base: TestWithZone,
}

rt::derives!(WasmModuleBuilderTest, base: TestWithZone);

impl WasmModuleBuilderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MODULE_BUILDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmModuleBuilderTestVtable {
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
pub struct WasmModuleBuilderTestRegression647329Test {
    pub base: WasmModuleBuilderTest,
}

rt::derives!(WasmModuleBuilderTestRegression647329Test, base: WasmModuleBuilderTest);

impl WasmModuleBuilderTestRegression647329Test {
    pub unsafe fn test_body(&self) {
        // Test crashed with asan.
        let buffer = ZoneBuffer::new(self.zone(), ZoneBuffer::INITIAL_SIZE);
        let size = ZoneBuffer::INITIAL_SIZE * 3 + 4096 + 100;
        let mut data: [u8; 7268] = [0; 7268];
        buffer.write(data.p().cast(), size);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmModuleBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regression_647329".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-module-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 27)).0), get_type_id_wasm_module_builder_test(), SuiteApiResolver::<WasmModuleBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-module-builder-unittest.cc".p(), 27), SuiteApiResolver::<WasmModuleBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-module-builder-unittest.cc".p(), 27), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmModuleBuilderTestRegression647329Test>(TestFactoryImpl::<WasmModuleBuilderTestRegression647329Test>::new_wasm_module_builder_test_regression_647329_test())).0).release().cast())
    };
}

impl WasmModuleBuilderTestRegression647329Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmModuleBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_MODULE_BUILDER_TEST_REGRESSION647329_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmModuleBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmModuleBuilderTestRegression647329TestVtable {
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
