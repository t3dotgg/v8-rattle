// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-sign-extension-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_9318_b9318, __Cr_unique_ptr_d0ba_dd0ba, make_unique_T_712, unique_ptr_0cd0, unique_ptr_1e07,
    unique_ptr_5d25, unique_ptr_6c73, unique_ptr_7de4, unique_ptr_c0c8, unique_ptr_c3d8, unique_ptr_e76b,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::copies::base::logging::CmpEQImpl_i32_isize;
use crate::src::wasm::wasm_opcodes::{
    kExprI32SExtendI16, kExprI32SExtendI8, kExprI64SExtendI16, kExprI64SExtendI32, kExprI64SExtendI8, kExprLocalGet,
};
use crate::test_::common::wasm::wasm_run_utils::{
    TestExecutionTier, WasmRunnerBase, test_execution_tier, wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_i64_isize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, wasm_WasmRunner_97b6d};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32SExtendI8(test_execution_tier::kLiftoff); }
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c73);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32SExtendI8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_6c73::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test,
                >::internal_new_8869d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32SExtendI8(test_execution_tier::kTurbofan); }
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7de4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32SExtendI8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_7de4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test,
                >::internal_new_2a53a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32SExtendI8(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI32SExtendI8 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(1)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -1,
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            -1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(-1)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0x7a,
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            0x7a,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x7a == r.Call(0x7a)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0x80i32.wrapping_neg(),
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            0x80,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-0x80 == r.Call(0x80)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32SExtendI16(test_execution_tier::kLiftoff); }
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d25);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I32SExtendI16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                25,
            ),
            unique_ptr_5d25::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test,
                >::internal_new_28d75());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmLiftoff_I32SExtendI16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I32SExtendI16(test_execution_tier::kTurbofan); }
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9318_b9318);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I32SExtendI16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                25,
            ),
            __Cr_unique_ptr_9318_b9318::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test,
                >::internal_new_3d9c4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmTurbofan_I32SExtendI16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I32SExtendI16(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI32SExtendI16 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(1)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -1,
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            -1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(-1)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0x7afa,
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            0x7afa,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x7afa == r.Call(0x7afa)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0x8000i32.wrapping_neg(),
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_Call_i32_70a3e(
            r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            0x8000,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-0x8000 == r.Call(0x8000)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SExtendI8(test_execution_tier::kLiftoff); }
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c3d8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SExtendI8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_c3d8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test,
                >::internal_new_a81d2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SExtendI8(test_execution_tier::kTurbofan); }
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e07);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SExtendI8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_1e07::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test,
                >::internal_new_357e7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SExtendI8(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
    wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64SExtendI8 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let _cmp = CmpEQImpl_i32_isize(
        0,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0)");
    let _cmp = CmpEQImpl_i32_isize(
        1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(1)");
    let _cmp = CmpEQImpl_i32_isize(
        -1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            -1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(-1)");
    let _cmp = CmpEQImpl_i32_isize(
        0x7a,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            0x7a,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x7a == r.Call(0x7a)");
    let _cmp = CmpEQImpl_i32_isize(
        0x80i32.wrapping_neg(),
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            0x80,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-0x80 == r.Call(0x80)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SExtendI16(test_execution_tier::kLiftoff); }
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d0ba_dd0ba);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SExtendI16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                45,
            ),
            __Cr_unique_ptr_d0ba_dd0ba::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test,
                >::internal_new_026cd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SExtendI16(test_execution_tier::kTurbofan); }
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c0c8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SExtendI16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                45,
            ),
            unique_ptr_c0c8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test,
                >::internal_new_08dbe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SExtendI16(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
    wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64SExtendI16 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let _cmp = CmpEQImpl_i32_isize(
        0,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0)");
    let _cmp = CmpEQImpl_i32_isize(
        1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(1)");
    let _cmp = CmpEQImpl_i32_isize(
        -1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            -1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(-1)");
    let _cmp = CmpEQImpl_i32_isize(
        0x7afa,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            0x7afa,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x7afa == r.Call(0x7afa)");
    let _cmp = CmpEQImpl_i32_isize(
        0x8000i32.wrapping_neg(),
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            0x8000,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-0x8000 == r.Call(0x8000)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SExtendI32(test_execution_tier::kLiftoff); }
}

pub static RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e76b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_I64SExtendI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_e76b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test,
                >::internal_new_cba81());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmLiftoff_I64SExtendI32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test),
    pub delete: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test),
    pub SetUp: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test),
    pub TearDown: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test),
    pub TestBody: unsafe fn(*mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test),
    pub Setup: unsafe fn(
        *mut RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test_vtable {
        destroy: RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test::dtor,
        delete: |p0| unsafe {
            RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_I64SExtendI32(test_execution_tier::kTurbofan); }
}

pub static RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test_test_info_() {
    *RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0cd0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmSignExtensionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_I64SExtendI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-sign-extension-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_0cd0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test>,
                >(TestFactoryImpl::<
                    RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test,
                >::internal_new_d0ed8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmSignExtensionTest_RunWasmTurbofan_I64SExtendI32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_I64SExtendI32(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<isize, isize>);
    wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_TestExecutionTier_91_ea692(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI64SExtendI32 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let _cmp = CmpEQImpl_i32_isize(
        0,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0)");
    let _cmp = CmpEQImpl_i32_isize(
        1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(1)");
    let _cmp = CmpEQImpl_i32_isize(
        -1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            -1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(-1)");
    let _cmp = CmpEQImpl_i32_isize(
        0x7fffffff,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            0x7fffffff,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x7fffffff == r.Call(0x7fffffff)");
    let _cmp = CmpEQImpl_i64_isize(
        0x80000000i64.wrapping_neg(),
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            0x80000000,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-0x80000000LL == r.Call(0x80000000)");
}
