// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/source-position-table-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4811_f4811, make_unique_T_712, unique_ptr_0c6d, unique_ptr_7dfc, unique_ptr_b699, unique_ptr_c1d1,
};
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_SourcePositionTableTest;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
    pub zone_: Zone,
    pub builder_: SourcePositionTableBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_vtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTest),
    pub delete: unsafe fn(*mut SourcePositionTableTest),
    pub SetUp: unsafe fn(*mut SourcePositionTableTest),
    pub TearDown: unsafe fn(*mut SourcePositionTableTest),
    pub TestBody: unsafe fn(*mut SourcePositionTableTest),
    pub Setup: unsafe fn(*mut SourcePositionTableTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourcePositionTableTest_VTABLE: rt::Const<(rt::VTable<SourcePositionTableTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourcePositionTableTest_vtable {
            destroy: SourcePositionTableTest::dtor,
            delete: |p0| unsafe {
                SourcePositionTableTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SourcePositionTableTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const SourcePositionTableTest_VTABLE.0.0.slots as *const rt::Table;
        Zone::ctor(
            &raw mut (*this).zone_,
            Isolate::allocator(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            c"SourcePositionTableTest".as_ptr(),
        );
        SourcePositionTableBuilder::ctor(
            &raw mut (*this).builder_,
            &raw mut (*this).zone_,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const SourcePositionTableTest_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn toPos(this: *mut Self, offset: i32) -> SourcePosition {
        SourcePosition::new(offset, (offset % 10).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut SourcePositionTableBuilder { &raw mut (*this).builder_ }
}

/// Some random offsets, mostly at 'suspicious' bit boundaries.
pub static offsets: rt::Global<[i32; 22]> = rt::Global::new([
    0, 1, 2, 3, 4, 30, 31, 32, 33, 62, 63, 64, 65, 126, 127, 128, 129, 250, 1000, 9999, 12000, 31415926,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeStatement_Test {
    pub base: SourcePositionTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeStatement_Test_vtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTest_EncodeStatement_Test),
    pub delete: unsafe fn(*mut SourcePositionTableTest_EncodeStatement_Test),
    pub SetUp: unsafe fn(*mut SourcePositionTableTest_EncodeStatement_Test),
    pub TearDown: unsafe fn(*mut SourcePositionTableTest_EncodeStatement_Test),
    pub TestBody: unsafe fn(*mut SourcePositionTableTest_EncodeStatement_Test),
    pub Setup: unsafe fn(*mut SourcePositionTableTest_EncodeStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourcePositionTableTest_EncodeStatement_Test_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTest_EncodeStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTest_EncodeStatement_Test_vtable {
        destroy: SourcePositionTableTest_EncodeStatement_Test::dtor,
        delete: |p0| unsafe {
            SourcePositionTableTest_EncodeStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SourcePositionTableTest_EncodeStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SourcePositionTableTest_EncodeStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SourcePositionTableTest::ctor(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SourcePositionTableTest_EncodeStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(offsets.p()) {
            SourcePositionTableBuilder::AddPosition(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                *(offsets.p() as *mut i32).add(i) as usize,
                SourcePositionTableTest::toPos(this as *mut SourcePositionTableTest, *(offsets.p() as *mut i32).add(i)),
                true,
                true,
            );
            i = i.wrapping_add(1);
        }
        // To test correctness, we rely on the assertions in ToSourcePositionTable().
        // (Also below.)
        rt::check!(
            !SourcePositionTableBuilder::ToSourcePositionTable_Isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )
            )
            .base
            .is_null(),
            V8_Fatal,
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SourcePositionTableTest_EncodeStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SourcePositionTableTest_EncodeStatement_Test_test_info_() {
    *SourcePositionTableTest_EncodeStatement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b699);
        string::ctor_0(t_1.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EncodeStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTypeId_SourcePositionTableTest(),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_b699::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SourcePositionTableTest_EncodeStatement_Test>>(
                    TestFactoryImpl::<SourcePositionTableTest_EncodeStatement_Test>::internal_new_85f2d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTest_EncodeStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SourcePositionTableTest::dtor(this as *mut SourcePositionTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeStatementDuplicates_Test {
    pub base: SourcePositionTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeStatementDuplicates_Test_vtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTest_EncodeStatementDuplicates_Test),
    pub delete: unsafe fn(*mut SourcePositionTableTest_EncodeStatementDuplicates_Test),
    pub SetUp: unsafe fn(*mut SourcePositionTableTest_EncodeStatementDuplicates_Test),
    pub TearDown: unsafe fn(*mut SourcePositionTableTest_EncodeStatementDuplicates_Test),
    pub TestBody: unsafe fn(*mut SourcePositionTableTest_EncodeStatementDuplicates_Test),
    pub Setup: unsafe fn(
        *mut SourcePositionTableTest_EncodeStatementDuplicates_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourcePositionTableTest_EncodeStatementDuplicates_Test_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTest_EncodeStatementDuplicates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTest_EncodeStatementDuplicates_Test_vtable {
        destroy: SourcePositionTableTest_EncodeStatementDuplicates_Test::dtor,
        delete: |p0| unsafe {
            SourcePositionTableTest_EncodeStatementDuplicates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SourcePositionTableTest_EncodeStatementDuplicates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SourcePositionTableTest_EncodeStatementDuplicates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SourcePositionTableTest::ctor(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SourcePositionTableTest_EncodeStatementDuplicates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(offsets.p()) {
            SourcePositionTableBuilder::AddPosition(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                *(offsets.p() as *mut i32).add(i) as usize,
                SourcePositionTableTest::toPos(this as *mut SourcePositionTableTest, *(offsets.p() as *mut i32).add(i)),
                true,
                true,
            );
            SourcePositionTableBuilder::AddPosition(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                *(offsets.p() as *mut i32).add(i) as usize,
                SourcePositionTableTest::toPos(
                    this as *mut SourcePositionTableTest,
                    (*(offsets.p() as *mut i32).add(i)).wrapping_add(1),
                ),
                true,
                true,
            );
            i = i.wrapping_add(1);
        }
        // To test correctness, we rely on the assertions in ToSourcePositionTable().
        // (Also below.)
        rt::check!(
            !SourcePositionTableBuilder::ToSourcePositionTable_Isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )
            )
            .base
            .is_null(),
            V8_Fatal,
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SourcePositionTableTest_EncodeStatementDuplicates_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SourcePositionTableTest_EncodeStatementDuplicates_Test_test_info_() {
    *SourcePositionTableTest_EncodeStatementDuplicates_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c6d);
        string::ctor_0(t_1.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EncodeStatementDuplicates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            GetTypeId_SourcePositionTableTest(),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_0c6d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SourcePositionTableTest_EncodeStatementDuplicates_Test>>(
                    TestFactoryImpl::<SourcePositionTableTest_EncodeStatementDuplicates_Test>::internal_new_33f7a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTest_EncodeStatementDuplicates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SourcePositionTableTest::dtor(this as *mut SourcePositionTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeExpression_Test {
    pub base: SourcePositionTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeExpression_Test_vtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTest_EncodeExpression_Test),
    pub delete: unsafe fn(*mut SourcePositionTableTest_EncodeExpression_Test),
    pub SetUp: unsafe fn(*mut SourcePositionTableTest_EncodeExpression_Test),
    pub TearDown: unsafe fn(*mut SourcePositionTableTest_EncodeExpression_Test),
    pub TestBody: unsafe fn(*mut SourcePositionTableTest_EncodeExpression_Test),
    pub Setup: unsafe fn(*mut SourcePositionTableTest_EncodeExpression_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourcePositionTableTest_EncodeExpression_Test_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTest_EncodeExpression_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTest_EncodeExpression_Test_vtable {
        destroy: SourcePositionTableTest_EncodeExpression_Test::dtor,
        delete: |p0| unsafe {
            SourcePositionTableTest_EncodeExpression_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SourcePositionTableTest_EncodeExpression_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SourcePositionTableTest_EncodeExpression_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SourcePositionTableTest::ctor(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SourcePositionTableTest_EncodeExpression_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(offsets.p()) {
            SourcePositionTableBuilder::AddPosition(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                *(offsets.p() as *mut i32).add(i) as usize,
                SourcePositionTableTest::toPos(this as *mut SourcePositionTableTest, *(offsets.p() as *mut i32).add(i)),
                false,
                true,
            );
            i = i.wrapping_add(1);
        }
        rt::check!(
            !SourcePositionTableBuilder::ToSourcePositionTable_Isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )
            )
            .base
            .is_null(),
            V8_Fatal,
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SourcePositionTableTest_EncodeExpression_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SourcePositionTableTest_EncodeExpression_Test_test_info_() {
    *SourcePositionTableTest_EncodeExpression_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1d1);
        string::ctor_0(t_1.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EncodeExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_SourcePositionTableTest(),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_c1d1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SourcePositionTableTest_EncodeExpression_Test>>(
                    TestFactoryImpl::<SourcePositionTableTest_EncodeExpression_Test>::internal_new_50b4d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTest_EncodeExpression_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SourcePositionTableTest::dtor(this as *mut SourcePositionTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeAscendingPositive_Test {
    pub base: SourcePositionTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeAscendingPositive_Test_vtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingPositive_Test),
    pub delete: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingPositive_Test),
    pub SetUp: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingPositive_Test),
    pub TearDown: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingPositive_Test),
    pub TestBody: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingPositive_Test),
    pub Setup:
        unsafe fn(*mut SourcePositionTableTest_EncodeAscendingPositive_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourcePositionTableTest_EncodeAscendingPositive_Test_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTest_EncodeAscendingPositive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTest_EncodeAscendingPositive_Test_vtable {
        destroy: SourcePositionTableTest_EncodeAscendingPositive_Test::dtor,
        delete: |p0| unsafe {
            SourcePositionTableTest_EncodeAscendingPositive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SourcePositionTableTest_EncodeAscendingPositive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SourcePositionTableTest_EncodeAscendingPositive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SourcePositionTableTest::ctor(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SourcePositionTableTest_EncodeAscendingPositive_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut code_offset: i32 = 0;
        let mut source_position: i32 = 0;
        let mut i: usize = 0;
        while i < rt::len(offsets.p()) {
            code_offset = code_offset.wrapping_add(*(offsets.p() as *mut i32).add(i));
            source_position = source_position.wrapping_add(*(offsets.p() as *mut i32).add(i));
            if i % 2 != 0 {
                SourcePositionTableBuilder::AddPosition(
                    SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                    code_offset as usize,
                    SourcePositionTableTest::toPos(this as *mut SourcePositionTableTest, source_position),
                    true,
                    true,
                );
            } else {
                SourcePositionTableBuilder::AddPosition(
                    SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                    code_offset as usize,
                    SourcePositionTableTest::toPos(this as *mut SourcePositionTableTest, source_position),
                    false,
                    true,
                );
            }
            i = i.wrapping_add(1);
        }
        rt::check!(
            !SourcePositionTableBuilder::ToSourcePositionTable_Isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )
            )
            .base
            .is_null(),
            V8_Fatal,
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SourcePositionTableTest_EncodeAscendingPositive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SourcePositionTableTest_EncodeAscendingPositive_Test_test_info_() {
    *SourcePositionTableTest_EncodeAscendingPositive_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7dfc);
        string::ctor_0(t_1.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EncodeAscendingPositive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_SourcePositionTableTest(),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_7dfc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SourcePositionTableTest_EncodeAscendingPositive_Test>>(
                    TestFactoryImpl::<SourcePositionTableTest_EncodeAscendingPositive_Test>::internal_new_49384(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTest_EncodeAscendingPositive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SourcePositionTableTest::dtor(this as *mut SourcePositionTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeAscendingNegative_Test {
    pub base: SourcePositionTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest_EncodeAscendingNegative_Test_vtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingNegative_Test),
    pub delete: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingNegative_Test),
    pub SetUp: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingNegative_Test),
    pub TearDown: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingNegative_Test),
    pub TestBody: unsafe fn(*mut SourcePositionTableTest_EncodeAscendingNegative_Test),
    pub Setup:
        unsafe fn(*mut SourcePositionTableTest_EncodeAscendingNegative_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourcePositionTableTest_EncodeAscendingNegative_Test_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTest_EncodeAscendingNegative_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTest_EncodeAscendingNegative_Test_vtable {
        destroy: SourcePositionTableTest_EncodeAscendingNegative_Test::dtor,
        delete: |p0| unsafe {
            SourcePositionTableTest_EncodeAscendingNegative_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SourcePositionTableTest_EncodeAscendingNegative_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SourcePositionTableTest_EncodeAscendingNegative_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SourcePositionTableTest::ctor(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SourcePositionTableTest_EncodeAscendingNegative_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut code_offset: i32 = 0;
        // Start with a big source position, then decrement it.
        let mut source_position: i32 = 1 << 26;
        let mut i: usize = 0;
        while i < rt::len(offsets.p()) {
            code_offset = code_offset.wrapping_add(*(offsets.p() as *mut i32).add(i));
            source_position = source_position.wrapping_sub(*(offsets.p() as *mut i32).add(i));
            if i % 2 != 0 {
                SourcePositionTableBuilder::AddPosition(
                    SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                    code_offset as usize,
                    SourcePositionTableTest::toPos(this as *mut SourcePositionTableTest, source_position),
                    true,
                    true,
                );
            } else {
                SourcePositionTableBuilder::AddPosition(
                    SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                    code_offset as usize,
                    SourcePositionTableTest::toPos(this as *mut SourcePositionTableTest, source_position),
                    false,
                    true,
                );
            }
            i = i.wrapping_add(1);
        }
        rt::check!(
            !SourcePositionTableBuilder::ToSourcePositionTable_Isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )
            )
            .base
            .is_null(),
            V8_Fatal,
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SourcePositionTableTest_EncodeAscendingNegative_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SourcePositionTableTest_EncodeAscendingNegative_Test_test_info_() {
    *SourcePositionTableTest_EncodeAscendingNegative_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4811_f4811);
        string::ctor_0(t_1.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EncodeAscendingNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_SourcePositionTableTest(),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                78,
            ),
            __Cr_unique_ptr_4811_f4811::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SourcePositionTableTest_EncodeAscendingNegative_Test>>(
                    TestFactoryImpl::<SourcePositionTableTest_EncodeAscendingNegative_Test>::internal_new_88102(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTest_EncodeAscendingNegative_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SourcePositionTableTest::dtor(this as *mut SourcePositionTableTest); }
}
