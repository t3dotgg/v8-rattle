// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-source-info-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_dd31};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeSourceInfo_Operations_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeSourceInfo_Operations_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeSourceInfo_Operations_Test),
    pub delete: unsafe fn(*mut BytecodeSourceInfo_Operations_Test),
    pub SetUp: unsafe fn(*mut BytecodeSourceInfo_Operations_Test),
    pub TearDown: unsafe fn(*mut BytecodeSourceInfo_Operations_Test),
    pub TestBody: unsafe fn(*mut BytecodeSourceInfo_Operations_Test),
    pub Setup: unsafe fn(*mut BytecodeSourceInfo_Operations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeSourceInfo_Operations_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeSourceInfo_Operations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeSourceInfo_Operations_Test_vtable {
        destroy: BytecodeSourceInfo_Operations_Test::dtor,
        delete: |p0| unsafe {
            BytecodeSourceInfo_Operations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeSourceInfo_Operations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeSourceInfo_Operations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BytecodeSourceInfo_Operations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut x = BytecodeSourceInfo::new_i32(0, true, true);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeSourceInfo::source_position(&raw const x), 0);
        rt::check!(_cmp, V8_Fatal, c"x.source_position() == 0");
        let _cmp = CmpEQImpl_bool_bool(BytecodeSourceInfo::is_statement(&raw const x), true);
        rt::check!(_cmp, V8_Fatal, c"x.is_statement() == true");
        let _cmp = CmpEQImpl_bool_bool(BytecodeSourceInfo::is_valid(&raw const x), true);
        rt::check!(_cmp, V8_Fatal, c"x.is_valid() == true");
        BytecodeSourceInfo::set_invalid(&raw mut x);
        let _cmp = CmpEQImpl_bool_bool(BytecodeSourceInfo::is_statement(&raw const x), false);
        rt::check!(_cmp, V8_Fatal, c"x.is_statement() == false");
        let _cmp = CmpEQImpl_bool_bool(BytecodeSourceInfo::is_valid(&raw const x), false);
        rt::check!(_cmp, V8_Fatal, c"x.is_valid() == false");
        BytecodeSourceInfo::MakeStatementPosition(&raw mut x, 1, true);
        let mut y = BytecodeSourceInfo::new_i32(1, true, true);
        rt::check!(BytecodeSourceInfo::op_eq(&raw const x, &raw const y), V8_Fatal, c"x == y");
        rt::check!(!BytecodeSourceInfo::op_ne(&raw const x, &raw const y), V8_Fatal, c"!(x != y)");
        BytecodeSourceInfo::set_invalid(&raw mut x);
        rt::check!(!BytecodeSourceInfo::op_eq(&raw const x, &raw const y), V8_Fatal, c"!(x == y)");
        rt::check!(BytecodeSourceInfo::op_ne(&raw const x, &raw const y), V8_Fatal, c"x != y");
        BytecodeSourceInfo::MakeStatementPosition(&raw mut y, 1, true);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeSourceInfo::source_position(&raw const y), 1);
        rt::check!(_cmp, V8_Fatal, c"y.source_position() == 1");
        let _cmp = CmpEQImpl_bool_bool(BytecodeSourceInfo::is_statement(&raw const y), true);
        rt::check!(_cmp, V8_Fatal, c"y.is_statement() == true");
        BytecodeSourceInfo::MakeStatementPosition(&raw mut y, 2, true);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeSourceInfo::source_position(&raw const y), 2);
        rt::check!(_cmp, V8_Fatal, c"y.source_position() == 2");
        let _cmp = CmpEQImpl_bool_bool(BytecodeSourceInfo::is_statement(&raw const y), true);
        rt::check!(_cmp, V8_Fatal, c"y.is_statement() == true");
        BytecodeSourceInfo::set_invalid(&raw mut y);
        BytecodeSourceInfo::MakeExpressionPosition(&raw mut y, 3);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeSourceInfo::source_position(&raw const y), 3);
        rt::check!(_cmp, V8_Fatal, c"y.source_position() == 3");
        let _cmp = CmpEQImpl_bool_bool(BytecodeSourceInfo::is_statement(&raw const y), false);
        rt::check!(_cmp, V8_Fatal, c"y.is_statement() == false");
        BytecodeSourceInfo::MakeStatementPosition(&raw mut y, 3, true);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeSourceInfo::source_position(&raw const y), 3);
        rt::check!(_cmp, V8_Fatal, c"y.source_position() == 3");
        let _cmp = CmpEQImpl_bool_bool(BytecodeSourceInfo::is_statement(&raw const y), true);
        rt::check!(_cmp, V8_Fatal, c"y.is_statement() == true");
    }
}

pub static BytecodeSourceInfo_Operations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeSourceInfo_Operations_Test_test_info_() {
    *BytecodeSourceInfo_Operations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd31);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeSourceInfo".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Operations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-source-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-source-info-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-source-info-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_dd31::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeSourceInfo_Operations_Test>>(TestFactoryImpl::<
                    BytecodeSourceInfo_Operations_Test,
                >::internal_new_3678f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeSourceInfo_Operations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
