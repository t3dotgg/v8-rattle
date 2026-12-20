// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/identity-map-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_internal::Internals;
use crate::include::v8_isolate::{CreateParams, IsolateScope};
use crate::lib::memory::{
    AllocatorIsizeTreeNode, UniquePtrArrayBufferAllocator, UniquePtrIdentityMapOnClientThread,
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
    UniquePtrIdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest, allocator, make_unique,
};
use crate::lib::set::SetIsize;
use crate::lib::string::basic_string;
use crate::lib::tree::{__tree_node, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::vector::VectorIdentityMapOnClientThread;
use crate::src::base::logging::{
    check, check_eq, check_ge, check_gt, check_lt, check_not_null, check_null, cmp_eq_impl_ptr_2, cmp_eq_impl_ptr_3,
    cmp_eq_impl_void, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{AllocationType, GarbageCollectionReason};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, indirect_handle_with_isolate};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::heap::parked_scope::{ParkingSemaphore, ParkingThread};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::Union;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::utils::identity_map::{
    IdentityMapBase, IdentityMapIteratableScopeVoid, IdentityMapIteratorVoid, IdentityMapZoneAllocationPolicy,
};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::test_::unittests::copies::lib::memory::make_unique_0_identity_map_on_client_thread;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_identity_map_test, get_type_id_test_js_shared_memory_with_isolate_with_heap_internals,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, WithHeapInternalsTestJSSharedMemoryWithIsolate};
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestJSSharedMemoryWithPlatform,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// Helper for testing. A "friend" of the IdentityMapBase class, it is able to
/// "move" objects to simulate GC for testing the internals of the map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTester {
    pub map: IdentityMapZoneAllocationPolicy<*mut rt::c_void>,
}

impl IdentityMapTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::destroy(&raw mut (*this).map);
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap, zone: *mut Zone) -> Self {
        Self {
            map: IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::new(heap, ZoneAllocationPolicy::with_zone(zone)),
        }
    }

    #[inline]
    pub unsafe fn test_insert_find(
        this: *mut Self,
        key1: DirectHandle<Object>,
        val1: *mut rt::c_void,
        key2: DirectHandle<Object>,
        val2: *mut rt::c_void,
    ) {
        check_null!(
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key1),
            c"(map.Find(key1)) == nullptr"
        );
        check_null!(
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key2),
            c"(map.Find(key2)) == nullptr"
        );
        // Set {key1} the first time.
        let find_result =
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find_or_insert(&raw mut (*this).map, key1);
        check_not_null!(find_result.entry, c"(find_result.entry) != nullptr");
        check!(!find_result.already_exists, c"!find_result.already_exists");
        *find_result.entry = val1;
        for _ in 0..3i32 {
            // Get and find {key1} K times.
            let new_find_result =
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find_or_insert(&raw mut (*this).map, key1);
            check!(new_find_result.already_exists, c"new_find_result.already_exists");
            let _cmp = cmp_eq_impl_ptr_2::<*mut rt::c_void>(find_result.entry, new_find_result.entry);
            rt::check!(_cmp, v8_fatal, c"find_result.entry == new_find_result.entry");
            let _cmp = cmp_eq_impl_void(val1, *new_find_result.entry);
            rt::check!(_cmp, v8_fatal, c"val1 == *new_find_result.entry");
            check_null!(
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key2),
                c"(map.Find(key2)) == nullptr"
            );
            let nentry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key1);
            let _cmp = cmp_eq_impl_ptr_2::<*mut rt::c_void>(find_result.entry, nentry);
            rt::check!(_cmp, v8_fatal, c"find_result.entry == nentry");
            let _cmp = cmp_eq_impl_void(val1, *nentry);
            rt::check!(_cmp, v8_fatal, c"val1 == *nentry");
            check_null!(
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key2),
                c"(map.Find(key2)) == nullptr"
            );
        }
        // Set {key2} the first time.
        let find_result2 =
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find_or_insert(&raw mut (*this).map, key2);
        check_not_null!(find_result2.entry, c"(find_result2.entry) != nullptr");
        check!(!find_result2.already_exists, c"!find_result2.already_exists");
        *find_result2.entry = val2;
        for _ in 0..3i32 {
            // Get and find {key1} and {key2} K times.
            let new_find_result =
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find_or_insert(&raw mut (*this).map, key2);
            let _cmp = cmp_eq_impl_ptr_2::<*mut rt::c_void>(find_result2.entry, new_find_result.entry);
            rt::check!(_cmp, v8_fatal, c"find_result2.entry == new_find_result.entry");
            let _cmp = cmp_eq_impl_void(val2, *new_find_result.entry);
            rt::check!(_cmp, v8_fatal, c"val2 == *new_find_result.entry");
            let nentry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key2);
            let _cmp = cmp_eq_impl_ptr_2::<*mut rt::c_void>(find_result2.entry, nentry);
            rt::check!(_cmp, v8_fatal, c"find_result2.entry == nentry");
            let _cmp = cmp_eq_impl_void(val2, *nentry);
            rt::check!(_cmp, v8_fatal, c"val2 == *nentry");
            let nentry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key1);
            let _cmp = cmp_eq_impl_void(val1, *nentry);
            rt::check!(_cmp, v8_fatal, c"val1 == *nentry");
        }
    }

    #[inline]
    pub unsafe fn test_find_delete(
        this: *mut Self,
        key1: DirectHandle<Object>,
        val1: *mut rt::c_void,
        key2: DirectHandle<Object>,
        val2: *mut rt::c_void,
    ) {
        check_null!(
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key1),
            c"(map.Find(key1)) == nullptr"
        );
        check_null!(
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key2),
            c"(map.Find(key2)) == nullptr"
        );
        // Set {key1} and {key2} for the first time.
        let find_result1 =
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find_or_insert(&raw mut (*this).map, key1);
        check!(!find_result1.already_exists, c"!find_result1.already_exists");
        check_not_null!(find_result1.entry, c"(find_result1.entry) != nullptr");
        *find_result1.entry = val1;
        let find_result2 =
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find_or_insert(&raw mut (*this).map, key2);
        check!(!find_result1.already_exists, c"!find_result1.already_exists");
        check_not_null!(find_result2.entry, c"(find_result2.entry) != nullptr");
        *find_result2.entry = val2;
        for _ in 0..3i32 {
            // Find {key1} and {key2} 3 times.
            let nentry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key2);
            let _cmp = cmp_eq_impl_void(val2, *nentry);
            rt::check!(_cmp, v8_fatal, c"val2 == *nentry");
            let nentry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key1);
            let _cmp = cmp_eq_impl_void(val1, *nentry);
            rt::check!(_cmp, v8_fatal, c"val1 == *nentry");
        }
        // Delete {key1}
        let mut deleted_entry_1 = std::ptr::null_mut::<rt::c_void>();
        check!(
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::delete(
                &raw mut (*this).map,
                key1,
                &raw mut deleted_entry_1
            ),
            c"map.Delete(key1, &deleted_entry_1)"
        );
        check_not_null!(deleted_entry_1, c"(deleted_entry_1) != nullptr");
        deleted_entry_1 = val1;
        for _ in 0..3i32 {
            // Find {key1} and not {key2} 3 times.
            let nentry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key1);
            check_null!(nentry, c"(nentry) == nullptr");
            let nentry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key2);
            let _cmp = cmp_eq_impl_void(val2, *nentry);
            rt::check!(_cmp, v8_fatal, c"val2 == *nentry");
        }
        // Delete {key2}
        let mut deleted_entry_2 = std::ptr::null_mut::<rt::c_void>();
        check!(
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::delete(
                &raw mut (*this).map,
                key2,
                &raw mut deleted_entry_2
            ),
            c"map.Delete(key2, &deleted_entry_2)"
        );
        check_not_null!(deleted_entry_2, c"(deleted_entry_2) != nullptr");
        deleted_entry_2 = val2;
        for _ in 0..3i32 {
            // Don't find {key1} and {key2} 3 times.
            let nentry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key1);
            check_null!(nentry, c"(nentry) == nullptr");
            let nentry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key2);
            check_null!(nentry, c"(nentry) == nullptr");
        }
    }

    #[inline]
    pub unsafe fn simulate_gc_by_incrementing_smis_by(this: *mut Self, shift: i32) {
        let mut i: i32 = 0;
        while i < (*this).map.base.capacity {
            let key = *(*this).map.base.keys.offset(i as isize);
            if !Internals::has_heap_object_tag(key) {
                *(*this).map.base.keys.offset(i as isize) =
                    Internals::integral_to_smi_i32(Internals::smi_value(key).wrapping_add(shift));
            }
            i += 1;
        }
        (*this).map.base.invalidated = true;
    }

    #[inline]
    pub unsafe fn check_find(this: *mut Self, key: DirectHandle<Object>, value: *mut rt::c_void) {
        let entry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(&raw const (*this).map, key);
        check_not_null!(entry, c"(entry) != nullptr");
        let _cmp = cmp_eq_impl_void(value, *entry);
        rt::check!(_cmp, v8_fatal, c"value == *entry");
    }

    #[inline]
    pub unsafe fn check_find_or_insert(this: *mut Self, key: DirectHandle<Object>, value: *mut rt::c_void) {
        let find_result = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find_or_insert(&raw mut (*this).map, key);
        check!(find_result.already_exists, c"find_result.already_exists");
        check_not_null!(find_result.entry, c"(find_result.entry) != nullptr");
        let _cmp = cmp_eq_impl_void(value, *find_result.entry);
        rt::check!(_cmp, v8_fatal, c"value == *find_result.entry");
    }

    #[inline]
    pub unsafe fn check_delete(this: *mut Self, key: DirectHandle<Object>, value: *mut rt::c_void) {
        let mut entry = std::ptr::null_mut::<rt::c_void>();
        check!(
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::delete(&raw mut (*this).map, key, &raw mut entry),
            c"map.Delete(key, &entry)"
        );
        check_not_null!(entry, c"(entry) != nullptr");
        let _cmp = cmp_eq_impl_void(value, entry);
        rt::check!(_cmp, v8_fatal, c"value == entry");
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self) {
        IdentityMapBase::resize(&raw mut (*this).map.base, (*this).map.base.capacity.wrapping_mul(4));
    }

    #[inline]
    pub unsafe fn rehash(this: *mut Self) { IdentityMapBase::rehash(&raw mut (*this).map.base); }
}

