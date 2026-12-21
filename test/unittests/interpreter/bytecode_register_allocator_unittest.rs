// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-register-allocator-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest,
    UniquePtrBytecodeRegisterAllocatorTestRegisterListAllocationsTest,
    UniquePtrBytecodeRegisterAllocatorTestSimpleAllocationsTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_register_allocator_test;
use crate::test_::unittests::test_utils::TestWithIsolateAndZone;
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
pub struct BytecodeRegisterAllocatorTest {
    pub base: TestWithIsolateAndZone,
    pub allocator: BytecodeRegisterAllocator,
}

rt::derives!(BytecodeRegisterAllocatorTest, base: TestWithIsolateAndZone);

impl BytecodeRegisterAllocatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_REGISTER_ALLOCATOR_TEST_VTABLE));
        self.m().allocator = BytecodeRegisterAllocator::new(0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<BytecodeRegisterAllocator> { self.allocator.p() }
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
        type_info: ptr::null(),
        slots: BytecodeRegisterAllocatorTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterAllocatorTestSimpleAllocationsTest {
    pub base: BytecodeRegisterAllocatorTest,
}

rt::derives!(BytecodeRegisterAllocatorTestSimpleAllocationsTest, base: BytecodeRegisterAllocatorTest);

impl BytecodeRegisterAllocatorTestSimpleAllocationsTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.allocator().maximum_register_count(), 0, c"allocator()->maximum_register_count() == 0");
        let mut reg0 = self.allocator().new_register();
        check_eq!(reg0.index(), 0, c"reg0.index() == 0");
        check_eq!(self.allocator().maximum_register_count(), 1, c"allocator()->maximum_register_count() == 1");
        check_eq!(self.allocator().next_register_index(), 1, c"allocator()->next_register_index() == 1");
        check!(self.allocator().register_is_live(reg0), c"allocator()->RegisterIsLive(reg0)");
        self.allocator().release_registers(0);
        check!(!self.allocator().register_is_live(reg0), c"!allocator()->RegisterIsLive(reg0)");
        check_eq!(self.allocator().maximum_register_count(), 1, c"allocator()->maximum_register_count() == 1");
        check_eq!(self.allocator().next_register_index(), 0, c"allocator()->next_register_index() == 0");
        reg0 = self.allocator().new_register();
        let reg1 = self.allocator().new_register();
        check_eq!(reg0.index(), 0, c"reg0.index() == 0");
        check_eq!(reg1.index(), 1, c"reg1.index() == 1");
        check!(self.allocator().register_is_live(reg0), c"allocator()->RegisterIsLive(reg0)");
        check!(self.allocator().register_is_live(reg1), c"allocator()->RegisterIsLive(reg1)");
        check_eq!(self.allocator().maximum_register_count(), 2, c"allocator()->maximum_register_count() == 2");
        check_eq!(self.allocator().next_register_index(), 2, c"allocator()->next_register_index() == 2");
        self.allocator().release_registers(1);
        check!(self.allocator().register_is_live(reg0), c"allocator()->RegisterIsLive(reg0)");
        check!(!self.allocator().register_is_live(reg1), c"!allocator()->RegisterIsLive(reg1)");
        check_eq!(self.allocator().maximum_register_count(), 2, c"allocator()->maximum_register_count() == 2");
        check_eq!(self.allocator().next_register_index(), 1, c"allocator()->next_register_index() == 1");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleAllocations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 27)).0), get_type_id_bytecode_register_allocator_test(), SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".p(), 27), SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".p(), 27), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterAllocatorTestSimpleAllocationsTest>(TestFactoryImpl::<BytecodeRegisterAllocatorTestSimpleAllocationsTest>::new_bytecode_register_allocator_test_simple_allocations_test())).0).release().cast())
    };
}

