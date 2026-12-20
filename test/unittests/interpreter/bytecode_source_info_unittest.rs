// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-source-info-unittest.cc

use crate::lib::memory::{UniquePtrBytecodeSourceInfoOperationsTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_eq_4};
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeSourceInfoOperationsTest {
    pub base: Test,
}

impl BytecodeSourceInfoOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut x = BytecodeSourceInfo::with_source_position(0, true, true);
        check_eq!(BytecodeSourceInfo::source_position(&raw const x), 0, c"x.source_position() == 0");
        check_eq_4!(BytecodeSourceInfo::is_statement(&raw const x), true, c"x.is_statement() == true");
        check_eq_4!(BytecodeSourceInfo::is_valid(&raw const x), true, c"x.is_valid() == true");
        BytecodeSourceInfo::set_invalid(&raw mut x);
        check_eq_4!(BytecodeSourceInfo::is_statement(&raw const x), false, c"x.is_statement() == false");
        check_eq_4!(BytecodeSourceInfo::is_valid(&raw const x), false, c"x.is_valid() == false");
        BytecodeSourceInfo::make_statement_position(&raw mut x, 1, true);
        let mut y = BytecodeSourceInfo::with_source_position(1, true, true);
        check!(BytecodeSourceInfo::eq(&raw const x, &raw const y), c"x == y");
        check!(!BytecodeSourceInfo::ne(&raw const x, &raw const y), c"!(x != y)");
        BytecodeSourceInfo::set_invalid(&raw mut x);
        check!(!BytecodeSourceInfo::eq(&raw const x, &raw const y), c"!(x == y)");
        check!(BytecodeSourceInfo::ne(&raw const x, &raw const y), c"x != y");
        BytecodeSourceInfo::make_statement_position(&raw mut y, 1, true);
        check_eq!(BytecodeSourceInfo::source_position(&raw const y), 1, c"y.source_position() == 1");
        check_eq_4!(BytecodeSourceInfo::is_statement(&raw const y), true, c"y.is_statement() == true");
        BytecodeSourceInfo::make_statement_position(&raw mut y, 2, true);
        check_eq!(BytecodeSourceInfo::source_position(&raw const y), 2, c"y.source_position() == 2");
        check_eq_4!(BytecodeSourceInfo::is_statement(&raw const y), true, c"y.is_statement() == true");
        BytecodeSourceInfo::set_invalid(&raw mut y);
        BytecodeSourceInfo::make_expression_position(&raw mut y, 3);
        check_eq!(BytecodeSourceInfo::source_position(&raw const y), 3, c"y.source_position() == 3");
        check_eq_4!(BytecodeSourceInfo::is_statement(&raw const y), false, c"y.is_statement() == false");
        BytecodeSourceInfo::make_statement_position(&raw mut y, 3, true);
        check_eq!(BytecodeSourceInfo::source_position(&raw const y), 3, c"y.source_position() == 3");
        check_eq_4!(BytecodeSourceInfo::is_statement(&raw const y), true, c"y.is_statement() == true");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BytecodeSourceInfo".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Operations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/bytecode-source-info-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                14,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-source-info-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-source-info-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrBytecodeSourceInfoOperationsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BytecodeSourceInfoOperationsTest>,
                    UniquePtrBytecodeSourceInfoOperationsTest,
                >(
                    TestFactoryImpl::<BytecodeSourceInfoOperationsTest>::new_bytecode_source_info_operations_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeSourceInfoOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(BYTECODE_SOURCE_INFO_OPERATIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeSourceInfoOperationsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeSourceInfoOperationsTest),
    pub delete: unsafe fn(*mut BytecodeSourceInfoOperationsTest),
    pub set_up: unsafe fn(*mut BytecodeSourceInfoOperationsTest),
    pub tear_down: unsafe fn(*mut BytecodeSourceInfoOperationsTest),
    pub test_body: unsafe fn(*mut BytecodeSourceInfoOperationsTest),
    pub setup: unsafe fn(*mut BytecodeSourceInfoOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_SOURCE_INFO_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeSourceInfoOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeSourceInfoOperationsTestVtable {
        destroy: BytecodeSourceInfoOperationsTest::destroy,
        delete: |p0| unsafe {
            BytecodeSourceInfoOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeSourceInfoOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
