// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-register-allocator-unittest.cc

use crate::lib::memory::{
    UniquePtrBytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest,
    UniquePtrBytecodeRegisterAllocatorTestRegisterListAllocationsTest,
    UniquePtrBytecodeRegisterAllocatorTestSimpleAllocationsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_register_allocator_test;
use crate::test_::unittests::test_utils::WithZoneMixinTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTest {
    pub base: WithZoneMixinTestWithIsolate,
    pub allocator: BytecodeRegisterAllocator,
}

impl BytecodeRegisterAllocatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_REGISTER_ALLOCATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocator = BytecodeRegisterAllocator::new(0);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut BytecodeRegisterAllocator { &raw mut (*this).allocator }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub set_up: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub tear_down: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub test_body: unsafe fn(*mut BytecodeRegisterAllocatorTest),
    pub setup: unsafe fn(*mut BytecodeRegisterAllocatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_REGISTER_ALLOCATOR_TEST_VTABLE: rt::Const<(rt::VTable<BytecodeRegisterAllocatorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterAllocatorTestVtable {
            destroy: BytecodeRegisterAllocatorTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterAllocatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTestSimpleAllocationsTest {
    pub base: BytecodeRegisterAllocatorTest,
}

impl BytecodeRegisterAllocatorTestSimpleAllocationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            0,
            c"allocator()->maximum_register_count() == 0"
        );
        let mut reg0 = BytecodeRegisterAllocator::new_register(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        check_eq!(reg0.index(), 0, c"reg0.index() == 0");
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            1,
            c"allocator()->maximum_register_count() == 1"
        );
        check_eq!(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            1,
            c"allocator()->next_register_index() == 1"
        );
        check!(
            BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg0
            ),
            c"allocator()->RegisterIsLive(reg0)"
        );
        BytecodeRegisterAllocator::release_registers(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            0,
        );
        check!(
            !BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg0
            ),
            c"!allocator()->RegisterIsLive(reg0)"
        );
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            1,
            c"allocator()->maximum_register_count() == 1"
        );
        check_eq!(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            0,
            c"allocator()->next_register_index() == 0"
        );
        reg0 = BytecodeRegisterAllocator::new_register(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        let reg1 = BytecodeRegisterAllocator::new_register(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        check_eq!(reg0.index(), 0, c"reg0.index() == 0");
        check_eq!(reg1.index(), 1, c"reg1.index() == 1");
        check!(
            BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg0
            ),
            c"allocator()->RegisterIsLive(reg0)"
        );
        check!(
            BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg1
            ),
            c"allocator()->RegisterIsLive(reg1)"
        );
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            2,
            c"allocator()->maximum_register_count() == 2"
        );
        check_eq!(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            2,
            c"allocator()->next_register_index() == 2"
        );
        BytecodeRegisterAllocator::release_registers(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            1,
        );
        check!(
            BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg0
            ),
            c"allocator()->RegisterIsLive(reg0)"
        );
        check!(
            !BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg1
            ),
            c"!allocator()->RegisterIsLive(reg1)"
        );
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            2,
            c"allocator()->maximum_register_count() == 2"
        );
        check_eq!(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            1,
            c"allocator()->next_register_index() == 1"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeRegisterAllocatorTestSimpleAllocationsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeRegisterAllocatorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SimpleAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_register_allocator_test(),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrBytecodeRegisterAllocatorTestSimpleAllocationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeRegisterAllocatorTestSimpleAllocationsTest>>(TestFactoryImplVtable::<BytecodeRegisterAllocatorTestSimpleAllocationsTest>::new_bytecode_register_allocator_test_simple_allocations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterAllocatorTestSimpleAllocationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterAllocatorTest::construct(this as *mut BytecodeRegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_REGISTER_ALLOCATOR_TEST_SIMPLE_ALLOCATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterAllocatorTest::destroy(this as *mut BytecodeRegisterAllocatorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTestSimpleAllocationsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocatorTestSimpleAllocationsTest),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocatorTestSimpleAllocationsTest),
    pub set_up: unsafe fn(*mut BytecodeRegisterAllocatorTestSimpleAllocationsTest),
    pub tear_down: unsafe fn(*mut BytecodeRegisterAllocatorTestSimpleAllocationsTest),
    pub test_body: unsafe fn(*mut BytecodeRegisterAllocatorTestSimpleAllocationsTest),
    pub setup: unsafe fn(*mut BytecodeRegisterAllocatorTestSimpleAllocationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_REGISTER_ALLOCATOR_TEST_SIMPLE_ALLOCATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterAllocatorTestSimpleAllocationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeRegisterAllocatorTestSimpleAllocationsTestVtable {
        destroy: BytecodeRegisterAllocatorTestSimpleAllocationsTest::destroy,
        delete: |p0| unsafe {
            BytecodeRegisterAllocatorTestSimpleAllocationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeRegisterAllocatorTestSimpleAllocationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTestRegisterListAllocationsTest {
    pub base: BytecodeRegisterAllocatorTest,
}

impl BytecodeRegisterAllocatorTestRegisterListAllocationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            0,
            c"allocator()->maximum_register_count() == 0"
        );
        let reg_list = BytecodeRegisterAllocator::new_register_list(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            3,
        );
        check_eq!(reg_list.first_register().index(), 0, c"reg_list.first_register().index() == 0");
        check_eq!(reg_list.register_count(), 3, c"reg_list.register_count() == 3");
        check_eq!(reg_list.index(0).index(), 0, c"reg_list[0].index() == 0");
        check_eq!(reg_list.index(1).index(), 1, c"reg_list[1].index() == 1");
        check_eq!(reg_list.index(2).index(), 2, c"reg_list[2].index() == 2");
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            3,
            c"allocator()->maximum_register_count() == 3"
        );
        check_eq!(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            3,
            c"allocator()->next_register_index() == 3"
        );
        check!(
            BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list.index(2)
            ),
            c"allocator()->RegisterIsLive(reg_list[2])"
        );
        let reg = BytecodeRegisterAllocator::new_register(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        let reg_list_2 = BytecodeRegisterAllocator::new_register_list(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            2,
        );
        check_eq!(reg.index(), 3, c"reg.index() == 3");
        check_eq!(reg_list_2.first_register().index(), 4, c"reg_list_2.first_register().index() == 4");
        check_eq!(reg_list_2.register_count(), 2, c"reg_list_2.register_count() == 2");
        check_eq!(reg_list_2.index(0).index(), 4, c"reg_list_2[0].index() == 4");
        check_eq!(reg_list_2.index(1).index(), 5, c"reg_list_2[1].index() == 5");
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            6,
            c"allocator()->maximum_register_count() == 6"
        );
        check_eq!(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            6,
            c"allocator()->next_register_index() == 6"
        );
        check!(
            BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg
            ),
            c"allocator()->RegisterIsLive(reg)"
        );
        check!(
            BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list_2.index(1)
            ),
            c"allocator()->RegisterIsLive(reg_list_2[1])"
        );
        BytecodeRegisterAllocator::release_registers(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            reg.index(),
        );
        check!(
            !BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg
            ),
            c"!allocator()->RegisterIsLive(reg)"
        );
        check!(
            !BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list_2.index(0)
            ),
            c"!allocator()->RegisterIsLive(reg_list_2[0])"
        );
        check!(
            !BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list_2.index(1)
            ),
            c"!allocator()->RegisterIsLive(reg_list_2[1])"
        );
        check!(
            BytecodeRegisterAllocator::register_is_live(
                BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
                reg_list.index(2)
            ),
            c"allocator()->RegisterIsLive(reg_list[2])"
        );
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            6,
            c"allocator()->maximum_register_count() == 6"
        );
        check_eq!(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            3,
            c"allocator()->next_register_index() == 3"
        );
        let empty_reg_list = BytecodeRegisterAllocator::new_register_list(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            0,
        );
        check_eq!(empty_reg_list.first_register().index(), 0, c"empty_reg_list.first_register().index() == 0");
        check_eq!(empty_reg_list.register_count(), 0, c"empty_reg_list.register_count() == 0");
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            6,
            c"allocator()->maximum_register_count() == 6"
        );
        check_eq!(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            3,
            c"allocator()->next_register_index() == 3"
        );
    }
}