impl BytecodeRegisterAllocatorTestSimpleAllocationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_REGISTER_ALLOCATOR_TEST_SIMPLE_ALLOCATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeRegisterAllocatorTestSimpleAllocationsTestVtable {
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
pub struct BytecodeRegisterAllocatorTestRegisterListAllocationsTest {
    pub base: BytecodeRegisterAllocatorTest,
}

rt::derives!(BytecodeRegisterAllocatorTestRegisterListAllocationsTest, base: BytecodeRegisterAllocatorTest);

impl BytecodeRegisterAllocatorTestRegisterListAllocationsTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.allocator().maximum_register_count(), 0, c"allocator()->maximum_register_count() == 0");
        let reg_list = self.allocator().new_register_list(3);
        check_eq!(reg_list.first_register().index(), 0, c"reg_list.first_register().index() == 0");
        check_eq!(reg_list.register_count(), 3, c"reg_list.register_count() == 3");
        check_eq!(reg_list.index(0).index(), 0, c"reg_list[0].index() == 0");
        check_eq!(reg_list.index(1).index(), 1, c"reg_list[1].index() == 1");
        check_eq!(reg_list.index(2).index(), 2, c"reg_list[2].index() == 2");
        check_eq!(self.allocator().maximum_register_count(), 3, c"allocator()->maximum_register_count() == 3");
        check_eq!(self.allocator().next_register_index(), 3, c"allocator()->next_register_index() == 3");
        check!(self.allocator().register_is_live(reg_list.index(2)), c"allocator()->RegisterIsLive(reg_list[2])");
        let reg = self.allocator().new_register();
        let reg_list_2 = self.allocator().new_register_list(2);
        check_eq!(reg.index(), 3, c"reg.index() == 3");
        check_eq!(reg_list_2.first_register().index(), 4, c"reg_list_2.first_register().index() == 4");
        check_eq!(reg_list_2.register_count(), 2, c"reg_list_2.register_count() == 2");
        check_eq!(reg_list_2.index(0).index(), 4, c"reg_list_2[0].index() == 4");
        check_eq!(reg_list_2.index(1).index(), 5, c"reg_list_2[1].index() == 5");
        check_eq!(self.allocator().maximum_register_count(), 6, c"allocator()->maximum_register_count() == 6");
        check_eq!(self.allocator().next_register_index(), 6, c"allocator()->next_register_index() == 6");
        check!(self.allocator().register_is_live(reg), c"allocator()->RegisterIsLive(reg)");
        check!(self.allocator().register_is_live(reg_list_2.index(1)), c"allocator()->RegisterIsLive(reg_list_2[1])");
        self.allocator().release_registers(reg.index());
        check!(!self.allocator().register_is_live(reg), c"!allocator()->RegisterIsLive(reg)");
        check!(!self.allocator().register_is_live(reg_list_2.index(0)), c"!allocator()->RegisterIsLive(reg_list_2[0])");
        check!(!self.allocator().register_is_live(reg_list_2.index(1)), c"!allocator()->RegisterIsLive(reg_list_2[1])");
        check!(self.allocator().register_is_live(reg_list.index(2)), c"allocator()->RegisterIsLive(reg_list[2])");
        check_eq!(self.allocator().maximum_register_count(), 6, c"allocator()->maximum_register_count() == 6");
        check_eq!(self.allocator().next_register_index(), 3, c"allocator()->next_register_index() == 3");
        let empty_reg_list = self.allocator().new_register_list(0);
        check_eq!(empty_reg_list.first_register().index(), 0, c"empty_reg_list.first_register().index() == 0");
        check_eq!(empty_reg_list.register_count(), 0, c"empty_reg_list.register_count() == 0");
        check_eq!(self.allocator().maximum_register_count(), 6, c"allocator()->maximum_register_count() == 6");
        check_eq!(self.allocator().next_register_index(), 3, c"allocator()->next_register_index() == 3");
    }
}

pub static BYTECODE_REGISTER_ALLOCATOR_TEST_REGISTER_LIST_ALLOCATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_allocator_test_register_list_allocations_test_test_info() {
    *BYTECODE_REGISTER_ALLOCATOR_TEST_REGISTER_LIST_ALLOCATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterListAllocations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 56)).0), get_type_id_bytecode_register_allocator_test(), SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".p(), 56), SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".p(), 56), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterAllocatorTestRegisterListAllocationsTest>(TestFactoryImpl::<BytecodeRegisterAllocatorTestRegisterListAllocationsTest>::new_bytecode_register_allocator_test_register_list_allocations_test())).0).release().cast())
    };
}

impl BytecodeRegisterAllocatorTestRegisterListAllocationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_REGISTER_ALLOCATOR_TEST_REGISTER_LIST_ALLOCATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeRegisterAllocatorTestRegisterListAllocationsTestVtable {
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
pub struct BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest {
    pub base: BytecodeRegisterAllocatorTest,
}

rt::derives!(BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest, base: BytecodeRegisterAllocatorTest);

impl BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.allocator().maximum_register_count(), 0, c"allocator()->maximum_register_count() == 0");
        let reg = self.allocator().new_register();
        check_eq!(reg.index(), 0, c"reg.index() == 0");
        let mut reg_list = self.allocator().new_growable_register_list();
        check_eq!(reg_list.register_count(), 0, c"reg_list.register_count() == 0");
        self.allocator().grow_register_list(reg_list.p());
        self.allocator().grow_register_list(reg_list.p());
        self.allocator().grow_register_list(reg_list.p());
        check_eq!(reg_list.register_count(), 3, c"reg_list.register_count() == 3");
        check_eq!(reg_list.index(0).index(), 1, c"reg_list[0].index() == 1");
        check_eq!(reg_list.index(1).index(), 2, c"reg_list[1].index() == 2");
        check_eq!(reg_list.index(2).index(), 3, c"reg_list[2].index() == 3");
        check_eq!(self.allocator().maximum_register_count(), 4, c"allocator()->maximum_register_count() == 4");
        check_eq!(self.allocator().next_register_index(), 4, c"allocator()->next_register_index() == 4");
    }
}

pub static BYTECODE_REGISTER_ALLOCATOR_TEST_GROWABLE_REGISTER_LIST_ALLOCATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_allocator_test_growable_register_list_allocations_test_test_info() {
    *BYTECODE_REGISTER_ALLOCATOR_TEST_GROWABLE_REGISTER_LIST_ALLOCATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GrowableRegisterListAllocations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_type_id_bytecode_register_allocator_test(), SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".p(), 95), SuiteApiResolver::<BytecodeRegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-allocator-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest>(TestFactoryImpl::<BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest>::new_bytecode_register_allocator_test_growable_register_list_allocations_test())).0).release().cast())
    };
}

impl BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_REGISTER_ALLOCATOR_TEST_GROWABLE_REGISTER_LIST_ALLOCATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeRegisterAllocatorTestGrowableRegisterListAllocationsTestVtable {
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
