// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/identity-map-unittest.cc

use std::ptr;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_internal::Internals;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::lib::memory::{
    UniquePtrIdentityMapTestCollisions1Test, UniquePtrIdentityMapTestCollisions2Test,
    UniquePtrIdentityMapTestCollisions3Test, UniquePtrIdentityMapTestCollisions5Test,
    UniquePtrIdentityMapTestCollisions7Test, UniquePtrIdentityMapTestDeleteNum1000Test,
    UniquePtrIdentityMapTestDeleteNum13Test, UniquePtrIdentityMapTestDeleteNumNotFoundTest,
    UniquePtrIdentityMapTestDeleteSmi13Test, UniquePtrIdentityMapTestDeleteSmi17mTest,
    UniquePtrIdentityMapTestDeleteSmiGc2Test, UniquePtrIdentityMapTestDeleteSmiGcNTest,
    UniquePtrIdentityMapTestDeleteSmiGcTest, UniquePtrIdentityMapTestDeleteSmiNotFoundTest,
    UniquePtrIdentityMapTestDeleteSmiNumGcNTest, UniquePtrIdentityMapTestDeleteSmiResizesTest,
    UniquePtrIdentityMapTestExplicitGCTest, UniquePtrIdentityMapTestFindNumNotFoundTest,
    UniquePtrIdentityMapTestFindSmiNotFoundTest, UniquePtrIdentityMapTestGCShortCuttingTest,
    UniquePtrIdentityMapTestGetFindNum1000Test, UniquePtrIdentityMapTestGetFindNum13Test,
    UniquePtrIdentityMapTestGetFindSmi0Test, UniquePtrIdentityMapTestGetFindSmi13Test,
    UniquePtrIdentityMapTestGetFindSmi17mTest, UniquePtrIdentityMapTestGetFindSmiGc2Test,
    UniquePtrIdentityMapTestGetFindSmiGcNTest, UniquePtrIdentityMapTestGetFindSmiGcTest,
    UniquePtrIdentityMapTestGetFindSmiNumGcNTest, UniquePtrIdentityMapTestIterateCollisions1Test,
    UniquePtrIdentityMapTestIterateCollisions2Test, UniquePtrIdentityMapTestIterateCollisions3Test,
    UniquePtrIdentityMapTestIterateCollisions5Test, UniquePtrIdentityMapTestIterateCollisions7Test,
    UniquePtrIdentityMapTestIteratorSmiNumGcTest, UniquePtrIdentityMapTestIteratorSmiNumTest,
    UniquePtrIdentityMapTestRehashTest, UniquePtrIdentityMapTestResizeTest,
    UniquePtrIdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::set::SetIsize;
use crate::lib::string::string;
use crate::lib::tree::{eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::vector::VectorIdentityMapOnClientThread;
use crate::src::base::logging::{check, check_eq, check_ge, check_gt, check_lt, check_not_null, check_null, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::common::globals::{AllocationType, GarbageCollectionReason};
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, indirect_handle_with_isolate};
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::parked_scope::{ParkingSemaphore, ParkingThread};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::utils::identity_map::{IdentityMapZoneAllocationPolicy, IteratableScope};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::test_::unittests::copies::lib::memory::make_unique_identity_map_on_client_thread;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_identity_map_test, get_type_id_test_js_shared_memory_with_isolate_with_heap_internals,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, WithHeapInternals};
use crate::test_::unittests::test_utils::{
    CountersMode, InternalTestWithIsolate, TestJSSharedMemoryWithIsolate, TestJSSharedMemoryWithPlatform,
    TestWithIsolate, TestWithIsolateAndZone, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Helper for testing. A "friend" of the IdentityMapBase class, it is able to
/// "move" objects to simulate GC for testing the internals of the map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTester {
    pub map: IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>,
}

impl IdentityMapTester {
    #[inline]
    pub unsafe fn destroy(&self) { self.map.destroy(); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, zone: Ptr<Zone>) -> Self {
        Self {
            map: IdentityMapZoneAllocationPolicy::<Ptr<rt::c_void>>::new(heap, ZoneAllocationPolicy::with_zone(zone)),
        }
    }

    #[inline]
    pub unsafe fn test_insert_find(
        &self,
        key1: DirectHandle<Object, Handle<Object>>,
        val1: Ptr<rt::c_void>,
        key2: DirectHandle<Object, Handle<Object>>,
        val2: Ptr<rt::c_void>,
    ) {
        check_null!(self.map.find(key1), c"(map.Find(key1)) == nullptr");
        check_null!(self.map.find(key2), c"(map.Find(key2)) == nullptr");
        // Set {key1} the first time.
        let find_result = self.map.find_or_insert(key1);
        check_not_null!(find_result.entry, c"(find_result.entry) != nullptr");
        check!(!find_result.already_exists, c"!find_result.already_exists");
        *find_result.entry.m() = val1;
        for _ in 0..3i32 {
            // Get and find {key1} K times.
            let new_find_result = self.map.find_or_insert(key1);
            check!(new_find_result.already_exists, c"new_find_result.already_exists");
            check_eq!(find_result.entry, new_find_result.entry, c"find_result.entry == new_find_result.entry");
            check_eq!(val1, *new_find_result.entry, c"val1 == *new_find_result.entry");
            check_null!(self.map.find(key2), c"(map.Find(key2)) == nullptr");
            let nentry = self.map.find(key1);
            check_eq!(find_result.entry, nentry, c"find_result.entry == nentry");
            check_eq!(val1, *nentry, c"val1 == *nentry");
            check_null!(self.map.find(key2), c"(map.Find(key2)) == nullptr");
        }
        // Set {key2} the first time.
        let find_result2 = self.map.find_or_insert(key2);
        check_not_null!(find_result2.entry, c"(find_result2.entry) != nullptr");
        check!(!find_result2.already_exists, c"!find_result2.already_exists");
        *find_result2.entry.m() = val2;
        for _ in 0..3i32 {
            // Get and find {key1} and {key2} K times.
            let new_find_result = self.map.find_or_insert(key2);
            check_eq!(find_result2.entry, new_find_result.entry, c"find_result2.entry == new_find_result.entry");
            check_eq!(val2, *new_find_result.entry, c"val2 == *new_find_result.entry");
            let nentry = self.map.find(key2);
            check_eq!(find_result2.entry, nentry, c"find_result2.entry == nentry");
            check_eq!(val2, *nentry, c"val2 == *nentry");
            let nentry = self.map.find(key1);
            check_eq!(val1, *nentry, c"val1 == *nentry");
        }
    }

    #[inline]
    pub unsafe fn test_find_delete(
        &self,
        key1: DirectHandle<Object, Handle<Object>>,
        val1: Ptr<rt::c_void>,
        key2: DirectHandle<Object, Handle<Object>>,
        val2: Ptr<rt::c_void>,
    ) {
        check_null!(self.map.find(key1), c"(map.Find(key1)) == nullptr");
        check_null!(self.map.find(key2), c"(map.Find(key2)) == nullptr");
        // Set {key1} and {key2} for the first time.
        let find_result1 = self.map.find_or_insert(key1);
        check!(!find_result1.already_exists, c"!find_result1.already_exists");
        check_not_null!(find_result1.entry, c"(find_result1.entry) != nullptr");
        *find_result1.entry.m() = val1;
        let find_result2 = self.map.find_or_insert(key2);
        check!(!find_result1.already_exists, c"!find_result1.already_exists");
        check_not_null!(find_result2.entry, c"(find_result2.entry) != nullptr");
        *find_result2.entry.m() = val2;
        for _ in 0..3i32 {
            // Find {key1} and {key2} 3 times.
            let nentry = self.map.find(key2);
            check_eq!(val2, *nentry, c"val2 == *nentry");
            let nentry = self.map.find(key1);
            check_eq!(val1, *nentry, c"val1 == *nentry");
        }
        // Delete {key1}
        let mut deleted_entry_1 = Ptr::<rt::c_void>::null();
        check!(self.map.delete_with_key(key1, deleted_entry_1.p()), c"map.Delete(key1, &deleted_entry_1)");
        check_not_null!(deleted_entry_1, c"(deleted_entry_1) != nullptr");
        deleted_entry_1 = val1;
        for _ in 0..3i32 {
            // Find {key1} and not {key2} 3 times.
            let nentry = self.map.find(key1);
            check_null!(nentry, c"(nentry) == nullptr");
            let nentry = self.map.find(key2);
            check_eq!(val2, *nentry, c"val2 == *nentry");
        }
        // Delete {key2}
        let mut deleted_entry_2 = Ptr::<rt::c_void>::null();
        check!(self.map.delete_with_key(key2, deleted_entry_2.p()), c"map.Delete(key2, &deleted_entry_2)");
        check_not_null!(deleted_entry_2, c"(deleted_entry_2) != nullptr");
        deleted_entry_2 = val2;
        for _ in 0..3i32 {
            // Don't find {key1} and {key2} 3 times.
            let nentry = self.map.find(key1);
            check_null!(nentry, c"(nentry) == nullptr");
            let nentry = self.map.find(key2);
            check_null!(nentry, c"(nentry) == nullptr");
        }
    }

    #[inline]
    pub unsafe fn simulate_gc_by_incrementing_smis_by(&self, shift: i32) {
        let mut i: i32 = 0;
        while i < self.map.capacity {
            let key = *self.map.keys.offset(i as isize);
            if !Internals::has_heap_object_tag(key) {
                *self.map.keys.offset(i as isize).m() =
                    Internals::integral_to_smi_i32(Internals::smi_value(key).wrapping_add(shift));
            }
            i += 1;
        }
        self.m().map.invalidated = true;
    }

    #[inline]
    pub unsafe fn check_find(&self, key: DirectHandle<Object, Handle<Object>>, value: Ptr<rt::c_void>) {
        let entry = self.map.find(key);
        check_not_null!(entry, c"(entry) != nullptr");
        check_eq!(value, *entry, c"value == *entry");
    }

    #[inline]
    pub unsafe fn check_find_or_insert(&self, key: DirectHandle<Object, Handle<Object>>, value: Ptr<rt::c_void>) {
        let find_result = self.map.find_or_insert(key);
        check!(find_result.already_exists, c"find_result.already_exists");
        check_not_null!(find_result.entry, c"(find_result.entry) != nullptr");
        check_eq!(value, *find_result.entry, c"value == *find_result.entry");
    }

    #[inline]
    pub unsafe fn check_delete(&self, key: DirectHandle<Object, Handle<Object>>, value: Ptr<rt::c_void>) {
        let mut entry = Ptr::<rt::c_void>::null();
        check!(self.map.delete_with_key(key, entry.p()), c"map.Delete(key, &entry)");
        check_not_null!(entry, c"(entry) != nullptr");
        check_eq!(value, entry, c"value == entry");
    }

    #[inline]
    pub unsafe fn resize(&self) { self.map.resize(self.map.capacity.wrapping_mul(4)); }

    #[inline]
    pub unsafe fn rehash(&self) { self.map.rehash(); }
}

impl rt::Destroy for IdentityMapTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMapTester) { IdentityMapTester::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(IdentityMapTest, base: TestWithIsolateAndZone);

impl IdentityMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn smi(&self, value: i32) -> DirectHandle<Smi, Handle<Smi>> {
        DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(value), InternalTestWithIsolate::isolate(self))
    }

    #[inline]
    pub unsafe fn num(&self, value: f64) -> Handle<Object> {
        Handle::from_handle_number(InternalTestWithIsolate::isolate(self).factory().new_number_young(value))
    }

    #[inline]
    pub unsafe fn iterate_collision_test(&self, stride: i32) {
        let mut load: i32 = 15;
        while load <= 120 {
            {
                rt::scoped!(
                    IdentityMapTester,
                    t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
                );
                {
                    // Add entries to the map.
                    let _scope = rt::scoped(HandleScope::new(InternalTestWithIsolate::isolate(self)));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        t.map.insert(
                            DirectHandle::from_direct_handle_smi(self.smi(next)),
                            Ptr::new(next as usize as *mut rt::c_void),
                        );
                        t.check_find(
                            DirectHandle::from_direct_handle_smi(self.smi(next)),
                            Ptr::new(next as usize as *mut rt::c_void),
                        );
                        next = next.wrapping_add(stride);
                    }
                }
                // Iterate through the map and check we see all elements only once.
                rt::object!(seen = SetIsize::construct());
                {
                    rt::scoped!(
                        IteratableScope<
                            Ptr<rt::c_void>,
                            ZoneAllocationPolicy,
                            IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>,
                        >,
                        it_scope = IteratableScope::<
                            Ptr<rt::c_void>,
                            ZoneAllocationPolicy,
                            IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>,
                        >::new(t.map.p())
                    );
                    let it = it_scope.begin();
                    while it.ne(it_scope.end()) {
                        check!(
                            eq_tree_const_iterator(
                                seen.find_mut(Ptr::to(&mut ((*it.deref()).raw() as usize as isize))),
                                seen.end_mut()
                            ),
                            c"seen.find(reinterpret_cast<intptr_t>(**it)) == seen.end()"
                        );
                        seen.insert_move(Ptr::to(&mut ((*it.deref()).raw() as usize as isize)));
                        it.inc();
                    }
                }
                // Check get and find on map.
                let _scope = rt::scoped(HandleScope::new(InternalTestWithIsolate::isolate(self)));
                let mut next: i32 = 1;
                for _ in 0..load {
                    check!(
                        ne_tree_const_iterator(seen.find_mut(Ptr::to(&mut (next as isize))), seen.end_mut()),
                        c"seen.find(next) != seen.end()"
                    );
                    t.check_find(
                        DirectHandle::from_direct_handle_smi(self.smi(next)),
                        Ptr::new(next as usize as *mut rt::c_void),
                    );
                    t.check_find_or_insert(
                        DirectHandle::from_direct_handle_smi(self.smi(next)),
                        Ptr::new(next as usize as *mut rt::c_void),
                    );
                    next = next.wrapping_add(stride);
                }
            }
            load = load.wrapping_mul(2);
        }
    }

    #[inline]
    pub unsafe fn collision_test(&self, stride: i32, rehash: bool, resize: bool) {
        let mut load: i32 = 15;
        while load <= 120 {
            {
                rt::scoped!(
                    IdentityMapTester,
                    t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
                );
                {
                    // Add entries to the map.
                    let _scope = rt::scoped(HandleScope::new(InternalTestWithIsolate::isolate(self)));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        t.map.insert(
                            DirectHandle::from_direct_handle_smi(self.smi(next)),
                            Ptr::new(next as usize as *mut rt::c_void),
                        );
                        t.check_find(
                            DirectHandle::from_direct_handle_smi(self.smi(next)),
                            Ptr::new(next as usize as *mut rt::c_void),
                        );
                        next = next.wrapping_add(stride);
                    }
                }
                if resize {
                    t.resize(); // Explicit resize (internal method).
                }
                if rehash {
                    t.rehash(); // Explicit rehash (internal method).
                }
                // Check find and get.
                let _scope = rt::scoped(HandleScope::new(InternalTestWithIsolate::isolate(self)));
                let mut next: i32 = 1;
                for _ in 0..load {
                    t.check_find(
                        DirectHandle::from_direct_handle_smi(self.smi(next)),
                        Ptr::new(next as usize as *mut rt::c_void),
                    );
                    t.check_find_or_insert(
                        DirectHandle::from_direct_handle_smi(self.smi(next)),
                        Ptr::new(next as usize as *mut rt::c_void),
                    );
                    next = next.wrapping_add(stride);
                }
            }
            load = load.wrapping_mul(2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTest),
    pub delete: unsafe fn(*mut IdentityMapTest),
    pub set_up: unsafe fn(*mut IdentityMapTest),
    pub tear_down: unsafe fn(*mut IdentityMapTest),
    pub test_body: unsafe fn(*mut IdentityMapTest),
    pub setup: unsafe fn(*mut IdentityMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestVtable {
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
pub struct IdentityMapTestFindSmiNotFoundTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestFindSmiNotFoundTest, base: IdentityMapTest);

impl IdentityMapTestFindSmiNotFoundTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        for i in 0..100i32 {
            check_null!(
                t.map.find(DirectHandle::from_direct_handle_smi(self.smi(i))),
                c"(t.map.Find(smi(i))) == nullptr"
            );
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"Find_smi_not_found".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 266)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 266), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 266), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestFindSmiNotFoundTest>(TestFactoryImpl::<IdentityMapTestFindSmiNotFoundTest>::new_identity_map_test_find_smi_not_found_test())).0).release().cast())
    };
}

impl IdentityMapTestFindSmiNotFoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_FIND_SMI_NOT_FOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestFindSmiNotFoundTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestFindSmiNotFoundTest),
    pub delete: unsafe fn(*mut IdentityMapTestFindSmiNotFoundTest),
    pub set_up: unsafe fn(*mut IdentityMapTestFindSmiNotFoundTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestFindSmiNotFoundTest),
    pub test_body: unsafe fn(*mut IdentityMapTestFindSmiNotFoundTest),
    pub setup: unsafe fn(*mut IdentityMapTestFindSmiNotFoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_FIND_SMI_NOT_FOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestFindSmiNotFoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestFindSmiNotFoundTestVtable {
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
pub struct IdentityMapTestFindNumNotFoundTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestFindNumNotFoundTest, base: IdentityMapTest);

impl IdentityMapTestFindNumNotFoundTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        for i in 0..100i32 {
            check_null!(
                t.map.find(DirectHandle::from_handle(self.num(i as f64 + 0.2))),
                c"(t.map.Find(num(i + 0.2))) == nullptr"
            );
        }
    }
}

pub static IDENTITY_MAP_TEST_FIND_NUM_NOT_FOUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_find_num_not_found_test_test_info() {
    *IDENTITY_MAP_TEST_FIND_NUM_NOT_FOUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"Find_num_not_found".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 273)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 273), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 273), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestFindNumNotFoundTest>(TestFactoryImpl::<IdentityMapTestFindNumNotFoundTest>::new_identity_map_test_find_num_not_found_test())).0).release().cast())
    };
}

impl IdentityMapTestFindNumNotFoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_FIND_NUM_NOT_FOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestFindNumNotFoundTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestFindNumNotFoundTest),
    pub delete: unsafe fn(*mut IdentityMapTestFindNumNotFoundTest),
    pub set_up: unsafe fn(*mut IdentityMapTestFindNumNotFoundTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestFindNumNotFoundTest),
    pub test_body: unsafe fn(*mut IdentityMapTestFindNumNotFoundTest),
    pub setup: unsafe fn(*mut IdentityMapTestFindNumNotFoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_FIND_NUM_NOT_FOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestFindNumNotFoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestFindNumNotFoundTestVtable {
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
pub struct IdentityMapTestDeleteSmiNotFoundTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteSmiNotFoundTest, base: IdentityMapTest);

impl IdentityMapTestDeleteSmiNotFoundTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        for i in 0..100i32 {
            let mut deleted_value = t.p().cast::<rt::c_void>();
            check!(
                !t.map.delete_with_key(DirectHandle::from_direct_handle_smi(self.smi(i)), deleted_value.p()),
                c"!t.map.Delete(smi(i), &deleted_value)"
            );
            let _cmp = t.p().cast() == deleted_value;
            rt::check!(_cmp, v8_fatal, c"&t == deleted_value");
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_NOT_FOUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_not_found_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_NOT_FOUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"Delete_smi_not_found".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 280)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 280), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 280), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteSmiNotFoundTest>(TestFactoryImpl::<IdentityMapTestDeleteSmiNotFoundTest>::new_identity_map_test_delete_smi_not_found_test())).0).release().cast())
    };
}

impl IdentityMapTestDeleteSmiNotFoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_SMI_NOT_FOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiNotFoundTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteSmiNotFoundTest),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteSmiNotFoundTest),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteSmiNotFoundTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteSmiNotFoundTest),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteSmiNotFoundTest),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteSmiNotFoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_NOT_FOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestDeleteSmiNotFoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestDeleteSmiNotFoundTestVtable {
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
pub struct IdentityMapTestDeleteNumNotFoundTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteNumNotFoundTest, base: IdentityMapTest);

impl IdentityMapTestDeleteNumNotFoundTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        for i in 0..100i32 {
            let mut deleted_value = t.p().cast::<rt::c_void>();
            check!(
                !t.map.delete_with_key(DirectHandle::from_handle(self.num(i as f64 + 0.2)), deleted_value.p()),
                c"!t.map.Delete(num(i + 0.2), &deleted_value)"
            );
            let _cmp = t.p().cast() == deleted_value;
            rt::check!(_cmp, v8_fatal, c"&t == deleted_value");
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_NUM_NOT_FOUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_num_not_found_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_NUM_NOT_FOUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"Delete_num_not_found".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 289)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 289), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 289), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteNumNotFoundTest>(TestFactoryImpl::<IdentityMapTestDeleteNumNotFoundTest>::new_identity_map_test_delete_num_not_found_test())).0).release().cast())
    };
}

impl IdentityMapTestDeleteNumNotFoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_NUM_NOT_FOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteNumNotFoundTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteNumNotFoundTest),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteNumNotFoundTest),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteNumNotFoundTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteNumNotFoundTest),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteNumNotFoundTest),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteNumNotFoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_NUM_NOT_FOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestDeleteNumNotFoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestDeleteNumNotFoundTestVtable {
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
pub struct IdentityMapTestGetFindSmi0Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGetFindSmi0Test, base: IdentityMapTest);

