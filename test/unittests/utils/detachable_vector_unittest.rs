// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/detachable-vector-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrDetachableVectorAfterFreeIsEmptyTest, UniquePtrDetachableVectorConstructIsEmptyTest,
    UniquePtrDetachableVectorDetachLeaksBackingStoreTest, UniquePtrDetachableVectorPushAddsElementTest,
    UniquePtrDetachableVectorPushAndPopWithReallocationTest, UniquePtrDetachableVectorShrinkToFitTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::utils::detachable_vector::{DetachableVector, MINIMUM_CAPACITY};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorConstructIsEmptyTest {
    pub base: Test,
}

rt::derives!(DetachableVectorConstructIsEmptyTest, base: Test);

impl DetachableVectorConstructIsEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(DetachableVector<i32>, v = DetachableVector::<i32>::new());
        let empty_size: usize = 0;
        expect_eq!(
            empty_size.p(),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"empty_size",
            c"v.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            16
        );
        expect_true_2!(v.empty(), c"../../test/unittests/utils/detachable-vector-unittest.cc", c"v.empty()", 17);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DetachableVector".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructIsEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 12)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 12), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 12), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDetachableVectorConstructIsEmptyTest>(TestFactoryImpl::<DetachableVectorConstructIsEmptyTest>::new_detachable_vector_construct_is_empty_test())).0).release().cast())
    };
}

impl DetachableVectorConstructIsEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DETACHABLE_VECTOR_CONSTRUCT_IS_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorConstructIsEmptyTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub delete: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub set_up: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub tear_down: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub test_body: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub setup: unsafe fn(*mut DetachableVectorConstructIsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_CONSTRUCT_IS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorConstructIsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DetachableVectorConstructIsEmptyTestVtable {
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
pub struct DetachableVectorPushAddsElementTest {
    pub base: Test,
}

rt::derives!(DetachableVectorPushAddsElementTest, base: Test);

impl DetachableVectorPushAddsElementTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(DetachableVector<i32>, v = DetachableVector::<i32>::new());
        v.push_back(Ptr::to(&mut 1));
        expect_eq!(
            Ptr::to(&mut 1),
            v.front(),
            i32,
            i32,
            c"1",
            c"v.front()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            25
        );
        expect_eq!(
            Ptr::to(&mut 1),
            v.back(),
            i32,
            i32,
            c"1",
            c"v.back()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            26
        );
        expect_eq!(
            Ptr::to(&mut 1),
            v.at(0),
            i32,
            i32,
            c"1",
            c"v.at(0)",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            27
        );
        let one_size: usize = 1;
        expect_eq!(
            one_size.p(),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"one_size",
            c"v.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            29
        );
        expect_false_2!(v.empty(), c"../../test/unittests/utils/detachable-vector-unittest.cc", c"v.empty()", 30);
    }
}

pub static DETACHABLE_VECTOR_PUSH_ADDS_ELEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_detachable_vector_push_adds_element_test_test_info() {
    *DETACHABLE_VECTOR_PUSH_ADDS_ELEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DetachableVector".p(), rt::zeroed!(allocator<i8>))).0), c"PushAddsElement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 20)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 20), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 20), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDetachableVectorPushAddsElementTest>(TestFactoryImpl::<DetachableVectorPushAddsElementTest>::new_detachable_vector_push_adds_element_test())).0).release().cast())
    };
}

impl DetachableVectorPushAddsElementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DETACHABLE_VECTOR_PUSH_ADDS_ELEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorPushAddsElementTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub delete: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub set_up: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub tear_down: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub test_body: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub setup: unsafe fn(*mut DetachableVectorPushAddsElementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_PUSH_ADDS_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorPushAddsElementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DetachableVectorPushAddsElementTestVtable {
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
pub struct DetachableVectorAfterFreeIsEmptyTest {
    pub base: Test,
}

rt::derives!(DetachableVectorAfterFreeIsEmptyTest, base: Test);

impl DetachableVectorAfterFreeIsEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(DetachableVector<i32>, v = DetachableVector::<i32>::new());
        v.push_back(Ptr::to(&mut 1));
        v.free();
        let empty_size: usize = 0;
        expect_eq!(
            empty_size.p(),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"empty_size",
            c"v.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            40
        );
        expect_true_2!(v.empty(), c"../../test/unittests/utils/detachable-vector-unittest.cc", c"v.empty()", 41);
    }
}

pub static DETACHABLE_VECTOR_AFTER_FREE_IS_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_detachable_vector_after_free_is_empty_test_test_info() {
    *DETACHABLE_VECTOR_AFTER_FREE_IS_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DetachableVector".p(), rt::zeroed!(allocator<i8>))).0), c"AfterFreeIsEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 33)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 33), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 33), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDetachableVectorAfterFreeIsEmptyTest>(TestFactoryImpl::<DetachableVectorAfterFreeIsEmptyTest>::new_detachable_vector_after_free_is_empty_test())).0).release().cast())
    };
}

impl DetachableVectorAfterFreeIsEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DETACHABLE_VECTOR_AFTER_FREE_IS_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorAfterFreeIsEmptyTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub delete: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub set_up: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub tear_down: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub test_body: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub setup: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_AFTER_FREE_IS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorAfterFreeIsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DetachableVectorAfterFreeIsEmptyTestVtable {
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

/// This test relies on ASAN to detect leaks and double-frees.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorDetachLeaksBackingStoreTest {
    pub base: Test,
}

rt::derives!(DetachableVectorDetachLeaksBackingStoreTest, base: Test);

impl DetachableVectorDetachLeaksBackingStoreTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(DetachableVector<i32>, v = DetachableVector::<i32>::new());
        rt::scoped!(DetachableVector<i32>, v2 = DetachableVector::<i32>::new());
        let one_size: usize = 1;
        expect_true!(v2.empty(), c"../../test/unittests/utils/detachable-vector-unittest.cc", c"v2.empty()", 50);
        // Force allocation of the backing store.
        v.push_back(Ptr::to(&mut 1));
        // Bit-copy the data structure.
        rt::memcpy_inline(v2.p().cast::<rt::c_void>(), v.p().cast::<rt::c_void>(), size_of::<DetachableVector<i32>>());
        // The backing store should be leaked here - free was not called.
        v.detach();
        // We have transferred the backing store to the second vector.
        expect_eq!(
            one_size.p(),
            Ptr::to(&mut v2.size()),
            usize,
            usize,
            c"one_size",
            c"v2.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            60
        );
        expect_true!(v.empty(), c"../../test/unittests/utils/detachable-vector-unittest.cc", c"v.empty()", 61);
        // The destructor of v2 will release the backing store.
    }
}

pub static DETACHABLE_VECTOR_DETACH_LEAKS_BACKING_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_detachable_vector_detach_leaks_backing_store_test_test_info() {
    *DETACHABLE_VECTOR_DETACH_LEAKS_BACKING_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DetachableVector".p(), rt::zeroed!(allocator<i8>))).0), c"DetachLeaksBackingStore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 45)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 45), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 45), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDetachableVectorDetachLeaksBackingStoreTest>(TestFactoryImpl::<DetachableVectorDetachLeaksBackingStoreTest>::new_detachable_vector_detach_leaks_backing_store_test())).0).release().cast())
    };
}

impl DetachableVectorDetachLeaksBackingStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DETACHABLE_VECTOR_DETACH_LEAKS_BACKING_STORE_TEST_VTABLE));
        // This test relies on ASAN to detect leaks and double-frees.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorDetachLeaksBackingStoreTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub delete: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub set_up: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub tear_down: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub test_body: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub setup: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_DETACH_LEAKS_BACKING_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorDetachLeaksBackingStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DetachableVectorDetachLeaksBackingStoreTestVtable {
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
pub struct DetachableVectorPushAndPopWithReallocationTest {
    pub base: Test,
}

rt::derives!(DetachableVectorPushAndPopWithReallocationTest, base: Test);

impl DetachableVectorPushAndPopWithReallocationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(DetachableVector<usize>, v = DetachableVector::<usize>::new());
        let minimum_capacity = *MINIMUM_CAPACITY.p();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.capacity()),
            u32,
            usize,
            c"0u",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            70
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            u32,
            usize,
            c"0u",
            c"v.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            71
        );
        v.push_back(Ptr::to(&mut 0));
        expect_eq!(
            minimum_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"kMinimumCapacity",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            73
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut v.size()),
            u32,
            usize,
            c"1u",
            c"v.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            74
        );
        // Push values until the reallocation happens.
        let mut i: usize = 1;
        while i <= minimum_capacity {
            v.push_back(i.p());
            i = i.wrapping_add(1);
        }
        expect_eq!(
            Ptr::to(&mut 2usize.wrapping_mul(minimum_capacity)),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"2 * kMinimumCapacity",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            80
        );
        expect_eq!(
            Ptr::to(&mut minimum_capacity.wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"kMinimumCapacity + 1",
            c"v.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            81
        );
        expect_eq!(
            minimum_capacity.p(),
            v.back(),
            usize,
            usize,
            c"kMinimumCapacity",
            c"v.back()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            83
        );
        v.pop_back();
        v.push_back(Ptr::to(&mut 100));
        expect_eq!(
            Ptr::to(&mut 100),
            v.back(),
            u32,
            usize,
            c"100u",
            c"v.back()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            87
        );
        v.pop_back();
        expect_eq_2!(
            Ptr::to(&mut minimum_capacity.wrapping_sub(1)),
            v.back(),
            usize,
            usize,
            c"kMinimumCapacity - 1",
            c"v.back()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            89
        );
    }
}

