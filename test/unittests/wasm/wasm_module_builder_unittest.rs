// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-module-builder-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_5a15};
use crate::lib::string::basic_string;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmModuleBuilderTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderTest_vtable {
    pub destroy: unsafe fn(*mut WasmModuleBuilderTest),
    pub delete: unsafe fn(*mut WasmModuleBuilderTest),
    pub SetUp: unsafe fn(*mut WasmModuleBuilderTest),
    pub TearDown: unsafe fn(*mut WasmModuleBuilderTest),
    pub TestBody: unsafe fn(*mut WasmModuleBuilderTest),
    pub Setup: unsafe fn(*mut WasmModuleBuilderTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmModuleBuilderTest_VTABLE: rt::Const<(rt::VTable<WasmModuleBuilderTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmModuleBuilderTest_vtable {
            destroy: WasmModuleBuilderTest::dtor,
            delete: |p0| unsafe {
                WasmModuleBuilderTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmModuleBuilderTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const WasmModuleBuilderTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderTest_Regression_647329_Test {
    pub base: WasmModuleBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderTest_Regression_647329_Test_vtable {
    pub destroy: unsafe fn(*mut WasmModuleBuilderTest_Regression_647329_Test),
    pub delete: unsafe fn(*mut WasmModuleBuilderTest_Regression_647329_Test),
    pub SetUp: unsafe fn(*mut WasmModuleBuilderTest_Regression_647329_Test),
    pub TearDown: unsafe fn(*mut WasmModuleBuilderTest_Regression_647329_Test),
    pub TestBody: unsafe fn(*mut WasmModuleBuilderTest_Regression_647329_Test),
    pub Setup: unsafe fn(*mut WasmModuleBuilderTest_Regression_647329_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmModuleBuilderTest_Regression_647329_Test_VTABLE: rt::Const<(
    rt::VTable<WasmModuleBuilderTest_Regression_647329_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmModuleBuilderTest_Regression_647329_Test_vtable {
        destroy: WasmModuleBuilderTest_Regression_647329_Test::dtor,
        delete: |p0| unsafe {
            WasmModuleBuilderTest_Regression_647329_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmModuleBuilderTest_Regression_647329_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmModuleBuilderTest_Regression_647329_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test crashed with asan.
        let mut buffer = ZoneBuffer::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            ZoneBuffer::kInitialSize,
        );
        let kSize = ZoneBuffer::kInitialSize * 3 + 4096 + 100;
        let mut data: [u8; 7268] = {
            let mut v_1: [u8; 7268] = [0; 7268];
            v_1[0] = 0;
            v_1
        };
        ZoneBuffer::write(&raw mut buffer, &raw mut data as *const u8, kSize);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmModuleBuilderTest::ctor(this as *mut WasmModuleBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmModuleBuilderTest_Regression_647329_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmModuleBuilderTest_Regression_647329_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmModuleBuilderTest_Regression_647329_Test_test_info_() {
    *WasmModuleBuilderTest_Regression_647329_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a15);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmModuleBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regression_647329".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-module-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            GetTypeId_WasmModuleBuilderTest(),
            SuiteApiResolver::<WasmModuleBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-module-builder-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<WasmModuleBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-module-builder-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_5a15::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmModuleBuilderTest_Regression_647329_Test>>(
                    TestFactoryImpl::<WasmModuleBuilderTest_Regression_647329_Test>::internal_new_826f2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmModuleBuilderTest_Regression_647329_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmModuleBuilderTest::dtor(this as *mut WasmModuleBuilderTest); }
}
