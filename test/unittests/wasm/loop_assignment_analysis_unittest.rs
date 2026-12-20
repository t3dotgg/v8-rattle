// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/loop-assignment-analysis-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4c51_e4c51, __Cr_unique_ptr_51e9_b51e9, __Cr_unique_ptr_5736_05736, make_unique_T_712,
    unique_ptr_298f, unique_ptr_31b0, unique_ptr_3750, unique_ptr_739e, unique_ptr_9044, unique_ptr_96b1,
    unique_ptr_a291, unique_ptr_a7ea, unique_ptr_ddce, unique_ptr_dfbd, unique_ptr_f02e, unique_ptr_faf3,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::function_body_decoder::AnalyzeLoopAssignmentForTesting;
use crate::src::wasm::wasm_constants::kVoidCode;
use crate::src::wasm::wasm_opcodes::{
    kExprBlock, kExprBr, kExprBrTable, kExprElse, kExprEnd, kExprF32Add, kExprF32Neg, kExprI32Const, kExprI32Sub,
    kExprIf, kExprLocalGet, kExprLocalSet, kExprLocalTee, kExprLoop,
};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::LoadStoreOpcodeOf;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmLoopAssignmentAnalyzerTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub sigs: TestSignatures,
    pub num_locals: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_VTABLE: rt::Const<(rt::VTable<WasmLoopAssignmentAnalyzerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLoopAssignmentAnalyzerTest_vtable {
            destroy: WasmLoopAssignmentAnalyzerTest::dtor,
            delete: |p0| unsafe {
                WasmLoopAssignmentAnalyzerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmLoopAssignmentAnalyzerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).num_locals = 0;
    }

    #[inline]
    pub unsafe fn Analyze(
        this: *mut Self,
        start: *const u8,
        end: *const u8,
        loop_is_innermost: *mut bool,
    ) -> *mut BitVector {
        AnalyzeLoopAssignmentForTesting(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            (*this).num_locals,
            start,
            end,
            loop_is_innermost,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Empty0_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Empty0_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty0_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty0_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty0_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty0_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty0_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_Empty0_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_Empty0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_Empty0_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_Empty0_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_Empty0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_Empty0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_Empty0_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [u8; 1] = [0];
        let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            &raw mut code as *const u8,
            std::ptr::null_mut::<bool>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<BitVector>(
                &raw mut gtest_ar,
                c"assigned".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const assigned,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_Empty0_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_Empty0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_Empty0_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_Empty0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_739e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    36,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                36,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                36,
            ),
            unique_ptr_739e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_Empty0_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_Empty0_Test>::internal_new_68266(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_Empty0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Empty1_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Empty1_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty1_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty1_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty1_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty1_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty1_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Empty1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_Empty1_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_Empty1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_Empty1_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_Empty1_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_Empty1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_Empty1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_Empty1_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [u8; 3] = [kExprLoop as u8, kVoidCode, 0];
        for _ in 0..5i32 {
            let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(rt::len(&raw const code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BitVector::Contains(assigned, j)),
                        expected_result: false,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                    __size_: 62,
                                    _of: std::marker::PhantomData,
                                },
                                47,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"assigned->Contains(j)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
            (*this).base.num_locals = (*this).base.num_locals.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_Empty1_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_Empty1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_Empty1_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_Empty1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7ea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                42,
            ),
            unique_ptr_a7ea::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_Empty1_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_Empty1_Test>::internal_new_2e3e0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_Empty1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_One_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_One_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_One_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_One_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_One_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_One_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_One_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_One_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_One_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_One_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_One_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_One_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_One_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_One_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_One_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            let mut code: [u8; 7] = [
                kExprLoop as u8,
                kVoidCode,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                i as u8,
                kExprEnd as u8,
            ];
            let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(rt::len(&raw const code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"j == i".as_ptr(),
                        c"assigned->Contains(j)".as_ptr(),
                        &(j == i),
                        &BitVector::Contains(assigned, j),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                59,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_One_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_One_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_One_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_One_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_298f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"One".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        53,
                    );
                    t_2.live()
                },
                GetTypeId_WasmLoopAssignmentAnalyzerTest(),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    53,
                ),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    53,
                ),
                unique_ptr_298f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_One_Test>>(
                        TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_One_Test>::internal_new_3f667(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmLoopAssignmentAnalyzerTest_One_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_TeeOne_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_TeeOne_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_TeeOne_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_TeeOne_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_TeeOne_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_TeeOne_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_TeeOne_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_TeeOne_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_TeeOne_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_TeeOne_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_TeeOne_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_TeeOne_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_TeeOne_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_TeeOne_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_TeeOne_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            let mut code: [u8; 7] = [
                kExprLoop as u8,
                kVoidCode,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalTee as u8,
                i as u8,
                kExprEnd as u8,
            ];
            let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(rt::len(&raw const code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"j == i".as_ptr(),
                        c"assigned->Contains(j)".as_ptr(),
                        &(j == i),
                        &BitVector::Contains(assigned, j),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                70,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_TeeOne_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_TeeOne_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_TeeOne_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_TeeOne_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3750);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TeeOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_3750::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_TeeOne_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_TeeOne_Test>::internal_new_58753(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_TeeOne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_OneBeyond_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_OneBeyond_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_OneBeyond_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_OneBeyond_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_OneBeyond_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_OneBeyond_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_OneBeyond_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_OneBeyond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_OneBeyond_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_OneBeyond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_OneBeyond_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_OneBeyond_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_OneBeyond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_OneBeyond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_OneBeyond_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            let mut code: [u8; 11] = [
                kExprLoop as u8,
                kVoidCode,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                i as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                1,
            ];
            let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(rt::len(&raw const code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"j == i".as_ptr(),
                        c"assigned->Contains(j)".as_ptr(),
                        &(j == i),
                        &BitVector::Contains(assigned, j),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                81,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_OneBeyond_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_OneBeyond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_OneBeyond_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_OneBeyond_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_31b0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneBeyond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    75,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                75,
            ),
            unique_ptr_31b0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_OneBeyond_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_OneBeyond_Test>::internal_new_85e33(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_OneBeyond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Two_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Two_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Two_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Two_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Two_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Two_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Two_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Two_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_Two_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_Two_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_Two_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_Two_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_Two_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_Two_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_Two_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            for j in 0..5i32 {
                let mut code: [u8; 11] = [
                    kExprLoop as u8,
                    kVoidCode,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    i as u8,
                    kExprI32Const as u8,
                    (0i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    j as u8,
                    kExprEnd as u8,
                ];
                let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
                    this as *mut WasmLoopAssignmentAnalyzerTest,
                    &raw mut code as *const u8,
                    (&raw mut code as *mut u8).add(rt::len(&raw const code)),
                    std::ptr::null_mut::<bool>(),
                );
                let mut k: i32 = 0;
                while k < BitVector::length(assigned) {
                    let expected = k == i || k == j;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_bool_bool(
                            &raw mut gtest_ar,
                            c"expected".as_ptr(),
                            c"assigned->Contains(k)".as_ptr(),
                            &raw const expected,
                            &BitVector::Contains(assigned, k),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_1, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::ctor(t_1.p());
                                let a_2 = t_1.live() as *const Message;
                                AssertHelper::ctor(
                                    t_3.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                    94,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_3.live(), a_2);
                            }
                        }
                    }
                    k = k.wrapping_add(1);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_Two_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_Two_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_Two_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_Two_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_5736_05736);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Two".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        86,
                    );
                    t_2.live()
                },
                GetTypeId_WasmLoopAssignmentAnalyzerTest(),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    86,
                ),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    86,
                ),
                __Cr_unique_ptr_5736_05736::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_Two_Test>>(
                        TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_Two_Test>::internal_new_85951(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmLoopAssignmentAnalyzerTest_Two_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_NestedIf_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_NestedIf_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedIf_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedIf_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedIf_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedIf_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedIf_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedIf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_NestedIf_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_NestedIf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_NestedIf_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_NestedIf_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_NestedIf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_NestedIf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_NestedIf_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            let mut code: [u8; 19] = [
                kExprLoop as u8,
                kVoidCode,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                0,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                i as u8,
                kExprElse as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                1,
                kExprEnd as u8,
                kExprEnd as u8,
            ];
            let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(rt::len(&raw const code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                let expected = i == j || j == 0 || j == 1;
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"expected".as_ptr(),
                        c"assigned->Contains(j)".as_ptr(),
                        &raw const expected,
                        &BitVector::Contains(assigned, j),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                108,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_NestedIf_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_NestedIf_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_NestedIf_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_NestedIf_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a291);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedIf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_a291::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_NestedIf_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_NestedIf_Test>::internal_new_88146(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_NestedIf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_BigLocal_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_BigLocal_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_BigLocal_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_BigLocal_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_BigLocal_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_BigLocal_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_BigLocal_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_BigLocal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_BigLocal_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_BigLocal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_BigLocal_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_BigLocal_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_BigLocal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_BigLocal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_BigLocal_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 65000;
        let mut i: i32 = 13;
        while i < 65000 {
            {
                let mut code: [u8; 9] = [
                    kExprLoop as u8,
                    kVoidCode,
                    kExprI32Const as u8,
                    (11i32 & ((1 << 7) - 1)) as u8,
                    kExprLocalSet as u8,
                    ((i & ((1 << 7) - 1)) | 0x80) as u8,
                    (((i >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((i >> 14) & ((1 << 7) - 1)) as u8,
                    kExprEnd as u8,
                ];
                let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
                    this as *mut WasmLoopAssignmentAnalyzerTest,
                    &raw mut code as *const u8,
                    (&raw mut code as *mut u8).add(rt::len(&raw const code)),
                    std::ptr::null_mut::<bool>(),
                );
                let mut j: i32 = 0;
                while j < BitVector::length(assigned) {
                    let expected = i == j;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_bool_bool(
                            &raw mut gtest_ar,
                            c"expected".as_ptr(),
                            c"assigned->Contains(j)".as_ptr(),
                            &raw const expected,
                            &BitVector::Contains(assigned, j),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_1, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::ctor(t_1.p());
                                let a_2 = t_1.live() as *const Message;
                                AssertHelper::ctor(
                                    t_3.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                    121,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_3.live(), a_2);
                            }
                        }
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = rt::f64_to_i32(i as f64 * 1.5);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_BigLocal_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_BigLocal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_BigLocal_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_BigLocal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4c51_e4c51);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BigLocal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                113,
            ),
            __Cr_unique_ptr_4c51_e4c51::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_BigLocal_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_BigLocal_Test>::internal_new_9defa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_BigLocal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Break_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Break_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Break_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Break_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Break_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Break_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Break_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Break_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_Break_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_Break_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_Break_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_Break_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_Break_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_Break_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_Break_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 3;
        let mut code: [u8; 18] = [
            kExprLoop as u8,
            kVoidCode,
            kExprLocalGet as u8,
            0,
            kExprIf as u8,
            kVoidCode,
            kExprI32Const as u8,
            (0i32 & ((1 << 7) - 1)) as u8,
            kExprLocalSet as u8,
            1,
            kExprBr as u8,
            1,
            kExprEnd as u8,
            kExprEnd as u8,
            kExprI32Const as u8,
            (0i32 & ((1 << 7) - 1)) as u8,
            kExprLocalSet as u8,
            0,
        ];
        let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(rt::len(&raw const code)),
            std::ptr::null_mut::<bool>(),
        );
        let mut j: i32 = 0;
        while j < BitVector::length(assigned) {
            let expected = j == 1;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::Contains(assigned, j),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            135,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            j = j.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_Break_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_Break_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_Break_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_Break_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ddce);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Break".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        126,
                    );
                    t_2.live()
                },
                GetTypeId_WasmLoopAssignmentAnalyzerTest(),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    126,
                ),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    126,
                ),
                unique_ptr_ddce::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_Break_Test>>(
                        TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_Break_Test>::internal_new_896c3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmLoopAssignmentAnalyzerTest_Break_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Loop1_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Loop1_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop1_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop1_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop1_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop1_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop1_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_Loop1_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_Loop1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_Loop1_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_Loop1_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_Loop1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_Loop1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_Loop1_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 5;
        let mut code: [u8; 19] = [
            kExprLoop as u8,
            kVoidCode,
            kExprLocalGet as u8,
            0,
            kExprIf as u8,
            kVoidCode,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            (1i32 & ((1 << 7) - 1)) as u8,
            kExprI32Sub as u8,
            kExprLocalSet as u8,
            3,
            kExprBr as u8,
            0,
            kExprEnd as u8,
            kExprEnd as u8,
            kExprLocalGet as u8,
            0,
        ];
        let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(rt::len(&raw const code)),
            std::ptr::null_mut::<bool>(),
        );
        let mut j: i32 = 0;
        while j < BitVector::length(assigned) {
            let expected = j == 3;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::Contains(assigned, j),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            151,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            j = j.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_Loop1_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_Loop1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_Loop1_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_Loop1_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_96b1);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Loop1".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        139,
                    );
                    t_2.live()
                },
                GetTypeId_WasmLoopAssignmentAnalyzerTest(),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    139,
                ),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    139,
                ),
                unique_ptr_96b1::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_Loop1_Test>>(
                        TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_Loop1_Test>::internal_new_a83b0(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmLoopAssignmentAnalyzerTest_Loop1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Loop2_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Loop2_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop2_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop2_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop2_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop2_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop2_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Loop2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_Loop2_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_Loop2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_Loop2_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_Loop2_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_Loop2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_Loop2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_Loop2_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 6;
        let kIter: u8 = 0;
        let kSum: u8 = 3;
        let mut code: [u8; 42] = [
            kExprBlock as u8,
            kVoidCode,
            kExprLoop as u8,
            kVoidCode,
            kExprLocalGet as u8,
            kIter,
            kExprIf as u8,
            kVoidCode,
            kExprBlock as u8,
            kVoidCode,
            kExprLocalGet as u8,
            kSum,
            kExprLocalGet as u8,
            kIter,
            LoadStoreOpcodeOf(MachineType::Float32(), false) as u8,
            0,
            0,
            kExprF32Add as u8,
            kExprLocalSet as u8,
            kSum,
            kExprLocalGet as u8,
            kIter,
            kExprI32Const as u8,
            (4i32 & ((1 << 7) - 1)) as u8,
            kExprI32Sub as u8,
            kExprLocalSet as u8,
            kIter,
            kExprEnd as u8,
            kExprBr as u8,
            1,
            kExprEnd as u8,
            kExprEnd as u8,
            kExprI32Const as u8,
            (0i32 & ((1 << 7) - 1)) as u8,
            kExprLocalGet as u8,
            kSum,
            LoadStoreOpcodeOf(MachineType::Float32(), true) as u8,
            0,
            0,
            kExprLocalGet as u8,
            kIter,
            kExprEnd as u8,
        ];
        let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            (&raw mut code as *mut u8).add(2),
            (&raw mut code as *mut u8).add(rt::len(&raw const code)),
            std::ptr::null_mut::<bool>(),
        );
        let mut j: i32 = 0;
        while j < BitVector::length(assigned) {
            let expected = j == kIter as i32 || j == kSum as i32;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::Contains(assigned, j),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            176,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            j = j.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_Loop2_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_Loop2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_Loop2_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_Loop2_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_51e9_b51e9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Loop2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        155,
                    );
                    t_2.live()
                },
                GetTypeId_WasmLoopAssignmentAnalyzerTest(),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    155,
                ),
                SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                    155,
                ),
                __Cr_unique_ptr_51e9_b51e9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_Loop2_Test>>(
                        TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_Loop2_Test>::internal_new_2afee(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmLoopAssignmentAnalyzerTest_Loop2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_NestedLoop_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_NestedLoop_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedLoop_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedLoop_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedLoop_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedLoop_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedLoop_Test),
    pub Setup:
        unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_NestedLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_NestedLoop_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_NestedLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_NestedLoop_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_NestedLoop_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_NestedLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_NestedLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_NestedLoop_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        (*this).base.num_locals = 5;
        let mut code: [u8; 9] = [
            kExprLoop as u8,
            kVoidCode,
            kExprLoop as u8,
            kVoidCode,
            1,
            kExprLocalSet as u8,
            0,
            kExprEnd as u8,
            kExprEnd as u8,
        ];
        let mut outer_is_innermost = false;
        let outer_assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(rt::len(&raw const code)),
            &raw mut outer_is_innermost,
        );
        let mut j: i32 = 0;
        while j < BitVector::length(outer_assigned) {
            let expected = j == 0;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"outer_assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::Contains(outer_assigned, j),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            189,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            j = j.wrapping_add(1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(outer_is_innermost),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        191,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"outer_is_innermost".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut inner_is_innermost = false;
        let inner_assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            (&raw mut code as *mut u8).add(2),
            (&raw mut code as *mut u8).add(rt::len(&raw const code)),
            &raw mut inner_is_innermost,
        );
        let mut j: i32 = 0;
        while j < BitVector::length(inner_assigned) {
            let expected = j == 0;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"inner_assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::Contains(inner_assigned, j),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            198,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            j = j.wrapping_add(1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(inner_is_innermost),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_is_innermost".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_NestedLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_NestedLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_NestedLoop_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_NestedLoop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfbd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                180,
            ),
            unique_ptr_dfbd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_NestedLoop_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_NestedLoop_Test>::internal_new_81468(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_NestedLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Malformed_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_Malformed_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Malformed_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Malformed_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Malformed_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Malformed_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Malformed_Test),
    pub Setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_Malformed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_Malformed_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_Malformed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_Malformed_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_Malformed_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_Malformed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_Malformed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_Malformed_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [u8; 18] = [
            kExprLoop as u8,
            kVoidCode,
            kExprF32Neg as u8,
            kExprBrTable as u8,
            0x0E,
            b'h',
            b'e',
            b'l',
            b'l',
            b'o',
            b',',
            b' ',
            b'w',
            b'o',
            b'r',
            b'l',
            b'd',
            b'!',
        ];
        let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(rt::len(&raw const code)),
            std::ptr::null_mut::<bool>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<BitVector>(
                &raw mut gtest_ar,
                c"assigned".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const assigned,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_Malformed_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_Malformed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_Malformed_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_Malformed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9044);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Malformed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    203,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                203,
            ),
            unique_ptr_9044::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_Malformed_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_Malformed_Test>::internal_new_c02a6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_Malformed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test),
    pub Setup:
        unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [u8; 4] = [kExprLoop as u8, kVoidCode, 0xFF, kExprEnd as u8];
        let assigned = WasmLoopAssignmentAnalyzerTest::Analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(rt::len(&raw const code)),
            std::ptr::null_mut::<bool>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<BitVector>(
                &raw mut gtest_ar,
                c"assigned".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const assigned,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f02e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidOpcode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                211,
            ),
            unique_ptr_f02e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test>::internal_new_3f34d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_InvalidOpcode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_regress_642867_Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest_regress_642867_Test_vtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_regress_642867_Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_regress_642867_Test),
    pub SetUp: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_regress_642867_Test),
    pub TearDown: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_regress_642867_Test),
    pub TestBody: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_regress_642867_Test),
    pub Setup:
        unsafe fn(*mut WasmLoopAssignmentAnalyzerTest_regress_642867_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmLoopAssignmentAnalyzerTest_regress_642867_Test_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTest_regress_642867_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTest_regress_642867_Test_vtable {
        destroy: WasmLoopAssignmentAnalyzerTest_regress_642867_Test::dtor,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTest_regress_642867_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmLoopAssignmentAnalyzerTest_regress_642867_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmLoopAssignmentAnalyzerTest_regress_642867_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if WasmLoopAssignmentAnalyzerTest_regress_642867_Test_TestBody_code_guard.begin() {
            *WasmLoopAssignmentAnalyzerTest_regress_642867_Test_TestBody_code.start() = [
                kExprLoop as u8,
                kVoidCode,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                0xFA,
                0xFF,
                0xFF,
                0xFF,
                0x0F,
                kExprEnd as u8,
            ];
            WasmLoopAssignmentAnalyzerTest_regress_642867_Test_TestBody_code_guard.end();
        } // local index LEB128 0xFFFFFFFA
        // Just make sure that the analysis does not crash.
        WasmLoopAssignmentAnalyzerTest::Analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            WasmLoopAssignmentAnalyzerTest_regress_642867_Test_TestBody_code.p() as *const u8,
            (WasmLoopAssignmentAnalyzerTest_regress_642867_Test_TestBody_code.p() as *const u8)
                .add(rt::len(WasmLoopAssignmentAnalyzerTest_regress_642867_Test_TestBody_code.p())),
            std::ptr::null_mut::<bool>(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::ctor(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmLoopAssignmentAnalyzerTest_regress_642867_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmLoopAssignmentAnalyzerTest_regress_642867_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmLoopAssignmentAnalyzerTest_regress_642867_Test_test_info_() {
    *WasmLoopAssignmentAnalyzerTest_regress_642867_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_faf3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmLoopAssignmentAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"regress_642867".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            GetTypeId_WasmLoopAssignmentAnalyzerTest(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                217,
            ),
            unique_ptr_faf3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmLoopAssignmentAnalyzerTest_regress_642867_Test>>(
                    TestFactoryImpl::<WasmLoopAssignmentAnalyzerTest_regress_642867_Test>::internal_new_56d74(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTest_regress_642867_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::dtor(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

/// local index LEB128 0xFFFFFFFA
pub static WasmLoopAssignmentAnalyzerTest_regress_642867_Test_TestBody_code: rt::Late<[u8; 11]> = rt::Late::zeroed();

pub static WasmLoopAssignmentAnalyzerTest_regress_642867_Test_TestBody_code_guard: rt::StaticGuard =
    rt::StaticGuard::new();