pub static DETACHABLE_VECTOR_PUSH_AND_POP_WITH_REALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_detachable_vector_push_and_pop_with_reallocation_test_test_info() {
    *DETACHABLE_VECTOR_PUSH_AND_POP_WITH_REALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DetachableVector".p(), rt::zeroed!(allocator<i8>))).0), c"PushAndPopWithReallocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 66), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/utils/detachable-vector-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDetachableVectorPushAndPopWithReallocationTest>(TestFactoryImpl::<DetachableVectorPushAndPopWithReallocationTest>::new_detachable_vector_push_and_pop_with_reallocation_test())).0).release().cast())
    };
}

impl DetachableVectorPushAndPopWithReallocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DETACHABLE_VECTOR_PUSH_AND_POP_WITH_REALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorPushAndPopWithReallocationTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub delete: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub set_up: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub tear_down: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub test_body: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub setup: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_PUSH_AND_POP_WITH_REALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorPushAndPopWithReallocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DetachableVectorPushAndPopWithReallocationTestVtable {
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
pub struct DetachableVectorShrinkToFitTest {
    pub base: Test,
}

rt::derives!(DetachableVectorShrinkToFitTest, base: Test);

impl DetachableVectorShrinkToFitTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(DetachableVector<usize>, v = DetachableVector::<usize>::new());
        let minimum_capacity = *MINIMUM_CAPACITY.p();
        // shrink_to_fit doesn't affect the empty capacity DetachableVector.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.capacity()),
            u32,
            usize,
            c"0u",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            97
        );
        v.shrink_to_fit();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.capacity()),
            u32,
            usize,
            c"0u",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            99
        );
        // Do not shrink the buffer if it's smaller than MINIMUM_CAPACITY.
        v.push_back(Ptr::to(&mut 0));
        expect_eq!(
            minimum_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"kMinimumCapacity",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            103
        );
        v.shrink_to_fit();
        expect_eq!(
            minimum_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"kMinimumCapacity",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            105
        );
        // Fill items to |v| until the buffer grows twice.
        let mut i: usize = 0;
        while i < 2usize.wrapping_mul(minimum_capacity) {
            v.push_back(i.p());
            i = i.wrapping_add(1);
        }
        expect_eq!(
            Ptr::to(&mut 2usize.wrapping_mul(minimum_capacity).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"2 * kMinimumCapacity + 1",
            c"v.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            111
        );
        expect_eq!(
            Ptr::to(&mut 4usize.wrapping_mul(minimum_capacity)),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"4 * kMinimumCapacity",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            112
        );
        // Do not shrink the buffer if the number of unused slots is not large enough.
        v.shrink_to_fit();
        expect_eq!(
            Ptr::to(&mut 2usize.wrapping_mul(minimum_capacity).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"2 * kMinimumCapacity + 1",
            c"v.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            116
        );
        expect_eq!(
            Ptr::to(&mut 4usize.wrapping_mul(minimum_capacity)),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"4 * kMinimumCapacity",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            117
        );
        v.pop_back();
        v.pop_back();
        v.shrink_to_fit();
        expect_eq!(
            Ptr::to(&mut 2usize.wrapping_mul(minimum_capacity).wrapping_sub(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"2 * kMinimumCapacity - 1",
            c"v.size()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            122
        );
        expect_eq_2!(
            Ptr::to(&mut 2usize.wrapping_mul(minimum_capacity).wrapping_sub(1)),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"2 * kMinimumCapacity - 1",
            c"v.capacity()",
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            123
        );
    }
}

pub static DETACHABLE_VECTOR_SHRINK_TO_FIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_detachable_vector_shrink_to_fit_test_test_info() {
    *DETACHABLE_VECTOR_SHRINK_TO_FIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DetachableVector".p(), rt::zeroed!(allocator<i8>))).0),
            c"ShrinkToFit".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/detachable-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    92,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".p(),
                92,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".p(),
                92,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDetachableVectorShrinkToFitTest>(
                    TestFactoryImpl::<DetachableVectorShrinkToFitTest>::new_detachable_vector_shrink_to_fit_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DetachableVectorShrinkToFitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DETACHABLE_VECTOR_SHRINK_TO_FIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorShrinkToFitTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub delete: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub set_up: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub tear_down: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub test_body: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub setup: unsafe fn(*mut DetachableVectorShrinkToFitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_SHRINK_TO_FIT_TEST_VTABLE: rt::Const<
    (rt::VTable<DetachableVectorShrinkToFitTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DetachableVectorShrinkToFitTestVtable {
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
