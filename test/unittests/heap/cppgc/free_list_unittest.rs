// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/free-list-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::lib::iterator::{__wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::memory::{
    UniquePtrFreeListTestAddTest, UniquePtrFreeListTestAddWastedTest, UniquePtrFreeListTestAllocateTest,
    UniquePtrFreeListTestAppendTest, UniquePtrFreeListTestClearTest, UniquePtrFreeListTestContainsTest,
    UniquePtrFreeListTestEmptyTest, UniquePtrFreeListTestMoveTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorBlockAllocator;
use crate::src::base::iterator::reversed;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::PAGE_SIZE_LOG2;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::test_::unittests::copies::lib::numeric::accumulate_block;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub address: *mut rt::c_void,
    pub size: usize,
}

impl Block {
    #[inline]
    pub unsafe fn new(size: usize) -> Self { Self { address: rt::calloc(1usize, size), size } }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { address: (*other).address, size: (*other).size };
        (*other).address = std::ptr::null_mut::<rt::c_void>();
        (*other).size = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { rt::free((*this).address); }

    #[inline]
    pub unsafe fn address(this: *const Self) -> *mut rt::c_void { (*this).address }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }
}

impl New<usize, false, (), (), (), false> for Block {
    #[inline(always)]
    unsafe fn new(size: usize) -> Self { Block::new(size) }
}

impl New<*mut Block, false, (), (), (), false> for Block {
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { Block::new_move(other) }
}

impl Destroy<(), (), (), 0, 0, 0> for Block {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Block::destroy(this) }
}

pub unsafe fn create_entries(ret: *mut VectorBlockAllocator) {
    *ret = VectorBlockAllocator::new();
    let _vector = rt::guard(ret);
    VectorBlockAllocator::reserve_5(ret, PAGE_SIZE_LOG2);
    for i in FREE_LIST_ENTRY_SIZE_LOG2..PAGE_SIZE_LOG2 {
        VectorBlockAllocator::emplace_back_8::<usize, usize>(ret, &mut (1 << i));
    }
    core::mem::forget(_vector);
}

pub const FREE_LIST_ENTRY_SIZE_LOG2: usize = 4;

