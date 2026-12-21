// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/source-position-table-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrSourcePositionTableTestEncodeAscendingNegativeTest,
    UniquePtrSourcePositionTableTestEncodeAscendingPositiveTest, UniquePtrSourcePositionTableTestEncodeExpressionTest,
    UniquePtrSourcePositionTableTestEncodeStatementDuplicatesTest, UniquePtrSourcePositionTableTestEncodeStatementTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_source_position_table_test;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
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
pub struct SourcePositionTableTest {
    pub base: InternalTestWithIsolate,
    pub zone: Zone,
    pub builder: SourcePositionTableBuilder,
}

rt::derives!(SourcePositionTableTest, base: InternalTestWithIsolate);

impl SourcePositionTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SOURCE_POSITION_TABLE_TEST_VTABLE));
        self.zone.construct(self.isolate().allocator(), c"SourcePositionTableTest".p());
        self.builder.construct(self.zone.p(), RecordingMode::RECORD_SOURCE_POSITIONS);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SOURCE_POSITION_TABLE_TEST_VTABLE));
        self.zone.destroy();
        InternalTestWithIsolate::destroy(self);
    }

    #[inline]
    pub unsafe fn to_pos(&self, offset: i32) -> SourcePosition { SourcePosition::new(offset, offset % 10 - 1) }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<SourcePositionTableBuilder> { self.builder.p() }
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
        type_info: ptr::null(),
        slots: SourcePositionTableTestVtable {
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

/// Some random offsets, mostly at 'suspicious' bit boundaries.
pub static OFFSETS: rt::Global<[i32; 22]> = rt::Global::new([
    0, 1, 2, 3, 4, 30, 31, 32, 33, 62, 63, 64, 65, 126, 127, 128, 129, 250, 1000, 9999, 12000, 31415926,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeStatementTest {
    pub base: SourcePositionTableTest,
}

rt::derives!(SourcePositionTableTestEncodeStatementTest, base: SourcePositionTableTest);

impl SourcePositionTableTestEncodeStatementTest {
    pub unsafe fn test_body(&self) {
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            self.builder().add_position(
                *OFFSETS.p().cast::<i32>().add(i) as usize,
                self.to_pos(*OFFSETS.p().cast::<i32>().add(i)),
                true,
                true,
            );
            i += 1;
        }
        // To test correctness, we rely on the assertions in ToSourcePositionTable().
        // (Also below.)
        check!(
            !self.builder().to_source_position_table_isolate(self.isolate()).base.is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SourcePositionTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"EncodeStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 34)).0), get_type_id_source_position_table_test(), SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 34), SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 34), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSourcePositionTableTestEncodeStatementTest>(TestFactoryImpl::<SourcePositionTableTestEncodeStatementTest>::new_source_position_table_test_encode_statement_test())).0).release().cast())
    };
}

impl SourcePositionTableTestEncodeStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SourcePositionTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SourcePositionTableTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SourcePositionTableTestEncodeStatementTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeStatementDuplicatesTest {
    pub base: SourcePositionTableTest,
}

rt::derives!(SourcePositionTableTestEncodeStatementDuplicatesTest, base: SourcePositionTableTest);

impl SourcePositionTableTestEncodeStatementDuplicatesTest {
    pub unsafe fn test_body(&self) {
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            self.builder().add_position(
                *OFFSETS.p().cast::<i32>().add(i) as usize,
                self.to_pos(*OFFSETS.p().cast::<i32>().add(i)),
                true,
                true,
            );
            self.builder().add_position(
                *OFFSETS.p().cast::<i32>().add(i) as usize,
                self.to_pos((*OFFSETS.p().cast::<i32>().add(i)).wrapping_add(1)),
                true,
                true,
            );
            i += 1;
        }
        // To test correctness, we rely on the assertions in ToSourcePositionTable().
        // (Also below.)
        check!(
            !self.builder().to_source_position_table_isolate(self.isolate()).base.is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_DUPLICATES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_source_position_table_test_encode_statement_duplicates_test_test_info() {
    *SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_DUPLICATES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SourcePositionTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"EncodeStatementDuplicates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 44)).0), get_type_id_source_position_table_test(), SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 44), SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 44), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSourcePositionTableTestEncodeStatementDuplicatesTest>(TestFactoryImpl::<SourcePositionTableTestEncodeStatementDuplicatesTest>::new_source_position_table_test_encode_statement_duplicates_test())).0).release().cast())
    };
}

impl SourcePositionTableTestEncodeStatementDuplicatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SourcePositionTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SOURCE_POSITION_TABLE_TEST_ENCODE_STATEMENT_DUPLICATES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SourcePositionTableTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SourcePositionTableTestEncodeStatementDuplicatesTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeExpressionTest {
    pub base: SourcePositionTableTest,
}

rt::derives!(SourcePositionTableTestEncodeExpressionTest, base: SourcePositionTableTest);

impl SourcePositionTableTestEncodeExpressionTest {
    pub unsafe fn test_body(&self) {
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            self.builder().add_position(
                *OFFSETS.p().cast::<i32>().add(i) as usize,
                self.to_pos(*OFFSETS.p().cast::<i32>().add(i)),
                false,
                true,
            );
            i += 1;
        }
        check!(
            !self.builder().to_source_position_table_isolate(self.isolate()).base.is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_EXPRESSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_source_position_table_test_encode_expression_test_test_info() {
    *SOURCE_POSITION_TABLE_TEST_ENCODE_EXPRESSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SourcePositionTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"EncodeExpression".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_source_position_table_test(), SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 55), SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSourcePositionTableTestEncodeExpressionTest>(TestFactoryImpl::<SourcePositionTableTestEncodeExpressionTest>::new_source_position_table_test_encode_expression_test())).0).release().cast())
    };
}

impl SourcePositionTableTestEncodeExpressionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SourcePositionTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SOURCE_POSITION_TABLE_TEST_ENCODE_EXPRESSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SourcePositionTableTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SourcePositionTableTestEncodeExpressionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeAscendingPositiveTest {
    pub base: SourcePositionTableTest,
}

rt::derives!(SourcePositionTableTestEncodeAscendingPositiveTest, base: SourcePositionTableTest);

impl SourcePositionTableTestEncodeAscendingPositiveTest {
    pub unsafe fn test_body(&self) {
        let mut code_offset: i32 = 0;
        let mut source_position: i32 = 0;
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            code_offset = code_offset.wrapping_add(*OFFSETS.p().cast::<i32>().add(i));
            source_position = source_position.wrapping_add(*OFFSETS.p().cast::<i32>().add(i));
            if i % 2 != 0 {
                self.builder().add_position(code_offset as usize, self.to_pos(source_position), true, true);
            } else {
                self.builder().add_position(code_offset as usize, self.to_pos(source_position), false, true);
            }
            i += 1;
        }
        check!(
            !self.builder().to_source_position_table_isolate(self.isolate()).base.is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_POSITIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_source_position_table_test_encode_ascending_positive_test_test_info() {
    *SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_POSITIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SourcePositionTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"EncodeAscendingPositive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_source_position_table_test(), SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 62), SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSourcePositionTableTestEncodeAscendingPositiveTest>(TestFactoryImpl::<SourcePositionTableTestEncodeAscendingPositiveTest>::new_source_position_table_test_encode_ascending_positive_test())).0).release().cast())
    };
}

impl SourcePositionTableTestEncodeAscendingPositiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SourcePositionTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_POSITIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SourcePositionTableTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SourcePositionTableTestEncodeAscendingPositiveTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableTestEncodeAscendingNegativeTest {
    pub base: SourcePositionTableTest,
}

rt::derives!(SourcePositionTableTestEncodeAscendingNegativeTest, base: SourcePositionTableTest);

impl SourcePositionTableTestEncodeAscendingNegativeTest {
    pub unsafe fn test_body(&self) {
        let mut code_offset: i32 = 0;
        // Start with a big source position, then decrement it.
        let mut source_position: i32 = 1 << 26;
        let mut i: usize = 0;
        while i < rt::len(OFFSETS.p()) {
            code_offset = code_offset.wrapping_add(*OFFSETS.p().cast::<i32>().add(i));
            source_position = source_position.wrapping_sub(*OFFSETS.p().cast::<i32>().add(i));
            if i % 2 != 0 {
                self.builder().add_position(code_offset as usize, self.to_pos(source_position), true, true);
            } else {
                self.builder().add_position(code_offset as usize, self.to_pos(source_position), false, true);
            }
            i += 1;
        }
        check!(
            !self.builder().to_source_position_table_isolate(self.isolate()).base.is_null(),
            c"!builder()->ToSourcePositionTable(isolate()).is_null()"
        );
    }
}

pub static SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_NEGATIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_source_position_table_test_encode_ascending_negative_test_test_info() {
    *SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_NEGATIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SourcePositionTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"EncodeAscendingNegative".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_source_position_table_test(), SuiteApiResolver::<SourcePositionTableTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 78), SuiteApiResolver::<SourcePositionTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/source-position-table-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSourcePositionTableTestEncodeAscendingNegativeTest>(TestFactoryImpl::<SourcePositionTableTestEncodeAscendingNegativeTest>::new_source_position_table_test_encode_ascending_negative_test())).0).release().cast())
    };
}

impl SourcePositionTableTestEncodeAscendingNegativeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SourcePositionTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SOURCE_POSITION_TABLE_TEST_ENCODE_ASCENDING_NEGATIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SourcePositionTableTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SourcePositionTableTestEncodeAscendingNegativeTestVtable {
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
