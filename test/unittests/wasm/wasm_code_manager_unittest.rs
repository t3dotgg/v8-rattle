// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-code-manager-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::src::base::address_region::AddressRegion;
use crate::src::wasm::wasm_code_manager::DisjointAllocationPool;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_disjoint_allocation_pool_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTest {
    pub base: Test,
}

rt::derives!(DisjointAllocationPoolTest, base: Test);

impl DisjointAllocationPoolTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: DisjointAllocationPoolTestVtable {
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

impl DisjointAllocationPoolTest {
    pub unsafe fn check_pool(
        &self,
        mem: Ptr<DisjointAllocationPool>,
        expected_regions: initializer_list<AddressRegion>,
    ) {
        let regions = mem.regions();
        expect_eq!(
            Ptr::to(&mut regions.size()),
            Ptr::to(&mut expected_regions.size()),
            usize,
            usize,
            c"regions.size()",
            c"expected_regions.size()",
            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc",
            31
        );
        let mut iter = expected_regions.begin();
        let it = regions.begin();
        let e = regions.end();
        while ne_tree_const_iterator(it, e) {
            {
                expect_eq_2!(
                    it.deref(),
                    iter,
                    AddressRegion,
                    AddressRegion,
                    c"*it",
                    c"*iter",
                    c"../../test/unittests/wasm/wasm-code-manager-unittest.cc",
                    34
                );
            }
            it.inc();
            iter = iter.add(1);
        }
    }

    pub unsafe fn check_range(&self, region1: AddressRegion, region2: AddressRegion) {
        expect_eq_2!(
            region1.p(),
            region2.p(),
            AddressRegion,
            AddressRegion,
            c"region1",
            c"region2",
            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc",
            40
        );
    }