impl rt::Destroy for IdentityMapTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMapTester) { IdentityMapTester::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl IdentityMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const IDENTITY_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn smi(this: *mut Self, value: i32) -> DirectHandle<Smi> {
        DirectHandle::<Smi>::with_object_smi(
            Smi::from_int(value),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        )
    }

    #[inline]
    pub unsafe fn num(this: *mut Self, value: f64) -> Handle<Object> {
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>,
            value,
        ))
    }

    #[inline]
    pub unsafe fn iterate_collision_test(this: *mut Self, stride: i32) {
        let mut load: i32 = 15;
        while load <= 120 {
            {
                rt::scoped!(
                    IdentityMapTester,
                    t = IdentityMapTester::new(
                        Isolate::heap(WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        )),
                        WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                    )
                );
                {
                    // Add entries to the map.
                    let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    )));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                            &raw mut t.map,
                            DirectHandle::<Object>::from_direct_handle_smi(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        IdentityMapTester::check_find(
                            &raw mut t,
                            DirectHandle::<Object>::from_direct_handle_smi(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        next = next.wrapping_add(stride);
                    }
                }
                // Iterate through the map and check we see all elements only once.
                rt::object!(seen = SetIsize::construct());
                {
                    rt::scoped!(
                        IdentityMapIteratableScopeVoid,
                        it_scope = IdentityMapIteratableScopeVoid::new(&raw mut t.map)
                    );
                    let mut it = IdentityMapIteratableScopeVoid::begin(&raw mut it_scope);
                    while it.ne(IdentityMapIteratableScopeVoid::end(&raw mut it_scope)) {
                        check!(
                            eq_tree_const_iterator::<isize, __tree_node<isize, isize>>(
                                SetIsize::find::<__tree_node<isize, isize>, (), ()>(
                                    seen,
                                    &(*IdentityMapIteratorVoid::deref(&raw mut it) as usize as isize)
                                ),
                                SetIsize::end(seen)
                            ),
                            c"seen.find(reinterpret_cast<intptr_t>(**it)) == seen.end()"
                        );
                        SetIsize::insert_move_move_2::<__tree_node<isize, isize>, (), (), AllocatorIsizeTreeNode>(
                            seen,
                            &mut (*IdentityMapIteratorVoid::deref(&raw mut it) as usize as isize),
                        );
                        IdentityMapIteratorVoid::inc(&raw mut it);
                    }
                }
                // Check get and find on map.
                {
                    let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    )));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        check!(
                            ne_tree_const_iterator::<isize, __tree_node<isize, isize>>(
                                SetIsize::find::<__tree_node<isize, isize>, (), ()>(seen, &(next as isize)),
                                SetIsize::end(seen)
                            ),
                            c"seen.find(next) != seen.end()"
                        );
                        IdentityMapTester::check_find(
                            &raw mut t,
                            DirectHandle::<Object>::from_direct_handle_smi(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        IdentityMapTester::check_find_or_insert(
                            &raw mut t,
                            DirectHandle::<Object>::from_direct_handle_smi(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        next = next.wrapping_add(stride);
                    }
                }
            }
            load = load.wrapping_mul(2);
        }
    }

    #[inline]
    pub unsafe fn collision_test(this: *mut Self, stride: i32, rehash: bool, resize: bool) {
        let mut load: i32 = 15;
        while load <= 120 {
            {
                rt::scoped!(
                    IdentityMapTester,
                    t = IdentityMapTester::new(
                        Isolate::heap(WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        )),
                        WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                    )
                );
                {
                    // Add entries to the map.
                    let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    )));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                            &raw mut t.map,
                            DirectHandle::<Object>::from_direct_handle_smi(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        IdentityMapTester::check_find(
                            &raw mut t,
                            DirectHandle::<Object>::from_direct_handle_smi(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        next = next.wrapping_add(stride);
                    }
                }
                if resize {
                    IdentityMapTester::resize(&raw mut t); // Explicit resize (internal method).
                }
                if rehash {
                    IdentityMapTester::rehash(&raw mut t); // Explicit rehash (internal method).
                }
                {
                    // Check find and get.
                    let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    )));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        IdentityMapTester::check_find(
                            &raw mut t,
                            DirectHandle::<Object>::from_direct_handle_smi(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        IdentityMapTester::check_find_or_insert(
                            &raw mut t,
                            DirectHandle::<Object>::from_direct_handle_smi(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        next = next.wrapping_add(stride);
                    }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestVtable {
        destroy: IdentityMapTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTest::destroy(p0);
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
pub struct IdentityMapTestFindSmiNotFoundTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestFindSmiNotFoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        for i in 0..100i32 {
            check_null!(
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(
                    &raw const t.map,
                    DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        i
                    ))
                ),
                c"(t.map.Find(smi(i))) == nullptr"
            );
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestFindSmiNotFoundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Find_smi_not_found".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    266,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                266,
            ),
            UniquePtrIdentityMapTestFindSmiNotFoundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestFindSmiNotFoundTest>>(TestFactoryImplVtable::<IdentityMapTestFindSmiNotFoundTest>::new_identity_map_test_find_smi_not_found_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestFindSmiNotFoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_FIND_SMI_NOT_FOUND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestFindSmiNotFoundTestVtable {
        destroy: IdentityMapTestFindSmiNotFoundTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestFindSmiNotFoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestFindSmiNotFoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestFindNumNotFoundTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestFindNumNotFoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        for i in 0..100i32 {
            check_null!(
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(
                    &raw const t.map,
                    DirectHandle::<Object>::from_handle(IdentityMapTest::num(
                        this as *mut IdentityMapTest,
                        i as f64 + 0.2
                    ))
                ),
                c"(t.map.Find(num(i + 0.2))) == nullptr"
            );
        }
    }
}

pub static IDENTITY_MAP_TEST_FIND_NUM_NOT_FOUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_find_num_not_found_test_test_info() {
    *IDENTITY_MAP_TEST_FIND_NUM_NOT_FOUND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestFindNumNotFoundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Find_num_not_found".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    273,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                273,
            ),
            UniquePtrIdentityMapTestFindNumNotFoundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestFindNumNotFoundTest>>(TestFactoryImplVtable::<IdentityMapTestFindNumNotFoundTest>::new_identity_map_test_find_num_not_found_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestFindNumNotFoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_FIND_NUM_NOT_FOUND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestFindNumNotFoundTestVtable {
        destroy: IdentityMapTestFindNumNotFoundTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestFindNumNotFoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestFindNumNotFoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiNotFoundTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteSmiNotFoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        for i in 0..100i32 {
            let mut deleted_value = &raw mut t as *mut rt::c_void;
            check!(
                !IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::delete(
                    &raw mut t.map,
                    DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        i
                    )),
                    &raw mut deleted_value
                ),
                c"!t.map.Delete(smi(i), &deleted_value)"
            );
            let _cmp = cmp_eq_impl_ptr_3::<IdentityMapTester, rt::c_void>(&raw mut t, deleted_value);
            rt::check!(_cmp, v8_fatal, c"&t == deleted_value");
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_NOT_FOUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_not_found_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_NOT_FOUND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteSmiNotFoundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_smi_not_found".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                280,
            ),
            UniquePtrIdentityMapTestDeleteSmiNotFoundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteSmiNotFoundTest>>(TestFactoryImplVtable::<IdentityMapTestDeleteSmiNotFoundTest>::new_identity_map_test_delete_smi_not_found_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteSmiNotFoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_SMI_NOT_FOUND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestDeleteSmiNotFoundTestVtable {
        destroy: IdentityMapTestDeleteSmiNotFoundTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestDeleteSmiNotFoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestDeleteSmiNotFoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteNumNotFoundTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteNumNotFoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        for i in 0..100i32 {
            let mut deleted_value = &raw mut t as *mut rt::c_void;
            check!(
                !IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::delete(
                    &raw mut t.map,
                    DirectHandle::<Object>::from_handle(IdentityMapTest::num(
                        this as *mut IdentityMapTest,
                        i as f64 + 0.2
                    )),
                    &raw mut deleted_value
                ),
                c"!t.map.Delete(num(i + 0.2), &deleted_value)"
            );
            let _cmp = cmp_eq_impl_ptr_3::<IdentityMapTester, rt::c_void>(&raw mut t, deleted_value);
            rt::check!(_cmp, v8_fatal, c"&t == deleted_value");
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_NUM_NOT_FOUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_num_not_found_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_NUM_NOT_FOUND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteNumNotFoundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_num_not_found".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                289,
            ),
            UniquePtrIdentityMapTestDeleteNumNotFoundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteNumNotFoundTest>>(TestFactoryImplVtable::<IdentityMapTestDeleteNumNotFoundTest>::new_identity_map_test_delete_num_not_found_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteNumNotFoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_NUM_NOT_FOUND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestDeleteNumNotFoundTestVtable {
        destroy: IdentityMapTestDeleteNumNotFoundTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestDeleteNumNotFoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestDeleteNumNotFoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmi0Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGetFindSmi0Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        IdentityMapTester::test_insert_find(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, 0)),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ) as *mut rt::c_void,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, 1)),
            Isolate::heap(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut rt::c_void,
        );
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_0_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGetFindSmi0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFind_smi_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    298,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                298,
            ),
            UniquePtrIdentityMapTestGetFindSmi0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGetFindSmi0Test>>(
                    TestFactoryImplVtable::<IdentityMapTestGetFindSmi0Test>::new_identity_map_test_get_find_smi_0_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGetFindSmi0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GET_FIND_SMI0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestGetFindSmi0TestVtable {
            destroy: IdentityMapTestGetFindSmi0Test::destroy,
            delete: |p0| unsafe {
                IdentityMapTestGetFindSmi0Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestGetFindSmi0Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmi13Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGetFindSmi13Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        IdentityMapTester::test_insert_find(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, 13)),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ) as *mut rt::c_void,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, 17)),
            Isolate::heap(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut rt::c_void,
        );
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_13_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_13_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_13_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGetFindSmi13Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFind_smi_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                303,
            ),
            UniquePtrIdentityMapTestGetFindSmi13Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGetFindSmi13Test>>(TestFactoryImplVtable::<IdentityMapTestGetFindSmi13Test>::new_identity_map_test_get_find_smi_13_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGetFindSmi13Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GET_FIND_SMI13_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestGetFindSmi13TestVtable {
        destroy: IdentityMapTestGetFindSmi13Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestGetFindSmi13Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestGetFindSmi13Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindNum13Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGetFindNum13Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        IdentityMapTester::test_insert_find(
            &raw mut t,
            DirectHandle::<Object>::from_handle(IdentityMapTest::num(this as *mut IdentityMapTest, 13.1)),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ) as *mut rt::c_void,
            DirectHandle::<Object>::from_handle(IdentityMapTest::num(this as *mut IdentityMapTest, 17.1)),
            Isolate::heap(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut rt::c_void,
        );
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_NUM_13_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_num_13_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_NUM_13_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGetFindNum13Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFind_num_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    308,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                308,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                308,
            ),
            UniquePtrIdentityMapTestGetFindNum13Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGetFindNum13Test>>(TestFactoryImplVtable::<IdentityMapTestGetFindNum13Test>::new_identity_map_test_get_find_num_13_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGetFindNum13Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GET_FIND_NUM13_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestGetFindNum13TestVtable {
        destroy: IdentityMapTestGetFindNum13Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestGetFindNum13Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestGetFindNum13Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmi13Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteSmi13Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        IdentityMapTester::test_find_delete(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, 13)),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ) as *mut rt::c_void,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, 17)),
            Isolate::heap(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut rt::c_void,
        );
        check!(IdentityMapBase::empty(&raw const t.map.base), c"t.map.empty()");
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_13_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_13_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_13_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteSmi13Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_smi_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    313,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                313,
            ),
            UniquePtrIdentityMapTestDeleteSmi13Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteSmi13Test>>(
                    TestFactoryImplVtable::<IdentityMapTestDeleteSmi13Test>::new_identity_map_test_delete_smi_13_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteSmi13Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_SMI13_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestDeleteSmi13TestVtable {
            destroy: IdentityMapTestDeleteSmi13Test::destroy,
            delete: |p0| unsafe {
                IdentityMapTestDeleteSmi13Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestDeleteSmi13Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteNum13Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteNum13Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        IdentityMapTester::test_find_delete(
            &raw mut t,
            DirectHandle::<Object>::from_handle(IdentityMapTest::num(this as *mut IdentityMapTest, 13.1)),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ) as *mut rt::c_void,
            DirectHandle::<Object>::from_handle(IdentityMapTest::num(this as *mut IdentityMapTest, 17.1)),
            Isolate::heap(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut rt::c_void,
        );
        check!(IdentityMapBase::empty(&raw const t.map.base), c"t.map.empty()");
    }
}

pub static IDENTITY_MAP_TEST_DELETE_NUM_13_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_num_13_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_NUM_13_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteNum13Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_num_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrIdentityMapTestDeleteNum13Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteNum13Test>>(
                    TestFactoryImplVtable::<IdentityMapTestDeleteNum13Test>::new_identity_map_test_delete_num_13_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteNum13Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_NUM13_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestDeleteNum13TestVtable {
            destroy: IdentityMapTestDeleteNum13Test::destroy,
            delete: |p0| unsafe {
                IdentityMapTestDeleteNum13Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestDeleteNum13Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmi17mTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGetFindSmi17mTest {
    pub unsafe fn test_body(this: *mut Self) {
        let interval: i32 = 17;
        let shift: i32 = 1099;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                (i + shift) as usize as *mut rt::c_void,
            );
            i += interval;
        }
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapTester::check_find(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                (i + shift) as usize as *mut rt::c_void,
            );
            i += interval;
        }
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapTester::check_find_or_insert(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                (i + shift) as usize as *mut rt::c_void,
            );
            i += interval;
        }
        for i in 1..100i32 {
            let entry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(
                &raw const t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
            );
            if i % interval != 1 {
                check_null!(entry, c"(entry) == nullptr");
            } else {
                check_not_null!(entry, c"(entry) != nullptr");
                let _cmp = cmp_eq_impl_void((i + shift) as usize as *mut rt::c_void, *entry);
                rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(i + kShift) == *entry");
            }
        }
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_17M_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_17m_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_17M_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGetFindSmi17mTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFind_smi_17m".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    325,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                325,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                325,
            ),
            UniquePtrIdentityMapTestGetFindSmi17mTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGetFindSmi17mTest>>(TestFactoryImplVtable::<IdentityMapTestGetFindSmi17mTest>::new_identity_map_test_get_find_smi_17m_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGetFindSmi17mTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GET_FIND_SMI17M_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestGetFindSmi17mTestVtable {
        destroy: IdentityMapTestGetFindSmi17mTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestGetFindSmi17mTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestGetFindSmi17mTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmi17mTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteSmi17mTest {
    pub unsafe fn test_body(this: *mut Self) {
        let interval: i32 = 17;
        let shift: i32 = 1099;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                (i + shift) as usize as *mut rt::c_void,
            );
            i += interval;
        }
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapTester::check_find(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                (i + shift) as usize as *mut rt::c_void,
            );
            i += interval;
        }
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapTester::check_delete(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                (i + shift) as usize as *mut rt::c_void,
            );
            let mut j: i32 = 1;
            while j < 100 {
                let entry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(
                    &raw const t.map,
                    DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        j,
                    )),
                );
                if j <= i {
                    check_null!(entry, c"(entry) == nullptr");
                } else {
                    check_not_null!(entry, c"(entry) != nullptr");
                    let _cmp = cmp_eq_impl_void((j + shift) as usize as *mut rt::c_void, *entry);
                    rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(j + kShift) == *entry");
                }
                j += interval;
            }
            i += interval;
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_17M_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_17m_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_17M_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteSmi17mTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_smi_17m".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                353,
            ),
            UniquePtrIdentityMapTestDeleteSmi17mTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteSmi17mTest>>(
                    TestFactoryImplVtable::<IdentityMapTestDeleteSmi17mTest>::new_identity_map_test_delete_smi_17m_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteSmi17mTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_SMI17M_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestDeleteSmi17mTestVtable {
        destroy: IdentityMapTestDeleteSmi17mTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestDeleteSmi17mTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestDeleteSmi17mTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindNum1000Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGetFindNum1000Test {
    pub unsafe fn test_body(this: *mut Self) {
        let prime: i32 = 137;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut val1: i32 = 0;
        let mut val2: i32 = 0;
        for i in 0..1000i32 {
            IdentityMapTester::test_insert_find(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i * prime,
                )),
                &raw mut val1 as *mut rt::c_void,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i * prime + 1,
                )),
                &raw mut val2 as *mut rt::c_void,
            );
        }
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_NUM_1000_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_num_1000_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_NUM_1000_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGetFindNum1000Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFind_num_1000".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    380,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                380,
            ),
            UniquePtrIdentityMapTestGetFindNum1000Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGetFindNum1000Test>>(TestFactoryImplVtable::<IdentityMapTestGetFindNum1000Test>::new_identity_map_test_get_find_num_1000_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGetFindNum1000Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GET_FIND_NUM1000_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestGetFindNum1000TestVtable {
        destroy: IdentityMapTestGetFindNum1000Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestGetFindNum1000Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestGetFindNum1000Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteNum1000Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteNum1000Test {
    pub unsafe fn test_body(this: *mut Self) {
        let prime: i32 = 137;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        for i in 0..1000i32 {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i * prime,
                )),
                (i * prime) as usize as *mut rt::c_void,
            );
        }
        // Delete every second value in reverse.
        let mut i: i32 = 999;
        while i >= 0 {
            let mut entry = std::ptr::null_mut::<rt::c_void>();
            check!(
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::delete(
                    &raw mut t.map,
                    DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        i.wrapping_mul(prime)
                    )),
                    &raw mut entry
                ),
                c"t.map.Delete(smi(i * kPrime), &entry)"
            );
            let _cmp = cmp_eq_impl_void(i.wrapping_mul(prime) as usize as *mut rt::c_void, entry);
            rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(i * kPrime) == entry");
            i -= 2;
        }
        for i in 0..1000i32 {
            let mut entry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(
                &raw const t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i * prime,
                )),
            );
            if i % 2 != 0 {
                check_null!(entry, c"(entry) == nullptr");
            } else {
                check_not_null!(entry, c"(entry) != nullptr");
                let _cmp = cmp_eq_impl_void((i * prime) as usize as *mut rt::c_void, *entry);
                rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(i * kPrime) == *entry");
            }
        }
        // Delete the rest.
        let mut i: i32 = 0;
        while i < 1000 {
            let mut entry = std::ptr::null_mut::<rt::c_void>();
            check!(
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::delete(
                    &raw mut t.map,
                    DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        i.wrapping_mul(prime)
                    )),
                    &raw mut entry
                ),
                c"t.map.Delete(smi(i * kPrime), &entry)"
            );
            let _cmp = cmp_eq_impl_void(i.wrapping_mul(prime) as usize as *mut rt::c_void, entry);
            rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(i * kPrime) == entry");
            i += 2;
        }
        for i in 0..1000i32 {
            let mut entry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(
                &raw const t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i * prime,
                )),
            );
            check_null!(entry, c"(entry) == nullptr");
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_NUM_1000_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_num_1000_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_NUM_1000_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteNum1000Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_num_1000".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    391,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                391,
            ),
            UniquePtrIdentityMapTestDeleteNum1000Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteNum1000Test>>(TestFactoryImplVtable::<IdentityMapTestDeleteNum1000Test>::new_identity_map_test_delete_num_1000_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteNum1000Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_NUM1000_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestDeleteNum1000TestVtable {
        destroy: IdentityMapTestDeleteNum1000Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestDeleteNum1000Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestDeleteNum1000Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmiGcTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGetFindSmiGcTest {
    pub unsafe fn test_body(this: *mut Self) {
        let key: i32 = 33;
        let shift: i32 = 1211;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
            &raw mut t.map,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, key)),
            &raw mut t as *mut rt::c_void,
        );
        IdentityMapTester::simulate_gc_by_incrementing_smis_by(&raw mut t, shift);
        IdentityMapTester::check_find(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                key + shift,
            )),
            &raw mut t as *mut rt::c_void,
        );
        IdentityMapTester::check_find_or_insert(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                key + shift,
            )),
            &raw mut t as *mut rt::c_void,
        );
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_gc_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGetFindSmiGcTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFind_smi_gc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    429,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                429,
            ),
            UniquePtrIdentityMapTestGetFindSmiGcTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGetFindSmiGcTest>>(TestFactoryImplVtable::<IdentityMapTestGetFindSmiGcTest>::new_identity_map_test_get_find_smi_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGetFindSmiGcTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GET_FIND_SMI_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestGetFindSmiGcTestVtable {
        destroy: IdentityMapTestGetFindSmiGcTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestGetFindSmiGcTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestGetFindSmiGcTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiGcTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteSmiGcTest {
    pub unsafe fn test_body(this: *mut Self) {
        let key: i32 = 33;
        let shift: i32 = 1211;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
            &raw mut t.map,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, key)),
            &raw mut t as *mut rt::c_void,
        );
        IdentityMapTester::simulate_gc_by_incrementing_smis_by(&raw mut t, shift);
        IdentityMapTester::check_delete(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                key + shift,
            )),
            &raw mut t as *mut rt::c_void,
        );
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_gc_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteSmiGcTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_smi_gc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    440,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                440,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                440,
            ),
            UniquePtrIdentityMapTestDeleteSmiGcTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteSmiGcTest>>(
                    TestFactoryImplVtable::<IdentityMapTestDeleteSmiGcTest>::new_identity_map_test_delete_smi_gc_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteSmiGcTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_SMI_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestDeleteSmiGcTestVtable {
            destroy: IdentityMapTestDeleteSmiGcTest::destroy,
            delete: |p0| unsafe {
                IdentityMapTestDeleteSmiGcTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestDeleteSmiGcTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmiGc2Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGetFindSmiGc2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key1: i32 = 1;
        let mut key2: i32 = 33;
        let shift: i32 = 1211;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
            &raw mut t.map,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, key1)),
            &raw mut key1 as *mut rt::c_void,
        );
        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
            &raw mut t.map,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, key2)),
            &raw mut key2 as *mut rt::c_void,
        );
        IdentityMapTester::simulate_gc_by_incrementing_smis_by(&raw mut t, shift);
        IdentityMapTester::check_find(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                key1.wrapping_add(shift),
            )),
            &raw mut key1 as *mut rt::c_void,
        );
        IdentityMapTester::check_find_or_insert(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                key1.wrapping_add(shift),
            )),
            &raw mut key1 as *mut rt::c_void,
        );
        IdentityMapTester::check_find(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                key2.wrapping_add(shift),
            )),
            &raw mut key2 as *mut rt::c_void,
        );
        IdentityMapTester::check_find_or_insert(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                key2.wrapping_add(shift),
            )),
            &raw mut key2 as *mut rt::c_void,
        );
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_GC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_gc2_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_GC2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGetFindSmiGc2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFind_smi_gc2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                450,
            ),
            UniquePtrIdentityMapTestGetFindSmiGc2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGetFindSmiGc2Test>>(TestFactoryImplVtable::<IdentityMapTestGetFindSmiGc2Test>::new_identity_map_test_get_find_smi_gc2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGetFindSmiGc2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GET_FIND_SMI_GC2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestGetFindSmiGc2TestVtable {
        destroy: IdentityMapTestGetFindSmiGc2Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestGetFindSmiGc2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestGetFindSmiGc2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiGc2Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteSmiGc2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key1: i32 = 1;
        let mut key2: i32 = 33;
        let shift: i32 = 1211;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
            &raw mut t.map,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, key1)),
            &raw mut key1 as *mut rt::c_void,
        );
        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
            &raw mut t.map,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, key2)),
            &raw mut key2 as *mut rt::c_void,
        );
        IdentityMapTester::simulate_gc_by_incrementing_smis_by(&raw mut t, shift);
        IdentityMapTester::check_delete(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                key1.wrapping_add(shift),
            )),
            &raw mut key1 as *mut rt::c_void,
        );
        IdentityMapTester::check_delete(
            &raw mut t,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                key2.wrapping_add(shift),
            )),
            &raw mut key2 as *mut rt::c_void,
        );
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_GC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_gc2_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_GC2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteSmiGc2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_smi_gc2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                465,
            ),
            UniquePtrIdentityMapTestDeleteSmiGc2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteSmiGc2Test>>(
                    TestFactoryImplVtable::<IdentityMapTestDeleteSmiGc2Test>::new_identity_map_test_delete_smi_gc2_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteSmiGc2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_SMI_GC2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestDeleteSmiGc2TestVtable {
        destroy: IdentityMapTestDeleteSmiGc2Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestDeleteSmiGc2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestDeleteSmiGc2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmiGcNTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGetFindSmiGcNTest {
    pub unsafe fn test_body(this: *mut Self) {
        let shift: i32 = 12011;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut keys: [i32; 12] = [1, 2, 7, 8, 15, 23, 1 + 32, 2 + 32, 7 + 32, 8 + 32, 15 + 32, 23 + 32];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            IdentityMapTester::test_insert_find(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut keys as *mut i32).add(i),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut keys as *mut i32).add(i + 1),
                )),
                (&raw mut keys as *mut i32).add(i + 1) as *mut rt::c_void,
            );
            i += 2;
        }
        // Check the above initialization.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            IdentityMapTester::check_find(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut keys as *mut i32).add(i),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        // Simulate a GC by "moving" the smis in the internal keys array.
        IdentityMapTester::simulate_gc_by_incrementing_smis_by(&raw mut t, shift);
        // Check that searching for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            IdentityMapTester::check_find(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut keys as *mut i32).add(i)).wrapping_add(shift),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        // Check that searching for the incremented smis gets the same values.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            IdentityMapTester::check_find_or_insert(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut keys as *mut i32).add(i)).wrapping_add(shift),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_GC_N_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_gc_n_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_GC_N_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGetFindSmiGcNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFind_smi_gc_n".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    478,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                478,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                478,
            ),
            UniquePtrIdentityMapTestGetFindSmiGcNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGetFindSmiGcNTest>>(TestFactoryImplVtable::<IdentityMapTestGetFindSmiGcNTest>::new_identity_map_test_get_find_smi_gc_n_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGetFindSmiGcNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GET_FIND_SMI_GC_N_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestGetFindSmiGcNTestVtable {
        destroy: IdentityMapTestGetFindSmiGcNTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestGetFindSmiGcNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestGetFindSmiGcNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiGcNTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteSmiGcNTest {
    pub unsafe fn test_body(this: *mut Self) {
        let shift: i32 = 12011;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut keys: [i32; 12] = [1, 2, 7, 8, 15, 23, 1 + 32, 2 + 32, 7 + 32, 8 + 32, 15 + 32, 23 + 32];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut keys as *mut i32).add(i),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        // Simulate a GC by "moving" the smis in the internal keys array.
        IdentityMapTester::simulate_gc_by_incrementing_smis_by(&raw mut t, shift);
        // Check that deleting for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(keys) {
            IdentityMapTester::check_delete(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut keys as *mut i32).add(i)).wrapping_add(shift),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_GC_N_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_gc_n_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_GC_N_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteSmiGcNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_smi_gc_n".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    503,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                503,
            ),
            UniquePtrIdentityMapTestDeleteSmiGcNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteSmiGcNTest>>(TestFactoryImplVtable::<IdentityMapTestDeleteSmiGcNTest>::new_identity_map_test_delete_smi_gc_n_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteSmiGcNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_SMI_GC_N_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestDeleteSmiGcNTestVtable {
        destroy: IdentityMapTestDeleteSmiGcNTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestDeleteSmiGcNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestDeleteSmiGcNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGetFindSmiNumGcNTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGetFindSmiNumGcNTest {
    pub unsafe fn test_body(this: *mut Self) {
        let shift: i32 = 12019;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut smi_keys: [i32; 5] = [1, 2, 7, 15, 23];
        let mut num_keys: [Handle<Object>; 10] = [
            IdentityMapTest::num(this as *mut IdentityMapTest, 1.1),
            IdentityMapTest::num(this as *mut IdentityMapTest, 2.2),
            IdentityMapTest::num(this as *mut IdentityMapTest, 3.3),
            IdentityMapTest::num(this as *mut IdentityMapTest, 4.4),
            IdentityMapTest::num(this as *mut IdentityMapTest, 5.5),
            IdentityMapTest::num(this as *mut IdentityMapTest, 6.6),
            IdentityMapTest::num(this as *mut IdentityMapTest, 7.7),
            IdentityMapTest::num(this as *mut IdentityMapTest, 8.8),
            IdentityMapTest::num(this as *mut IdentityMapTest, 9.9),
            IdentityMapTest::num(this as *mut IdentityMapTest, 10.1),
        ];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        // Check the above initialization.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            IdentityMapTester::check_find(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            IdentityMapTester::check_find(
                &raw mut t,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        // Simulate a GC by moving SMIs.
        // Ironically the SMIs "move", but the heap numbers don't!
        IdentityMapTester::simulate_gc_by_incrementing_smis_by(&raw mut t, shift);
        // Check that searching for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            IdentityMapTester::check_find(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut smi_keys as *mut i32).add(i)).wrapping_add(shift),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            IdentityMapTester::check_find_or_insert(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut smi_keys as *mut i32).add(i)).wrapping_add(shift),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        // Check that searching for the numbers finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            IdentityMapTester::check_find(
                &raw mut t,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            IdentityMapTester::check_find_or_insert(
                &raw mut t,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_GET_FIND_SMI_NUM_GC_N_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_get_find_smi_num_gc_n_test_test_info() {
    *IDENTITY_MAP_TEST_GET_FIND_SMI_NUM_GC_N_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGetFindSmiNumGcNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFind_smi_num_gc_n".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    520,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                520,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                520,
            ),
            UniquePtrIdentityMapTestGetFindSmiNumGcNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGetFindSmiNumGcNTest>>(TestFactoryImplVtable::<IdentityMapTestGetFindSmiNumGcNTest>::new_identity_map_test_get_find_smi_num_gc_n_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGetFindSmiNumGcNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GET_FIND_SMI_NUM_GC_N_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestGetFindSmiNumGcNTestVtable {
        destroy: IdentityMapTestGetFindSmiNumGcNTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestGetFindSmiNumGcNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestGetFindSmiNumGcNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiNumGcNTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteSmiNumGcNTest {
    pub unsafe fn test_body(this: *mut Self) {
        let shift: i32 = 12019;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut smi_keys: [i32; 5] = [1, 2, 7, 15, 23];
        let mut num_keys: [Handle<Object>; 10] = [
            IdentityMapTest::num(this as *mut IdentityMapTest, 1.1),
            IdentityMapTest::num(this as *mut IdentityMapTest, 2.2),
            IdentityMapTest::num(this as *mut IdentityMapTest, 3.3),
            IdentityMapTest::num(this as *mut IdentityMapTest, 4.4),
            IdentityMapTest::num(this as *mut IdentityMapTest, 5.5),
            IdentityMapTest::num(this as *mut IdentityMapTest, 6.6),
            IdentityMapTest::num(this as *mut IdentityMapTest, 7.7),
            IdentityMapTest::num(this as *mut IdentityMapTest, 8.8),
            IdentityMapTest::num(this as *mut IdentityMapTest, 9.9),
            IdentityMapTest::num(this as *mut IdentityMapTest, 10.1),
        ];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        // Simulate a GC by moving SMIs.
        // Ironically the SMIs "move", but the heap numbers don't!
        IdentityMapTester::simulate_gc_by_incrementing_smis_by(&raw mut t, shift);
        // Check that deleting for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            IdentityMapTester::check_delete(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut smi_keys as *mut i32).add(i)).wrapping_add(shift),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        // Check that deleting the numbers finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            IdentityMapTester::check_delete(
                &raw mut t,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_NUM_GC_N_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_num_gc_n_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_NUM_GC_N_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteSmiNumGcNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_smi_num_gc_n".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    559,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                559,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                559,
            ),
            UniquePtrIdentityMapTestDeleteSmiNumGcNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteSmiNumGcNTest>>(TestFactoryImplVtable::<IdentityMapTestDeleteSmiNumGcNTest>::new_identity_map_test_delete_smi_num_gc_n_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteSmiNumGcNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_SMI_NUM_GC_N_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestDeleteSmiNumGcNTestVtable {
        destroy: IdentityMapTestDeleteSmiNumGcNTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestDeleteSmiNumGcNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestDeleteSmiNumGcNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestDeleteSmiResizesTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestDeleteSmiResizesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let key_count: i32 = 1024;
        let value_offset: i32 = 27;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        // Insert one element to initialize map.
        IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
            &raw mut t.map,
            DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, 0)),
            value_offset as usize as *mut rt::c_void,
        );
        let initial_capacity = IdentityMapBase::capacity(&raw const t.map.base);
        check_lt!(initial_capacity, key_count, c"initial_capacity < kKeyCount");
        // Insert another kKeyCount - 1 keys.
        for i in 1..key_count {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                (i + value_offset) as usize as *mut rt::c_void,
            );
        }
        // Check capacity increased.
        check_gt!(
            IdentityMapBase::capacity(&raw const t.map.base),
            initial_capacity,
            c"t.map.capacity() > initial_capacity"
        );
        check_ge!(IdentityMapBase::capacity(&raw const t.map.base), key_count, c"t.map.capacity() >= kKeyCount");
        // Delete all the keys.
        for i in 0..key_count {
            IdentityMapTester::check_delete(
                &raw mut t,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                (i + value_offset) as usize as *mut rt::c_void,
            );
        }
        // Should resize back to initial capacity.
        check_eq!(
            IdentityMapBase::capacity(&raw const t.map.base),
            initial_capacity,
            c"t.map.capacity() == initial_capacity"
        );
    }
}

pub static IDENTITY_MAP_TEST_DELETE_SMI_RESIZES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_delete_smi_resizes_test_test_info() {
    *IDENTITY_MAP_TEST_DELETE_SMI_RESIZES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestDeleteSmiResizesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Delete_smi_resizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    589,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                589,
            ),
            UniquePtrIdentityMapTestDeleteSmiResizesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestDeleteSmiResizesTest>>(TestFactoryImplVtable::<IdentityMapTestDeleteSmiResizesTest>::new_identity_map_test_delete_smi_resizes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestDeleteSmiResizesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_DELETE_SMI_RESIZES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestDeleteSmiResizesTestVtable {
        destroy: IdentityMapTestDeleteSmiResizesTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestDeleteSmiResizesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestDeleteSmiResizesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIteratorSmiNumTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestIteratorSmiNumTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut smi_keys: [i32; 5] = [1, 2, 7, 15, 23];
        let mut num_keys: [Handle<Object>; 10] = [
            IdentityMapTest::num(this as *mut IdentityMapTest, 1.1),
            IdentityMapTest::num(this as *mut IdentityMapTest, 2.2),
            IdentityMapTest::num(this as *mut IdentityMapTest, 3.3),
            IdentityMapTest::num(this as *mut IdentityMapTest, 4.4),
            IdentityMapTest::num(this as *mut IdentityMapTest, 5.5),
            IdentityMapTest::num(this as *mut IdentityMapTest, 6.6),
            IdentityMapTest::num(this as *mut IdentityMapTest, 7.7),
            IdentityMapTest::num(this as *mut IdentityMapTest, 8.8),
            IdentityMapTest::num(this as *mut IdentityMapTest, 9.9),
            IdentityMapTest::num(this as *mut IdentityMapTest, 10.1),
        ];
        // Initialize the map.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                i as *mut rt::c_void,
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (i + 5) as *mut rt::c_void,
            );
            i += 1;
        }
        // Check iterator sees all values once.
        rt::object!(seen = SetIsize::construct());
        {
            rt::scoped!(IdentityMapIteratableScopeVoid, it_scope = IdentityMapIteratableScopeVoid::new(&raw mut t.map));
            let mut it = IdentityMapIteratableScopeVoid::begin(&raw mut it_scope);
            while it.ne(IdentityMapIteratableScopeVoid::end(&raw mut it_scope)) {
                check!(
                    eq_tree_const_iterator::<isize, __tree_node<isize, isize>>(
                        SetIsize::find::<__tree_node<isize, isize>, (), ()>(
                            seen,
                            &(*IdentityMapIteratorVoid::deref(&raw mut it) as usize as isize)
                        ),
                        SetIsize::end(seen)
                    ),
                    c"seen.find(reinterpret_cast<intptr_t>(**it)) == seen.end()"
                );
                SetIsize::insert_move_move_2::<__tree_node<isize, isize>, (), (), AllocatorIsizeTreeNode>(
                    seen,
                    &mut (*IdentityMapIteratorVoid::deref(&raw mut it) as usize as isize),
                );
                IdentityMapIteratorVoid::inc(&raw mut it);
            }
        }
        let mut i: isize = 0;
        while i < 15 {
            check!(
                ne_tree_const_iterator::<isize, __tree_node<isize, isize>>(
                    SetIsize::find::<__tree_node<isize, isize>, (), ()>(seen, &raw const i),
                    SetIsize::end(seen)
                ),
                c"seen.find(i) != seen.end()"
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterator_smi_num_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestIteratorSmiNumTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Iterator_smi_num".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    618,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                618,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                618,
            ),
            UniquePtrIdentityMapTestIteratorSmiNumTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestIteratorSmiNumTest>>(TestFactoryImplVtable::<IdentityMapTestIteratorSmiNumTest>::new_identity_map_test_iterator_smi_num_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestIteratorSmiNumTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestIteratorSmiNumTestVtable {
        destroy: IdentityMapTestIteratorSmiNumTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestIteratorSmiNumTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestIteratorSmiNumTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIteratorSmiNumGcTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestIteratorSmiNumGcTest {
    pub unsafe fn test_body(this: *mut Self) {
        let shift: i32 = 16039;
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut smi_keys: [i32; 5] = [1, 2, 7, 15, 23];
        let mut num_keys: [Handle<Object>; 10] = [
            IdentityMapTest::num(this as *mut IdentityMapTest, 1.1),
            IdentityMapTest::num(this as *mut IdentityMapTest, 2.2),
            IdentityMapTest::num(this as *mut IdentityMapTest, 3.3),
            IdentityMapTest::num(this as *mut IdentityMapTest, 4.4),
            IdentityMapTest::num(this as *mut IdentityMapTest, 5.5),
            IdentityMapTest::num(this as *mut IdentityMapTest, 6.6),
            IdentityMapTest::num(this as *mut IdentityMapTest, 7.7),
            IdentityMapTest::num(this as *mut IdentityMapTest, 8.8),
            IdentityMapTest::num(this as *mut IdentityMapTest, 9.9),
            IdentityMapTest::num(this as *mut IdentityMapTest, 10.1),
        ];
        // Initialize the map.
        let mut i: usize = 0;
        while i < arraysize!(smi_keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                i as *mut rt::c_void,
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (i + 5) as *mut rt::c_void,
            );
            i += 1;
        }
        // Simulate GC by moving the SMIs.
        IdentityMapTester::simulate_gc_by_incrementing_smis_by(&raw mut t, shift);
        // Check iterator sees all values.
        rt::object!(seen = SetIsize::construct());
        {
            rt::scoped!(IdentityMapIteratableScopeVoid, it_scope = IdentityMapIteratableScopeVoid::new(&raw mut t.map));
            let mut it = IdentityMapIteratableScopeVoid::begin(&raw mut it_scope);
            while it.ne(IdentityMapIteratableScopeVoid::end(&raw mut it_scope)) {
                check!(
                    eq_tree_const_iterator::<isize, __tree_node<isize, isize>>(
                        SetIsize::find::<__tree_node<isize, isize>, (), ()>(
                            seen,
                            &(*IdentityMapIteratorVoid::deref(&raw mut it) as usize as isize)
                        ),
                        SetIsize::end(seen)
                    ),
                    c"seen.find(reinterpret_cast<intptr_t>(**it)) == seen.end()"
                );
                SetIsize::insert_move_move_2::<__tree_node<isize, isize>, (), (), AllocatorIsizeTreeNode>(
                    seen,
                    &mut (*IdentityMapIteratorVoid::deref(&raw mut it) as usize as isize),
                );
                IdentityMapIteratorVoid::inc(&raw mut it);
            }
        }
        let mut i: isize = 0;
        while i < 15 {
            check!(
                ne_tree_const_iterator::<isize, __tree_node<isize, isize>>(
                    SetIsize::find::<__tree_node<isize, isize>, (), ()>(seen, &raw const i),
                    SetIsize::end(seen)
                ),
                c"seen.find(i) != seen.end()"
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterator_smi_num_gc_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestIteratorSmiNumGcTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Iterator_smi_num_gc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    646,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                646,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                646,
            ),
            UniquePtrIdentityMapTestIteratorSmiNumGcTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestIteratorSmiNumGcTest>>(TestFactoryImplVtable::<IdentityMapTestIteratorSmiNumGcTest>::new_identity_map_test_iterator_smi_num_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestIteratorSmiNumGcTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_ITERATOR_SMI_NUM_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestIteratorSmiNumGcTestVtable {
        destroy: IdentityMapTestIteratorSmiNumGcTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestIteratorSmiNumGcTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestIteratorSmiNumGcTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions1Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestIterateCollisions1Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::iterate_collision_test(this as *mut IdentityMapTest, 1);
    }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_1_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestIterateCollisions1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateCollisions_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    678,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                678,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                678,
            ),
            UniquePtrIdentityMapTestIterateCollisions1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestIterateCollisions1Test>>(TestFactoryImplVtable::<IdentityMapTestIterateCollisions1Test>::new_identity_map_test_iterate_collisions_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestIterateCollisions1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_ITERATE_COLLISIONS1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestIterateCollisions1TestVtable {
        destroy: IdentityMapTestIterateCollisions1Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestIterateCollisions1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestIterateCollisions1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions2Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestIterateCollisions2Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::iterate_collision_test(this as *mut IdentityMapTest, 2);
    }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_2_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestIterateCollisions2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateCollisions_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    679,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                679,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                679,
            ),
            UniquePtrIdentityMapTestIterateCollisions2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestIterateCollisions2Test>>(TestFactoryImplVtable::<IdentityMapTestIterateCollisions2Test>::new_identity_map_test_iterate_collisions_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestIterateCollisions2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_ITERATE_COLLISIONS2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestIterateCollisions2TestVtable {
        destroy: IdentityMapTestIterateCollisions2Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestIterateCollisions2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestIterateCollisions2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions3Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestIterateCollisions3Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::iterate_collision_test(this as *mut IdentityMapTest, 3);
    }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_3_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestIterateCollisions3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateCollisions_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    680,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                680,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                680,
            ),
            UniquePtrIdentityMapTestIterateCollisions3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestIterateCollisions3Test>>(TestFactoryImplVtable::<IdentityMapTestIterateCollisions3Test>::new_identity_map_test_iterate_collisions_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestIterateCollisions3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_ITERATE_COLLISIONS3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestIterateCollisions3TestVtable {
        destroy: IdentityMapTestIterateCollisions3Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestIterateCollisions3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestIterateCollisions3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions5Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestIterateCollisions5Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::iterate_collision_test(this as *mut IdentityMapTest, 5);
    }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_5_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestIterateCollisions5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateCollisions_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    681,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                681,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                681,
            ),
            UniquePtrIdentityMapTestIterateCollisions5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestIterateCollisions5Test>>(TestFactoryImplVtable::<IdentityMapTestIterateCollisions5Test>::new_identity_map_test_iterate_collisions_5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestIterateCollisions5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_ITERATE_COLLISIONS5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestIterateCollisions5TestVtable {
        destroy: IdentityMapTestIterateCollisions5Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestIterateCollisions5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestIterateCollisions5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestIterateCollisions7Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestIterateCollisions7Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::iterate_collision_test(this as *mut IdentityMapTest, 7);
    }
}

pub static IDENTITY_MAP_TEST_ITERATE_COLLISIONS_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_iterate_collisions_7_test_test_info() {
    *IDENTITY_MAP_TEST_ITERATE_COLLISIONS_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestIterateCollisions7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateCollisions_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    682,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                682,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                682,
            ),
            UniquePtrIdentityMapTestIterateCollisions7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestIterateCollisions7Test>>(TestFactoryImplVtable::<IdentityMapTestIterateCollisions7Test>::new_identity_map_test_iterate_collisions_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestIterateCollisions7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_ITERATE_COLLISIONS7_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestIterateCollisions7TestVtable {
        destroy: IdentityMapTestIterateCollisions7Test::destroy,
        delete: |p0| unsafe {
            IdentityMapTestIterateCollisions7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestIterateCollisions7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions1Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestCollisions1Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::collision_test(this as *mut IdentityMapTest, 1, false, false);
    }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_1_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestCollisions1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Collisions_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    684,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                684,
            ),
            UniquePtrIdentityMapTestCollisions1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestCollisions1Test>>(
                    TestFactoryImplVtable::<IdentityMapTestCollisions1Test>::new_identity_map_test_collisions_1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestCollisions1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_COLLISIONS1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestCollisions1TestVtable {
            destroy: IdentityMapTestCollisions1Test::destroy,
            delete: |p0| unsafe {
                IdentityMapTestCollisions1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestCollisions1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions2Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestCollisions2Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::collision_test(this as *mut IdentityMapTest, 2, false, false);
    }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_2_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestCollisions2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Collisions_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                685,
            ),
            UniquePtrIdentityMapTestCollisions2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestCollisions2Test>>(
                    TestFactoryImplVtable::<IdentityMapTestCollisions2Test>::new_identity_map_test_collisions_2_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestCollisions2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_COLLISIONS2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestCollisions2TestVtable {
            destroy: IdentityMapTestCollisions2Test::destroy,
            delete: |p0| unsafe {
                IdentityMapTestCollisions2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestCollisions2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions3Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestCollisions3Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::collision_test(this as *mut IdentityMapTest, 3, false, false);
    }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_3_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestCollisions3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Collisions_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    686,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                686,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                686,
            ),
            UniquePtrIdentityMapTestCollisions3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestCollisions3Test>>(
                    TestFactoryImplVtable::<IdentityMapTestCollisions3Test>::new_identity_map_test_collisions_3_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestCollisions3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_COLLISIONS3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestCollisions3TestVtable {
            destroy: IdentityMapTestCollisions3Test::destroy,
            delete: |p0| unsafe {
                IdentityMapTestCollisions3Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestCollisions3Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions5Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestCollisions5Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::collision_test(this as *mut IdentityMapTest, 5, false, false);
    }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_5_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestCollisions5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Collisions_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    687,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                687,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                687,
            ),
            UniquePtrIdentityMapTestCollisions5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestCollisions5Test>>(
                    TestFactoryImplVtable::<IdentityMapTestCollisions5Test>::new_identity_map_test_collisions_5_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestCollisions5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_COLLISIONS5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestCollisions5TestVtable {
            destroy: IdentityMapTestCollisions5Test::destroy,
            delete: |p0| unsafe {
                IdentityMapTestCollisions5Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestCollisions5Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestCollisions7Test {
    pub base: IdentityMapTest,
}

impl IdentityMapTestCollisions7Test {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::collision_test(this as *mut IdentityMapTest, 7, false, false);
    }
}

pub static IDENTITY_MAP_TEST_COLLISIONS_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_collisions_7_test_test_info() {
    *IDENTITY_MAP_TEST_COLLISIONS_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestCollisions7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Collisions_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    688,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                688,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                688,
            ),
            UniquePtrIdentityMapTestCollisions7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestCollisions7Test>>(
                    TestFactoryImplVtable::<IdentityMapTestCollisions7Test>::new_identity_map_test_collisions_7_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestCollisions7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_COLLISIONS7_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestCollisions7TestVtable {
            destroy: IdentityMapTestCollisions7Test::destroy,
            delete: |p0| unsafe {
                IdentityMapTestCollisions7Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestCollisions7Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestResizeTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestResizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::collision_test(this as *mut IdentityMapTest, 9, false, true);
    }
}

pub static IDENTITY_MAP_TEST_RESIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_resize_test_test_info() {
    *IDENTITY_MAP_TEST_RESIZE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrIdentityMapTestResizeTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Resize".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        689,
                    );
                    t_2.live()
                },
                get_type_id_identity_map_test(),
                SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    689,
                ),
                SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    689,
                ),
                UniquePtrIdentityMapTestResizeTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestResizeTest>>(
                        TestFactoryImplVtable::<IdentityMapTestResizeTest>::new_identity_map_test_resize_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTestResizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_RESIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestResizeTestVtable {
            destroy: IdentityMapTestResizeTest::destroy,
            delete: |p0| unsafe {
                IdentityMapTestResizeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestResizeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestRehashTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestRehashTest {
    pub unsafe fn test_body(this: *mut Self) {
        IdentityMapTest::collision_test(this as *mut IdentityMapTest, 11, true, false);
    }
}

pub static IDENTITY_MAP_TEST_REHASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_rehash_test_test_info() {
    *IDENTITY_MAP_TEST_REHASH_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrIdentityMapTestRehashTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Rehash".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        690,
                    );
                    t_2.live()
                },
                get_type_id_identity_map_test(),
                SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    690,
                ),
                SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    690,
                ),
                UniquePtrIdentityMapTestRehashTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestRehashTest>>(
                        TestFactoryImplVtable::<IdentityMapTestRehashTest>::new_identity_map_test_rehash_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTestRehashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_REHASH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestRehashTestVtable {
            destroy: IdentityMapTestRehashTest::destroy,
            delete: |p0| unsafe {
                IdentityMapTestRehashTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestRehashTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestExplicitGCTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestExplicitGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let mut num_keys: [Handle<Object>; 10] = [
            IdentityMapTest::num(this as *mut IdentityMapTest, 2.1),
            IdentityMapTest::num(this as *mut IdentityMapTest, 2.4),
            IdentityMapTest::num(this as *mut IdentityMapTest, 3.3),
            IdentityMapTest::num(this as *mut IdentityMapTest, 4.3),
            IdentityMapTest::num(this as *mut IdentityMapTest, 7.5),
            IdentityMapTest::num(this as *mut IdentityMapTest, 6.4),
            IdentityMapTest::num(this as *mut IdentityMapTest, 7.3),
            IdentityMapTest::num(this as *mut IdentityMapTest, 8.3),
            IdentityMapTest::num(this as *mut IdentityMapTest, 8.9),
            IdentityMapTest::num(this as *mut IdentityMapTest, 10.4),
        ];
        // Insert some objects that should be in new space.
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
        // Do an explicit, real GC.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        // Check that searching for the numbers finds the same values.
        let mut i: usize = 0;
        while i < arraysize!(num_keys) {
            IdentityMapTester::check_find(
                &raw mut t,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            IdentityMapTester::check_find_or_insert(
                &raw mut t,
                DirectHandle::<Object>::from_handle(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i += 1;
        }
    }
}

pub static IDENTITY_MAP_TEST_EXPLICIT_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_explicit_gc_test_test_info() {
    *IDENTITY_MAP_TEST_EXPLICIT_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestExplicitGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExplicitGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    692,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                692,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                692,
            ),
            UniquePtrIdentityMapTestExplicitGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestExplicitGCTest>>(
                    TestFactoryImplVtable::<IdentityMapTestExplicitGCTest>::new_identity_map_test_explicit_gc_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestExplicitGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_EXPLICIT_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
        type_info: std::ptr::null(),
        slots: IdentityMapTestExplicitGCTestVtable {
            destroy: IdentityMapTestExplicitGCTest::destroy,
            delete: |p0| unsafe {
                IdentityMapTestExplicitGCTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IdentityMapTestExplicitGCTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestGCShortCuttingTest {
    pub base: IdentityMapTest,
}

impl IdentityMapTestGCShortCuttingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // We don't create ThinStrings immediately when using the forwarding table.
        if FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).shortcut_strings_with_stack, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).scavenger_precise_object_pinning, false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >
            ))
        );
        rt::scoped!(
            IdentityMapTester,
            t = IdentityMapTester::new(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let factory = Isolate::factory(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        let dummy_value: i32 = 0;
        for i in 0..16i32 {
            // Insert a varying number of Smis as padding to ensure some tests straddle
            // a boundary where the thin string short cutting will cause size to be
            // greater to capacity if not corrected by IdentityMap
            // (see crbug.com/704132).
            for j in 0..i {
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                    &raw mut t.map,
                    DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        j,
                    )),
                    dummy_value as usize as *mut rt::c_void,
                );
            }
            let mut thin_string = FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"thin_string".as_ptr(),
                AllocationType::Young,
            );
            let mut internalized_string = Factory::internalize_string_string(factory, thin_string);
            // Insert both keys into the map.
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_handle_string(thin_string),
                &raw mut thin_string as *mut rt::c_void,
            );
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                &raw mut t.map,
                DirectHandle::<Object>::from_handle_string(internalized_string),
                &raw mut internalized_string as *mut rt::c_void,
            );
            // Do an explicit, real GC, this should short-cut the thin string to point
            // to the internalized string (this is not implemented for MinorMS).
            {
                // If CSS pins a this string, it will not be considered as a candidate
                // for shortcutting.
                rt::object!(
                    no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        )
                    ))
                );
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
            }
            // Check that getting the object points to one of the handles.
            let thin_string_entry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(
                &raw const t.map,
                DirectHandle::<Object>::from_handle_string(thin_string),
            );
            check!(
                *thin_string_entry == &raw mut thin_string as *mut rt::c_void
                    || *thin_string_entry == &raw mut internalized_string as *mut rt::c_void,
                c"*thin_string_entry == &thin_string || *thin_string_entry == &internalized_string"
            );
            let internalized_string_entry = IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::find(
                &raw const t.map,
                DirectHandle::<Object>::from_handle_string(internalized_string),
            );
            check!(
                *internalized_string_entry == &raw mut thin_string as *mut rt::c_void
                    || *internalized_string_entry == &raw mut internalized_string as *mut rt::c_void,
                c"*internalized_string_entry == &thin_string || *internalized_string_entry == &internalized_string"
            );
            // Trigger resize.
            for j in 0..16i32 {
                IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::insert(
                    &raw mut t.map,
                    DirectHandle::<Object>::from_direct_handle_smi(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        j + 16,
                    )),
                    dummy_value as usize as *mut rt::c_void,
                );
            }
            IdentityMapZoneAllocationPolicy::<*mut rt::c_void>::clear(&raw mut t.map);
        }
    }
}

pub static IDENTITY_MAP_TEST_GC_SHORT_CUTTING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_identity_map_test_gc_short_cutting_test_test_info() {
    *IDENTITY_MAP_TEST_GC_SHORT_CUTTING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestGCShortCuttingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GCShortCutting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    713,
                );
                t_2.live()
            },
            get_type_id_identity_map_test(),
            SuiteApiResolver::<IdentityMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                713,
            ),
            SuiteApiResolver::<IdentityMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                713,
            ),
            UniquePtrIdentityMapTestGCShortCuttingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestGCShortCuttingTest>>(TestFactoryImplVtable::<IdentityMapTestGCShortCuttingTest>::new_identity_map_test_gc_short_cutting_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTestGCShortCuttingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IdentityMapTest::construct(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_GC_SHORT_CUTTING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IdentityMapTest::destroy(this as *mut IdentityMapTest); }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestGCShortCuttingTestVtable {
        destroy: IdentityMapTestGCShortCuttingTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestGCShortCuttingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestGCShortCuttingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// In multi-cage mode we create one cage per isolate
// and we don't share objects between cages.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapper {
    pub isolate: *mut v8_isolate::Isolate,
}

impl IsolateWrapper {
    #[inline]
    pub unsafe fn new(isolate: *mut v8_isolate::Isolate) -> Self { Self { isolate } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { v8_isolate::Isolate::dispose((*this).isolate); }
}

impl rt::Destroy for IsolateWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateWrapper) { IsolateWrapper::destroy(this) }
}

pub unsafe fn new_client_isolate() -> *mut v8_isolate::Isolate {
    rt::scoped!(
        UniquePtrArrayBufferAllocator,
        allocator = UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
    );
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = allocator.get();
    v8_isolate::Isolate::make(create_params)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapOnClientThread {
    pub base: ParkingThread,
    pub shared_string: Handle<String>,
    pub sema_ready: *mut ParkingSemaphore,
    pub sema_gc_done: *mut ParkingSemaphore,
}

impl IdentityMapOnClientThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        shared_string: Handle<String>,
        sema_ready: *mut ParkingSemaphore,
        sema_gc_done: *mut ParkingSemaphore,
    ) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"IdentityMapOnClientThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_ON_CLIENT_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_string = shared_string;
        (*this).sema_ready = sema_ready;
        (*this).sema_gc_done = sema_gc_done;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(IsolateWrapper, isolate_wrapper = IsolateWrapper::new(new_client_isolate()));
        let i_client = isolate_wrapper.isolate as *mut Isolate;
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate_wrapper.isolate));
            let _scope = rt::scoped(HandleScope::new(i_client));
            rt::object!(zone = Zone::construct(Isolate::allocator(i_client), c"identity-map-test".as_ptr()));
            rt::scoped!(
                IdentityMapZoneAllocationPolicy<i32>,
                map = IdentityMapZoneAllocationPolicy::<i32>::new(
                    Isolate::heap(i_client),
                    ZoneAllocationPolicy::with_zone(zone)
                )
            );
            // Insert the shared string into the IdentityMap.
            IdentityMapZoneAllocationPolicy::<i32>::insert_tagged(
                &raw mut map,
                TaggedObject::from_tagged_impl((*this).shared_string.deref().base.base),
                42,
            );
            // Verify it can be found before GC.
            let mut entry = IdentityMapZoneAllocationPolicy::<i32>::find_tagged(
                &raw const map,
                TaggedObject::from_tagged_impl((*this).shared_string.deref().base.base),
            );
            check_not_null!(entry, c"(entry) != nullptr");
            check_eq!(42, *entry, c"42 == *entry");
            // Signal the main thread that we're ready.
            Semaphore::signal((*this).sema_ready as *mut Semaphore);
            // Verify the map is not invalidated yet.
            // CHECK(!map.IsInvalidatedForTesting());

            // Wait for main thread to perform GC.
            ParkingSemaphore::parked_wait_local_isolate(
                (*this).sema_gc_done,
                Isolate::main_thread_local_isolate(i_client),
            );
            // Verify the map was invalidated by GC.
            // CHECK(map.IsInvalidatedForTesting());

            // Verify the string is still in the IdentityMap after GC.
            // Note: Find() triggers rehash and clears the invalidated flag.
            entry = IdentityMapZoneAllocationPolicy::<i32>::find_tagged(
                &raw const map,
                TaggedObject::from_tagged_impl((*this).shared_string.deref().base.base),
            );
            check_not_null!(entry, c"(entry) != nullptr");
            check_eq!(42, *entry, c"42 == *entry");
            IdentityMapZoneAllocationPolicy::<i32>::clear(&raw mut map);
        }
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
        type_info: std::ptr::null(),
        slots: IdentityMapOnClientThreadVtable {
            destroy: IdentityMapOnClientThread::destroy,
            delete: |p0| unsafe {
                IdentityMapOnClientThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: IdentityMapOnClientThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest {
    pub base: WithHeapInternalsTestJSSharedMemoryWithIsolate,
}

impl IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !FlagValues::SHARED_STRING_TABLE.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).manual_evacuation_candidates_selection, true);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>
            ))
        );
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        )));
        // Ensure that shared space allocation doesn't land on never_evacuate() page.
        WithHeapInternalsTestJSSharedMemoryWithIsolate::simulate_full_space(Heap::shared_space(Isolate::heap(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            ),
        )) as *mut PagedSpace);
        // Create a shared string.
        let shared_string = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )) as *mut FactoryBase<Factory>,
            RAW_ONE_BYTE.p() as *const i8,
            AllocationType::SharedOld,
        ));
        rt::object!(sema_ready = ParkingSemaphore::construct(0));
        rt::object!(sema_gc_done = ParkingSemaphore::construct(0));
        rt::scoped!(VectorIdentityMapOnClientThread, threads = VectorIdentityMapOnClientThread::new());
        rt::scoped!(
            UniquePtrIdentityMapOnClientThread,
            thread = make_unique_0_identity_map_on_client_thread(
                indirect_handle_with_isolate::<String>(
                    shared_string,
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>
                    )
                ),
                sema_ready,
                sema_gc_done
            )
        );
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        VectorIdentityMapOnClientThread::push_back_move(&raw mut threads, &raw mut thread);
        // Wait for the client isolate thread to set up its IdentityMap.
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        ));
        ParkingSemaphore::parked_wait_local_isolate(sema_ready, local_isolate);
        // Mark the page containing the shared string for compaction.
        BasePage::set_forced_evacuation_candidate_for_testing(
            MutablePage::from_heap_object(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
                ),
                shared_string.deref().base,
            ) as *mut BasePage,
            true,
        );
        // Perform a shared GC to relocate the shared string.
        Heap::collect_garbage_shared(
            Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
            LocalIsolate::heap(local_isolate),
            GarbageCollectionReason::Testing,
        );
        // Signal the client isolate  thread that GC is done.
        Semaphore::signal(sema_gc_done as *mut Semaphore);
        ParkingThread::parked_join_all_local_isolate::<IdentityMapOnClientThread>(local_isolate, &raw const threads);
    }
}

