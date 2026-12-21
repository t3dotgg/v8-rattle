// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/free-list-unittest.cc

use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::iterator::ne_ptr___wrap_iter;
use crate::lib::memory::{
    UniquePtrFreeListTestAddTest, UniquePtrFreeListTestAddWastedTest, UniquePtrFreeListTestAllocateTest,
    UniquePtrFreeListTestAppendTest, UniquePtrFreeListTestClearTest, UniquePtrFreeListTestContainsTest,
    UniquePtrFreeListTestEmptyTest, UniquePtrFreeListTestMoveTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::iterator::reversed;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::PAGE_SIZE_LOG2;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::test_::unittests::copies::lib::numeric::accumulate_block;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub address: Ptr<rt::c_void>,
    pub size: usize,
}

impl Block {
    #[inline]
    pub unsafe fn new(size: usize) -> Self { Self { address: rt::calloc(1usize, size), size } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let this = Self { address: other.address, size: other.size };
        other.m().address = Ptr::null();
        other.m().size = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { rt::free(self.address); }

    #[inline]
    pub unsafe fn address(&self) -> Ptr<rt::c_void> { self.address }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }
}

rt::forward!(Block as NewWithZone<usize, false, (), (), (), false>: new(size: usize) -> Self = Self::new);
rt::forward!(Block as NewWithZone<Ptr<Block>, false, (), (), (), false>: new(other: Ptr<Block>) -> Self = Self::new_move);

pub unsafe fn create_entries(ret: Ptr<vector<Block, allocator<Block>>>) {
    *ret.m() = vector::new();
    let _vector = rt::guard(ret);
    ret.reserve_2(PAGE_SIZE_LOG2);
    for i in FREE_LIST_ENTRY_SIZE_LOG2..PAGE_SIZE_LOG2 {
        ret.emplace_back_with_arg_3::<usize, usize>(Ptr::to(&mut (1 << i)));
    }
    core::mem::forget(_vector);
}

pub const FREE_LIST_ENTRY_SIZE_LOG2: usize = 4;