    pub unsafe fn make(&self, ret: Ptr<DisjointAllocationPool>, regions: initializer_list<AddressRegion>) {
        ret.construct();
        let _ret = rt::guard(ret);
        for region in rt::each(regions.begin(), regions.end()) {
            ret.merge(*region);
        }
        core::mem::forget(_ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPoolTestConstructEmptyTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestConstructEmptyTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestConstructEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(a = DisjointAllocationPool::construct());
        expect_true!(a.is_empty(), c"../../test/unittests/wasm/wasm-code-manager-unittest.cc", c"a.IsEmpty()", 54);
        self.check_pool(a, initializer_list::new());
        a.merge(AddressRegion::with_address(1, 4));
        self.check_pool(a, initializer_list::of(&[AddressRegion::with_address(1, 4)]));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 52)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 52), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 52), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestConstructEmptyTest>(TestFactoryImpl::<DisjointAllocationPoolTestConstructEmptyTest>::new_disjoint_allocation_pool_test_construct_empty_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestConstructEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestConstructEmptyTestVtable {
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
pub struct DisjointAllocationPoolTestConstructWithRangeTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestConstructWithRangeTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestConstructWithRangeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(a = DisjointAllocationPool::construct_with_region(AddressRegion::with_address(1, 4)));
        expect_false!(a.is_empty(), c"../../test/unittests/wasm/wasm-code-manager-unittest.cc", c"a.IsEmpty()", 62);
        self.check_pool(a, initializer_list::of(&[AddressRegion::with_address(1, 4)]));
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_WITH_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_construct_with_range_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_WITH_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructWithRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 60)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 60), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 60), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestConstructWithRangeTest>(TestFactoryImpl::<DisjointAllocationPoolTestConstructWithRangeTest>::new_disjoint_allocation_pool_test_construct_with_range_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestConstructWithRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_CONSTRUCT_WITH_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestConstructWithRangeTestVtable {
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
pub struct DisjointAllocationPoolTestSimpleExtractTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestSimpleExtractTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestSimpleExtractTest {
    pub unsafe fn test_body(&self) {
        rt::object!(DisjointAllocationPool, a = self.make(initializer_list::of(&[AddressRegion::with_address(1, 4)])));
        let b = a.allocate(2);
        self.check_pool(a, initializer_list::of(&[AddressRegion::with_address(3, 2)]));
        self.check_range(b, AddressRegion::with_address(1, 2));
        a.merge(b);
        self.check_pool(a, initializer_list::of(&[AddressRegion::with_address(1, 4)]));
        expect_eq!(
            Ptr::to(&mut a.regions().size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"a.regions().size()",
            c"uint32_t{1}",
            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc",
            73
        );
        expect_eq!(
            Ptr::to(&mut a.regions().begin().begin()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"a.regions().begin()->begin()",
            c"uint32_t{1}",
            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc",
            74
        );
        expect_eq_2!(
            Ptr::to(&mut a.regions().begin().end()),
            Ptr::to(&mut 5),
            usize,
            u32,
            c"a.regions().begin()->end()",
            c"uint32_t{5}",
            c"../../test/unittests/wasm/wasm-code-manager-unittest.cc",
            75
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_SIMPLE_EXTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_simple_extract_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_SIMPLE_EXTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleExtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 66), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestSimpleExtractTest>(TestFactoryImpl::<DisjointAllocationPoolTestSimpleExtractTest>::new_disjoint_allocation_pool_test_simple_extract_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestSimpleExtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_SIMPLE_EXTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestSimpleExtractTestVtable {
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
pub struct DisjointAllocationPoolTestExtractAllTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestExtractAllTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestExtractAllTest {
    pub unsafe fn test_body(&self) {
        rt::object!(a = DisjointAllocationPool::construct_with_region(AddressRegion::with_address(1, 4)));
        let b = a.allocate(4);
        self.check_range(b, AddressRegion::with_address(1, 4));
        expect_true!(a.is_empty(), c"../../test/unittests/wasm/wasm-code-manager-unittest.cc", c"a.IsEmpty()", 82);
        a.merge(b);
        self.check_pool(a, initializer_list::of(&[AddressRegion::with_address(1, 4)]));
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_ALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_extract_all_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_ALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExtractAll".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 78), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestExtractAllTest>(TestFactoryImpl::<DisjointAllocationPoolTestExtractAllTest>::new_disjoint_allocation_pool_test_extract_all_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestExtractAllTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_ALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestExtractAllTestVtable {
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
pub struct DisjointAllocationPoolTestFailToExtractTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestFailToExtractTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestFailToExtractTest {
    pub unsafe fn test_body(&self) {
        rt::object!(DisjointAllocationPool, a = self.make(initializer_list::of(&[AddressRegion::with_address(1, 4)])));
        let b = a.allocate(5);
        self.check_pool(a, initializer_list::of(&[AddressRegion::with_address(1, 4)]));
        expect_true_2!(b.is_empty(), c"../../test/unittests/wasm/wasm-code-manager-unittest.cc", c"b.is_empty()", 91);
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_fail_to_extract_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"FailToExtract".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 87)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 87), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 87), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestFailToExtractTest>(TestFactoryImpl::<DisjointAllocationPoolTestFailToExtractTest>::new_disjoint_allocation_pool_test_fail_to_extract_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestFailToExtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestFailToExtractTestVtable {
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
pub struct DisjointAllocationPoolTestFailToExtractExactTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestFailToExtractExactTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestFailToExtractExactTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            DisjointAllocationPool,
            a = self
                .make(initializer_list::of(&[AddressRegion::with_address(1, 4), AddressRegion::with_address(10, 4)]))
        );
        let b = a.allocate(5);
        self.check_pool(
            a,
            initializer_list::of(&[AddressRegion::with_address(1, 4), AddressRegion::with_address(10, 4)]),
        );
        expect_true_2!(b.is_empty(), c"../../test/unittests/wasm/wasm-code-manager-unittest.cc", c"b.is_empty()", 98);
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_EXACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_fail_to_extract_exact_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_EXACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"FailToExtractExact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 94), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestFailToExtractExactTest>(TestFactoryImpl::<DisjointAllocationPoolTestFailToExtractExactTest>::new_disjoint_allocation_pool_test_fail_to_extract_exact_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestFailToExtractExactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_FAIL_TO_EXTRACT_EXACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestFailToExtractExactTestVtable {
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
pub struct DisjointAllocationPoolTestExtractExactTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestExtractExactTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestExtractExactTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            DisjointAllocationPool,
            a = self
                .make(initializer_list::of(&[AddressRegion::with_address(1, 4), AddressRegion::with_address(10, 5)]))
        );
        let b = a.allocate(5);
        self.check_pool(a, initializer_list::of(&[AddressRegion::with_address(1, 4)]));
        self.check_range(b, AddressRegion::with_address(10, 5));
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_EXACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_extract_exact_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_EXACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExtractExact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 101), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestExtractExactTest>(TestFactoryImpl::<DisjointAllocationPoolTestExtractExactTest>::new_disjoint_allocation_pool_test_extract_exact_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestExtractExactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_EXTRACT_EXACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestExtractExactTestVtable {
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
pub struct DisjointAllocationPoolTestMergingTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestMergingTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestMergingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            DisjointAllocationPool,
            a = self
                .make(initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 5)]))
        );
        a.merge(AddressRegion::with_address(15, 5));
        self.check_pool(a, initializer_list::of(&[AddressRegion::with_address(10, 15)]));
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"Merging".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 108)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 108), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 108), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestMergingTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingTest>::new_disjoint_allocation_pool_test_merging_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestMergingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestMergingTestVtable {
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
pub struct DisjointAllocationPoolTestMergingFirstTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestMergingFirstTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestMergingFirstTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            DisjointAllocationPool,
            a = self
                .make(initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 5)]))
        );
        a.merge(AddressRegion::with_address(5, 5));
        self.check_pool(
            a,
            initializer_list::of(&[AddressRegion::with_address(5, 10), AddressRegion::with_address(20, 5)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_first_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergingFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 114)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 114), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestMergingFirstTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingFirstTest>::new_disjoint_allocation_pool_test_merging_first_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestMergingFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_FIRST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestMergingFirstTestVtable {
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
pub struct DisjointAllocationPoolTestMergingAboveTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestMergingAboveTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestMergingAboveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            DisjointAllocationPool,
            a = self
                .make(initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(25, 5)]))
        );
        a.merge(AddressRegion::with_address(20, 5));
        self.check_pool(
            a,
            initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 10)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_ABOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_above_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_ABOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergingAbove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 120)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 120), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 120), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestMergingAboveTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingAboveTest>::new_disjoint_allocation_pool_test_merging_above_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestMergingAboveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_ABOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestMergingAboveTestVtable {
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
pub struct DisjointAllocationPoolTestMergingMoreTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestMergingMoreTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestMergingMoreTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            DisjointAllocationPool,
            a = self.make(initializer_list::of(&[
                AddressRegion::with_address(10, 5),
                AddressRegion::with_address(20, 5),
                AddressRegion::with_address(30, 5)
            ]))
        );
        a.merge(AddressRegion::with_address(15, 5));
        a.merge(AddressRegion::with_address(25, 5));
        self.check_pool(a, initializer_list::of(&[AddressRegion::with_address(10, 25)]));
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_MORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_more_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_MORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergingMore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 126)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 126), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 126), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestMergingMoreTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingMoreTest>::new_disjoint_allocation_pool_test_merging_more_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestMergingMoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_MORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestMergingMoreTestVtable {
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
pub struct DisjointAllocationPoolTestMergingSkipTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestMergingSkipTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestMergingSkipTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            DisjointAllocationPool,
            a = self.make(initializer_list::of(&[
                AddressRegion::with_address(10, 5),
                AddressRegion::with_address(20, 5),
                AddressRegion::with_address(30, 5)
            ]))
        );
        a.merge(AddressRegion::with_address(25, 5));
        self.check_pool(
            a,
            initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 15)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_skip_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergingSkip".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 133)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 133), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestMergingSkipTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingSkipTest>::new_disjoint_allocation_pool_test_merging_skip_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestMergingSkipTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestMergingSkipTestVtable {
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
pub struct DisjointAllocationPoolTestMergingSkipLargerSrcTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestMergingSkipLargerSrcTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestMergingSkipLargerSrcTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            DisjointAllocationPool,
            a = self.make(initializer_list::of(&[
                AddressRegion::with_address(10, 5),
                AddressRegion::with_address(20, 5),
                AddressRegion::with_address(30, 5)
            ]))
        );
        a.merge(AddressRegion::with_address(25, 5));
        a.merge(AddressRegion::with_address(35, 5));
        self.check_pool(
            a,
            initializer_list::of(&[AddressRegion::with_address(10, 5), AddressRegion::with_address(20, 20)]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_skip_larger_src_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergingSkipLargerSrc".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 139)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 139), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 139), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestMergingSkipLargerSrcTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingSkipLargerSrcTest>::new_disjoint_allocation_pool_test_merging_skip_larger_src_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestMergingSkipLargerSrcTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestMergingSkipLargerSrcTestVtable {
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
pub struct DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest {
    pub base: DisjointAllocationPoolTest,
}

rt::derives!(DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest, base: DisjointAllocationPoolTest);

impl DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            DisjointAllocationPool,
            a = self.make(initializer_list::of(&[
                AddressRegion::with_address(10, 5),
                AddressRegion::with_address(20, 5),
                AddressRegion::with_address(30, 5)
            ]))
        );
        a.merge(AddressRegion::with_address(25, 5));
        a.merge(AddressRegion::with_address(36, 4));
        self.check_pool(
            a,
            initializer_list::of(&[
                AddressRegion::with_address(10, 5),
                AddressRegion::with_address(20, 15),
                AddressRegion::with_address(36, 4),
            ]),
        );
    }
}

pub static DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_WITH_GAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_disjoint_allocation_pool_test_merging_skip_larger_src_with_gap_test_test_info() {
    *DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_WITH_GAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisjointAllocationPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergingSkipLargerSrcWithGap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 146)).0), get_type_id_disjoint_allocation_pool_test(), SuiteApiResolver::<DisjointAllocationPoolTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 146), SuiteApiResolver::<DisjointAllocationPoolTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-manager-unittest.cc".p(), 146), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest>(TestFactoryImpl::<DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest>::new_disjoint_allocation_pool_test_merging_skip_larger_src_with_gap_test())).0).release().cast())
    };
}

impl DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DisjointAllocationPoolTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(DISJOINT_ALLOCATION_POOL_TEST_MERGING_SKIP_LARGER_SRC_WITH_GAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DisjointAllocationPoolTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DisjointAllocationPoolTestMergingSkipLargerSrcWithGapTestVtable {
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