pub unsafe fn create_populated_free_list(ret: *mut FreeList, blocks: *const VectorBlockAllocator) {
    FreeList::construct(ret);
    for block in rt::each(VectorBlockAllocator::begin_const(blocks).__i, VectorBlockAllocator::end_const(blocks).__i) {
        FreeList::add(ret, FreeListBlock { address: Block::address(block), size: Block::size(block) });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestEmptyTest {
    pub base: Test,
}

impl FreeListTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(list = FreeList::construct());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::is_empty(list)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list.Size()".as_ptr(),
                &0,
                &FreeList::size(list),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let block = FreeList::allocate(list, 16);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_void(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"block.address".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                block.address,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"block.size".as_ptr(),
                &0,
                &raw const block.size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFreeListTestEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrFreeListTestEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FreeListTestEmptyTest>>(TestFactoryImplVtable::<
                    FreeListTestEmptyTest,
                >::new_free_list_test_empty_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FREE_LIST_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FreeListTestEmptyTestVtable {
            destroy: FreeListTestEmptyTest::destroy,
            delete: |p0| unsafe {
                FreeListTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FreeListTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestAddTest {
    pub base: Test,
}

impl FreeListTestAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(VectorBlockAllocator, blocks = create_entries());
        rt::local!(FreeList, list = create_populated_free_list(blocks));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::is_empty(list)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let allocated_size = accumulate_block(
            VectorBlockAllocator::cbegin(blocks),
            VectorBlockAllocator::cend(blocks),
            0,
            FreeListTestAddTestTestBodyClosure { _empty: 0 },
        ) as usize;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_size".as_ptr(),
                c"list.Size()".as_ptr(),
                &raw const allocated_size,
                &FreeList::size(list),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FREE_LIST_TEST_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_add_test_test_info() {
    *FREE_LIST_TEST_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFreeListTestAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrFreeListTestAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FreeListTestAddTest>>(TestFactoryImplVtable::<
                    FreeListTestAddTest,
                >::new_free_list_test_add_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestAddTestTestBodyClosure {
    pub _empty: u8,
}

impl FreeListTestAddTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, acc: usize, b: *const Block) -> usize { acc.wrapping_add(Block::size(b)) }
}

impl FreeListTestAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FREE_LIST_TEST_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FreeListTestAddTestVtable {
            destroy: FreeListTestAddTest::destroy,
            delete: |p0| unsafe {
                FreeListTestAddTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FreeListTestAddTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestAddWastedTest {
    pub base: Test,
}

impl FreeListTestAddWastedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(list = FreeList::construct());
        rt::local!(buffer, rt::Align4<[u8; 8]>);
        FreeList::add(
            list,
            FreeListBlock {
                address: &raw mut (*buffer).0 as *mut rt::c_void,
                size: size_of::<[u8; size_of::<HeapObjectHeader>()]>(),
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list.Size()".as_ptr(),
                &0,
                &FreeList::size(list),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::is_empty(list)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static FREE_LIST_TEST_ADD_WASTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_add_wasted_test_test_info() {
    *FREE_LIST_TEST_ADD_WASTED_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrFreeListTestAddWastedTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"AddWasted".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        91,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                    91,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                    91,
                ),
                UniquePtrFreeListTestAddWastedTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<FreeListTestAddWastedTest>>(
                        TestFactoryImplVtable::<FreeListTestAddWastedTest>::new_free_list_test_add_wasted_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FreeListTestAddWastedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FREE_LIST_TEST_ADD_WASTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FreeListTestAddWastedTestVtable {
            destroy: FreeListTestAddWastedTest::destroy,
            delete: |p0| unsafe {
                FreeListTestAddWastedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FreeListTestAddWastedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestClearTest {
    pub base: Test,
}

impl FreeListTestClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(VectorBlockAllocator, blocks = create_entries());
        rt::local!(FreeList, list = create_populated_free_list(blocks));
        FreeList::clear(list);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list.Size()".as_ptr(),
                &0,
                &FreeList::size(list),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::is_empty(list)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static FREE_LIST_TEST_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_clear_test_test_info() {
    *FREE_LIST_TEST_CLEAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFreeListTestClearTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                99,
            ),
            UniquePtrFreeListTestClearTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FreeListTestClearTest>>(TestFactoryImplVtable::<
                    FreeListTestClearTest,
                >::new_free_list_test_clear_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTestClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FREE_LIST_TEST_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FreeListTestClearTestVtable {
            destroy: FreeListTestClearTest::destroy,
            delete: |p0| unsafe {
                FreeListTestClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FreeListTestClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestMoveTest {
    pub base: Test,
}

impl FreeListTestMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(VectorBlockAllocator, blocks = create_entries());
            rt::local!(FreeList, list1 = create_populated_free_list(blocks));
            let expected_size = FreeList::size(list1);
            rt::local!(list2 = FreeList::construct_move(list1));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"expected_size".as_ptr(),
                    c"list2.Size()".as_ptr(),
                    &raw const expected_size,
                    &FreeList::size(list2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            113,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(FreeList::is_empty(list2)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size: 53,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list2.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"list1.Size()".as_ptr(),
                    &0,
                    &FreeList::size(list1),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            115,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(FreeList::is_empty(list1)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size: 53,
                                _of: std::marker::PhantomData,
                            },
                            116,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list1.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            rt::object!(VectorBlockAllocator, blocks1 = create_entries());
            rt::local!(FreeList, list1 = create_populated_free_list(blocks1));
            let expected_size = FreeList::size(list1);
            rt::object!(VectorBlockAllocator, blocks2 = create_entries());
            rt::local!(FreeList, list2 = create_populated_free_list(blocks2));
            FreeList::assign_move(list2, list1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"expected_size".as_ptr(),
                    c"list2.Size()".as_ptr(),
                    &raw const expected_size,
                    &FreeList::size(list2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            127,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(FreeList::is_empty(list2)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size: 53,
                                _of: std::marker::PhantomData,
                            },
                            128,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list2.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"list1.Size()".as_ptr(),
                    &0,
                    &FreeList::size(list1),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            129,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(FreeList::is_empty(list1)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size: 53,
                                _of: std::marker::PhantomData,
                            },
                            130,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list1.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static FREE_LIST_TEST_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_move_test_test_info() {
    *FREE_LIST_TEST_MOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFreeListTestMoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Move".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrFreeListTestMoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FreeListTestMoveTest>>(TestFactoryImplVtable::<
                    FreeListTestMoveTest,
                >::new_free_list_test_move_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTestMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FREE_LIST_TEST_MOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FreeListTestMoveTestVtable {
            destroy: FreeListTestMoveTest::destroy,
            delete: |p0| unsafe {
                FreeListTestMoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FreeListTestMoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestAppendTest {
    pub base: Test,
}

impl FreeListTestAppendTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(VectorBlockAllocator, blocks1 = create_entries());
        rt::local!(FreeList, list1 = create_populated_free_list(blocks1));
        let list1_size = FreeList::size(list1);
        rt::object!(VectorBlockAllocator, blocks2 = create_entries());
        rt::local!(FreeList, list2 = create_populated_free_list(blocks2));
        let list2_size = FreeList::size(list1);
        FreeList::append(list2, list1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"list1_size + list2_size".as_ptr(),
                c"list2.Size()".as_ptr(),
                &list1_size.wrapping_add(list2_size),
                &FreeList::size(list2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::is_empty(list2)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list2.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list1.Size()".as_ptr(),
                &0,
                &FreeList::size(list1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::is_empty(list1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list1.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static FREE_LIST_TEST_APPEND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_append_test_test_info() {
    *FREE_LIST_TEST_APPEND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFreeListTestAppendTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Append".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                134,
            ),
            UniquePtrFreeListTestAppendTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FreeListTestAppendTest>>(TestFactoryImplVtable::<
                    FreeListTestAppendTest,
                >::new_free_list_test_append_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTestAppendTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FREE_LIST_TEST_APPEND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FreeListTestAppendTestVtable {
            destroy: FreeListTestAppendTest::destroy,
            delete: |p0| unsafe {
                FreeListTestAppendTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FreeListTestAppendTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestContainsTest {
    pub base: Test,
}

impl FreeListTestContainsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(VectorBlockAllocator, blocks = create_entries());
        rt::local!(FreeList, list = create_populated_free_list(blocks));
        for block in rt::each(VectorBlockAllocator::begin(blocks).__i, VectorBlockAllocator::end(blocks).__i) {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(FreeList::contains_for_testing(
                            list,
                            FreeListBlock { address: Block::address(block), size: Block::size(block) }
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size: 53,
                                _of: std::marker::PhantomData,
                            },
                            164,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list.ContainsForTesting({block.Address(), block.Size()})".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static FREE_LIST_TEST_CONTAINS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_contains_test_test_info() {
    *FREE_LIST_TEST_CONTAINS_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrFreeListTestContainsTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Contains".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        159,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                    159,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                    159,
                ),
                UniquePtrFreeListTestContainsTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<FreeListTestContainsTest>>(
                        TestFactoryImplVtable::<FreeListTestContainsTest>::new_free_list_test_contains_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FreeListTestContainsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FREE_LIST_TEST_CONTAINS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FreeListTestContainsTestVtable {
            destroy: FreeListTestContainsTest::destroy,
            delete: |p0| unsafe {
                FreeListTestContainsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FreeListTestContainsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTestAllocateTest {
    pub base: Test,
}

impl FreeListTestAllocateTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorBlockAllocator, blocks = VectorBlockAllocator::new());
        VectorBlockAllocator::reserve_5(&raw mut blocks, PAGE_SIZE_LOG2);
        for i in TEST_BODY_FREE_LIST_ENTRY_SIZE_LOG2..PAGE_SIZE_LOG2 {
            VectorBlockAllocator::emplace_back_8::<usize, usize>(&raw mut blocks, &mut (1 << i));
        }
        rt::local!(FreeList, list = create_populated_free_list(&raw const blocks));
        // Try allocate from the biggest block.
        let range =
            reversed::<*mut VectorBlockAllocator, reverse_iterator<__wrap_iter<*mut Block>>, VectorBlockAllocator>(
                &raw mut blocks,
            );
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr___wrap_iter::<*mut Block>(begin, end) {
            let block = begin.deref_4() as *const Block;
            let result = FreeList::allocate(list, Block::size(block));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_void_void_3(
                    &raw mut gtest_ar,
                    c"block.Address()".as_ptr(),
                    c"result.address".as_ptr(),
                    &Block::address(block),
                    &raw const result.address,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            183,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"block.Size()".as_ptr(),
                    c"result.size".as_ptr(),
                    &Block::size(block),
                    &raw const result.size,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            184,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            reverse_iterator::<__wrap_iter<*mut Block>>::inc(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list.Size()".as_ptr(),
                &0,
                &FreeList::size(list),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::is_empty(list)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Check that allocation fails for empty list:
        let empty_block = FreeList::allocate(list, 8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_void(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"empty_block.address".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                empty_block.address,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"empty_block.size".as_ptr(),
                &0,
                &raw const empty_block.size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FREE_LIST_TEST_ALLOCATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_free_list_test_allocate_test_test_info() {
    *FREE_LIST_TEST_ALLOCATE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrFreeListTestAllocateTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Allocate".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        168,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                    168,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                    168,
                ),
                UniquePtrFreeListTestAllocateTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<FreeListTestAllocateTest>>(
                        TestFactoryImplVtable::<FreeListTestAllocateTest>::new_free_list_test_allocate_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

pub const TEST_BODY_FREE_LIST_ENTRY_SIZE_LOG2: usize = 4;

impl FreeListTestAllocateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FREE_LIST_TEST_ALLOCATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FreeListTestAllocateTestVtable {
            destroy: FreeListTestAllocateTest::destroy,
            delete: |p0| unsafe {
                FreeListTestAllocateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FreeListTestAllocateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