impl IdentityMapTestGetFindSmi0Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        t.test_insert_find(
            DirectHandle::from_direct_handle_smi(self.smi(0)),
            InternalTestWithIsolate::isolate(self).cast(),
            DirectHandle::from_direct_handle_smi(self.smi(1)),
            InternalTestWithIsolate::isolate(self).heap_mut().cast(),
        );
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_0_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetFind_smi_0".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    298,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                298,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                298,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGetFindSmi0Test>(
                    TestFactoryImpl::<IdentityMapTestGetFindSmi0Test>::new_identity_map_test_get_find_smi_0_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestGetFindSmi0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_GET_FIND_SMI0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmi0TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGetFindSmi0Test),
    pub delete: unsafe fn(*mut IdentityMapTestGetFindSmi0Test),
    pub set_up: unsafe fn(*mut IdentityMapTestGetFindSmi0Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestGetFindSmi0Test),
    pub test_body: unsafe fn(*mut IdentityMapTestGetFindSmi0Test),
    pub setup: unsafe fn(*mut IdentityMapTestGetFindSmi0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI0_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestGetFindSmi0TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestGetFindSmi0TestVtable {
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
pub struct IdentityMapTestGetFindSmi13Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGetFindSmi13Test, base: IdentityMapTest);

impl IdentityMapTestGetFindSmi13Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        t.test_insert_find(
            DirectHandle::from_direct_handle_smi(self.smi(13)),
            InternalTestWithIsolate::isolate(self).cast(),
            DirectHandle::from_direct_handle_smi(self.smi(17)),
            InternalTestWithIsolate::isolate(self).heap_mut().cast(),
        );
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_13_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_13_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_13_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetFind_smi_13".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    303,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                303,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                303,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGetFindSmi13Test>(
                    TestFactoryImpl::<IdentityMapTestGetFindSmi13Test>::new_identity_map_test_get_find_smi_13_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestGetFindSmi13Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_GET_FIND_SMI13_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmi13TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGetFindSmi13Test),
    pub delete: unsafe fn(*mut IdentityMapTestGetFindSmi13Test),
    pub set_up: unsafe fn(*mut IdentityMapTestGetFindSmi13Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestGetFindSmi13Test),
    pub test_body: unsafe fn(*mut IdentityMapTestGetFindSmi13Test),
    pub setup: unsafe fn(*mut IdentityMapTestGetFindSmi13Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI13_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestGetFindSmi13TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestGetFindSmi13TestVtable {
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
pub struct IdentityMapTestGetFindNum13Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGetFindNum13Test, base: IdentityMapTest);

impl IdentityMapTestGetFindNum13Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        t.test_insert_find(
            DirectHandle::from_handle(self.num(13.1)),
            InternalTestWithIsolate::isolate(self).cast(),
            DirectHandle::from_handle(self.num(17.1)),
            InternalTestWithIsolate::isolate(self).heap_mut().cast(),
        );
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_NUM_13_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_num_13_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_NUM_13_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetFind_num_13".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    308,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                308,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                308,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGetFindNum13Test>(
                    TestFactoryImpl::<IdentityMapTestGetFindNum13Test>::new_identity_map_test_get_find_num_13_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestGetFindNum13Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_GET_FIND_NUM13_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindNum13TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGetFindNum13Test),
    pub delete: unsafe fn(*mut IdentityMapTestGetFindNum13Test),
    pub set_up: unsafe fn(*mut IdentityMapTestGetFindNum13Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestGetFindNum13Test),
    pub test_body: unsafe fn(*mut IdentityMapTestGetFindNum13Test),
    pub setup: unsafe fn(*mut IdentityMapTestGetFindNum13Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GET_FIND_NUM13_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestGetFindNum13TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestGetFindNum13TestVtable {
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
pub struct IdentityMapTestDeleteSmi13Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteSmi13Test, base: IdentityMapTest);

impl IdentityMapTestDeleteSmi13Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        t.test_find_delete(
            DirectHandle::from_direct_handle_smi(self.smi(13)),
            InternalTestWithIsolate::isolate(self).cast(),
            DirectHandle::from_direct_handle_smi(self.smi(17)),
            InternalTestWithIsolate::isolate(self).heap_mut().cast(),
        );
        check!(t.map.empty(), c"t.map.empty()");
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_13_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_13_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_13_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Delete_smi_13".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    313,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                313,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                313,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteSmi13Test>(
                    TestFactoryImpl::<IdentityMapTestDeleteSmi13Test>::new_identity_map_test_delete_smi_13_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestDeleteSmi13Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_SMI13_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmi13TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteSmi13Test),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteSmi13Test),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteSmi13Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteSmi13Test),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteSmi13Test),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteSmi13Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_SMI13_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestDeleteSmi13TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestDeleteSmi13TestVtable {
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
pub struct IdentityMapTestDeleteNum13Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteNum13Test, base: IdentityMapTest);

impl IdentityMapTestDeleteNum13Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        t.test_find_delete(
            DirectHandle::from_handle(self.num(13.1)),
            InternalTestWithIsolate::isolate(self).cast(),
            DirectHandle::from_handle(self.num(17.1)),
            InternalTestWithIsolate::isolate(self).heap_mut().cast(),
        );
        check!(t.map.empty(), c"t.map.empty()");
    }
}

pub static IDENTITY_MAP_TEST_DELETE_NUM_13_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_num_13_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_NUM_13_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Delete_num_13".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    319,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                319,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                319,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteNum13Test>(
                    TestFactoryImpl::<IdentityMapTestDeleteNum13Test>::new_identity_map_test_delete_num_13_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestDeleteNum13Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_NUM13_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteNum13TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteNum13Test),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteNum13Test),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteNum13Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteNum13Test),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteNum13Test),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteNum13Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_NUM13_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestDeleteNum13TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestDeleteNum13TestVtable {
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
pub struct IdentityMapTestGetFindSmi17mTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGetFindSmi17mTest, base: IdentityMapTest);

