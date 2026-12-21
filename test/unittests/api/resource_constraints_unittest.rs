// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/resource-constraints-unittest.cc

use std::ptr;
use crate::include::v8_internal::{GB, MB};
use crate::include::v8_isolate::ResourceConstraints;
use crate::lib::memory::{
    UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest,
    UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest,
    UniquePtrResourceConstraintsConfigureDefaultsTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::Heap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest {
    pub base: Test,
}

rt::derives!(ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest, base: Test);

impl ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest {
    pub unsafe fn test_body(&self) {
        let constraints = ResourceConstraints::new();
        constraints.configure_defaults_from_heap_size((1 * MB) as usize, (1 * MB) as usize);
        assert_eq!(
            Ptr::to(&mut Heap::min_old_generation_size()),
            Ptr::to(&mut constraints.max_old_generation_size_in_bytes()),
            usize,
            usize,
            c"Heap::MinOldGenerationSize()",
            c"constraints.max_old_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            17
        );
        assert_eq!(
            Ptr::to(&mut Heap::min_young_generation_size()),
            Ptr::to(&mut constraints.max_young_generation_size_in_bytes()),
            usize,
            usize,
            c"Heap::MinYoungGenerationSize()",
            c"constraints.max_young_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            19
        );
        assert_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut constraints.initial_old_generation_size_in_bytes()),
            u32,
            usize,
            c"0u",
            c"constraints.initial_old_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            20
        );
        assert_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut constraints.initial_young_generation_size_in_bytes()),
            u32,
            usize,
            c"0u",
            c"constraints.initial_young_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            21
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ResourceConstraints".p(), rt::zeroed!(allocator<i8>))).0), c"ConfigureDefaultsFromHeapSizeSmall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/resource-constraints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 13)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/api/resource-constraints-unittest.cc".p(), 13), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/api/resource-constraints-unittest.cc".p(), 13), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest>(TestFactoryImpl::<ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest>::new_resource_constraints_configure_defaults_from_heap_size_small_test())).0).release().cast())
    };
}

impl ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_SMALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTestVtable {
    pub destroy: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub delete: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub set_up: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub tear_down: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub test_body: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub setup:
        unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_SMALL_TEST_VTABLE: rt::Const<(
    rt::VTable<ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTestVtable {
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
pub struct ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest {
    pub base: Test,
}

rt::derives!(ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest, base: Test);

impl ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest {
    pub unsafe fn test_body(&self) {
        let physical_memory: usize = 0;
        let heap_max_size = Heap::DEFAULT_MAX_HEAP_SIZE;
        let constraints = ResourceConstraints::new();
        let expected_young_gen_max_size =
            Heap::default_max_semi_space_size(physical_memory).wrapping_mul(if V8_FLAGS.minor_ms.to_value() {
                2i32
            } else {
                3i32
            } as usize);
        constraints.configure_defaults_from_heap_size(
            (8 * MB as u32) as usize,
            heap_max_size.wrapping_add(expected_young_gen_max_size),
        );
        // Check that for large heap sizes max semi space size is set to the maximum
        // supported capacity (i.e. 8MB with pointer compression and 16MB without;
        // MinorMS supports double capacity).
        assert_eq!(
            expected_young_gen_max_size.p(),
            Ptr::to(&mut constraints.max_young_generation_size_in_bytes()),
            usize,
            usize,
            c"expected_young_gen_max_size",
            c"constraints.max_young_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            37
        );
        assert_eq!(
            heap_max_size.p(),
            Ptr::to(&mut constraints.max_old_generation_size_in_bytes()),
            usize,
            usize,
            c"heap_max_size",
            c"constraints.max_old_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            38
        );
        // Check that for small initial heap sizes initial semi space size is set to
        // the minimum supported capacity.
        assert_eq!(
            Ptr::to(&mut (if V8_FLAGS.minor_ms.to_value() { 2i32 } else { 3i32 } as u32 * 2 * MB as u32)),
            Ptr::to(&mut constraints.initial_young_generation_size_in_bytes()),
            u32,
            usize,
            c"(internal::v8_flags.minor_ms ? 2 : 3) * 2u * MB",
            c"constraints.initial_young_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            42
        );
        assert_eq_2!(
            Ptr::to(
                &mut (8 * MB as u32 - if V8_FLAGS.minor_ms.to_value() { 2i32 } else { 3i32 } as u32 * 2 * MB as u32)
            ),
            Ptr::to(&mut constraints.initial_old_generation_size_in_bytes()),
            u32,
            usize,
            c"8u * MB - (internal::v8_flags.minor_ms ? 2 : 3) * 2u * MB",
            c"constraints.initial_old_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            44
        );
    }
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_LARGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_resource_constraints_configure_defaults_from_heap_size_large_test_test_info() {
    *RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_LARGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ResourceConstraints".p(), rt::zeroed!(allocator<i8>))).0), c"ConfigureDefaultsFromHeapSizeLarge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/resource-constraints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 24)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/api/resource-constraints-unittest.cc".p(), 24), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/api/resource-constraints-unittest.cc".p(), 24), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest>(TestFactoryImpl::<ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest>::new_resource_constraints_configure_defaults_from_heap_size_large_test())).0).release().cast())
    };
}

