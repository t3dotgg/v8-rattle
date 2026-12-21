// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/active-system-pages-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrActiveSystemPagesTestAddFullBitsetTest, UniquePtrActiveSystemPagesTestAddTest,
    UniquePtrActiveSystemPagesTestAddUnalignedRangeTest, UniquePtrActiveSystemPagesTestClearTest,
    UniquePtrActiveSystemPagesTestReduceFullBitsetTest, UniquePtrActiveSystemPagesTestReduceTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestAddTest {
    pub base: Test,
}

rt::derives!(ActiveSystemPagesTestAddTest, base: Test);

impl ActiveSystemPagesTestAddTest {
    pub unsafe fn test_body(&self) {
        let pages = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        expect_eq!(
            Ptr::to(&mut pages.add(0, 1, page_size_bits)),
            Ptr::to(&mut 1),
            usize,
            usize,
            c"pages.Add(0, 1, kPageSizeBits)",
            c"size_t{1}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            15
        );
        expect_eq!(
            Ptr::to(&mut pages.add(1, 2, page_size_bits)),
            Ptr::to(&mut 1),
            usize,
            usize,
            c"pages.Add(1, 2, kPageSizeBits)",
            c"size_t{1}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            16
        );
        expect_eq!(
            Ptr::to(&mut pages.add(63, 64, page_size_bits)),
            Ptr::to(&mut 1),
            usize,
            usize,
            c"pages.Add(63, 64, kPageSizeBits)",
            c"size_t{1}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            17
        );
        expect_eq!(
            Ptr::to(&mut pages.size(page_size_bits)),
            Ptr::to(&mut 3),
            usize,
            usize,
            c"pages.Size(kPageSizeBits)",
            c"size_t{3}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            18
        );
        // Try to add page a second time.
        expect_eq_2!(
            Ptr::to(&mut pages.add(0, 2, page_size_bits)),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"pages.Add(0, 2, kPageSizeBits)",
            c"size_t{0}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            21
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ActiveSystemPagesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Add".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    12,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(),
                12,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(),
                12,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrActiveSystemPagesTestAddTest>(
                    TestFactoryImpl::<ActiveSystemPagesTestAddTest>::new_active_system_pages_test_add_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ActiveSystemPagesTestAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ACTIVE_SYSTEM_PAGES_TEST_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestAddTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_TEST_VTABLE: rt::Const<(rt::VTable<ActiveSystemPagesTestAddTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ActiveSystemPagesTestAddTestVtable {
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
pub struct ActiveSystemPagesTestAddUnalignedRangeTest {
    pub base: Test,
}

rt::derives!(ActiveSystemPagesTestAddUnalignedRangeTest, base: Test);

impl ActiveSystemPagesTestAddUnalignedRangeTest {
    pub unsafe fn test_body(&self) {
        let pages = ActiveSystemPages::new();
        let page_size_bits: usize = 12;
        let page_size: usize = 1 << page_size_bits;
        let word_size: usize = 8;
        expect_eq!(
            Ptr::to(&mut pages.add(0, page_size + word_size, page_size_bits)),
            Ptr::to(&mut 2),
            usize,
            usize,
            c"pages.Add(0, kPageSize + kWordSize, kPageSizeBits)",
            c"size_t{2}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            29
        );
        expect_eq!(
            Ptr::to(&mut pages.add(3 * page_size - word_size, 3 * page_size, page_size_bits)),
            Ptr::to(&mut 1),
            usize,
            usize,
            c"pages.Add(3 * kPageSize - kWordSize, 3 * kPageSize, kPageSizeBits)",
            c"size_t{1}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            31
        );
        expect_eq!(
            Ptr::to(&mut pages.add(page_size + word_size, 3 * page_size - word_size, page_size_bits)),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"pages.Add(kPageSize + kWordSize, 3 * kPageSize - kWordSize, kPageSizeBits)",
            c"size_t{0}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            34
        );
        expect_eq_2!(
            Ptr::to(&mut pages.size(page_size_bits)),
            Ptr::to(&mut 3usize.wrapping_mul(page_size)),
            usize,
            usize,
            c"pages.Size(kPageSizeBits)",
            c"size_t{3} * kPageSize",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            35
        );
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_add_unaligned_range_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ActiveSystemPagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddUnalignedRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 24)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(), 24), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(), 24), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrActiveSystemPagesTestAddUnalignedRangeTest>(TestFactoryImpl::<ActiveSystemPagesTestAddUnalignedRangeTest>::new_active_system_pages_test_add_unaligned_range_test())).0).release().cast())
    };
}

impl ActiveSystemPagesTestAddUnalignedRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestAddUnalignedRangeTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ActiveSystemPagesTestAddUnalignedRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ActiveSystemPagesTestAddUnalignedRangeTestVtable {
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
pub struct ActiveSystemPagesTestAddFullBitsetTest {
    pub base: Test,
}

rt::derives!(ActiveSystemPagesTestAddFullBitsetTest, base: Test);

impl ActiveSystemPagesTestAddFullBitsetTest {
    pub unsafe fn test_body(&self) {
        let pages = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        expect_eq!(
            Ptr::to(&mut pages.add(0, 64, page_size_bits)),
            Ptr::to(&mut 64),
            usize,
            usize,
            c"pages.Add(0, 64, kPageSizeBits)",
            c"size_t{64}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            41
        );
        expect_eq!(
            Ptr::to(&mut pages.add(0, 64, page_size_bits)),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"pages.Add(0, 64, kPageSizeBits)",
            c"size_t{0}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            42
        );
        expect_eq_2!(
            Ptr::to(&mut pages.size(page_size_bits)),
            Ptr::to(&mut 64),
            usize,
            usize,
            c"pages.Size(kPageSizeBits)",
            c"size_t{64}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            43
        );
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_add_full_bitset_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ActiveSystemPagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddFullBitset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 38)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(), 38), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(), 38), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrActiveSystemPagesTestAddFullBitsetTest>(TestFactoryImpl::<ActiveSystemPagesTestAddFullBitsetTest>::new_active_system_pages_test_add_full_bitset_test())).0).release().cast())
    };
}

impl ActiveSystemPagesTestAddFullBitsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestAddFullBitsetTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ActiveSystemPagesTestAddFullBitsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ActiveSystemPagesTestAddFullBitsetTestVtable {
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
pub struct ActiveSystemPagesTestReduceTest {
    pub base: Test,
}

rt::derives!(ActiveSystemPagesTestReduceTest, base: Test);

impl ActiveSystemPagesTestReduceTest {
    pub unsafe fn test_body(&self) {
        let original = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        expect_eq!(
            Ptr::to(&mut original.add(0, 3, page_size_bits)),
            Ptr::to(&mut 3),
            usize,
            usize,
            c"original.Add(0, 3, kPageSizeBits)",
            c"size_t{3}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            49
        );
        let updated = ActiveSystemPages::new();
        expect_eq!(
            Ptr::to(&mut updated.add(1, 3, page_size_bits)),
            Ptr::to(&mut 2),
            usize,
            usize,
            c"updated.Add(1, 3, kPageSizeBits)",
            c"size_t{2}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            52
        );
        expect_eq_2!(
            Ptr::to(&mut original.reduce(updated)),
            Ptr::to(&mut 1),
            usize,
            usize,
            c"original.Reduce(updated)",
            c"size_t{1}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            54
        );
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_reduce_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ActiveSystemPagesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Reduce".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    46,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(),
                46,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(),
                46,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrActiveSystemPagesTestReduceTest>(
                    TestFactoryImpl::<ActiveSystemPagesTestReduceTest>::new_active_system_pages_test_reduce_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ActiveSystemPagesTestReduceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestReduceTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_VTABLE: rt::Const<
    (rt::VTable<ActiveSystemPagesTestReduceTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ActiveSystemPagesTestReduceTestVtable {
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
pub struct ActiveSystemPagesTestReduceFullBitsetTest {
    pub base: Test,
}

rt::derives!(ActiveSystemPagesTestReduceFullBitsetTest, base: Test);

impl ActiveSystemPagesTestReduceFullBitsetTest {
    pub unsafe fn test_body(&self) {
        let original = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        expect_eq!(
            Ptr::to(&mut original.add(0, 64, page_size_bits)),
            Ptr::to(&mut 64),
            usize,
            usize,
            c"original.Add(0, 64, kPageSizeBits)",
            c"size_t{64}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            60
        );
        let updated = ActiveSystemPages::new();
        expect_eq!(
            Ptr::to(&mut updated.add(63, 64, page_size_bits)),
            Ptr::to(&mut 1),
            usize,
            usize,
            c"updated.Add(63, 64, kPageSizeBits)",
            c"size_t{1}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            63
        );
        expect_eq_2!(
            Ptr::to(&mut original.reduce(updated)),
            Ptr::to(&mut 63),
            usize,
            usize,
            c"original.Reduce(updated)",
            c"size_t{63}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            65
        );
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_reduce_full_bitset_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ActiveSystemPagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceFullBitset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(), 57), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrActiveSystemPagesTestReduceFullBitsetTest>(TestFactoryImpl::<ActiveSystemPagesTestReduceFullBitsetTest>::new_active_system_pages_test_reduce_full_bitset_test())).0).release().cast())
    };
}

impl ActiveSystemPagesTestReduceFullBitsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestReduceFullBitsetTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ActiveSystemPagesTestReduceFullBitsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ActiveSystemPagesTestReduceFullBitsetTestVtable {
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
pub struct ActiveSystemPagesTestClearTest {
    pub base: Test,
}

rt::derives!(ActiveSystemPagesTestClearTest, base: Test);

impl ActiveSystemPagesTestClearTest {
    pub unsafe fn test_body(&self) {
        let pages = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        expect_eq!(
            Ptr::to(&mut pages.add(0, 64, page_size_bits)),
            Ptr::to(&mut 64),
            usize,
            usize,
            c"pages.Add(0, 64, kPageSizeBits)",
            c"size_t{64}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            71
        );
        expect_eq!(
            Ptr::to(&mut pages.clear()),
            Ptr::to(&mut 64),
            usize,
            usize,
            c"pages.Clear()",
            c"size_t{64}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            72
        );
        expect_eq!(
            Ptr::to(&mut pages.size(page_size_bits)),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"pages.Size(kPageSizeBits)",
            c"size_t{0}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            73
        );
        expect_eq!(
            Ptr::to(&mut pages.add(0, 2, page_size_bits)),
            Ptr::to(&mut 2),
            usize,
            usize,
            c"pages.Add(0, 2, kPageSizeBits)",
            c"size_t{2}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            75
        );
        expect_eq!(
            Ptr::to(&mut pages.clear()),
            Ptr::to(&mut 2),
            usize,
            usize,
            c"pages.Clear()",
            c"size_t{2}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            76
        );
        expect_eq_2!(
            Ptr::to(&mut pages.size(page_size_bits)),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"pages.Size(kPageSizeBits)",
            c"size_t{0}",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc",
            77
        );
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_clear_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ActiveSystemPagesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    68,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(),
                68,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".p(),
                68,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrActiveSystemPagesTestClearTest>(
                    TestFactoryImpl::<ActiveSystemPagesTestClearTest>::new_active_system_pages_test_clear_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ActiveSystemPagesTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestClearTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<ActiveSystemPagesTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ActiveSystemPagesTestClearTestVtable {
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
