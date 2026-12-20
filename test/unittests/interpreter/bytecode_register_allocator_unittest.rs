// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-register-allocator-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_59e3, unique_ptr_8bdf, unique_ptr_b376};
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_BytecodeRegisterAllocatorTest;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
    pub allocator_: BytecodeRegisterAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTest_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub SetUp: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub TearDown: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub TestBody: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub Setup: unsafe fn(*mut BytecodeRegisterAllocatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeRegisterAllocatorTest_VTABLE: rt::Const<(rt::VTable<BytecodeRegisterAllocatorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterAllocatorTest_vtable {
            destroy: BytecodeRegisterAllocatorTest::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterAllocatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytecodeRegisterAllocatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeRegisterAllocatorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocator_ = BytecodeRegisterAllocator::new(0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut BytecodeRegisterAllocator { &raw mut (*this).allocator_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTest_SimpleAllocations_Test {
    pub base: BytecodeRegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTest_SimpleAllocations_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocatorTest_SimpleAllocations_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocatorTest_SimpleAllocations_Test),
    pub SetUp: unsafe fn(*mut BytecodeRegisterAllocatorTest_SimpleAllocations_Test),
    pub TearDown: unsafe fn(*mut BytecodeRegisterAllocatorTest_SimpleAllocations_Test),
    pub TestBody: unsafe fn(*mut BytecodeRegisterAllocatorTest_SimpleAllocations_Test),
    pub Setup:
        unsafe fn(*mut BytecodeRegisterAllocatorTest_SimpleAllocations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeRegisterAllocatorTest_SimpleAllocations_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterAllocatorTest_SimpleAllocations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeRegisterAllocatorTest_SimpleAllocations_Test_vtable {
        destroy: BytecodeRegisterAllocatorTest_SimpleAllocations_Test::dtor,
        delete: |p0| unsafe {
            BytecodeRegisterAllocatorTest_SimpleAllocations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeRegisterAllocatorTest_SimpleAllocations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeRegisterAllocatorTest_SimpleAllocations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterAllocatorTest::ctor(this as *mut BytecodeRegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeRegisterAllocatorTest_SimpleAllocations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 0");
        let mut reg0 = BytecodeRegisterAllocator::NewRegister(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg0.index(), 0);
        rt::check!(_cmp, V8_Fatal, c"reg0.index() == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->next_register_index() == 1");
        rt::check!(
            BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg0
            ),
            V8_Fatal,
            c"allocator()->RegisterIsLive(reg0)"
        );
        BytecodeRegisterAllocator::ReleaseRegisters(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            0,
        );
        rt::check!(
            !BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg0
            ),
            V8_Fatal,
            c"!allocator()->RegisterIsLive(reg0)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->next_register_index() == 0");
        reg0 = BytecodeRegisterAllocator::NewRegister(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        let reg1 = BytecodeRegisterAllocator::NewRegister(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg0.index(), 0);
        rt::check!(_cmp, V8_Fatal, c"reg0.index() == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg1.index(), 1);
        rt::check!(_cmp, V8_Fatal, c"reg1.index() == 1");
        rt::check!(
            BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg0
            ),
            V8_Fatal,
            c"allocator()->RegisterIsLive(reg0)"
        );
        rt::check!(
            BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg1
            ),
            V8_Fatal,
            c"allocator()->RegisterIsLive(reg1)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->next_register_index() == 2");
        BytecodeRegisterAllocator::ReleaseRegisters(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            1,
        );
        rt::check!(
            BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg0
            ),
            V8_Fatal,
            c"allocator()->RegisterIsLive(reg0)"
        );
        rt::check!(
            !BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg1
            ),
            V8_Fatal,
            c"!allocator()->RegisterIsLive(reg1)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->next_register_index() == 1");
    }
}

pub static BytecodeRegisterAllocatorTest_SimpleAllocations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterAllocatorTest_SimpleAllocations_Test_test_info_() {
    *BytecodeRegisterAllocatorTest_SimpleAllocations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b376);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterAllocatorTest(),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_b376::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeRegisterAllocatorTest_SimpleAllocations_Test>>(
                    TestFactoryImpl::<BytecodeRegisterAllocatorTest_SimpleAllocations_Test>::internal_new_aca09(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterAllocatorTest_SimpleAllocations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterAllocatorTest::dtor(this as *mut BytecodeRegisterAllocatorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTest_RegisterListAllocations_Test {
    pub base: BytecodeRegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTest_RegisterListAllocations_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocatorTest_RegisterListAllocations_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocatorTest_RegisterListAllocations_Test),
    pub SetUp: unsafe fn(*mut BytecodeRegisterAllocatorTest_RegisterListAllocations_Test),
    pub TearDown: unsafe fn(*mut BytecodeRegisterAllocatorTest_RegisterListAllocations_Test),
    pub TestBody: unsafe fn(*mut BytecodeRegisterAllocatorTest_RegisterListAllocations_Test),
    pub Setup: unsafe fn(
        *mut BytecodeRegisterAllocatorTest_RegisterListAllocations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeRegisterAllocatorTest_RegisterListAllocations_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterAllocatorTest_RegisterListAllocations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeRegisterAllocatorTest_RegisterListAllocations_Test_vtable {
        destroy: BytecodeRegisterAllocatorTest_RegisterListAllocations_Test::dtor,
        delete: |p0| unsafe {
            BytecodeRegisterAllocatorTest_RegisterListAllocations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeRegisterAllocatorTest_RegisterListAllocations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeRegisterAllocatorTest_RegisterListAllocations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterAllocatorTest::ctor(this as *mut BytecodeRegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeRegisterAllocatorTest_RegisterListAllocations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 0");
        let reg_list = BytecodeRegisterAllocator::NewRegisterList(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            3,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.first_register().index(), 0);
        rt::check!(_cmp, V8_Fatal, c"reg_list.first_register().index() == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.register_count(), 3);
        rt::check!(_cmp, V8_Fatal, c"reg_list.register_count() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.op_index(0).index(), 0);
        rt::check!(_cmp, V8_Fatal, c"reg_list[0].index() == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.op_index(1).index(), 1);
        rt::check!(_cmp, V8_Fatal, c"reg_list[1].index() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.op_index(2).index(), 2);
        rt::check!(_cmp, V8_Fatal, c"reg_list[2].index() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->next_register_index() == 3");
        rt::check!(
            BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list.op_index(2)
            ),
            V8_Fatal,
            c"allocator()->RegisterIsLive(reg_list[2])"
        );
        let reg = BytecodeRegisterAllocator::NewRegister(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        let reg_list_2 = BytecodeRegisterAllocator::NewRegisterList(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            2,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg.index(), 3);
        rt::check!(_cmp, V8_Fatal, c"reg.index() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list_2.first_register().index(), 4);
        rt::check!(_cmp, V8_Fatal, c"reg_list_2.first_register().index() == 4");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list_2.register_count(), 2);
        rt::check!(_cmp, V8_Fatal, c"reg_list_2.register_count() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list_2.op_index(0).index(), 4);
        rt::check!(_cmp, V8_Fatal, c"reg_list_2[0].index() == 4");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list_2.op_index(1).index(), 5);
        rt::check!(_cmp, V8_Fatal, c"reg_list_2[1].index() == 5");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            6,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 6");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            6,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->next_register_index() == 6");
        rt::check!(
            BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg
            ),
            V8_Fatal,
            c"allocator()->RegisterIsLive(reg)"
        );
        rt::check!(
            BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list_2.op_index(1)
            ),
            V8_Fatal,
            c"allocator()->RegisterIsLive(reg_list_2[1])"
        );
        BytecodeRegisterAllocator::ReleaseRegisters(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            reg.index(),
        );
        rt::check!(
            !BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg
            ),
            V8_Fatal,
            c"!allocator()->RegisterIsLive(reg)"
        );
        rt::check!(
            !BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list_2.op_index(0)
            ),
            V8_Fatal,
            c"!allocator()->RegisterIsLive(reg_list_2[0])"
        );
        rt::check!(
            !BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list_2.op_index(1)
            ),
            V8_Fatal,
            c"!allocator()->RegisterIsLive(reg_list_2[1])"
        );
        rt::check!(
            BytecodeRegisterAllocator::RegisterIsLive(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list.op_index(2)
            ),
            V8_Fatal,
            c"allocator()->RegisterIsLive(reg_list[2])"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            6,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 6");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->next_register_index() == 3");
        let empty_reg_list = BytecodeRegisterAllocator::NewRegisterList(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            0,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(empty_reg_list.first_register().index(), 0);
        rt::check!(_cmp, V8_Fatal, c"empty_reg_list.first_register().index() == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(empty_reg_list.register_count(), 0);
        rt::check!(_cmp, V8_Fatal, c"empty_reg_list.register_count() == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            6,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 6");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->next_register_index() == 3");
    }
}

pub static BytecodeRegisterAllocatorTest_RegisterListAllocations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterAllocatorTest_RegisterListAllocations_Test_test_info_() {
    *BytecodeRegisterAllocatorTest_RegisterListAllocations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8bdf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterListAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterAllocatorTest(),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_8bdf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeRegisterAllocatorTest_RegisterListAllocations_Test>,
                >(TestFactoryImpl::<
                    BytecodeRegisterAllocatorTest_RegisterListAllocations_Test,
                >::internal_new_966bc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterAllocatorTest_RegisterListAllocations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterAllocatorTest::dtor(this as *mut BytecodeRegisterAllocatorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test {
    pub base: BytecodeRegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test),
    pub SetUp: unsafe fn(*mut BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test),
    pub TearDown: unsafe fn(*mut BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test),
    pub TestBody: unsafe fn(*mut BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test),
    pub Setup: unsafe fn(
        *mut BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test_vtable {
        destroy: BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test::dtor,
        delete: |p0| unsafe {
            BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterAllocatorTest::ctor(this as *mut BytecodeRegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 0");
        let reg = BytecodeRegisterAllocator::NewRegister(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg.index(), 0);
        rt::check!(_cmp, V8_Fatal, c"reg.index() == 0");
        let mut reg_list = BytecodeRegisterAllocator::NewGrowableRegisterList(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.register_count(), 0);
        rt::check!(_cmp, V8_Fatal, c"reg_list.register_count() == 0");
        BytecodeRegisterAllocator::GrowRegisterList(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            &raw mut reg_list,
        );
        BytecodeRegisterAllocator::GrowRegisterList(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            &raw mut reg_list,
        );
        BytecodeRegisterAllocator::GrowRegisterList(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            &raw mut reg_list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.register_count(), 3);
        rt::check!(_cmp, V8_Fatal, c"reg_list.register_count() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.op_index(0).index(), 1);
        rt::check!(_cmp, V8_Fatal, c"reg_list[0].index() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.op_index(1).index(), 2);
        rt::check!(_cmp, V8_Fatal, c"reg_list[1].index() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(reg_list.op_index(2).index(), 3);
        rt::check!(_cmp, V8_Fatal, c"reg_list[2].index() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            4,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->maximum_register_count() == 4");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest,
            )),
            4,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator()->next_register_index() == 4");
    }
}

pub static BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test_test_info_() {
    *BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_59e3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GrowableRegisterListAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterAllocatorTest(),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                95,
            ),
            unique_ptr_59e3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test>,
                >(TestFactoryImpl::<
                    BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test,
                >::internal_new_ede7c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterAllocatorTest_GrowableRegisterListAllocations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterAllocatorTest::dtor(this as *mut BytecodeRegisterAllocatorTest);
    }
}