pub unsafe fn create_populated_free_list(ret: Ptr<FreeList>, blocks: Ptr<vector<Block, allocator<Block>>>) {
    ret.construct();
    for block in rt::each(blocks.begin().__i, blocks.end().__i) {
        (*ret).add(FreeListBlock { address: block.address(), size: block.size() });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestEmptyTest {
    pub base: Test,
}

rt::derives!(FreeListTestEmptyTest, base: Test);

impl FreeListTestEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::local!(list = FreeList::construct());
        expect_true!(list.is_empty(), c"../../test/unittests/heap/cppgc/free-list-unittest.cc", c"list.IsEmpty()", 73);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.Size()",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            74
        );
        let block = list.allocate(16);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_void(c"nullptr".p(), c"block.address".p(), Ptr::null(), block.address));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                        77,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            block.size.p(),
            u32,
            usize,
            c"0u",
            c"block.size",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            78
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FreeListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    71,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                71,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                71,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFreeListTestEmptyTest>(TestFactoryImpl::<
                    FreeListTestEmptyTest,
                >::new_free_list_test_empty_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FreeListTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FREE_LIST_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut FreeListTestEmptyTest),
    pub delete: unsafe fn(*mut FreeListTestEmptyTest),
    pub set_up: unsafe fn(*mut FreeListTestEmptyTest),
    pub tear_down: unsafe fn(*mut FreeListTestEmptyTest),
    pub test_body: unsafe fn(*mut FreeListTestEmptyTest),
    pub setup: unsafe fn(*mut FreeListTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FREE_LIST_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<FreeListTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FreeListTestEmptyTestVtable {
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
pub struct FreeListTestAddTest {
    pub base: Test,
}

rt::derives!(FreeListTestAddTest, base: Test);

impl FreeListTestAddTest {
    pub unsafe fn test_body(&self) {
        rt::object!(vector<Block, allocator<Block>>, blocks = create_entries());
        rt::local!(FreeList, list = create_populated_free_list(blocks));
        expect_false!(list.is_empty(), c"../../test/unittests/heap/cppgc/free-list-unittest.cc", c"list.IsEmpty()", 84);
        let allocated_size =
            accumulate_block(blocks.cbegin(), blocks.cend(), 0, |acc: usize, b: Ptr<Block>| acc.wrapping_add(b.size()))
                as usize;
        expect_eq_2!(
            allocated_size.p(),
            Ptr::to(&mut list.size()),
            usize,
            usize,
            c"allocated_size",
            c"list.Size()",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            88
        );
    }
}

pub static FREE_LIST_TEST_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_add_test_test_info() {
    *FREE_LIST_TEST_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FreeListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Add".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    81,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                81,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                81,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFreeListTestAddTest>(
                    TestFactoryImpl::<FreeListTestAddTest>::new_free_list_test_add_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FreeListTestAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FREE_LIST_TEST_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestAddTestVtable {
    pub destroy: unsafe fn(*mut FreeListTestAddTest),
    pub delete: unsafe fn(*mut FreeListTestAddTest),
    pub set_up: unsafe fn(*mut FreeListTestAddTest),
    pub tear_down: unsafe fn(*mut FreeListTestAddTest),
    pub test_body: unsafe fn(*mut FreeListTestAddTest),
    pub setup: unsafe fn(*mut FreeListTestAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FREE_LIST_TEST_ADD_TEST_VTABLE: rt::Const<(rt::VTable<FreeListTestAddTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FreeListTestAddTestVtable {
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
pub struct FreeListTestAddWastedTest {
    pub base: Test,
}

rt::derives!(FreeListTestAddWastedTest, base: Test);

impl FreeListTestAddWastedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(list = FreeList::construct());
        rt::local!(buffer, rt::Align4<[u8; 8]>);
        (*list).add(FreeListBlock {
            address: (*buffer).0.p().cast(),
            size: size_of::<[u8; size_of::<HeapObjectHeader>()]>(),
        });
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.Size()",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            95
        );
        expect_true_2!(
            list.is_empty(),
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            c"list.IsEmpty()",
            96
        );
    }
}

pub static FREE_LIST_TEST_ADD_WASTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_add_wasted_test_test_info() {
    *FREE_LIST_TEST_ADD_WASTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FreeListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AddWasted".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    91,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                91,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                91,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFreeListTestAddWastedTest>(
                    TestFactoryImpl::<FreeListTestAddWastedTest>::new_free_list_test_add_wasted_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FreeListTestAddWastedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FREE_LIST_TEST_ADD_WASTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestAddWastedTestVtable {
    pub destroy: unsafe fn(*mut FreeListTestAddWastedTest),
    pub delete: unsafe fn(*mut FreeListTestAddWastedTest),
    pub set_up: unsafe fn(*mut FreeListTestAddWastedTest),
    pub tear_down: unsafe fn(*mut FreeListTestAddWastedTest),
    pub test_body: unsafe fn(*mut FreeListTestAddWastedTest),
    pub setup: unsafe fn(*mut FreeListTestAddWastedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FREE_LIST_TEST_ADD_WASTED_TEST_VTABLE: rt::Const<(rt::VTable<FreeListTestAddWastedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FreeListTestAddWastedTestVtable {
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
pub struct FreeListTestClearTest {
    pub base: Test,
}

rt::derives!(FreeListTestClearTest, base: Test);

impl FreeListTestClearTest {
    pub unsafe fn test_body(&self) {
        rt::object!(vector<Block, allocator<Block>>, blocks = create_entries());
        rt::local!(FreeList, list = create_populated_free_list(blocks));
        list.clear();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.Size()",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            103
        );
        expect_true_2!(
            list.is_empty(),
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            c"list.IsEmpty()",
            104
        );
    }
}

pub static FREE_LIST_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_clear_test_test_info() {
    *FREE_LIST_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FreeListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    99,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                99,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                99,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFreeListTestClearTest>(TestFactoryImpl::<
                    FreeListTestClearTest,
                >::new_free_list_test_clear_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FreeListTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FREE_LIST_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestClearTestVtable {
    pub destroy: unsafe fn(*mut FreeListTestClearTest),
    pub delete: unsafe fn(*mut FreeListTestClearTest),
    pub set_up: unsafe fn(*mut FreeListTestClearTest),
    pub tear_down: unsafe fn(*mut FreeListTestClearTest),
    pub test_body: unsafe fn(*mut FreeListTestClearTest),
    pub setup: unsafe fn(*mut FreeListTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FREE_LIST_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<FreeListTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FreeListTestClearTestVtable {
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
pub struct FreeListTestMoveTest {
    pub base: Test,
}

rt::derives!(FreeListTestMoveTest, base: Test);

impl FreeListTestMoveTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(vector<Block, allocator<Block>>, blocks = create_entries());
            rt::local!(FreeList, list1 = create_populated_free_list(blocks));
            let expected_size = list1.size();
            rt::local!(list2 = FreeList::construct_move(list1));
            expect_eq!(
                expected_size.p(),
                Ptr::to(&mut list2.size()),
                usize,
                usize,
                c"expected_size",
                c"list2.Size()",
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
                113
            );
            expect_false!(
                list2.is_empty(),
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
                c"list2.IsEmpty()",
                114
            );
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut list1.size()),
                u32,
                usize,
                c"0u",
                c"list1.Size()",
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
                115
            );
            expect_true_2!(
                list1.is_empty(),
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
                c"list1.IsEmpty()",
                116
            );
        }
        rt::object!(vector<Block, allocator<Block>>, blocks1 = create_entries());
        rt::local!(FreeList, list1 = create_populated_free_list(blocks1));
        let expected_size = list1.size();
        rt::object!(vector<Block, allocator<Block>>, blocks2 = create_entries());
        rt::local!(FreeList, list2 = create_populated_free_list(blocks2));
        list2.assign_move(list1);
        expect_eq!(
            expected_size.p(),
            Ptr::to(&mut list2.size()),
            usize,
            usize,
            c"expected_size",
            c"list2.Size()",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            127
        );
        expect_false!(
            list2.is_empty(),
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            c"list2.IsEmpty()",
            128
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list1.size()),
            u32,
            usize,
            c"0u",
            c"list1.Size()",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            129
        );
        expect_true_2!(
            list1.is_empty(),
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            c"list1.IsEmpty()",
            130
        );
    }
}

pub static FREE_LIST_TEST_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_move_test_test_info() {
    *FREE_LIST_TEST_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FreeListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Move".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    107,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                107,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                107,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFreeListTestMoveTest>(
                    TestFactoryImpl::<FreeListTestMoveTest>::new_free_list_test_move_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FreeListTestMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FREE_LIST_TEST_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestMoveTestVtable {
    pub destroy: unsafe fn(*mut FreeListTestMoveTest),
    pub delete: unsafe fn(*mut FreeListTestMoveTest),
    pub set_up: unsafe fn(*mut FreeListTestMoveTest),
    pub tear_down: unsafe fn(*mut FreeListTestMoveTest),
    pub test_body: unsafe fn(*mut FreeListTestMoveTest),
    pub setup: unsafe fn(*mut FreeListTestMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FREE_LIST_TEST_MOVE_TEST_VTABLE: rt::Const<(rt::VTable<FreeListTestMoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FreeListTestMoveTestVtable {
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
pub struct FreeListTestAppendTest {
    pub base: Test,
}

rt::derives!(FreeListTestAppendTest, base: Test);

impl FreeListTestAppendTest {
    pub unsafe fn test_body(&self) {
        rt::object!(vector<Block, allocator<Block>>, blocks1 = create_entries());
        rt::local!(FreeList, list1 = create_populated_free_list(blocks1));
        let list1_size = list1.size();
        rt::object!(vector<Block, allocator<Block>>, blocks2 = create_entries());
        rt::local!(FreeList, list2 = create_populated_free_list(blocks2));
        let list2_size = list1.size();
        list2.append(list1);
        expect_eq!(
            Ptr::to(&mut list1_size.wrapping_add(list2_size)),
            Ptr::to(&mut list2.size()),
            usize,
            usize,
            c"list1_size + list2_size",
            c"list2.Size()",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            144
        );
        expect_false!(
            list2.is_empty(),
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            c"list2.IsEmpty()",
            145
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list1.size()),
            u32,
            usize,
            c"0u",
            c"list1.Size()",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            146
        );
        expect_true_2!(
            list1.is_empty(),
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            c"list1.IsEmpty()",
            147
        );
    }
}

pub static FREE_LIST_TEST_APPEND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_append_test_test_info() {
    *FREE_LIST_TEST_APPEND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FreeListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Append".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    134,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                134,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                134,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFreeListTestAppendTest>(TestFactoryImpl::<
                    FreeListTestAppendTest,
                >::new_free_list_test_append_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FreeListTestAppendTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FREE_LIST_TEST_APPEND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestAppendTestVtable {
    pub destroy: unsafe fn(*mut FreeListTestAppendTest),
    pub delete: unsafe fn(*mut FreeListTestAppendTest),
    pub set_up: unsafe fn(*mut FreeListTestAppendTest),
    pub tear_down: unsafe fn(*mut FreeListTestAppendTest),
    pub test_body: unsafe fn(*mut FreeListTestAppendTest),
    pub setup: unsafe fn(*mut FreeListTestAppendTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FREE_LIST_TEST_APPEND_TEST_VTABLE: rt::Const<(rt::VTable<FreeListTestAppendTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FreeListTestAppendTestVtable {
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
pub struct FreeListTestContainsTest {
    pub base: Test,
}

rt::derives!(FreeListTestContainsTest, base: Test);

impl FreeListTestContainsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(vector<Block, allocator<Block>>, blocks = create_entries());
        rt::local!(FreeList, list = create_populated_free_list(blocks));
        for block in rt::each(blocks.begin_mut().__i, blocks.end_mut().__i) {
            expect_true_2!(
                list.contains_for_testing(FreeListBlock { address: block.address(), size: block.size() }),
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
                c"list.ContainsForTesting({block.Address(), block.Size()})",
                164
            );
        }
    }
}

pub static FREE_LIST_TEST_CONTAINS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_contains_test_test_info() {
    *FREE_LIST_TEST_CONTAINS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FreeListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Contains".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    159,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                159,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                159,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFreeListTestContainsTest>(TestFactoryImpl::<
                    FreeListTestContainsTest,
                >::new_free_list_test_contains_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FreeListTestContainsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FREE_LIST_TEST_CONTAINS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestContainsTestVtable {
    pub destroy: unsafe fn(*mut FreeListTestContainsTest),
    pub delete: unsafe fn(*mut FreeListTestContainsTest),
    pub set_up: unsafe fn(*mut FreeListTestContainsTest),
    pub tear_down: unsafe fn(*mut FreeListTestContainsTest),
    pub test_body: unsafe fn(*mut FreeListTestContainsTest),
    pub setup: unsafe fn(*mut FreeListTestContainsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FREE_LIST_TEST_CONTAINS_TEST_VTABLE: rt::Const<(rt::VTable<FreeListTestContainsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FreeListTestContainsTestVtable {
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
pub struct FreeListTestAllocateTest {
    pub base: Test,
}

rt::derives!(FreeListTestAllocateTest, base: Test);

impl FreeListTestAllocateTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<Block, allocator<Block>>, blocks = vector::<Block, allocator<Block>>::new());
        blocks.reserve_2(PAGE_SIZE_LOG2);
        for i in TEST_BODY_FREE_LIST_ENTRY_SIZE_LOG2..PAGE_SIZE_LOG2 {
            blocks.emplace_back_with_arg_3::<usize, usize>(Ptr::to(&mut (1 << i)));
        }
        rt::local!(FreeList, list = create_populated_free_list(blocks.p()));
        // Try allocate from the biggest block.
        let range = reversed(blocks.p());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            {
                let block = begin.deref();
                let result = list.allocate(block.size());
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"block.Address()".p(), c"result.address".p(), Ptr::to(&mut block.address()), result.address.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                                183,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                expect_eq_2!(
                    Ptr::to(&mut block.size()),
                    result.size.p(),
                    usize,
                    usize,
                    c"block.Size()",
                    c"result.size",
                    c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
                    184
                );
            }
            begin.inc();
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.Size()",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            187
        );
        expect_true!(list.is_empty(), c"../../test/unittests/heap/cppgc/free-list-unittest.cc", c"list.IsEmpty()", 188);
        // Check that allocation fails for empty list:
        let empty_block = list.allocate(8);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_void(c"nullptr".p(), c"empty_block.address".p(), Ptr::null(), empty_block.address));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                        192,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            empty_block.size.p(),
            u32,
            usize,
            c"0u",
            c"empty_block.size",
            c"../../test/unittests/heap/cppgc/free-list-unittest.cc",
            193
        );
    }
}

pub static FREE_LIST_TEST_ALLOCATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_allocate_test_test_info() {
    *FREE_LIST_TEST_ALLOCATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FreeListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Allocate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    168,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                168,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".p(),
                168,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFreeListTestAllocateTest>(TestFactoryImpl::<
                    FreeListTestAllocateTest,
                >::new_free_list_test_allocate_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const TEST_BODY_FREE_LIST_ENTRY_SIZE_LOG2: usize = 4;

impl FreeListTestAllocateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FREE_LIST_TEST_ALLOCATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestAllocateTestVtable {
    pub destroy: unsafe fn(*mut FreeListTestAllocateTest),
    pub delete: unsafe fn(*mut FreeListTestAllocateTest),
    pub set_up: unsafe fn(*mut FreeListTestAllocateTest),
    pub tear_down: unsafe fn(*mut FreeListTestAllocateTest),
    pub test_body: unsafe fn(*mut FreeListTestAllocateTest),
    pub setup: unsafe fn(*mut FreeListTestAllocateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FREE_LIST_TEST_ALLOCATE_TEST_VTABLE: rt::Const<(rt::VTable<FreeListTestAllocateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FreeListTestAllocateTestVtable {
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
