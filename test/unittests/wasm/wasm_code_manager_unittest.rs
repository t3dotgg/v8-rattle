// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-code-manager-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrDisjointAllocationPoolTestConstructEmptyTest, UniquePtrDisjointAllocationPoolTestConstructWithRangeTest,
    UniquePtrDisjointAllocationPoolTestExtractAllTest, UniquePtrDisjointAllocationPoolTestExtractExactTest,
    UniquePtrDisjointAllocationPoolTestFailToExtractExactTest, UniquePtrDisjointAllocationPoolTestFailToExtractTest,
    UniquePtrDisjointAllocationPoolTestMergingAboveTest, UniquePtrDisjointAllocationPoolTestMergingFirstTest,
    UniquePtrDisjointAllocationPoolTestMergingMoreTest, UniquePtrDisjointAllocationPoolTestMergingSkipLargerSrcTest,
    UniquePtrDisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest,
    UniquePtrDisjointAllocationPoolTestMergingSkipTest, UniquePtrDisjointAllocationPoolTestMergingTest,
    UniquePtrDisjointAllocationPoolTestSimpleExtractTest, allocator, make_unique,
};
use crate::lib::set::SetAddressRegion;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::src::base::address_region::AddressRegion;
use crate::src::wasm::wasm_code_manager::DisjointAllocationPool;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_disjoint_allocation_pool_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest {
    pub base: Test,
}