pub static BYTECODE_REGISTER_ALLOCATOR_TEST_REGISTER_LIST_ALLOCATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_allocator_test_register_list_allocations_test_test_info() {
    *BYTECODE_REGISTER_ALLOCATOR_TEST_REGISTER_LIST_ALLOCATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeRegisterAllocatorTestRegisterListAllocationsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeRegisterAllocatorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RegisterListAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_register_allocator_test(),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                56,
            ),
            UniquePtrBytecodeRegisterAllocatorTestRegisterListAllocationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeRegisterAllocatorTestRegisterListAllocationsTest>>(TestFactoryImplVtable::<BytecodeRegisterAllocatorTestRegisterListAllocationsTest>::new_bytecode_register_allocator_test_register_list_allocations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterAllocatorTestRegisterListAllocationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterAllocatorTest::construct(this as *mut BytecodeRegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_REGISTER_ALLOCATOR_TEST_REGISTER_LIST_ALLOCATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterAllocatorTest::destroy(this as *mut BytecodeRegisterAllocatorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTestRegisterListAllocationsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocatorTestRegisterListAllocationsTest),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocatorTestRegisterListAllocationsTest),
    pub set_up: unsafe fn(*mut BytecodeRegisterAllocatorTestRegisterListAllocationsTest),
    pub tear_down: unsafe fn(*mut BytecodeRegisterAllocatorTestRegisterListAllocationsTest),
    pub test_body: unsafe fn(*mut BytecodeRegisterAllocatorTestRegisterListAllocationsTest),
    pub setup:
        unsafe fn(*mut BytecodeRegisterAllocatorTestRegisterListAllocationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_REGISTER_ALLOCATOR_TEST_REGISTER_LIST_ALLOCATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterAllocatorTestRegisterListAllocationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeRegisterAllocatorTestRegisterListAllocationsTestVtable {
        destroy: BytecodeRegisterAllocatorTestRegisterListAllocationsTest::destroy,
        delete: |p0| unsafe {
            BytecodeRegisterAllocatorTestRegisterListAllocationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeRegisterAllocatorTestRegisterListAllocationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest {
    pub base: BytecodeRegisterAllocatorTest,
}

impl BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            0,
            c"allocator()->maximum_register_count() == 0"
        );
        let reg = BytecodeRegisterAllocator::new_register(BytecodeRegisterAllocatorTest::allocator(
            this as *mut BytecodeRegisterAllocatorTest,
        ));
        check_eq!(reg.index(), 0, c"reg.index() == 0");
        let mut reg_list = BytecodeRegisterAllocator::new_growable_register_list(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
        );
        check_eq!(reg_list.register_count(), 0, c"reg_list.register_count() == 0");
        BytecodeRegisterAllocator::grow_register_list(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            &raw mut reg_list,
        );
        BytecodeRegisterAllocator::grow_register_list(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            &raw mut reg_list,
        );
        BytecodeRegisterAllocator::grow_register_list(
            BytecodeRegisterAllocatorTest::allocator(this as *mut BytecodeRegisterAllocatorTest),
            &raw mut reg_list,
        );
        check_eq!(reg_list.register_count(), 3, c"reg_list.register_count() == 3");
        check_eq!(reg_list.index(0).index(), 1, c"reg_list[0].index() == 1");
        check_eq!(reg_list.index(1).index(), 2, c"reg_list[1].index() == 2");
        check_eq!(reg_list.index(2).index(), 3, c"reg_list[2].index() == 3");
        check_eq!(
            BytecodeRegisterAllocator::maximum_register_count(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            4,
            c"allocator()->maximum_register_count() == 4"
        );
        check_eq!(
            BytecodeRegisterAllocator::next_register_index(BytecodeRegisterAllocatorTest::allocator(
                this as *mut BytecodeRegisterAllocatorTest
            )),
            4,
            c"allocator()->next_register_index() == 4"
        );
    }
}

pub static BYTECODE_REGISTER_ALLOCATOR_TEST_GROWABLE_REGISTER_LIST_ALLOCATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_allocator_test_growable_register_list_allocations_test_test_info() {
    *BYTECODE_REGISTER_ALLOCATOR_TEST_GROWABLE_REGISTER_LIST_ALLOCATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeRegisterAllocatorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"GrowableRegisterListAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_register_allocator_test(),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrBytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest>,
                    >(TestFactoryImplVtable::<
                        BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest,
                    >::new_bytecode_register_allocator_test_growable_register_list_allocations_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterAllocatorTest::construct(this as *mut BytecodeRegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_REGISTER_ALLOCATOR_TEST_GROWABLE_REGISTER_LIST_ALLOCATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterAllocatorTest::destroy(this as *mut BytecodeRegisterAllocatorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest),
    pub delete: unsafe fn(*mut BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest),
    pub set_up: unsafe fn(*mut BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest),
    pub tear_down: unsafe fn(*mut BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest),
    pub test_body: unsafe fn(*mut BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest),
    pub setup: unsafe fn(
        *mut BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_REGISTER_ALLOCATOR_TEST_GROWABLE_REGISTER_LIST_ALLOCATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTestVtable {
        destroy: BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest::destroy,
        delete: |p0| unsafe {
            BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