impl IdentityMapTestGetFindSmi17mTest {
    pub unsafe fn test_body(&self) {
        let interval: i32 = 17;
        let shift: i32 = 1099;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut i: i32 = 1;
        while i < 100 {
            t.map.insert(
                DirectHandle::from_direct_handle_smi(self.smi(i)),
                Ptr::new((i + shift) as usize as *mut rt::c_void),
            );
            i += interval;
        }
        let mut i: i32 = 1;
        while i < 100 {
            t.check_find(
                DirectHandle::from_direct_handle_smi(self.smi(i)),
                Ptr::new((i + shift) as usize as *mut rt::c_void),
            );
            i += interval;
        }
        let mut i: i32 = 1;
        while i < 100 {
            t.check_find_or_insert(
                DirectHandle::from_direct_handle_smi(self.smi(i)),
                Ptr::new((i + shift) as usize as *mut rt::c_void),
            );
            i += interval;
        }
        for i in 1..100i32 {
            let entry = t.map.find(DirectHandle::from_direct_handle_smi(self.smi(i)));
            if i % interval != 1 {
                check_null!(entry, c"(entry) == nullptr");
            } else {
                check_not_null!(entry, c"(entry) != nullptr");
                check_eq!(
                    Ptr::new((i + shift) as usize as *mut rt::c_void),
                    *entry,
                    c"reinterpret_cast<void*>(i + kShift) == *entry"
                );
            }
        }
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_17M_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_17m_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_17M_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetFind_smi_17m".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    325,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                325,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                325,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGetFindSmi17mTest>(
                    TestFactoryImpl::<IdentityMapTestGetFindSmi17mTest>::new_identity_map_test_get_find_smi_17m_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestGetFindSmi17mTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_GET_FIND_SMI17M_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmi17mTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGetFindSmi17mTest),
    pub delete: unsafe fn(*mut IdentityMapTestGetFindSmi17mTest),
    pub set_up: unsafe fn(*mut IdentityMapTestGetFindSmi17mTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestGetFindSmi17mTest),
    pub test_body: unsafe fn(*mut IdentityMapTestGetFindSmi17mTest),
    pub setup: unsafe fn(*mut IdentityMapTestGetFindSmi17mTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI17M_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestGetFindSmi17mTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestGetFindSmi17mTestVtable {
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
pub struct IdentityMapTestDeleteSmi17mTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteSmi17mTest, base: IdentityMapTest);

impl IdentityMapTestDeleteSmi17mTest {
    pub unsafe fn test_body(&self) {
        let interval: i32 = 17;
        let shift: i32 = 1099;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut i: i32 = 1;
        while i < 100 {
            t.map.insert(
                DirectHandle::from_direct_handle_smi(self.smi(i)),
                Ptr::new((i + shift) as usize as *mut rt::c_void),
            );
            i += interval;
        }
        let mut i: i32 = 1;
        while i < 100 {
            t.check_find(
                DirectHandle::from_direct_handle_smi(self.smi(i)),
                Ptr::new((i + shift) as usize as *mut rt::c_void),
            );
            i += interval;
        }
        let mut i: i32 = 1;
        while i < 100 {
            t.check_delete(
                DirectHandle::from_direct_handle_smi(self.smi(i)),
                Ptr::new((i + shift) as usize as *mut rt::c_void),
            );
            let mut j: i32 = 1;
            while j < 100 {
                let entry = t.map.find(DirectHandle::from_direct_handle_smi(self.smi(j)));
                if j <= i {
                    check_null!(entry, c"(entry) == nullptr");
                } else {
                    check_not_null!(entry, c"(entry) != nullptr");
                    check_eq!(
                        Ptr::new((j + shift) as usize as *mut rt::c_void),
                        *entry,
                        c"reinterpret_cast<void*>(j + kShift) == *entry"
                    );
                }
                j += interval;
            }
            i += interval;
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_17M_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_17m_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_17M_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Delete_smi_17m".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    353,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                353,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                353,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteSmi17mTest>(
                    TestFactoryImpl::<IdentityMapTestDeleteSmi17mTest>::new_identity_map_test_delete_smi_17m_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestDeleteSmi17mTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_SMI17M_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmi17mTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteSmi17mTest),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteSmi17mTest),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteSmi17mTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteSmi17mTest),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteSmi17mTest),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteSmi17mTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_SMI17M_TEST_VTABLE: rt::Const<
    (rt::VTable<IdentityMapTestDeleteSmi17mTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestDeleteSmi17mTestVtable {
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
pub struct IdentityMapTestGetFindNum1000Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGetFindNum1000Test, base: IdentityMapTest);

impl IdentityMapTestGetFindNum1000Test {
    pub unsafe fn test_body(&self) {
        let prime: i32 = 137;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut val1: i32 = 0;
        let mut val2: i32 = 0;
        for i in 0..1000i32 {
            t.test_insert_find(
                DirectHandle::from_direct_handle_smi(self.smi(i * prime)),
                val1.p().cast(),
                DirectHandle::from_direct_handle_smi(self.smi(i * prime + 1)),
                val2.p().cast(),
            );
        }
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_NUM_1000_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_num_1000_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_NUM_1000_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetFind_num_1000".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    380,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                380,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                380,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGetFindNum1000Test>(
                    TestFactoryImpl::<IdentityMapTestGetFindNum1000Test>::new_identity_map_test_get_find_num_1000_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestGetFindNum1000Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_GET_FIND_NUM1000_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindNum1000TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGetFindNum1000Test),
    pub delete: unsafe fn(*mut IdentityMapTestGetFindNum1000Test),
    pub set_up: unsafe fn(*mut IdentityMapTestGetFindNum1000Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestGetFindNum1000Test),
    pub test_body: unsafe fn(*mut IdentityMapTestGetFindNum1000Test),
    pub setup: unsafe fn(*mut IdentityMapTestGetFindNum1000Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GET_FIND_NUM1000_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestGetFindNum1000TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestGetFindNum1000TestVtable {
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
pub struct IdentityMapTestDeleteNum1000Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteNum1000Test, base: IdentityMapTest);

impl IdentityMapTestDeleteNum1000Test {
    pub unsafe fn test_body(&self) {
        let prime: i32 = 137;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        for i in 0..1000i32 {
            t.map.insert(
                DirectHandle::from_direct_handle_smi(self.smi(i * prime)),
                Ptr::new((i * prime) as usize as *mut rt::c_void),
            );
        }
        // Delete every second value in reverse.
        let mut i: i32 = 999;
        while i >= 0 {
            let mut entry = Ptr::<rt::c_void>::null();
            check!(
                t.map.delete_with_key(DirectHandle::from_direct_handle_smi(self.smi(i.wrapping_mul(prime))), entry.p()),
                c"t.map.Delete(smi(i * kPrime), &entry)"
            );
            check_eq!(
                Ptr::new(i.wrapping_mul(prime) as usize as *mut rt::c_void),
                entry,
                c"reinterpret_cast<void*>(i * kPrime) == entry"
            );
            i -= 2;
        }
        for i in 0..1000i32 {
            let mut entry = t.map.find(DirectHandle::from_direct_handle_smi(self.smi(i * prime)));
            if i % 2 != 0 {
                check_null!(entry, c"(entry) == nullptr");
            } else {
                check_not_null!(entry, c"(entry) != nullptr");
                check_eq!(
                    Ptr::new((i * prime) as usize as *mut rt::c_void),
                    *entry,
                    c"reinterpret_cast<void*>(i * kPrime) == *entry"
                );
            }
        }
        // Delete the rest.
        let mut i: i32 = 0;
        while i < 1000 {
            let mut entry = Ptr::<rt::c_void>::null();
            check!(
                t.map.delete_with_key(DirectHandle::from_direct_handle_smi(self.smi(i.wrapping_mul(prime))), entry.p()),
                c"t.map.Delete(smi(i * kPrime), &entry)"
            );
            check_eq!(
                Ptr::new(i.wrapping_mul(prime) as usize as *mut rt::c_void),
                entry,
                c"reinterpret_cast<void*>(i * kPrime) == entry"
            );
            i += 2;
        }
        for i in 0..1000i32 {
            let mut entry = t.map.find(DirectHandle::from_direct_handle_smi(self.smi(i * prime)));
            check_null!(entry, c"(entry) == nullptr");
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_NUM_1000_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_num_1000_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_NUM_1000_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Delete_num_1000".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    391,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                391,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                391,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteNum1000Test>(
                    TestFactoryImpl::<IdentityMapTestDeleteNum1000Test>::new_identity_map_test_delete_num_1000_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestDeleteNum1000Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_NUM1000_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteNum1000TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteNum1000Test),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteNum1000Test),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteNum1000Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteNum1000Test),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteNum1000Test),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteNum1000Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_NUM1000_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestDeleteNum1000TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestDeleteNum1000TestVtable {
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
pub struct IdentityMapTestGetFindSmiGcTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGetFindSmiGcTest, base: IdentityMapTest);

impl IdentityMapTestGetFindSmiGcTest {
    pub unsafe fn test_body(&self) {
        let key: i32 = 33;
        let shift: i32 = 1211;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        t.map.insert(DirectHandle::from_direct_handle_smi(self.smi(key)), t.p().cast());
        t.simulate_gc_by_incrementing_smis_by(shift);
        t.check_find(DirectHandle::from_direct_handle_smi(self.smi(key + shift)), t.p().cast());
        t.check_find_or_insert(DirectHandle::from_direct_handle_smi(self.smi(key + shift)), t.p().cast());
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_gc_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetFind_smi_gc".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    429,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                429,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                429,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGetFindSmiGcTest>(
                    TestFactoryImpl::<IdentityMapTestGetFindSmiGcTest>::new_identity_map_test_get_find_smi_gc_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestGetFindSmiGcTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_GET_FIND_SMI_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmiGcTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGetFindSmiGcTest),
    pub delete: unsafe fn(*mut IdentityMapTestGetFindSmiGcTest),
    pub set_up: unsafe fn(*mut IdentityMapTestGetFindSmiGcTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestGetFindSmiGcTest),
    pub test_body: unsafe fn(*mut IdentityMapTestGetFindSmiGcTest),
    pub setup: unsafe fn(*mut IdentityMapTestGetFindSmiGcTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestGetFindSmiGcTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestGetFindSmiGcTestVtable {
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
pub struct IdentityMapTestDeleteSmiGcTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteSmiGcTest, base: IdentityMapTest);

impl IdentityMapTestDeleteSmiGcTest {
    pub unsafe fn test_body(&self) {
        let key: i32 = 33;
        let shift: i32 = 1211;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        t.map.insert(DirectHandle::from_direct_handle_smi(self.smi(key)), t.p().cast());
        t.simulate_gc_by_incrementing_smis_by(shift);
        t.check_delete(DirectHandle::from_direct_handle_smi(self.smi(key + shift)), t.p().cast());
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_gc_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Delete_smi_gc".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    440,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                440,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                440,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteSmiGcTest>(
                    TestFactoryImpl::<IdentityMapTestDeleteSmiGcTest>::new_identity_map_test_delete_smi_gc_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestDeleteSmiGcTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_SMI_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiGcTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteSmiGcTest),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteSmiGcTest),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteSmiGcTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteSmiGcTest),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteSmiGcTest),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteSmiGcTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_GC_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestDeleteSmiGcTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestDeleteSmiGcTestVtable {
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
pub struct IdentityMapTestGetFindSmiGc2Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGetFindSmiGc2Test, base: IdentityMapTest);

impl IdentityMapTestGetFindSmiGc2Test {
    pub unsafe fn test_body(&self) {
        let mut key1: i32 = 1;
        let mut key2: i32 = 33;
        let shift: i32 = 1211;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        t.map.insert(DirectHandle::from_direct_handle_smi(self.smi(key1)), key1.p().cast());
        t.map.insert(DirectHandle::from_direct_handle_smi(self.smi(key2)), key2.p().cast());
        t.simulate_gc_by_incrementing_smis_by(shift);
        t.check_find(DirectHandle::from_direct_handle_smi(self.smi(key1.wrapping_add(shift))), key1.p().cast());
        t.check_find_or_insert(
            DirectHandle::from_direct_handle_smi(self.smi(key1.wrapping_add(shift))),
            key1.p().cast(),
        );
        t.check_find(DirectHandle::from_direct_handle_smi(self.smi(key2.wrapping_add(shift))), key2.p().cast());
        t.check_find_or_insert(
            DirectHandle::from_direct_handle_smi(self.smi(key2.wrapping_add(shift))),
            key2.p().cast(),
        );
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_GC2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_gc2_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_GC2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetFind_smi_gc2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    450,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                450,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                450,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGetFindSmiGc2Test>(
                    TestFactoryImpl::<IdentityMapTestGetFindSmiGc2Test>::new_identity_map_test_get_find_smi_gc2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestGetFindSmiGc2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_GET_FIND_SMI_GC2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmiGc2TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGetFindSmiGc2Test),
    pub delete: unsafe fn(*mut IdentityMapTestGetFindSmiGc2Test),
    pub set_up: unsafe fn(*mut IdentityMapTestGetFindSmiGc2Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestGetFindSmiGc2Test),
    pub test_body: unsafe fn(*mut IdentityMapTestGetFindSmiGc2Test),
    pub setup: unsafe fn(*mut IdentityMapTestGetFindSmiGc2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_GC2_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestGetFindSmiGc2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestGetFindSmiGc2TestVtable {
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
pub struct IdentityMapTestDeleteSmiGc2Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteSmiGc2Test, base: IdentityMapTest);

impl IdentityMapTestDeleteSmiGc2Test {
    pub unsafe fn test_body(&self) {
        let mut key1: i32 = 1;
        let mut key2: i32 = 33;
        let shift: i32 = 1211;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        t.map.insert(DirectHandle::from_direct_handle_smi(self.smi(key1)), key1.p().cast());
        t.map.insert(DirectHandle::from_direct_handle_smi(self.smi(key2)), key2.p().cast());
        t.simulate_gc_by_incrementing_smis_by(shift);
        t.check_delete(DirectHandle::from_direct_handle_smi(self.smi(key1.wrapping_add(shift))), key1.p().cast());
        t.check_delete(DirectHandle::from_direct_handle_smi(self.smi(key2.wrapping_add(shift))), key2.p().cast());
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_GC2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_gc2_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_GC2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Delete_smi_gc2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    465,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                465,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                465,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteSmiGc2Test>(
                    TestFactoryImpl::<IdentityMapTestDeleteSmiGc2Test>::new_identity_map_test_delete_smi_gc2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestDeleteSmiGc2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_SMI_GC2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiGc2TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteSmiGc2Test),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteSmiGc2Test),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteSmiGc2Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteSmiGc2Test),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteSmiGc2Test),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteSmiGc2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_GC2_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestDeleteSmiGc2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestDeleteSmiGc2TestVtable {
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
pub struct IdentityMapTestGetFindSmiGcNTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGetFindSmiGcNTest, base: IdentityMapTest);

impl IdentityMapTestGetFindSmiGcNTest {
    pub unsafe fn test_body(&self) {
        let shift: i32 = 12011;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut keys: [i32; 12] = [1, 2, 7, 8, 15, 23, 1 + 32, 2 + 32, 7 + 32, 8 + 32, 15 + 32, 23 + 32];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            t.test_insert_find(
                DirectHandle::from_direct_handle_smi(self.smi(*keys.p().cast::<i32>().add(i))),
                keys.p().cast::<i32>().add(i).cast(),
                DirectHandle::from_direct_handle_smi(self.smi(*keys.p().cast::<i32>().add(i + 1))),
                keys.p().cast::<i32>().add(i + 1).cast(),
            );
            i += 2;
        }
        // Check the above initialization.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            t.check_find(
                DirectHandle::from_direct_handle_smi(self.smi(*keys.p().cast::<i32>().add(i))),
                keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
        // Simulate a GC by "moving" the smis in the internal keys array.
        t.simulate_gc_by_incrementing_smis_by(shift);
        // Check that searching for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            t.check_find(
                DirectHandle::from_direct_handle_smi(self.smi((*keys.p().cast::<i32>().add(i)).wrapping_add(shift))),
                keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
        // Check that searching for the incremented smis gets the same values.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            t.check_find_or_insert(
                DirectHandle::from_direct_handle_smi(self.smi((*keys.p().cast::<i32>().add(i)).wrapping_add(shift))),
                keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_GC_N_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_gc_n_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_GC_N_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetFind_smi_gc_n".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    478,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                478,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                478,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGetFindSmiGcNTest>(
                    TestFactoryImpl::<IdentityMapTestGetFindSmiGcNTest>::new_identity_map_test_get_find_smi_gc_n_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestGetFindSmiGcNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_GET_FIND_SMI_GC_N_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmiGcNTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGetFindSmiGcNTest),
    pub delete: unsafe fn(*mut IdentityMapTestGetFindSmiGcNTest),
    pub set_up: unsafe fn(*mut IdentityMapTestGetFindSmiGcNTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestGetFindSmiGcNTest),
    pub test_body: unsafe fn(*mut IdentityMapTestGetFindSmiGcNTest),
    pub setup: unsafe fn(*mut IdentityMapTestGetFindSmiGcNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_GC_N_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestGetFindSmiGcNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestGetFindSmiGcNTestVtable {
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
pub struct IdentityMapTestDeleteSmiGcNTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteSmiGcNTest, base: IdentityMapTest);

impl IdentityMapTestDeleteSmiGcNTest {
    pub unsafe fn test_body(&self) {
        let shift: i32 = 12011;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut keys: [i32; 12] = [1, 2, 7, 8, 15, 23, 1 + 32, 2 + 32, 7 + 32, 8 + 32, 15 + 32, 23 + 32];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            t.map.insert(
                DirectHandle::from_direct_handle_smi(self.smi(*keys.p().cast::<i32>().add(i))),
                keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
        // Simulate a GC by "moving" the smis in the internal keys array.
        t.simulate_gc_by_incrementing_smis_by(shift);
        // Check that deleting for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            t.check_delete(
                DirectHandle::from_direct_handle_smi(self.smi((*keys.p().cast::<i32>().add(i)).wrapping_add(shift))),
                keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_GC_N_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_gc_n_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_GC_N_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Delete_smi_gc_n".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    503,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                503,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                503,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteSmiGcNTest>(
                    TestFactoryImpl::<IdentityMapTestDeleteSmiGcNTest>::new_identity_map_test_delete_smi_gc_n_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestDeleteSmiGcNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_SMI_GC_N_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiGcNTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteSmiGcNTest),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteSmiGcNTest),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteSmiGcNTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteSmiGcNTest),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteSmiGcNTest),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteSmiGcNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_GC_N_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestDeleteSmiGcNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestDeleteSmiGcNTestVtable {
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
pub struct IdentityMapTestGetFindSmiNumGcNTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGetFindSmiNumGcNTest, base: IdentityMapTest);

impl IdentityMapTestGetFindSmiNumGcNTest {
    pub unsafe fn test_body(&self) {
        let shift: i32 = 12019;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut smi_keys: [i32; 5] = [1, 2, 7, 15, 23];
        let mut num_keys: [Handle<Object>; 10] = [
            self.num(1.1),
            self.num(2.2),
            self.num(3.3),
            self.num(4.4),
            self.num(5.5),
            self.num(6.6),
            self.num(7.7),
            self.num(8.8),
            self.num(9.9),
            self.num(10.1),
        ];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            t.map.insert(
                DirectHandle::from_direct_handle_smi(self.smi(*smi_keys.p().cast::<i32>().add(i))),
                smi_keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            t.map.insert(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                num_keys.p().cast::<Handle<Object>>().add(i).cast(),
            );
            i += 1;
        }
        // Check the above initialization.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            t.check_find(
                DirectHandle::from_direct_handle_smi(self.smi(*smi_keys.p().cast::<i32>().add(i))),
                smi_keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            t.check_find(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                num_keys.p().cast::<Handle<Object>>().add(i).cast(),
            );
            i += 1;
        }
        // Simulate a GC by moving SMIs.
        // Ironically the SMIs "move", but the heap numbers don't!
        t.simulate_gc_by_incrementing_smis_by(shift);
        // Check that searching for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            t.check_find(
                DirectHandle::from_direct_handle_smi(
                    self.smi((*smi_keys.p().cast::<i32>().add(i)).wrapping_add(shift)),
                ),
                smi_keys.p().cast::<i32>().add(i).cast(),
            );
            t.check_find_or_insert(
                DirectHandle::from_direct_handle_smi(
                    self.smi((*smi_keys.p().cast::<i32>().add(i)).wrapping_add(shift)),
                ),
                smi_keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
        // Check that searching for the numbers finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            t.check_find(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                num_keys.p().cast::<Handle<Object>>().add(i).cast(),
            );
            t.check_find_or_insert(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                num_keys.p().cast::<Handle<Object>>().add(i).cast(),
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_NUM_GC_N_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_num_gc_n_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_NUM_GC_N_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetFind_smi_num_gc_n".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 520)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 520), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 520), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGetFindSmiNumGcNTest>(TestFactoryImpl::<IdentityMapTestGetFindSmiNumGcNTest>::new_identity_map_test_get_find_smi_num_gc_n_test())).0).release().cast())
    };
}

impl IdentityMapTestGetFindSmiNumGcNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_GET_FIND_SMI_NUM_GC_N_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmiNumGcNTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGetFindSmiNumGcNTest),
    pub delete: unsafe fn(*mut IdentityMapTestGetFindSmiNumGcNTest),
    pub set_up: unsafe fn(*mut IdentityMapTestGetFindSmiNumGcNTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestGetFindSmiNumGcNTest),
    pub test_body: unsafe fn(*mut IdentityMapTestGetFindSmiNumGcNTest),
    pub setup: unsafe fn(*mut IdentityMapTestGetFindSmiNumGcNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_NUM_GC_N_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestGetFindSmiNumGcNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestGetFindSmiNumGcNTestVtable {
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
pub struct IdentityMapTestDeleteSmiNumGcNTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteSmiNumGcNTest, base: IdentityMapTest);

impl IdentityMapTestDeleteSmiNumGcNTest {
    pub unsafe fn test_body(&self) {
        let shift: i32 = 12019;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut smi_keys: [i32; 5] = [1, 2, 7, 15, 23];
        let mut num_keys: [Handle<Object>; 10] = [
            self.num(1.1),
            self.num(2.2),
            self.num(3.3),
            self.num(4.4),
            self.num(5.5),
            self.num(6.6),
            self.num(7.7),
            self.num(8.8),
            self.num(9.9),
            self.num(10.1),
        ];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            t.map.insert(
                DirectHandle::from_direct_handle_smi(self.smi(*smi_keys.p().cast::<i32>().add(i))),
                smi_keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            t.map.insert(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                num_keys.p().cast::<Handle<Object>>().add(i).cast(),
            );
            i += 1;
        }
        // Simulate a GC by moving SMIs.
        // Ironically the SMIs "move", but the heap numbers don't!
        t.simulate_gc_by_incrementing_smis_by(shift);
        // Check that deleting for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            t.check_delete(
                DirectHandle::from_direct_handle_smi(
                    self.smi((*smi_keys.p().cast::<i32>().add(i)).wrapping_add(shift)),
                ),
                smi_keys.p().cast::<i32>().add(i).cast(),
            );
            i += 1;
        }
        // Check that deleting the numbers finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            t.check_delete(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                num_keys.p().cast::<Handle<Object>>().add(i).cast(),
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_NUM_GC_N_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_num_gc_n_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_NUM_GC_N_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"Delete_smi_num_gc_n".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 559)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 559), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 559), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteSmiNumGcNTest>(TestFactoryImpl::<IdentityMapTestDeleteSmiNumGcNTest>::new_identity_map_test_delete_smi_num_gc_n_test())).0).release().cast())
    };
}