impl DisjointAllocationPoolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_VTABLE: rt::Const<(rt::VTable<DisjointAllocationPoolTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DisjointAllocationPoolTestVtable {
            destroy: DisjointAllocationPoolTest::destroy,
            delete: |p0| unsafe {
                DisjointAllocationPoolTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl DisjointAllocationPoolTest {
    pub unsafe fn check_pool(
        this: *mut Self,
        mem: *const DisjointAllocationPool,
        expected_regions: initializer_list<AddressRegion>,
    ) {
        let regions = DisjointAllocationPool::regions(mem);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"regions.size()".as_ptr(),
                c"expected_regions.size()".as_ptr(),
                &SetAddressRegion::size(regions),
                &expected_regions.size(),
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
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut iter = expected_regions.begin();
        let mut it = SetAddressRegion::begin(regions);
        let e = SetAddressRegion::end(regions);
        while ne_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(it, e) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<AddressRegion, AddressRegion>(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"*iter".as_ptr(),
                    __tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::deref::<
                        AddressRegion,
                    >(&raw const it),
                    iter,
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
                            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                            34,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            __tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::inc(&raw mut it);
            iter = iter.add(1);
        }
    }

    pub unsafe fn check_range(this: *mut Self, region1: AddressRegion, region2: AddressRegion) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AddressRegion, AddressRegion>(
                &raw mut gtest_ar,
                c"region1".as_ptr(),
                c"region2".as_ptr(),
                &raw const region1,
                &raw const region2,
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
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    pub unsafe fn make(ret: *mut DisjointAllocationPool, this: *mut Self, regions: initializer_list<AddressRegion>) {
        DisjointAllocationPool::construct(ret);
        let _ret = rt::guard(ret);
        for region in rt::each(regions.begin(), regions.end()) {
            DisjointAllocationPool::merge(ret, *region);
        }
        core::mem::forget(_ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestConstructEmptyTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestConstructEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(a = DisjointAllocationPool::construct());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DisjointAllocationPool::is_empty(a)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc"),
                        54,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::<AddressRegion>::new(),
        );
        DisjointAllocationPool::merge(a, AddressRegion::with_address(1, 4));
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(1, 4)]),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConstructEmpty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 52)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 52), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 52), UniquePtrDisjointAllocationPoolTestConstructEmptyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestConstructEmptyTest>, UniquePtrDisjointAllocationPoolTestConstructEmptyTest>(TestFactoryImpl::<DisjointAllocationPoolTestConstructEmptyTest>::new_disjoint_allocation_pool_test_construct_empty_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestConstructEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestConstructEmptyTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestConstructEmptyTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestConstructEmptyTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestConstructEmptyTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestConstructEmptyTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestConstructEmptyTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestConstructEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestConstructEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestConstructEmptyTestVtable {
        destroy: DisjointAllocationPoolTestConstructEmptyTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestConstructEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestConstructEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestConstructWithRangeTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestConstructWithRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(a = DisjointAllocationPool::construct_with_region(AddressRegion::with_address(1, 4)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DisjointAllocationPool::is_empty(a)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc"),
                        62,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(1, 4)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_WITH_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_construct_with_range_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_WITH_RANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConstructWithRange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 60)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 60), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 60), UniquePtrDisjointAllocationPoolTestConstructWithRangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestConstructWithRangeTest>, UniquePtrDisjointAllocationPoolTestConstructWithRangeTest>(TestFactoryImpl::<DisjointAllocationPoolTestConstructWithRangeTest>::new_disjoint_allocation_pool_test_construct_with_range_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestConstructWithRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_WITH_RANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestConstructWithRangeTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestConstructWithRangeTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestConstructWithRangeTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestConstructWithRangeTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestConstructWithRangeTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestConstructWithRangeTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestConstructWithRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_WITH_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestConstructWithRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestConstructWithRangeTestVtable {
        destroy: DisjointAllocationPoolTestConstructWithRangeTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestConstructWithRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestConstructWithRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestSimpleExtractTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestSimpleExtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[AddressRegion::with_address(1, 4)])
            )
        );
        let b = DisjointAllocationPool::allocate(a, 2);
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(3, 2)]),
        );
        DisjointAllocationPoolTest::check_range(
            this as *mut DisjointAllocationPoolTest,
            b,
            AddressRegion::with_address(1, 2),
        );
        DisjointAllocationPool::merge(a, b);
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(1, 4)]),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"a.regions().size()".as_ptr(),
                c"uint32_t{1}".as_ptr(),
                &SetAddressRegion::size(DisjointAllocationPool::regions(a)),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"a.regions().begin()->begin()".as_ptr(),
                c"uint32_t{1}".as_ptr(),
                &(*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(
                    &SetAddressRegion::begin(DisjointAllocationPool::regions(a)),
                ))
                .begin(),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"a.regions().begin()->end()".as_ptr(),
                c"uint32_t{5}".as_ptr(),
                &(*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(
                    &SetAddressRegion::begin(DisjointAllocationPool::regions(a)),
                ))
                .end(),
                &5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_SIMPLE_EXTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_simple_extract_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_SIMPLE_EXTRACT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SimpleExtract".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 66)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 66), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 66), UniquePtrDisjointAllocationPoolTestSimpleExtractTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestSimpleExtractTest>, UniquePtrDisjointAllocationPoolTestSimpleExtractTest>(TestFactoryImpl::<DisjointAllocationPoolTestSimpleExtractTest>::new_disjoint_allocation_pool_test_simple_extract_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestSimpleExtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_SIMPLE_EXTRACT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestSimpleExtractTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestSimpleExtractTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestSimpleExtractTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestSimpleExtractTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestSimpleExtractTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestSimpleExtractTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestSimpleExtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_SIMPLE_EXTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestSimpleExtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestSimpleExtractTestVtable {
        destroy: DisjointAllocationPoolTestSimpleExtractTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestSimpleExtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestSimpleExtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestExtractAllTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestExtractAllTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(a = DisjointAllocationPool::construct_with_region(AddressRegion::with_address(1, 4)));
        let b = DisjointAllocationPool::allocate(a, 4);
        DisjointAllocationPoolTest::check_range(
            this as *mut DisjointAllocationPoolTest,
            b,
            AddressRegion::with_address(1, 4),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DisjointAllocationPool::is_empty(a)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc"),
                        82,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        DisjointAllocationPool::merge(a, b);
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(1, 4)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_ALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_extract_all_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_ALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ExtractAll".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 78)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 78), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 78), UniquePtrDisjointAllocationPoolTestExtractAllTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestExtractAllTest>, UniquePtrDisjointAllocationPoolTestExtractAllTest>(TestFactoryImpl::<DisjointAllocationPoolTestExtractAllTest>::new_disjoint_allocation_pool_test_extract_all_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestExtractAllTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_ALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestExtractAllTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestExtractAllTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestExtractAllTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestExtractAllTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestExtractAllTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestExtractAllTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestExtractAllTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_ALL_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestExtractAllTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestExtractAllTestVtable {
        destroy: DisjointAllocationPoolTestExtractAllTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestExtractAllTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestExtractAllTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestFailToExtractTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestFailToExtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[AddressRegion::with_address(1, 4)])
            )
        );
        let b = DisjointAllocationPool::allocate(a, 5);
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(1, 4)]),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(b.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc"),
                        91,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"b.is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_fail_to_extract_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FailToExtract".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 87)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 87), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 87), UniquePtrDisjointAllocationPoolTestFailToExtractTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestFailToExtractTest>, UniquePtrDisjointAllocationPoolTestFailToExtractTest>(TestFactoryImpl::<DisjointAllocationPoolTestFailToExtractTest>::new_disjoint_allocation_pool_test_fail_to_extract_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestFailToExtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestFailToExtractTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestFailToExtractTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestFailToExtractTestVtable {
        destroy: DisjointAllocationPoolTestFailToExtractTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestFailToExtractTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestFailToExtractTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestFailToExtractExactTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestFailToExtractExactTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[AddressRegion::with_address(1, 4), AddressRegion::with_address(10, 4)])
            )
        );
        let b = DisjointAllocationPool::allocate(a, 5);
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(1, 4), AddressRegion::with_address(10, 4)]),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(b.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc"),
                        98,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"b.is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_EXACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_fail_to_extract_exact_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_EXACT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FailToExtractExact".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 94)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 94), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 94), UniquePtrDisjointAllocationPoolTestFailToExtractExactTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestFailToExtractExactTest>, UniquePtrDisjointAllocationPoolTestFailToExtractExactTest>(TestFactoryImpl::<DisjointAllocationPoolTestFailToExtractExactTest>::new_disjoint_allocation_pool_test_fail_to_extract_exact_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestFailToExtractExactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_EXACT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestFailToExtractExactTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractExactTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractExactTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractExactTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractExactTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractExactTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestFailToExtractExactTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_EXACT_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestFailToExtractExactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestFailToExtractExactTestVtable {
        destroy: DisjointAllocationPoolTestFailToExtractExactTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestFailToExtractExactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestFailToExtractExactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestExtractExactTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestExtractExactTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[AddressRegion::with_address(1, 4), AddressRegion::with_address(10, 5)])
            )
        );
        let b = DisjointAllocationPool::allocate(a, 5);
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(1, 4)]),
        );
        DisjointAllocationPoolTest::check_range(
            this as *mut DisjointAllocationPoolTest,
            b,
            AddressRegion::with_address(10, 5),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_EXACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_extract_exact_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_EXACT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ExtractExact".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 101)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 101), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 101), UniquePtrDisjointAllocationPoolTestExtractExactTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestExtractExactTest>, UniquePtrDisjointAllocationPoolTestExtractExactTest>(TestFactoryImpl::<DisjointAllocationPoolTestExtractExactTest>::new_disjoint_allocation_pool_test_extract_exact_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestExtractExactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_EXACT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestExtractExactTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestExtractExactTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestExtractExactTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestExtractExactTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestExtractExactTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestExtractExactTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestExtractExactTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_EXACT_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestExtractExactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestExtractExactTestVtable {
        destroy: DisjointAllocationPoolTestExtractExactTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestExtractExactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestExtractExactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestMergingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 5)])
            )
        );
        DisjointAllocationPool::merge(a, AddressRegion::with_address(15, 5));
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(10, 15)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Merging".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 108)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 108), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 108), UniquePtrDisjointAllocationPoolTestMergingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestMergingTest>, UniquePtrDisjointAllocationPoolTestMergingTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingTest>::new_disjoint_allocation_pool_test_merging_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestMergingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestMergingTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestMergingTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestMergingTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestMergingTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestMergingTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestMergingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestMergingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestMergingTestVtable {
        destroy: DisjointAllocationPoolTestMergingTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestMergingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestMergingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingFirstTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestMergingFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 5)])
            )
        );
        DisjointAllocationPool::merge(a, AddressRegion::with_address(5, 5));
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(5, 10), AddressRegion::with_address(20, 5)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_first_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_FIRST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergingFirst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 114)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 114), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 114), UniquePtrDisjointAllocationPoolTestMergingFirstTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestMergingFirstTest>, UniquePtrDisjointAllocationPoolTestMergingFirstTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingFirstTest>::new_disjoint_allocation_pool_test_merging_first_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestMergingFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_FIRST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingFirstTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestMergingFirstTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestMergingFirstTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestMergingFirstTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestMergingFirstTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestMergingFirstTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestMergingFirstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_FIRST_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestMergingFirstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestMergingFirstTestVtable {
        destroy: DisjointAllocationPoolTestMergingFirstTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestMergingFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestMergingFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingAboveTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestMergingAboveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(25, 5)])
            )
        );
        DisjointAllocationPool::merge(a, AddressRegion::with_address(20, 5));
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 10)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_ABOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_above_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_ABOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergingAbove".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 120)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 120), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 120), UniquePtrDisjointAllocationPoolTestMergingAboveTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestMergingAboveTest>, UniquePtrDisjointAllocationPoolTestMergingAboveTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingAboveTest>::new_disjoint_allocation_pool_test_merging_above_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestMergingAboveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_ABOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingAboveTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestMergingAboveTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestMergingAboveTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestMergingAboveTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestMergingAboveTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestMergingAboveTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestMergingAboveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_ABOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestMergingAboveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestMergingAboveTestVtable {
        destroy: DisjointAllocationPoolTestMergingAboveTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestMergingAboveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestMergingAboveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingMoreTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestMergingMoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[
                    AddressRegion::with_address(10, 5),
                    AddressRegion::with_address(20, 5),
                    AddressRegion::with_address(30, 5)
                ])
            )
        );
        DisjointAllocationPool::merge(a, AddressRegion::with_address(15, 5));
        DisjointAllocationPool::merge(a, AddressRegion::with_address(25, 5));
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(10, 25)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_MORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_more_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_MORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergingMore".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 126)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 126), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 126), UniquePtrDisjointAllocationPoolTestMergingMoreTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestMergingMoreTest>, UniquePtrDisjointAllocationPoolTestMergingMoreTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingMoreTest>::new_disjoint_allocation_pool_test_merging_more_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestMergingMoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_MORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingMoreTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestMergingMoreTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestMergingMoreTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestMergingMoreTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestMergingMoreTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestMergingMoreTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestMergingMoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_MORE_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestMergingMoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestMergingMoreTestVtable {
        destroy: DisjointAllocationPoolTestMergingMoreTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestMergingMoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestMergingMoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingSkipTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestMergingSkipTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[
                    AddressRegion::with_address(10, 5),
                    AddressRegion::with_address(20, 5),
                    AddressRegion::with_address(30, 5)
                ])
            )
        );
        DisjointAllocationPool::merge(a, AddressRegion::with_address(25, 5));
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 15)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_skip_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergingSkip".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 133)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 133), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 133), UniquePtrDisjointAllocationPoolTestMergingSkipTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestMergingSkipTest>, UniquePtrDisjointAllocationPoolTestMergingSkipTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingSkipTest>::new_disjoint_allocation_pool_test_merging_skip_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestMergingSkipTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingSkipTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestMergingSkipTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestMergingSkipTestVtable {
        destroy: DisjointAllocationPoolTestMergingSkipTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestMergingSkipTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestMergingSkipTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingSkipLargerSrcTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestMergingSkipLargerSrcTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[
                    AddressRegion::with_address(10, 5),
                    AddressRegion::with_address(20, 5),
                    AddressRegion::with_address(30, 5)
                ])
            )
        );
        DisjointAllocationPool::merge(a, AddressRegion::with_address(25, 5));
        DisjointAllocationPool::merge(a, AddressRegion::with_address(35, 5));
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 20)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_skip_larger_src_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergingSkipLargerSrc".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 139)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 139), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 139), UniquePtrDisjointAllocationPoolTestMergingSkipLargerSrcTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestMergingSkipLargerSrcTest>, UniquePtrDisjointAllocationPoolTestMergingSkipLargerSrcTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingSkipLargerSrcTest>::new_disjoint_allocation_pool_test_merging_skip_larger_src_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestMergingSkipLargerSrcTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingSkipLargerSrcTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcTest),
    pub setup: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestMergingSkipLargerSrcTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestMergingSkipLargerSrcTestVtable {
        destroy: DisjointAllocationPoolTestMergingSkipLargerSrcTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestMergingSkipLargerSrcTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestMergingSkipLargerSrcTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest {
    pub base: DisjointAllocationPoolTest,
}

impl DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            DisjointAllocationPool,
            a = DisjointAllocationPoolTest::make(
                this as *mut DisjointAllocationPoolTest,
                initializer_list::of(&[
                    AddressRegion::with_address(10, 5),
                    AddressRegion::with_address(20, 5),
                    AddressRegion::with_address(30, 5)
                ])
            )
        );
        DisjointAllocationPool::merge(a, AddressRegion::with_address(25, 5));
        DisjointAllocationPool::merge(a, AddressRegion::with_address(36, 4));
        DisjointAllocationPoolTest::check_pool(
            this as *mut DisjointAllocationPoolTest,
            a,
            initializer_list::of(&[
                AddressRegion::with_address(10, 5),
                AddressRegion::with_address(20, 15),
                AddressRegion::with_address(36, 4),
            ]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_WITH_GAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_skip_larger_src_with_gap_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_WITH_GAP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DisjointAllocationPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergingSkipLargerSrcWithGap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 146)).0, get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 146), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".as_ptr(), 146), UniquePtrDisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest>, UniquePtrDisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest>::new_disjoint_allocation_pool_test_merging_skip_larger_src_with_gap_test())).0) as *mut TestFactoryBase)
    };
}

impl DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DisjointAllocationPoolTest::construct(this as *mut DisjointAllocationPoolTest);
        (*this).base.base.vptr = rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_WITH_GAP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DisjointAllocationPoolTest::destroy(this as *mut DisjointAllocationPoolTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTestVtable {
    pub destroy: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest),
    pub delete: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest),
    pub set_up: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest),
    pub tear_down: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest),
    pub test_body: unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest),
    pub setup:
        unsafe fn(*mut DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_WITH_GAP_TEST_VTABLE: rt::Const<(
    rt::VTable<DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTestVtable {
        destroy: DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest::destroy,
        delete: |p0| unsafe {
            DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