impl ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_LARGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTestVtable {
    pub destroy: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub delete: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub set_up: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub tear_down: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub test_body: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub setup:
        unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTestVtable {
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
pub struct ResourceConstraintsConfigureDefaultsTest {
    pub base: Test,
}

rt::derives!(ResourceConstraintsConfigureDefaultsTest, base: Test);

impl ResourceConstraintsConfigureDefaultsTest {
    pub unsafe fn test_body(&self) {
        let physical_memory = (2 * GB as u32) as usize;
        let constraints = ResourceConstraints::new();
        constraints.configure_defaults((2 * GB as u32) as usize, 0);
        assert_eq!(
            Ptr::to(&mut (1 * GB as u32)),
            Ptr::to(&mut constraints.max_old_generation_size_in_bytes()),
            u32,
            usize,
            c"1u * GB",
            c"constraints.max_old_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            54
        );
        assert_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut constraints.initial_old_generation_size_in_bytes()),
            u32,
            usize,
            c"0u",
            c"constraints.initial_old_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            56
        );
        assert_eq!(
            Ptr::to(
                &mut (Heap::default_max_semi_space_size(physical_memory) / 2).wrapping_mul(if V8_FLAGS
                    .minor_ms
                    .to_value()
                {
                    2i32 * 2
                } else {
                    3i32
                } as usize)
            ),
            Ptr::to(&mut constraints.max_young_generation_size_in_bytes()),
            usize,
            usize,
            c"Heap::DefaultMaxSemiSpaceSize(physical_memory) / 2 * (internal::v8_flags.minor_ms ? (2 * 2) : 3)",
            c"constraints.max_young_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            59
        );
        assert_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut constraints.initial_young_generation_size_in_bytes()),
            u32,
            usize,
            c"0u",
            c"constraints.initial_young_generation_size_in_bytes()",
            c"../../test/unittests/api/resource-constraints-unittest.cc",
            60
        );
    }
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_resource_constraints_configure_defaults_test_test_info() {
    *RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ResourceConstraints".p(), rt::zeroed!(allocator<i8>))).0), c"ConfigureDefaults".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/resource-constraints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 47)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/api/resource-constraints-unittest.cc".p(), 47), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/api/resource-constraints-unittest.cc".p(), 47), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrResourceConstraintsConfigureDefaultsTest>(TestFactoryImpl::<ResourceConstraintsConfigureDefaultsTest>::new_resource_constraints_configure_defaults_test())).0).release().cast())
    };
}

impl ResourceConstraintsConfigureDefaultsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsTestVtable {
    pub destroy: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub delete: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub set_up: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub tear_down: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub test_body: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub setup: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ResourceConstraintsConfigureDefaultsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ResourceConstraintsConfigureDefaultsTestVtable {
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