impl IdentityMapTestDeleteSmiNumGcNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_SMI_NUM_GC_N_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiNumGcNTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteSmiNumGcNTest),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteSmiNumGcNTest),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteSmiNumGcNTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteSmiNumGcNTest),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteSmiNumGcNTest),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteSmiNumGcNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_NUM_GC_N_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestDeleteSmiNumGcNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestDeleteSmiNumGcNTestVtable {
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
pub struct IdentityMapTestDeleteSmiResizesTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestDeleteSmiResizesTest, base: IdentityMapTest);

impl IdentityMapTestDeleteSmiResizesTest {
    pub unsafe fn test_body(&self) {
        let key_count: i32 = 1024;
        let value_offset: i32 = 27;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        // Insert one element to initialize map.
        t.map.insert(
            DirectHandle::from_direct_handle_smi(self.smi(0)),
            Ptr::new(value_offset as usize as *mut rt::c_void),
        );
        let initial_capacity = t.map.capacity();
        check_lt!(initial_capacity, key_count, c"initial_capacity < kKeyCount");
        // Insert another kKeyCount - 1 keys.
        for i in 1..key_count {
            t.map.insert(
                DirectHandle::from_direct_handle_smi(self.smi(i)),
                Ptr::new((i + value_offset) as usize as *mut rt::c_void),
            );
        }
        // Check capacity increased.
        check_gt!(t.map.capacity(), initial_capacity, c"t.map.capacity() > initial_capacity");
        check_ge!(t.map.capacity(), key_count, c"t.map.capacity() >= kKeyCount");
        // Delete all the keys.
        for i in 0..key_count {
            t.check_delete(
                DirectHandle::from_direct_handle_smi(self.smi(i)),
                Ptr::new((i + value_offset) as usize as *mut rt::c_void),
            );
        }
        // Should resize back to initial capacity.
        check_eq!(t.map.capacity(), initial_capacity, c"t.map.capacity() == initial_capacity");
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_RESIZES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_resizes_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_RESIZES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"Delete_smi_resizes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 589)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 589), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 589), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestDeleteSmiResizesTest>(TestFactoryImpl::<IdentityMapTestDeleteSmiResizesTest>::new_identity_map_test_delete_smi_resizes_test())).0).release().cast())
    };
}

impl IdentityMapTestDeleteSmiResizesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_DELETE_SMI_RESIZES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiResizesTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestDeleteSmiResizesTest),
    pub delete: unsafe fn(*mut IdentityMapTestDeleteSmiResizesTest),
    pub set_up: unsafe fn(*mut IdentityMapTestDeleteSmiResizesTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestDeleteSmiResizesTest),
    pub test_body: unsafe fn(*mut IdentityMapTestDeleteSmiResizesTest),
    pub setup: unsafe fn(*mut IdentityMapTestDeleteSmiResizesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_RESIZES_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestDeleteSmiResizesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestDeleteSmiResizesTestVtable {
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
pub struct IdentityMapTestIteratorSmiNumTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestIteratorSmiNumTest, base: IdentityMapTest);

impl IdentityMapTestIteratorSmiNumTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut smi_keys: [i32; 5] = [1, 2, 7, 15, 23];
        let mut num_keys: [Handle<Object>; 10] = [
            self.num(1.1),
            self.num(2.2),
            self.num(3.3),
            self.num(4.4),
            self.num(5.5),
            self.num(6.6),
            self.num(7.7),
            self.num(8.8),
            self.num(9.9),
            self.num(10.1),
        ];
        // Initialize the map.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            t.map.insert(
                DirectHandle::from_direct_handle_smi(self.smi(*smi_keys.p().cast::<i32>().add(i))),
                Ptr::new(i as *mut rt::c_void),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            t.map.insert(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                Ptr::new((i + 5) as *mut rt::c_void),
            );
            i += 1;
        }
        // Check iterator sees all values once.
        rt::object!(seen = SetIsize::construct());
        {
            rt::scoped!(
                IteratableScope<
                    Ptr<rt::c_void>,
                    ZoneAllocationPolicy,
                    IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>,
                >,
                it_scope = IteratableScope::<
                    Ptr<rt::c_void>,
                    ZoneAllocationPolicy,
                    IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>,
                >::new(t.map.p())
            );
            let it = it_scope.begin();
            while it.ne(it_scope.end()) {
                check!(
                    eq_tree_const_iterator(
                        seen.find_mut(Ptr::to(&mut ((*it.deref()).raw() as usize as isize))),
                        seen.end_mut()
                    ),
                    c"seen.find(reinterpret_cast<intptr_t>(**it)) == seen.end()"
                );
                seen.insert_move(Ptr::to(&mut ((*it.deref()).raw() as usize as isize)));
                it.inc();
            }
        }
        let mut i: isize = 0;
        while i < 15 {
            check!(ne_tree_const_iterator(seen.find_mut(i.p()), seen.end_mut()), c"seen.find(i) != seen.end()");
            i = i.wrapping_add(1);
        }
    }
}

pub static IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterator_smi_num_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Iterator_smi_num".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    618,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                618,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                618,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestIteratorSmiNumTest>(
                    TestFactoryImpl::<IdentityMapTestIteratorSmiNumTest>::new_identity_map_test_iterator_smi_num_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestIteratorSmiNumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIteratorSmiNumTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestIteratorSmiNumTest),
    pub delete: unsafe fn(*mut IdentityMapTestIteratorSmiNumTest),
    pub set_up: unsafe fn(*mut IdentityMapTestIteratorSmiNumTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestIteratorSmiNumTest),
    pub test_body: unsafe fn(*mut IdentityMapTestIteratorSmiNumTest),
    pub setup: unsafe fn(*mut IdentityMapTestIteratorSmiNumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestIteratorSmiNumTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestIteratorSmiNumTestVtable {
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
pub struct IdentityMapTestIteratorSmiNumGcTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestIteratorSmiNumGcTest, base: IdentityMapTest);

impl IdentityMapTestIteratorSmiNumGcTest {
    pub unsafe fn test_body(&self) {
        let shift: i32 = 16039;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut smi_keys: [i32; 5] = [1, 2, 7, 15, 23];
        let mut num_keys: [Handle<Object>; 10] = [
            self.num(1.1),
            self.num(2.2),
            self.num(3.3),
            self.num(4.4),
            self.num(5.5),
            self.num(6.6),
            self.num(7.7),
            self.num(8.8),
            self.num(9.9),
            self.num(10.1),
        ];
        // Initialize the map.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            t.map.insert(
                DirectHandle::from_direct_handle_smi(self.smi(*smi_keys.p().cast::<i32>().add(i))),
                Ptr::new(i as *mut rt::c_void),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            t.map.insert(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                Ptr::new((i + 5) as *mut rt::c_void),
            );
            i += 1;
        }
        // Simulate GC by moving the SMIs.
        t.simulate_gc_by_incrementing_smis_by(shift);
        // Check iterator sees all values.
        rt::object!(seen = SetIsize::construct());
        {
            rt::scoped!(
                IteratableScope<
                    Ptr<rt::c_void>,
                    ZoneAllocationPolicy,
                    IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>,
                >,
                it_scope = IteratableScope::<
                    Ptr<rt::c_void>,
                    ZoneAllocationPolicy,
                    IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>,
                >::new(t.map.p())
            );
            let it = it_scope.begin();
            while it.ne(it_scope.end()) {
                check!(
                    eq_tree_const_iterator(
                        seen.find_mut(Ptr::to(&mut ((*it.deref()).raw() as usize as isize))),
                        seen.end_mut()
                    ),
                    c"seen.find(reinterpret_cast<intptr_t>(**it)) == seen.end()"
                );
                seen.insert_move(Ptr::to(&mut ((*it.deref()).raw() as usize as isize)));
                it.inc();
            }
        }
        let mut i: isize = 0;
        while i < 15 {
            check!(ne_tree_const_iterator(seen.find_mut(i.p()), seen.end_mut()), c"seen.find(i) != seen.end()");
            i = i.wrapping_add(1);
        }
    }
}

pub static IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterator_smi_num_gc_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"Iterator_smi_num_gc".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 646)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 646), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 646), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestIteratorSmiNumGcTest>(TestFactoryImpl::<IdentityMapTestIteratorSmiNumGcTest>::new_identity_map_test_iterator_smi_num_gc_test())).0).release().cast())
    };
}

impl IdentityMapTestIteratorSmiNumGcTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIteratorSmiNumGcTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestIteratorSmiNumGcTest),
    pub delete: unsafe fn(*mut IdentityMapTestIteratorSmiNumGcTest),
    pub set_up: unsafe fn(*mut IdentityMapTestIteratorSmiNumGcTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestIteratorSmiNumGcTest),
    pub test_body: unsafe fn(*mut IdentityMapTestIteratorSmiNumGcTest),
    pub setup: unsafe fn(*mut IdentityMapTestIteratorSmiNumGcTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestIteratorSmiNumGcTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestIteratorSmiNumGcTestVtable {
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
pub struct IdentityMapTestIterateCollisions1Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestIterateCollisions1Test, base: IdentityMapTest);

impl IdentityMapTestIterateCollisions1Test {
    pub unsafe fn test_body(&self) { self.iterate_collision_test(1); }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_1_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"IterateCollisions_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 678)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 678), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 678), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestIterateCollisions1Test>(TestFactoryImpl::<IdentityMapTestIterateCollisions1Test>::new_identity_map_test_iterate_collisions_1_test())).0).release().cast())
    };
}

impl IdentityMapTestIterateCollisions1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_ITERATE_COLLISIONS1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions1TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestIterateCollisions1Test),
    pub delete: unsafe fn(*mut IdentityMapTestIterateCollisions1Test),
    pub set_up: unsafe fn(*mut IdentityMapTestIterateCollisions1Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestIterateCollisions1Test),
    pub test_body: unsafe fn(*mut IdentityMapTestIterateCollisions1Test),
    pub setup: unsafe fn(*mut IdentityMapTestIterateCollisions1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS1_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestIterateCollisions1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestIterateCollisions1TestVtable {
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
pub struct IdentityMapTestIterateCollisions2Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestIterateCollisions2Test, base: IdentityMapTest);

impl IdentityMapTestIterateCollisions2Test {
    pub unsafe fn test_body(&self) { self.iterate_collision_test(2); }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_2_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"IterateCollisions_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 679)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 679), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 679), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestIterateCollisions2Test>(TestFactoryImpl::<IdentityMapTestIterateCollisions2Test>::new_identity_map_test_iterate_collisions_2_test())).0).release().cast())
    };
}

impl IdentityMapTestIterateCollisions2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_ITERATE_COLLISIONS2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions2TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestIterateCollisions2Test),
    pub delete: unsafe fn(*mut IdentityMapTestIterateCollisions2Test),
    pub set_up: unsafe fn(*mut IdentityMapTestIterateCollisions2Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestIterateCollisions2Test),
    pub test_body: unsafe fn(*mut IdentityMapTestIterateCollisions2Test),
    pub setup: unsafe fn(*mut IdentityMapTestIterateCollisions2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS2_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestIterateCollisions2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestIterateCollisions2TestVtable {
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
pub struct IdentityMapTestIterateCollisions3Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestIterateCollisions3Test, base: IdentityMapTest);

impl IdentityMapTestIterateCollisions3Test {
    pub unsafe fn test_body(&self) { self.iterate_collision_test(3); }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_3_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"IterateCollisions_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 680)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 680), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 680), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestIterateCollisions3Test>(TestFactoryImpl::<IdentityMapTestIterateCollisions3Test>::new_identity_map_test_iterate_collisions_3_test())).0).release().cast())
    };
}

impl IdentityMapTestIterateCollisions3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_ITERATE_COLLISIONS3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions3TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestIterateCollisions3Test),
    pub delete: unsafe fn(*mut IdentityMapTestIterateCollisions3Test),
    pub set_up: unsafe fn(*mut IdentityMapTestIterateCollisions3Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestIterateCollisions3Test),
    pub test_body: unsafe fn(*mut IdentityMapTestIterateCollisions3Test),
    pub setup: unsafe fn(*mut IdentityMapTestIterateCollisions3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS3_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestIterateCollisions3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestIterateCollisions3TestVtable {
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
pub struct IdentityMapTestIterateCollisions5Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestIterateCollisions5Test, base: IdentityMapTest);

impl IdentityMapTestIterateCollisions5Test {
    pub unsafe fn test_body(&self) { self.iterate_collision_test(5); }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_5_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"IterateCollisions_5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 681)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 681), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 681), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestIterateCollisions5Test>(TestFactoryImpl::<IdentityMapTestIterateCollisions5Test>::new_identity_map_test_iterate_collisions_5_test())).0).release().cast())
    };
}

impl IdentityMapTestIterateCollisions5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_ITERATE_COLLISIONS5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions5TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestIterateCollisions5Test),
    pub delete: unsafe fn(*mut IdentityMapTestIterateCollisions5Test),
    pub set_up: unsafe fn(*mut IdentityMapTestIterateCollisions5Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestIterateCollisions5Test),
    pub test_body: unsafe fn(*mut IdentityMapTestIterateCollisions5Test),
    pub setup: unsafe fn(*mut IdentityMapTestIterateCollisions5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS5_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestIterateCollisions5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestIterateCollisions5TestVtable {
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
pub struct IdentityMapTestIterateCollisions7Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestIterateCollisions7Test, base: IdentityMapTest);

impl IdentityMapTestIterateCollisions7Test {
    pub unsafe fn test_body(&self) { self.iterate_collision_test(7); }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_7_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"IterateCollisions_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 682)).0), get_type_id_identity_map_test(), SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 682), SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 682), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestIterateCollisions7Test>(TestFactoryImpl::<IdentityMapTestIterateCollisions7Test>::new_identity_map_test_iterate_collisions_7_test())).0).release().cast())
    };
}

