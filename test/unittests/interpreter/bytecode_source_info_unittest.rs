// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-source-info-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrBytecodeSourceInfoOperationsTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq};
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeSourceInfoOperationsTest {
    pub base: Test,
}

rt::derives!(BytecodeSourceInfoOperationsTest, base: Test);

impl BytecodeSourceInfoOperationsTest {
    pub unsafe fn test_body(&self) {
        let x = BytecodeSourceInfo::with_source_position(0, true, true);
        check_eq!(x.source_position(), 0, c"x.source_position() == 0");
        check_eq!(x.is_statement(), true, c"x.is_statement() == true");
        check_eq!(x.is_valid(), true, c"x.is_valid() == true");
        x.set_invalid();
        check_eq!(x.is_statement(), false, c"x.is_statement() == false");
        check_eq!(x.is_valid(), false, c"x.is_valid() == false");
        x.make_statement_position(1, true);
        let y = BytecodeSourceInfo::with_source_position(1, true, true);
        check!(x.eq(y.p()), c"x == y");
        check!(!x.ne(y.p()), c"!(x != y)");
        x.set_invalid();
        check!(!x.eq(y.p()), c"!(x == y)");
        check!(x.ne(y.p()), c"x != y");
        y.make_statement_position(1, true);
        check_eq!(y.source_position(), 1, c"y.source_position() == 1");
        check_eq!(y.is_statement(), true, c"y.is_statement() == true");
        y.make_statement_position(2, true);
        check_eq!(y.source_position(), 2, c"y.source_position() == 2");
        check_eq!(y.is_statement(), true, c"y.is_statement() == true");
        y.set_invalid();
        y.make_expression_position(3);
        check_eq!(y.source_position(), 3, c"y.source_position() == 3");
        check_eq!(y.is_statement(), false, c"y.is_statement() == false");
        y.make_statement_position(3, true);
        check_eq!(y.source_position(), 3, c"y.source_position() == 3");
        check_eq!(y.is_statement(), true, c"y.is_statement() == true");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeSourceInfo".p(), rt::zeroed!(allocator<i8>))).0),
            c"Operations".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/bytecode-source-info-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    14,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-source-info-unittest.cc".p(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-source-info-unittest.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeSourceInfoOperationsTest>(
                    TestFactoryImpl::<BytecodeSourceInfoOperationsTest>::new_bytecode_source_info_operations_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeSourceInfoOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_SOURCE_INFO_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeSourceInfoOperationsTestVtable {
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
