// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/source-position-table-unittest.cc

use crate::lib::memory::{
    UniquePtrSourcePositionTableTestEncodeAscendingNegativeTest,
    UniquePtrSourcePositionTableTestEncodeAscendingPositiveTest, UniquePtrSourcePositionTableTestEncodeExpressionTest,
    UniquePtrSourcePositionTableTestEncodeStatementDuplicatesTest, UniquePtrSourcePositionTableTestEncodeStatementTest,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::check;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_source_position_table_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    pub zone: Zone,
    pub builder: SourcePositionTableBuilder,
}

impl SourcePositionTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const SOURCE_POSITION_TABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        Zone::construct(
            &raw mut (*this).zone,
            Isolate::allocator(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )),
            c"SourcePositionTableTest".as_ptr(),
        );
        SourcePositionTableBuilder::construct(
            &raw mut (*this).builder,
            &raw mut (*this).zone,
            RecordingMode::RECORD_SOURCE_POSITIONS,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const SOURCE_POSITION_TABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn to_pos(this: *mut Self, offset: i32) -> SourcePosition {
        SourcePosition::new(offset, offset % 10 - 1)
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut SourcePositionTableBuilder { &raw mut (*this).builder }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestVtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTest),
    pub delete: unsafe fn(*mut SourcePositionTableTest),
    pub set_up: unsafe fn(*mut SourcePositionTableTest),
    pub tear_down: unsafe fn(*mut SourcePositionTableTest),
    pub test_body: unsafe fn(*mut SourcePositionTableTest),
    pub setup: unsafe fn(*mut SourcePositionTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_POSITION_TABLE_TEST_VTABLE: rt::Const<(rt::VTable<SourcePositionTableTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourcePositionTableTestVtable {
            destroy: SourcePositionTableTest::destroy,
            delete: |p0| unsafe {
                SourcePositionTableTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Some random offsets, mostly at 'suspicious' bit boundaries.
pub static OFFSETS: rt::Global<[i32; 22]> = rt::Global::new([
    0, 1, 2, 3, 4, 30, 31, 32, 33, 62, 63, 64, 65, 126, 127, 128, 129, 250, 1000, 9999, 12000, 31415926,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeStatementTest {
    pub base: SourcePositionTableTest,
}

impl SourcePositionTableTestEncodeStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            SourcePositionTableBuilder::add_position(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                *(OFFSETS.p() as *mut i32).add(i) as usize,
                SourcePositionTableTest::to_pos(
                    this as *mut SourcePositionTableTest,
                    *(OFFSETS.p() as *mut i32).add(i),
                ),
                true,
                true,
            );
            i += 1;
        }
        // To test correctness, we rely on the assertions in ToSourcePositionTable().
        // (Also below.)
        check!(
            !SourcePositionTableBuilder::to_source_position_table_isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )
            .base
            .is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSourcePositionTableTestEncodeStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EncodeStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_source_position_table_test(),
            SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrSourcePositionTableTestEncodeStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SourcePositionTableTestEncodeStatementTest>>(TestFactoryImplVtable::<SourcePositionTableTestEncodeStatementTest>::new_source_position_table_test_encode_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTestEncodeStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SourcePositionTableTest::construct(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SourcePositionTableTest::destroy(this as *mut SourcePositionTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeStatementTestVtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTestEncodeStatementTest),
    pub delete: unsafe fn(*mut SourcePositionTableTestEncodeStatementTest),
    pub set_up: unsafe fn(*mut SourcePositionTableTestEncodeStatementTest),
    pub tear_down: unsafe fn(*mut SourcePositionTableTestEncodeStatementTest),
    pub test_body: unsafe fn(*mut SourcePositionTableTestEncodeStatementTest),
    pub setup: unsafe fn(*mut SourcePositionTableTestEncodeStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTestEncodeStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTestEncodeStatementTestVtable {
        destroy: SourcePositionTableTestEncodeStatementTest::destroy,
        delete: |p0| unsafe {
            SourcePositionTableTestEncodeStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SourcePositionTableTestEncodeStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeStatementDuplicatesTest {
    pub base: SourcePositionTableTest,
}

impl SourcePositionTableTestEncodeStatementDuplicatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            SourcePositionTableBuilder::add_position(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                *(OFFSETS.p() as *mut i32).add(i) as usize,
                SourcePositionTableTest::to_pos(
                    this as *mut SourcePositionTableTest,
                    *(OFFSETS.p() as *mut i32).add(i),
                ),
                true,
                true,
            );
            SourcePositionTableBuilder::add_position(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                *(OFFSETS.p() as *mut i32).add(i) as usize,
                SourcePositionTableTest::to_pos(
                    this as *mut SourcePositionTableTest,
                    (*(OFFSETS.p() as *mut i32).add(i)).wrapping_add(1),
                ),
                true,
                true,
            );
            i += 1;
        }
        // To test correctness, we rely on the assertions in ToSourcePositionTable().
        // (Also below.)
        check!(
            !SourcePositionTableBuilder::to_source_position_table_isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )
            .base
            .is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_DUPLICATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_source_position_table_test_encode_statement_duplicates_test_test_info() {
    *SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_DUPLICATES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSourcePositionTableTestEncodeStatementDuplicatesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EncodeStatementDuplicates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_source_position_table_test(),
            SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrSourcePositionTableTestEncodeStatementDuplicatesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SourcePositionTableTestEncodeStatementDuplicatesTest>>(TestFactoryImplVtable::<SourcePositionTableTestEncodeStatementDuplicatesTest>::new_source_position_table_test_encode_statement_duplicates_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTestEncodeStatementDuplicatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SourcePositionTableTest::construct(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_DUPLICATES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SourcePositionTableTest::destroy(this as *mut SourcePositionTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeStatementDuplicatesTestVtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTestEncodeStatementDuplicatesTest),
    pub delete: unsafe fn(*mut SourcePositionTableTestEncodeStatementDuplicatesTest),
    pub set_up: unsafe fn(*mut SourcePositionTableTestEncodeStatementDuplicatesTest),
    pub tear_down: unsafe fn(*mut SourcePositionTableTestEncodeStatementDuplicatesTest),
    pub test_body: unsafe fn(*mut SourcePositionTableTestEncodeStatementDuplicatesTest),
    pub setup:
        unsafe fn(*mut SourcePositionTableTestEncodeStatementDuplicatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_DUPLICATES_TEST_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTestEncodeStatementDuplicatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTestEncodeStatementDuplicatesTestVtable {
        destroy: SourcePositionTableTestEncodeStatementDuplicatesTest::destroy,
        delete: |p0| unsafe {
            SourcePositionTableTestEncodeStatementDuplicatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SourcePositionTableTestEncodeStatementDuplicatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeExpressionTest {
    pub base: SourcePositionTableTest,
}

impl SourcePositionTableTestEncodeExpressionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            SourcePositionTableBuilder::add_position(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                *(OFFSETS.p() as *mut i32).add(i) as usize,
                SourcePositionTableTest::to_pos(
                    this as *mut SourcePositionTableTest,
                    *(OFFSETS.p() as *mut i32).add(i),
                ),
                false,
                true,
            );
            i += 1;
        }
        check!(
            !SourcePositionTableBuilder::to_source_position_table_isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )
            .base
            .is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_EXPRESSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_source_position_table_test_encode_expression_test_test_info() {
    *SOURCE_POSITION_TABLE_TEST_ENCODE_EXPRESSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSourcePositionTableTestEncodeExpressionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EncodeExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_source_position_table_test(),
            SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrSourcePositionTableTestEncodeExpressionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SourcePositionTableTestEncodeExpressionTest>>(TestFactoryImplVtable::<SourcePositionTableTestEncodeExpressionTest>::new_source_position_table_test_encode_expression_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTestEncodeExpressionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SourcePositionTableTest::construct(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SOURCE_POSITION_TABLE_TEST_ENCODE_EXPRESSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SourcePositionTableTest::destroy(this as *mut SourcePositionTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeExpressionTestVtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTestEncodeExpressionTest),
    pub delete: unsafe fn(*mut SourcePositionTableTestEncodeExpressionTest),
    pub set_up: unsafe fn(*mut SourcePositionTableTestEncodeExpressionTest),
    pub tear_down: unsafe fn(*mut SourcePositionTableTestEncodeExpressionTest),
    pub test_body: unsafe fn(*mut SourcePositionTableTestEncodeExpressionTest),
    pub setup: unsafe fn(*mut SourcePositionTableTestEncodeExpressionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_EXPRESSION_TEST_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTestEncodeExpressionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTestEncodeExpressionTestVtable {
        destroy: SourcePositionTableTestEncodeExpressionTest::destroy,
        delete: |p0| unsafe {
            SourcePositionTableTestEncodeExpressionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SourcePositionTableTestEncodeExpressionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeAscendingPositiveTest {
    pub base: SourcePositionTableTest,
}

impl SourcePositionTableTestEncodeAscendingPositiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code_offset: i32 = 0;
        let mut source_position: i32 = 0;
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            code_offset = code_offset.wrapping_add(*(OFFSETS.p() as *mut i32).add(i));
            source_position = source_position.wrapping_add(*(OFFSETS.p() as *mut i32).add(i));
            if i % 2 != 0 {
                SourcePositionTableBuilder::add_position(
                    SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                    code_offset as usize,
                    SourcePositionTableTest::to_pos(this as *mut SourcePositionTableTest, source_position),
                    true,
                    true,
                );
            } else {
                SourcePositionTableBuilder::add_position(
                    SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                    code_offset as usize,
                    SourcePositionTableTest::to_pos(this as *mut SourcePositionTableTest, source_position),
                    false,
                    true,
                );
            }
            i += 1;
        }
        check!(
            !SourcePositionTableBuilder::to_source_position_table_isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )
            .base
            .is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_POSITIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_source_position_table_test_encode_ascending_positive_test_test_info() {
    *SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_POSITIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSourcePositionTableTestEncodeAscendingPositiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EncodeAscendingPositive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_source_position_table_test(),
            SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrSourcePositionTableTestEncodeAscendingPositiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SourcePositionTableTestEncodeAscendingPositiveTest>>(TestFactoryImplVtable::<SourcePositionTableTestEncodeAscendingPositiveTest>::new_source_position_table_test_encode_ascending_positive_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTestEncodeAscendingPositiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SourcePositionTableTest::construct(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_POSITIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SourcePositionTableTest::destroy(this as *mut SourcePositionTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeAscendingPositiveTestVtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTestEncodeAscendingPositiveTest),
    pub delete: unsafe fn(*mut SourcePositionTableTestEncodeAscendingPositiveTest),
    pub set_up: unsafe fn(*mut SourcePositionTableTestEncodeAscendingPositiveTest),
    pub tear_down: unsafe fn(*mut SourcePositionTableTestEncodeAscendingPositiveTest),
    pub test_body: unsafe fn(*mut SourcePositionTableTestEncodeAscendingPositiveTest),
    pub setup: unsafe fn(*mut SourcePositionTableTestEncodeAscendingPositiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_POSITIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTestEncodeAscendingPositiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTestEncodeAscendingPositiveTestVtable {
        destroy: SourcePositionTableTestEncodeAscendingPositiveTest::destroy,
        delete: |p0| unsafe {
            SourcePositionTableTestEncodeAscendingPositiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SourcePositionTableTestEncodeAscendingPositiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeAscendingNegativeTest {
    pub base: SourcePositionTableTest,
}

impl SourcePositionTableTestEncodeAscendingNegativeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code_offset: i32 = 0;
        // Start with a big source position, then decrement it.
        let mut source_position: i32 = 1 << 26;
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            code_offset = code_offset.wrapping_add(*(OFFSETS.p() as *mut i32).add(i));
            source_position = source_position.wrapping_sub(*(OFFSETS.p() as *mut i32).add(i));
            if i % 2 != 0 {
                SourcePositionTableBuilder::add_position(
                    SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                    code_offset as usize,
                    SourcePositionTableTest::to_pos(this as *mut SourcePositionTableTest, source_position),
                    true,
                    true,
                );
            } else {
                SourcePositionTableBuilder::add_position(
                    SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                    code_offset as usize,
                    SourcePositionTableTest::to_pos(this as *mut SourcePositionTableTest, source_position),
                    false,
                    true,
                );
            }
            i += 1;
        }
        check!(
            !SourcePositionTableBuilder::to_source_position_table_isolate(
                SourcePositionTableTest::builder(this as *mut SourcePositionTableTest),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )
            .base
            .is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_NEGATIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_source_position_table_test_encode_ascending_negative_test_test_info() {
    *SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_NEGATIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSourcePositionTableTestEncodeAscendingNegativeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SourcePositionTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EncodeAscendingNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_source_position_table_test(),
            SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/source-position-table-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrSourcePositionTableTestEncodeAscendingNegativeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SourcePositionTableTestEncodeAscendingNegativeTest>>(TestFactoryImplVtable::<SourcePositionTableTestEncodeAscendingNegativeTest>::new_source_position_table_test_encode_ascending_negative_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourcePositionTableTestEncodeAscendingNegativeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SourcePositionTableTest::construct(this as *mut SourcePositionTableTest);
        *(this as *mut *const rt::Table) =
            &raw const SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_NEGATIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SourcePositionTableTest::destroy(this as *mut SourcePositionTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeAscendingNegativeTestVtable {
    pub destroy: unsafe fn(*mut SourcePositionTableTestEncodeAscendingNegativeTest),
    pub delete: unsafe fn(*mut SourcePositionTableTestEncodeAscendingNegativeTest),
    pub set_up: unsafe fn(*mut SourcePositionTableTestEncodeAscendingNegativeTest),
    pub tear_down: unsafe fn(*mut SourcePositionTableTestEncodeAscendingNegativeTest),
    pub test_body: unsafe fn(*mut SourcePositionTableTestEncodeAscendingNegativeTest),
    pub setup: unsafe fn(*mut SourcePositionTableTestEncodeAscendingNegativeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_NEGATIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTableTestEncodeAscendingNegativeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourcePositionTableTestEncodeAscendingNegativeTestVtable {
        destroy: SourcePositionTableTestEncodeAscendingNegativeTest::destroy,
        delete: |p0| unsafe {
            SourcePositionTableTestEncodeAscendingNegativeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SourcePositionTableTestEncodeAscendingNegativeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