impl IdentityMapTestIterateCollisions7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_ITERATE_COLLISIONS7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions7TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestIterateCollisions7Test),
    pub delete: unsafe fn(*mut IdentityMapTestIterateCollisions7Test),
    pub set_up: unsafe fn(*mut IdentityMapTestIterateCollisions7Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestIterateCollisions7Test),
    pub test_body: unsafe fn(*mut IdentityMapTestIterateCollisions7Test),
    pub setup: unsafe fn(*mut IdentityMapTestIterateCollisions7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS7_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestIterateCollisions7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestIterateCollisions7TestVtable {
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
pub struct IdentityMapTestCollisions1Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestCollisions1Test, base: IdentityMapTest);

impl IdentityMapTestCollisions1Test {
    pub unsafe fn test_body(&self) { self.collision_test(1, false, false); }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_1_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Collisions_1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    684,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                684,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                684,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestCollisions1Test>(
                    TestFactoryImpl::<IdentityMapTestCollisions1Test>::new_identity_map_test_collisions_1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestCollisions1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_COLLISIONS1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions1TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestCollisions1Test),
    pub delete: unsafe fn(*mut IdentityMapTestCollisions1Test),
    pub set_up: unsafe fn(*mut IdentityMapTestCollisions1Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestCollisions1Test),
    pub test_body: unsafe fn(*mut IdentityMapTestCollisions1Test),
    pub setup: unsafe fn(*mut IdentityMapTestCollisions1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_COLLISIONS1_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestCollisions1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestCollisions1TestVtable {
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
pub struct IdentityMapTestCollisions2Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestCollisions2Test, base: IdentityMapTest);

impl IdentityMapTestCollisions2Test {
    pub unsafe fn test_body(&self) { self.collision_test(2, false, false); }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_2_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Collisions_2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    685,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                685,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                685,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestCollisions2Test>(
                    TestFactoryImpl::<IdentityMapTestCollisions2Test>::new_identity_map_test_collisions_2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestCollisions2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_COLLISIONS2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions2TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestCollisions2Test),
    pub delete: unsafe fn(*mut IdentityMapTestCollisions2Test),
    pub set_up: unsafe fn(*mut IdentityMapTestCollisions2Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestCollisions2Test),
    pub test_body: unsafe fn(*mut IdentityMapTestCollisions2Test),
    pub setup: unsafe fn(*mut IdentityMapTestCollisions2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_COLLISIONS2_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestCollisions2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestCollisions2TestVtable {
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
pub struct IdentityMapTestCollisions3Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestCollisions3Test, base: IdentityMapTest);

impl IdentityMapTestCollisions3Test {
    pub unsafe fn test_body(&self) { self.collision_test(3, false, false); }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_3_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Collisions_3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    686,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                686,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                686,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestCollisions3Test>(
                    TestFactoryImpl::<IdentityMapTestCollisions3Test>::new_identity_map_test_collisions_3_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestCollisions3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_COLLISIONS3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions3TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestCollisions3Test),
    pub delete: unsafe fn(*mut IdentityMapTestCollisions3Test),
    pub set_up: unsafe fn(*mut IdentityMapTestCollisions3Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestCollisions3Test),
    pub test_body: unsafe fn(*mut IdentityMapTestCollisions3Test),
    pub setup: unsafe fn(*mut IdentityMapTestCollisions3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_COLLISIONS3_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestCollisions3TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestCollisions3TestVtable {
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
pub struct IdentityMapTestCollisions5Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestCollisions5Test, base: IdentityMapTest);

impl IdentityMapTestCollisions5Test {
    pub unsafe fn test_body(&self) { self.collision_test(5, false, false); }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_5_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Collisions_5".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    687,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                687,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                687,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestCollisions5Test>(
                    TestFactoryImpl::<IdentityMapTestCollisions5Test>::new_identity_map_test_collisions_5_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestCollisions5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_COLLISIONS5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions5TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestCollisions5Test),
    pub delete: unsafe fn(*mut IdentityMapTestCollisions5Test),
    pub set_up: unsafe fn(*mut IdentityMapTestCollisions5Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestCollisions5Test),
    pub test_body: unsafe fn(*mut IdentityMapTestCollisions5Test),
    pub setup: unsafe fn(*mut IdentityMapTestCollisions5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_COLLISIONS5_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestCollisions5TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestCollisions5TestVtable {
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
pub struct IdentityMapTestCollisions7Test {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestCollisions7Test, base: IdentityMapTest);

impl IdentityMapTestCollisions7Test {
    pub unsafe fn test_body(&self) { self.collision_test(7, false, false); }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_7_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Collisions_7".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    688,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                688,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                688,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestCollisions7Test>(
                    TestFactoryImpl::<IdentityMapTestCollisions7Test>::new_identity_map_test_collisions_7_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestCollisions7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_COLLISIONS7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions7TestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestCollisions7Test),
    pub delete: unsafe fn(*mut IdentityMapTestCollisions7Test),
    pub set_up: unsafe fn(*mut IdentityMapTestCollisions7Test),
    pub tear_down: unsafe fn(*mut IdentityMapTestCollisions7Test),
    pub test_body: unsafe fn(*mut IdentityMapTestCollisions7Test),
    pub setup: unsafe fn(*mut IdentityMapTestCollisions7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_COLLISIONS7_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestCollisions7TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestCollisions7TestVtable {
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
pub struct IdentityMapTestResizeTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestResizeTest, base: IdentityMapTest);

impl IdentityMapTestResizeTest {
    pub unsafe fn test_body(&self) { self.collision_test(9, false, true); }
}

pub static IDENTITY_MAP_TEST_RESIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_resize_test_test_info() {
    *IDENTITY_MAP_TEST_RESIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Resize".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    689,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                689,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                689,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestResizeTest>(
                    TestFactoryImpl::<IdentityMapTestResizeTest>::new_identity_map_test_resize_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestResizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_RESIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestResizeTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestResizeTest),
    pub delete: unsafe fn(*mut IdentityMapTestResizeTest),
    pub set_up: unsafe fn(*mut IdentityMapTestResizeTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestResizeTest),
    pub test_body: unsafe fn(*mut IdentityMapTestResizeTest),
    pub setup: unsafe fn(*mut IdentityMapTestResizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_RESIZE_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestResizeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestResizeTestVtable {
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
pub struct IdentityMapTestRehashTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestRehashTest, base: IdentityMapTest);

impl IdentityMapTestRehashTest {
    pub unsafe fn test_body(&self) { self.collision_test(11, true, false); }
}

pub static IDENTITY_MAP_TEST_REHASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_rehash_test_test_info() {
    *IDENTITY_MAP_TEST_REHASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Rehash".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    690,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                690,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                690,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestRehashTest>(
                    TestFactoryImpl::<IdentityMapTestRehashTest>::new_identity_map_test_rehash_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestRehashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_REHASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestRehashTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestRehashTest),
    pub delete: unsafe fn(*mut IdentityMapTestRehashTest),
    pub set_up: unsafe fn(*mut IdentityMapTestRehashTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestRehashTest),
    pub test_body: unsafe fn(*mut IdentityMapTestRehashTest),
    pub setup: unsafe fn(*mut IdentityMapTestRehashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_REHASH_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestRehashTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestRehashTestVtable {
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
pub struct IdentityMapTestExplicitGCTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestExplicitGCTest, base: IdentityMapTest);

impl IdentityMapTestExplicitGCTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let mut num_keys: [Handle<Object>; 10] = [
            self.num(2.1),
            self.num(2.4),
            self.num(3.3),
            self.num(4.3),
            self.num(7.5),
            self.num(6.4),
            self.num(7.3),
            self.num(8.3),
            self.num(8.9),
            self.num(10.4),
        ];
        // Insert some objects that should be in new space.
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            t.map.insert(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                num_keys.p().cast::<Handle<Object>>().add(i).cast(),
            );
            i += 1;
        }
        // Do an explicit, real GC.
        TestWithIsolate::invoke_minor_gc(self, Ptr::null());
        // Check that searching for the numbers finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            t.check_find(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                num_keys.p().cast::<Handle<Object>>().add(i).cast(),
            );
            t.check_find_or_insert(
                DirectHandle::from_handle(*num_keys.p().cast::<Handle<Object>>().add(i)),
                num_keys.p().cast::<Handle<Object>>().add(i).cast(),
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_EXPLICIT_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_explicit_gc_test_test_info() {
    *IDENTITY_MAP_TEST_EXPLICIT_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ExplicitGC".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    692,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                692,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                692,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestExplicitGCTest>(
                    TestFactoryImpl::<IdentityMapTestExplicitGCTest>::new_identity_map_test_explicit_gc_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestExplicitGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_EXPLICIT_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestExplicitGCTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestExplicitGCTest),
    pub delete: unsafe fn(*mut IdentityMapTestExplicitGCTest),
    pub set_up: unsafe fn(*mut IdentityMapTestExplicitGCTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestExplicitGCTest),
    pub test_body: unsafe fn(*mut IdentityMapTestExplicitGCTest),
    pub setup: unsafe fn(*mut IdentityMapTestExplicitGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_EXPLICIT_GC_TEST_VTABLE: rt::Const<(rt::VTable<IdentityMapTestExplicitGCTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapTestExplicitGCTestVtable {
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
pub struct IdentityMapTestGCShortCuttingTest {
    pub base: IdentityMapTest,
}

rt::derives!(IdentityMapTestGCShortCuttingTest, base: IdentityMapTest);

impl IdentityMapTestGCShortCuttingTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // We don't create ThinStrings immediately when using the forwarding table.
        if FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_value() {
            return;
        }
        V8_FLAGS.shortcut_strings_with_stack.set(true);
        V8_FLAGS.scavenger_precise_object_pinning.set(false);
        rt::object!(manual_gc_scope = ManualGCScope::construct(InternalTestWithIsolate::isolate(self)));
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(InternalTestWithIsolate::isolate(self).heap_mut(), self.zone())
        );
        let factory = InternalTestWithIsolate::isolate(self).factory();
        let dummy_value: i32 = 0;
        for i in 0..16i32 {
            // Insert a varying number of Smis as padding to ensure some tests straddle
            // a boundary where the thin string short cutting will cause size to be
            // greater to capacity if not corrected by IdentityMap
            // (see crbug.com/704132).
            for j in 0..i {
                t.map.insert(
                    DirectHandle::from_direct_handle_smi(self.smi(j)),
                    Ptr::new(dummy_value as usize as *mut rt::c_void),
                );
            }
            let mut thin_string = factory.new_string_from_ascii_checked(c"thin_string".p(), AllocationType::Young);
            let mut internalized_string = factory.internalize_string_string(thin_string);
            // DCHECK(is_thin_string(*thin_string));
            // DCHECK_NE(*thin_string, *internalized_string);
            // Insert both keys into the map.
            t.map.insert(DirectHandle::from_handle_string(thin_string), thin_string.p().cast());
            t.map.insert(DirectHandle::from_handle_string(internalized_string), internalized_string.p().cast());
            // Do an explicit, real GC, this should short-cut the thin string to point
            // to the internalized string (this is not implemented for MinorMS).
            {
                // If CSS pins a this string, it will not be considered as a candidate
                // for shortcutting.
                rt::object!(
                    no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                        InternalTestWithIsolate::isolate(self).heap_mut()
                    )
                );
                TestWithIsolate::invoke_minor_gc(self, Ptr::null());
            }
            // DCHECK_IMPLIES(!v8_flags.minor_ms && !v8_flags.optimize_for_size, *thin_string == *internalized_string);
            // Check that getting the object points to one of the handles.
            let thin_string_entry = t.map.find(DirectHandle::from_handle_string(thin_string));
            check!(
                *thin_string_entry == thin_string.p().cast() || *thin_string_entry == internalized_string.p().cast(),
                c"*thin_string_entry == &thin_string || *thin_string_entry == &internalized_string"
            );
            let internalized_string_entry = t.map.find(DirectHandle::from_handle_string(internalized_string));
            check!(
                *internalized_string_entry == thin_string.p().cast()
                    || *internalized_string_entry == internalized_string.p().cast(),
                c"*internalized_string_entry == &thin_string || *internalized_string_entry == &internalized_string"
            );
            // Trigger resize.
            for j in 0..16i32 {
                t.map.insert(
                    DirectHandle::from_direct_handle_smi(self.smi(j + 16)),
                    Ptr::new(dummy_value as usize as *mut rt::c_void),
                );
            }
            t.map.clear();
        }
    }
}

pub static IDENTITY_MAP_TEST_GC_SHORT_CUTTING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_gc_short_cutting_test_test_info() {
    *IDENTITY_MAP_TEST_GC_SHORT_CUTTING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GCShortCutting".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    713,
                ))
                .0,
            ),
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                713,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".p(),
                713,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestGCShortCuttingTest>(
                    TestFactoryImpl::<IdentityMapTestGCShortCuttingTest>::new_identity_map_test_gc_short_cutting_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IdentityMapTestGCShortCuttingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IdentityMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_TEST_GC_SHORT_CUTTING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IdentityMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGCShortCuttingTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestGCShortCuttingTest),
    pub delete: unsafe fn(*mut IdentityMapTestGCShortCuttingTest),
    pub set_up: unsafe fn(*mut IdentityMapTestGCShortCuttingTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestGCShortCuttingTest),
    pub test_body: unsafe fn(*mut IdentityMapTestGCShortCuttingTest),
    pub setup: unsafe fn(*mut IdentityMapTestGCShortCuttingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_GC_SHORT_CUTTING_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestGCShortCuttingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestGCShortCuttingTestVtable {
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

// In multi-cage mode we create one cage per isolate
// and we don't share objects between cages.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapper {
    pub isolate: Ptr<Isolate>,
}

impl IsolateWrapper {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate } }

    #[inline]
    pub unsafe fn destroy(&self) { self.isolate.dispose(); }
}

impl rt::Destroy for IsolateWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateWrapper) { IsolateWrapper::destroy(&*this) }
}

pub unsafe fn new_client_isolate() -> Ptr<Isolate> {
    rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = allocator.get();
    Isolate::make(create_params)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapOnClientThread {
    pub base: ParkingThread,
    pub shared_string: Handle_2<String>,
    pub sema_ready: Ptr<ParkingSemaphore>,
    pub sema_gc_done: Ptr<ParkingSemaphore>,
}

rt::derives!(IdentityMapOnClientThread, base: ParkingThread);

impl IdentityMapOnClientThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IdentityMapOnClientThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        shared_string: Handle_2<String>,
        sema_ready: Ptr<ParkingSemaphore>,
        sema_gc_done: Ptr<ParkingSemaphore>,
    ) {
        ParkingThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"IdentityMapOnClientThread".p(), 0)));
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTITY_MAP_ON_CLIENT_THREAD_VTABLE));
        self.m().shared_string = shared_string;
        self.m().sema_ready = sema_ready;
        self.m().sema_gc_done = sema_gc_done;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(IsolateWrapper, isolate_wrapper = IsolateWrapper::new(new_client_isolate()));
        let i_client = isolate_wrapper.isolate.cast::<isolate::Isolate>();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate_wrapper.isolate));
        let _scope = rt::scoped(HandleScope::new(i_client));
        rt::object!(zone = Zone::construct(i_client.allocator(), c"identity-map-test".p()));
        rt::scoped!(
            IdentityMapZoneAllocationPolicy<i32>,
            map =
                IdentityMapZoneAllocationPolicy::<i32>::new(i_client.heap_mut(), ZoneAllocationPolicy::with_zone(zone))
        );
        // Insert the shared string into the IdentityMap.
        map.insert_tagged(TaggedObject::from_tagged_impl(self.shared_string.deref().base.base), 42);
        // Verify it can be found before GC.
        let mut entry = map.find_tagged(TaggedObject::from_tagged_impl(self.shared_string.deref().base.base));
        check_not_null!(entry, c"(entry) != nullptr");
        check_eq!(42, *entry, c"42 == *entry");
        // Signal the main thread that we're ready.
        self.sema_ready.signal();
        // Verify the map is not invalidated yet.
        // CHECK(!map.IsInvalidatedForTesting());

        // Wait for main thread to perform GC.
        self.sema_gc_done.parked_wait_local_isolate(i_client.main_thread_local_isolate());
        // Verify the map was invalidated by GC.
        // CHECK(map.IsInvalidatedForTesting());

        // Verify the string is still in the IdentityMap after GC.
        // Note: Find() triggers rehash and clears the invalidated flag.
        entry = map.find_tagged(TaggedObject::from_tagged_impl(self.shared_string.deref().base.base));
        check_not_null!(entry, c"(entry) != nullptr");
        check_eq!(42, *entry, c"42 == *entry");
        map.clear();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapOnClientThreadVtable {
    pub destroy: unsafe fn(*mut IdentityMapOnClientThread),
    pub delete: unsafe fn(*mut IdentityMapOnClientThread),
    pub run: unsafe fn(*mut IdentityMapOnClientThread),
    pub notify_started_and_dispatch: unsafe fn(*mut IdentityMapOnClientThread),
    pub dispatch: unsafe fn(*mut IdentityMapOnClientThread),
}