pub static IDENTITY_MAP_TEST_WITH_SHARED_HEAP_IDENTITY_MAP_ON_CLIENT_ISOLATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_identity_map_test_with_shared_heap_identity_map_on_client_isolate_test_test_info() {
    *IDENTITY_MAP_TEST_WITH_SHARED_HEAP_IDENTITY_MAP_ON_CLIENT_ISOLATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"IdentityMapTestWithSharedHeap".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"IdentityMapOnClientIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    855,
                );
                t_2.live()
            },
            get_type_id_test_js_shared_memory_with_isolate_with_heap_internals(),
            SuiteApiResolver::<WithHeapInternalsTestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                855,
            ),
            SuiteApiResolver::<WithHeapInternalsTestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                855,
            ),
            UniquePtrIdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest>>(TestFactoryImplVtable::<IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest>::new_identity_map_test_with_shared_heap_identity_map_on_client_isolate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Create a shared string.
pub static RAW_ONE_BYTE: rt::Const<[i8; 19]> = rt::Const::new(rt::chars(b"test_shared_string"));

impl IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestJSSharedMemoryWithIsolate::construct(
            this as *mut WithHeapInternalsTestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            &raw const IDENTITY_MAP_TEST_WITH_SHARED_HEAP_IDENTITY_MAP_ON_CLIENT_ISOLATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestJSSharedMemoryWithIsolate::destroy(
            this as *mut WithHeapInternalsTestJSSharedMemoryWithIsolate,
        );
    }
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
    type_info: std::ptr::null(),
    slots: IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTestVtable {
        destroy: IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest::destroy,
        delete: |p0| unsafe {
            IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IdentityMapTestWithSharedHeapIdentityMapOnClientIsolateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