pub static IDENTITY_MAP_ON_CLIENT_THREAD_VTABLE: rt::Const<(rt::VTable<IdentityMapOnClientThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IdentityMapOnClientThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest {
    pub base: WithHeapInternals<TestJSSharedMemoryWithIsolate>,
}

rt::derives!(IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest, base: WithHeapInternals<TestJSSharedMemoryWithIsolate>);

impl IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest {
    pub unsafe fn test_body(&self) {
        if !FlagValues::SHARED_STRING_TABLE.to_value() {
            return;
        }
        V8_FLAGS.manual_evacuation_candidates_selection.set(true);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)));
        // Ensure that shared space allocation doesn't land on never_evacuate() page.
        WithHeapInternals::<TestJSSharedMemoryWithIsolate>::simulate_full_space(
            WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)
            .heap_mut()
            .shared_space()
            .cast(),
        );
        // Create a shared string.
        let shared_string = <DirectHandle<String>>::from_handle(
            WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)
            .factory()
            .new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::SharedOld),
        );
        rt::object!(sema_ready = ParkingSemaphore::construct(0));
        rt::object!(sema_gc_done = ParkingSemaphore::construct(0));
        rt::scoped!(VectorIdentityMapOnClientThread, threads = VectorIdentityMapOnClientThread::new());
        rt::scoped!(unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>, thread = make_unique_identity_map_on_client_thread(indirect_handle_with_isolate(shared_string, WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self)), sema_ready, sema_gc_done));
        check!(thread.start(), c"thread->Start()");
        threads.push_back(thread.p());
        // Wait for the client isolate thread to set up its IdentityMap.
        let local_isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .main_thread_local_isolate();
        sema_ready.parked_wait_local_isolate(local_isolate);
        // Mark the page containing the shared string for compaction.
        MutablePage::from_heap_object(
            WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self),
            shared_string.deref().base,
        )
        .set_forced_evacuation_candidate_for_testing(true);
        // Perform a shared GC to relocate the shared string.
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().collect_garbage_shared(local_isolate.heap_mut(), GarbageCollectionReason::Testing);
        // Signal the client isolate  thread that GC is done.
        sema_gc_done.signal();
        ParkingThread::parked_join_all_local_isolate(local_isolate, threads.p());
    }
}

pub static IDENTITY_MAP_TEST_WITH_SHARED_HEAP_IDENTITY_MAP_ON_CLIENT_ISOLATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_identity_map_test_with_shared_heap_identity_map_on_client_isolate_test_test_info() {
    *IDENTITY_MAP_TEST_WITH_SHARED_HEAP_IDENTITY_MAP_ON_CLIENT_ISOLATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IdentityMapTestWithSharedHeap".p(), rt::zeroed!(allocator<i8>))).0), c"IdentityMapOnClientIsolate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/identity-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 855)).0), get_type_id_test_js_shared_memory_with_isolate_with_heap_internals(), SuiteApiResolver::<WithHeapInternals<TestJSSharedMemoryWithIsolate>>::get_set_up_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 855), SuiteApiResolver::<WithHeapInternals<TestJSSharedMemoryWithIsolate>>::get_tear_down_case_or_suite(c"../../test/unittests/utils/identity-map-unittest.cc".p(), 855), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest>(TestFactoryImpl::<IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest>::new_identity_map_test_with_shared_heap_identity_map_on_client_isolate_test())).0).release().cast())
    };
}

/// Create a shared string.
pub static RAW_ONE_BYTE: rt::Const<[i8; 19]> = rt::Const::new(rt::chars(b"test_shared_string"));

impl IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithHeapInternals::<TestJSSharedMemoryWithIsolate>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IDENTITY_MAP_TEST_WITH_SHARED_HEAP_IDENTITY_MAP_ON_CLIENT_ISOLATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WithHeapInternals::<TestJSSharedMemoryWithIsolate>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTestVtable {
    pub destroy: unsafe fn(*mut IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest),
    pub delete: unsafe fn(*mut IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest),
    pub set_up: unsafe fn(*mut IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest),
    pub tear_down: unsafe fn(*mut IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest),
    pub test_body: unsafe fn(*mut IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest),
    pub setup: unsafe fn(
        *mut IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IDENTITY_MAP_TEST_WITH_SHARED_HEAP_IDENTITY_MAP_ON_CLIENT_ISOLATE_TEST_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTestVtable {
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
