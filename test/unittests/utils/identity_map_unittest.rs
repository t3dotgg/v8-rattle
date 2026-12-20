// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/identity-map-unittest.cc

use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_internal::Internals;
use crate::include::v8_isolate::{Isolate_CreateParams, Isolate_Scope};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_07a6_bfea3650c3bb07a6, __Cr_unique_ptr_6213_c6213, __Cr_unique_ptr_76c9_776c9,
    __Cr_unique_ptr_cabf_7cabf, __Cr_unique_ptr_f5aa_10870d1ab6b5f5aa, __Cr_unique_ptr_f997_2f997, make_unique_T_712,
    unique_ptr_00f2, unique_ptr_0cdf, unique_ptr_1a56, unique_ptr_1bd5, unique_ptr_1e1a, unique_ptr_1e48,
    unique_ptr_2208, unique_ptr_2291, unique_ptr_23fc, unique_ptr_2fbc, unique_ptr_30f5, unique_ptr_3c8d,
    unique_ptr_436d, unique_ptr_499c, unique_ptr_519d, unique_ptr_5599, unique_ptr_6b03, unique_ptr_7bf4,
    unique_ptr_80ea, unique_ptr_81bf, unique_ptr_Allocator, unique_ptr_a04b, unique_ptr_a14c, unique_ptr_a826,
    unique_ptr_b30d, unique_ptr_b430, unique_ptr_b613, unique_ptr_c5d1, unique_ptr_c999, unique_ptr_cc7b,
    unique_ptr_d678, unique_ptr_da14, unique_ptr_e482, unique_ptr_f636,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1, __Cr_op_ne_T_T_76893};
use crate::lib::__vector::vector::vector_1b15;
use crate::lib::set::set_isize;
use crate::lib::string::string;
use crate::src::base::logging::{
    CmpEQImpl_void_ptr_void_ptr, CmpGTImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_77f3f, base_CmpEQImpl_T_T_424_a67a9,
};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{allocation_type, garbage_collection_reason};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, indirect_handle_Isolate_ptr};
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
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::utils::identity_map::{
    IdentityMapBase, IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope,
    IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_, internal_IdentityMap_77165,
};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_IdentityMapOnClientThread_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_IdentityMapTest, GetTypeId_cf03,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, WithHeapInternals_TestJSSharedMemoryWithIsolate};
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithIsolateMixin_TestJSSharedMemoryWithPlatform, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

/// Helper for testing. A "friend" of the IdentityMapBase class, it is able to
/// "move" objects to simulate GC for testing the internals of the map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTester {
    pub map: internal_IdentityMap_77165<*mut rt::c_void>,
}

impl rt::Destroy for IdentityMapTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMapTester) { IdentityMapTester::dtor(this) }
}

impl IdentityMapTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_IdentityMap_77165::<*mut rt::c_void>::internal_dtor_ef133(&raw mut (*this).map);
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap, zone: *mut Zone) -> Self {
        Self {
            map: internal_IdentityMap_77165::<*mut rt::c_void>::internal_new_Heap_ptr_ZoneAllocationPolicy_3ab29(
                heap,
                ZoneAllocationPolicy::new_Zone_ptr(zone),
            ),
        }
    }

    #[inline]
    pub unsafe fn TestInsertFind(
        this: *mut Self,
        key1: DirectHandle<Object>,
        val1: *mut rt::c_void,
        key2: DirectHandle<Object>,
        val2: *mut rt::c_void,
    ) {
        rt::check!(
            internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key1)
                .is_null(),
            V8_Fatal,
            c"(map.Find(key1)) == nullptr"
        );
        rt::check!(
            internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key2)
                .is_null(),
            V8_Fatal,
            c"(map.Find(key2)) == nullptr"
        );
        // Set {key1} the first time.
        let find_result =
            internal_IdentityMap_77165::<*mut rt::c_void>::FindOrInsert_DirectHandle_Object(&raw mut (*this).map, key1);
        rt::check!(!find_result.entry.is_null(), V8_Fatal, c"(find_result.entry) != nullptr");
        rt::check!(!find_result.already_exists, V8_Fatal, c"!find_result.already_exists");
        *find_result.entry = val1;
        for _ in 0..3i32 {
            // Get and find {key1} K times.
            let new_find_result = internal_IdentityMap_77165::<*mut rt::c_void>::FindOrInsert_DirectHandle_Object(
                &raw mut (*this).map,
                key1,
            );
            rt::check!(new_find_result.already_exists, V8_Fatal, c"new_find_result.already_exists");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<*mut rt::c_void>(find_result.entry, new_find_result.entry);
            rt::check!(_cmp, V8_Fatal, c"find_result.entry == new_find_result.entry");
            let _cmp = CmpEQImpl_void_ptr_void_ptr(val1, *new_find_result.entry);
            rt::check!(_cmp, V8_Fatal, c"val1 == *new_find_result.entry");
            rt::check!(
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key2)
                    .is_null(),
                V8_Fatal,
                c"(map.Find(key2)) == nullptr"
            );
            let nentry =
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key1);
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<*mut rt::c_void>(find_result.entry, nentry);
            rt::check!(_cmp, V8_Fatal, c"find_result.entry == nentry");
            let _cmp = CmpEQImpl_void_ptr_void_ptr(val1, *nentry);
            rt::check!(_cmp, V8_Fatal, c"val1 == *nentry");
            rt::check!(
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key2)
                    .is_null(),
                V8_Fatal,
                c"(map.Find(key2)) == nullptr"
            );
        }
        // Set {key2} the first time.
        let find_result2 =
            internal_IdentityMap_77165::<*mut rt::c_void>::FindOrInsert_DirectHandle_Object(&raw mut (*this).map, key2);
        rt::check!(!find_result2.entry.is_null(), V8_Fatal, c"(find_result2.entry) != nullptr");
        rt::check!(!find_result2.already_exists, V8_Fatal, c"!find_result2.already_exists");
        *find_result2.entry = val2;
        for _ in 0..3i32 {
            // Get and find {key1} and {key2} K times.
            let new_find_result = internal_IdentityMap_77165::<*mut rt::c_void>::FindOrInsert_DirectHandle_Object(
                &raw mut (*this).map,
                key2,
            );
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<*mut rt::c_void>(find_result2.entry, new_find_result.entry);
            rt::check!(_cmp, V8_Fatal, c"find_result2.entry == new_find_result.entry");
            let _cmp = CmpEQImpl_void_ptr_void_ptr(val2, *new_find_result.entry);
            rt::check!(_cmp, V8_Fatal, c"val2 == *new_find_result.entry");
            let nentry =
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key2);
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<*mut rt::c_void>(find_result2.entry, nentry);
            rt::check!(_cmp, V8_Fatal, c"find_result2.entry == nentry");
            let _cmp = CmpEQImpl_void_ptr_void_ptr(val2, *nentry);
            rt::check!(_cmp, V8_Fatal, c"val2 == *nentry");
            let nentry =
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key1);
            let _cmp = CmpEQImpl_void_ptr_void_ptr(val1, *nentry);
            rt::check!(_cmp, V8_Fatal, c"val1 == *nentry");
        }
    }

    #[inline]
    pub unsafe fn TestFindDelete(
        this: *mut Self,
        key1: DirectHandle<Object>,
        val1: *mut rt::c_void,
        key2: DirectHandle<Object>,
        val2: *mut rt::c_void,
    ) {
        rt::check!(
            internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key1)
                .is_null(),
            V8_Fatal,
            c"(map.Find(key1)) == nullptr"
        );
        rt::check!(
            internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key2)
                .is_null(),
            V8_Fatal,
            c"(map.Find(key2)) == nullptr"
        );
        // Set {key1} and {key2} for the first time.
        let find_result1 =
            internal_IdentityMap_77165::<*mut rt::c_void>::FindOrInsert_DirectHandle_Object(&raw mut (*this).map, key1);
        rt::check!(!find_result1.already_exists, V8_Fatal, c"!find_result1.already_exists");
        rt::check!(!find_result1.entry.is_null(), V8_Fatal, c"(find_result1.entry) != nullptr");
        *find_result1.entry = val1;
        let find_result2 =
            internal_IdentityMap_77165::<*mut rt::c_void>::FindOrInsert_DirectHandle_Object(&raw mut (*this).map, key2);
        rt::check!(!find_result1.already_exists, V8_Fatal, c"!find_result1.already_exists");
        rt::check!(!find_result2.entry.is_null(), V8_Fatal, c"(find_result2.entry) != nullptr");
        *find_result2.entry = val2;
        for _ in 0..3i32 {
            // Find {key1} and {key2} 3 times.
            let nentry =
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key2);
            let _cmp = CmpEQImpl_void_ptr_void_ptr(val2, *nentry);
            rt::check!(_cmp, V8_Fatal, c"val2 == *nentry");
            let nentry =
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key1);
            let _cmp = CmpEQImpl_void_ptr_void_ptr(val1, *nentry);
            rt::check!(_cmp, V8_Fatal, c"val1 == *nentry");
        }
        // Delete {key1}
        let mut deleted_entry_1 = std::ptr::null_mut::<rt::c_void>();
        rt::check!(
            internal_IdentityMap_77165::<*mut rt::c_void>::Delete_DirectHandle_Object(
                &raw mut (*this).map,
                key1,
                &raw mut deleted_entry_1
            ),
            V8_Fatal,
            c"map.Delete(key1, &deleted_entry_1)"
        );
        rt::check!(!deleted_entry_1.is_null(), V8_Fatal, c"(deleted_entry_1) != nullptr");
        deleted_entry_1 = val1;
        for _ in 0..3i32 {
            // Find {key1} and not {key2} 3 times.
            let nentry =
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key1);
            rt::check!(nentry.is_null(), V8_Fatal, c"(nentry) == nullptr");
            let nentry =
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key2);
            let _cmp = CmpEQImpl_void_ptr_void_ptr(val2, *nentry);
            rt::check!(_cmp, V8_Fatal, c"val2 == *nentry");
        }
        // Delete {key2}
        let mut deleted_entry_2 = std::ptr::null_mut::<rt::c_void>();
        rt::check!(
            internal_IdentityMap_77165::<*mut rt::c_void>::Delete_DirectHandle_Object(
                &raw mut (*this).map,
                key2,
                &raw mut deleted_entry_2
            ),
            V8_Fatal,
            c"map.Delete(key2, &deleted_entry_2)"
        );
        rt::check!(!deleted_entry_2.is_null(), V8_Fatal, c"(deleted_entry_2) != nullptr");
        deleted_entry_2 = val2;
        for _ in 0..3i32 {
            // Don't find {key1} and {key2} 3 times.
            let nentry =
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key1);
            rt::check!(nentry.is_null(), V8_Fatal, c"(nentry) == nullptr");
            let nentry =
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key2);
            rt::check!(nentry.is_null(), V8_Fatal, c"(nentry) == nullptr");
        }
    }

    #[inline]
    pub unsafe fn SimulateGCByIncrementingSmisBy(this: *mut Self, shift: i32) {
        let mut i: i32 = 0;
        while i < (*this).map.base.capacity_ {
            let key = *(*this).map.base.keys_.offset(i as isize);
            if !Internals::HasHeapObjectTag(key) {
                *(*this).map.base.keys_.offset(i as isize) =
                    Internals::IntegralToSmi_i32(Internals::SmiValue(key).wrapping_add(shift));
            }
            i = i.wrapping_add(1);
        }
        (*this).map.base.invalidated_ = true;
    }

    #[inline]
    pub unsafe fn CheckFind(this: *mut Self, key: DirectHandle<Object>, value: *mut rt::c_void) {
        let entry =
            internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(&raw const (*this).map, key);
        rt::check!(!entry.is_null(), V8_Fatal, c"(entry) != nullptr");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(value, *entry);
        rt::check!(_cmp, V8_Fatal, c"value == *entry");
    }

    #[inline]
    pub unsafe fn CheckFindOrInsert(this: *mut Self, key: DirectHandle<Object>, value: *mut rt::c_void) {
        let find_result =
            internal_IdentityMap_77165::<*mut rt::c_void>::FindOrInsert_DirectHandle_Object(&raw mut (*this).map, key);
        rt::check!(find_result.already_exists, V8_Fatal, c"find_result.already_exists");
        rt::check!(!find_result.entry.is_null(), V8_Fatal, c"(find_result.entry) != nullptr");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(value, *find_result.entry);
        rt::check!(_cmp, V8_Fatal, c"value == *find_result.entry");
    }

    #[inline]
    pub unsafe fn CheckDelete(this: *mut Self, key: DirectHandle<Object>, value: *mut rt::c_void) {
        let mut entry = std::ptr::null_mut::<rt::c_void>();
        rt::check!(
            internal_IdentityMap_77165::<*mut rt::c_void>::Delete_DirectHandle_Object(
                &raw mut (*this).map,
                key,
                &raw mut entry
            ),
            V8_Fatal,
            c"map.Delete(key, &entry)"
        );
        rt::check!(!entry.is_null(), V8_Fatal, c"(entry) != nullptr");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(value, entry);
        rt::check!(_cmp, V8_Fatal, c"value == entry");
    }

    #[inline]
    pub unsafe fn Resize(this: *mut Self) {
        IdentityMapBase::Resize(&raw mut (*this).map.base, (*this).map.base.capacity_.wrapping_mul(4));
    }

    #[inline]
    pub unsafe fn Rehash(this: *mut Self) { IdentityMapBase::Rehash(&raw mut (*this).map.base); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest),
    pub delete: unsafe fn(*mut IdentityMapTest),
    pub SetUp: unsafe fn(*mut IdentityMapTest),
    pub TearDown: unsafe fn(*mut IdentityMapTest),
    pub TestBody: unsafe fn(*mut IdentityMapTest),
    pub Setup: unsafe fn(*mut IdentityMapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_VTABLE: rt::Const<(rt::VTable<IdentityMapTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_vtable {
        destroy: IdentityMapTest::dtor,
        delete: |p0| unsafe {
            IdentityMapTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const IdentityMapTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }

    #[inline]
    pub unsafe fn smi(this: *mut Self, value: i32) -> DirectHandle<Smi> {
        DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
            Smi::FromInt(value),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        )
    }

    #[inline]
    pub unsafe fn num(this: *mut Self, value: f64) -> Handle<Object> {
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ) as *mut FactoryBase<Factory>,
            value,
        ))
    }

    #[inline]
    pub unsafe fn IterateCollisionTest(this: *mut Self, stride: i32) {
        let mut load: i32 = 15;
        while load <= 120 {
            {
                let mut t =
                    IdentityMapTester::new(
                        Isolate::heap(WithInternalIsolateMixin::<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        )),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    );
                let _t = rt::guard(&raw mut t);
                {
                    // Add entries to the map.
                    let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    )));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                            &raw mut t.map,
                            DirectHandle::<Object>::new_T_669::<Smi>(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        IdentityMapTester::CheckFind(
                            &raw mut t,
                            DirectHandle::<Object>::new_T_669::<Smi>(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        next = next.wrapping_add(stride);
                    }
                }
                // Iterate through the map and check we see all elements only once.
                rt::local!(seen, set_isize);
                set_isize::ctor(seen);
                let _seen = rt::guard(seen);
                {
                    let mut it_scope = IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::new(&raw mut t.map);
                    let _it_scope = rt::guard(&raw mut it_scope);
                    let mut it = IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::begin(&raw mut it_scope);
                    while it.op_ne(IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::end(&raw mut it_scope)) {
                        rt::check!(
                            __Cr_op_eq_T_T_750d1::<isize, __Cr___tree_node_c55ed<isize, isize>>(
                                set_isize::find_isize_ref(
                                    seen,
                                    &(*IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::op_deref(&raw mut it)
                                        as usize as isize)
                                ),
                                set_isize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<isize, isize>>(seen)
                            ),
                            V8_Fatal,
                            c"seen.find(reinterpret_cast<intptr_t>(**it)) == seen.end()"
                        );
                        set_isize::__Cr_insert_isize_ref_1f364(
                            seen,
                            &mut (*IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::op_deref(&raw mut it) as usize
                                as isize),
                        );
                        IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::op_inc(&raw mut it);
                    }
                }
                // Check get and find on map.
                {
                    let _scope_2 = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    )));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        rt::check!(
                            __Cr_op_ne_T_T_76893::<isize, __Cr___tree_node_c55ed<isize, isize>>(
                                set_isize::find_isize_ref(seen, &(next as isize)),
                                set_isize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<isize, isize>>(seen)
                            ),
                            V8_Fatal,
                            c"seen.find(next) != seen.end()"
                        );
                        IdentityMapTester::CheckFind(
                            &raw mut t,
                            DirectHandle::<Object>::new_T_669::<Smi>(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        IdentityMapTester::CheckFindOrInsert(
                            &raw mut t,
                            DirectHandle::<Object>::new_T_669::<Smi>(Self::smi(this, next)),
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
    pub unsafe fn CollisionTest(this: *mut Self, stride: i32, rehash: bool, resize: bool) {
        let mut load: i32 = 15;
        while load <= 120 {
            {
                let mut t =
                    IdentityMapTester::new(
                        Isolate::heap(WithInternalIsolateMixin::<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        )),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    );
                let _t = rt::guard(&raw mut t);
                {
                    // Add entries to the map.
                    let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    )));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                            &raw mut t.map,
                            DirectHandle::<Object>::new_T_669::<Smi>(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        IdentityMapTester::CheckFind(
                            &raw mut t,
                            DirectHandle::<Object>::new_T_669::<Smi>(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        next = next.wrapping_add(stride);
                    }
                }
                if resize {
                    IdentityMapTester::Resize(&raw mut t); // Explicit resize (internal method).
                }
                if rehash {
                    IdentityMapTester::Rehash(&raw mut t); // Explicit rehash (internal method).
                }
                {
                    // Check find and get.
                    let _scope_2 = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    )));
                    let mut next: i32 = 1;
                    for _ in 0..load {
                        IdentityMapTester::CheckFind(
                            &raw mut t,
                            DirectHandle::<Object>::new_T_669::<Smi>(Self::smi(this, next)),
                            next as usize as *mut rt::c_void,
                        );
                        IdentityMapTester::CheckFindOrInsert(
                            &raw mut t,
                            DirectHandle::<Object>::new_T_669::<Smi>(Self::smi(this, next)),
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
pub struct IdentityMapTest_Find_smi_not_found_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Find_smi_not_found_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Find_smi_not_found_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Find_smi_not_found_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Find_smi_not_found_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Find_smi_not_found_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Find_smi_not_found_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Find_smi_not_found_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Find_smi_not_found_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Find_smi_not_found_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Find_smi_not_found_Test_vtable {
        destroy: IdentityMapTest_Find_smi_not_found_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Find_smi_not_found_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Find_smi_not_found_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Find_smi_not_found_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Find_smi_not_found_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        for i in 0..100i32 {
            rt::check!(
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(
                    &raw const t.map,
                    DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i))
                )
                .is_null(),
                V8_Fatal,
                c"(t.map.Find(smi(i))) == nullptr"
            );
        }
    }
}

pub static IdentityMapTest_Find_smi_not_found_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Find_smi_not_found_Test_test_info_() {
    *IdentityMapTest_Find_smi_not_found_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1e1a);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Find_smi_not_found".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    266,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    266,
                ),
                unique_ptr_1e1a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Find_smi_not_found_Test>>(
                        TestFactoryImpl::<IdentityMapTest_Find_smi_not_found_Test>::internal_new_ddc78(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_Find_smi_not_found_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Find_num_not_found_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Find_num_not_found_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Find_num_not_found_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Find_num_not_found_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Find_num_not_found_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Find_num_not_found_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Find_num_not_found_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Find_num_not_found_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Find_num_not_found_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Find_num_not_found_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Find_num_not_found_Test_vtable {
        destroy: IdentityMapTest_Find_num_not_found_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Find_num_not_found_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Find_num_not_found_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Find_num_not_found_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Find_num_not_found_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        for i in 0..100i32 {
            rt::check!(
                internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(
                    &raw const t.map,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(IdentityMapTest::num(
                        this as *mut IdentityMapTest,
                        i as f64 + 0.2
                    ))
                )
                .is_null(),
                V8_Fatal,
                c"(t.map.Find(num(i + 0.2))) == nullptr"
            );
        }
    }
}

pub static IdentityMapTest_Find_num_not_found_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Find_num_not_found_Test_test_info_() {
    *IdentityMapTest_Find_num_not_found_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e482);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Find_num_not_found".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    273,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    273,
                ),
                unique_ptr_e482::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Find_num_not_found_Test>>(
                        TestFactoryImpl::<IdentityMapTest_Find_num_not_found_Test>::internal_new_ec1a7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_Find_num_not_found_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_not_found_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_not_found_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_smi_not_found_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_smi_not_found_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_smi_not_found_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_smi_not_found_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_smi_not_found_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_smi_not_found_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_smi_not_found_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_smi_not_found_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_smi_not_found_Test_vtable {
        destroy: IdentityMapTest_Delete_smi_not_found_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_smi_not_found_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_smi_not_found_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_smi_not_found_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_smi_not_found_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        for i in 0..100i32 {
            let mut deleted_value = &raw mut t as *mut rt::c_void;
            rt::check!(
                !internal_IdentityMap_77165::<*mut rt::c_void>::Delete_DirectHandle_Object(
                    &raw mut t.map,
                    DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                    &raw mut deleted_value
                ),
                V8_Fatal,
                c"!t.map.Delete(smi(i), &deleted_value)"
            );
            let _cmp = base_CmpEQImpl_T_T_424_77f3f::<IdentityMapTester, rt::c_void>(&raw mut t, deleted_value);
            rt::check!(_cmp, V8_Fatal, c"&t == deleted_value");
        }
    }
}

pub static IdentityMapTest_Delete_smi_not_found_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_smi_not_found_Test_test_info_() {
    *IdentityMapTest_Delete_smi_not_found_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_23fc);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Delete_smi_not_found".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    280,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    280,
                ),
                unique_ptr_23fc::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_smi_not_found_Test>>(
                        TestFactoryImpl::<IdentityMapTest_Delete_smi_not_found_Test>::internal_new_9d804(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_Delete_smi_not_found_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_num_not_found_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_num_not_found_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_num_not_found_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_num_not_found_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_num_not_found_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_num_not_found_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_num_not_found_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_num_not_found_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_num_not_found_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_num_not_found_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_num_not_found_Test_vtable {
        destroy: IdentityMapTest_Delete_num_not_found_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_num_not_found_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_num_not_found_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_num_not_found_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_num_not_found_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        for i in 0..100i32 {
            let mut deleted_value = &raw mut t as *mut rt::c_void;
            rt::check!(
                !internal_IdentityMap_77165::<*mut rt::c_void>::Delete_DirectHandle_Object(
                    &raw mut t.map,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(IdentityMapTest::num(
                        this as *mut IdentityMapTest,
                        i as f64 + 0.2
                    )),
                    &raw mut deleted_value
                ),
                V8_Fatal,
                c"!t.map.Delete(num(i + 0.2), &deleted_value)"
            );
            let _cmp = base_CmpEQImpl_T_T_424_77f3f::<IdentityMapTester, rt::c_void>(&raw mut t, deleted_value);
            rt::check!(_cmp, V8_Fatal, c"&t == deleted_value");
        }
    }
}

pub static IdentityMapTest_Delete_num_not_found_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_num_not_found_Test_test_info_() {
    *IdentityMapTest_Delete_num_not_found_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0cdf);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Delete_num_not_found".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    289,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    289,
                ),
                unique_ptr_0cdf::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_num_not_found_Test>>(
                        TestFactoryImpl::<IdentityMapTest_Delete_num_not_found_Test>::internal_new_707e5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_Delete_num_not_found_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_0_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_0_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GetFind_smi_0_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GetFind_smi_0_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GetFind_smi_0_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GetFind_smi_0_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GetFind_smi_0_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GetFind_smi_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GetFind_smi_0_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GetFind_smi_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GetFind_smi_0_Test_vtable {
        destroy: IdentityMapTest_GetFind_smi_0_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GetFind_smi_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GetFind_smi_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GetFind_smi_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GetFind_smi_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        IdentityMapTester::TestInsertFind(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, 0)),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ) as *mut rt::c_void,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, 1)),
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ) as *mut rt::c_void,
        );
    }
}

pub static IdentityMapTest_GetFind_smi_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GetFind_smi_0_Test_test_info_() {
    *IdentityMapTest_GetFind_smi_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c8d);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetFind_smi_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                298,
            ),
            unique_ptr_3c8d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GetFind_smi_0_Test>>(TestFactoryImpl::<
                    IdentityMapTest_GetFind_smi_0_Test,
                >::internal_new_c0f91(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_GetFind_smi_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_13_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_13_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GetFind_smi_13_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GetFind_smi_13_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GetFind_smi_13_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GetFind_smi_13_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GetFind_smi_13_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GetFind_smi_13_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GetFind_smi_13_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GetFind_smi_13_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GetFind_smi_13_Test_vtable {
        destroy: IdentityMapTest_GetFind_smi_13_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GetFind_smi_13_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GetFind_smi_13_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GetFind_smi_13_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GetFind_smi_13_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        IdentityMapTester::TestInsertFind(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, 13)),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ) as *mut rt::c_void,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, 17)),
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ) as *mut rt::c_void,
        );
    }
}

pub static IdentityMapTest_GetFind_smi_13_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GetFind_smi_13_Test_test_info_() {
    *IdentityMapTest_GetFind_smi_13_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_00f2);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetFind_smi_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_00f2::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GetFind_smi_13_Test>>(TestFactoryImpl::<
                        IdentityMapTest_GetFind_smi_13_Test,
                    >::internal_new_bc011(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_GetFind_smi_13_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_num_13_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_num_13_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GetFind_num_13_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GetFind_num_13_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GetFind_num_13_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GetFind_num_13_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GetFind_num_13_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GetFind_num_13_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GetFind_num_13_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GetFind_num_13_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GetFind_num_13_Test_vtable {
        destroy: IdentityMapTest_GetFind_num_13_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GetFind_num_13_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GetFind_num_13_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GetFind_num_13_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GetFind_num_13_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        IdentityMapTester::TestInsertFind(
            &raw mut t,
            DirectHandle::<Object>::internal_new_T_674_f08ef(IdentityMapTest::num(this as *mut IdentityMapTest, 13.1)),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ) as *mut rt::c_void,
            DirectHandle::<Object>::internal_new_T_674_f08ef(IdentityMapTest::num(this as *mut IdentityMapTest, 17.1)),
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ) as *mut rt::c_void,
        );
    }
}

pub static IdentityMapTest_GetFind_num_13_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GetFind_num_13_Test_test_info_() {
    *IdentityMapTest_GetFind_num_13_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2fbc);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetFind_num_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                308,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                308,
            ),
            unique_ptr_2fbc::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GetFind_num_13_Test>>(TestFactoryImpl::<
                        IdentityMapTest_GetFind_num_13_Test,
                    >::internal_new_e32da(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_GetFind_num_13_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_13_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_13_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_smi_13_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_smi_13_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_smi_13_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_smi_13_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_smi_13_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_smi_13_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_smi_13_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_smi_13_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_smi_13_Test_vtable {
        destroy: IdentityMapTest_Delete_smi_13_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_smi_13_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_smi_13_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_smi_13_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_smi_13_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        IdentityMapTester::TestFindDelete(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, 13)),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ) as *mut rt::c_void,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, 17)),
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ) as *mut rt::c_void,
        );
        rt::check!(IdentityMapBase::empty(&raw const t.map.base), V8_Fatal, c"t.map.empty()");
    }
}

pub static IdentityMapTest_Delete_smi_13_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_smi_13_Test_test_info_() {
    *IdentityMapTest_Delete_smi_13_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c5d1);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Delete_smi_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                313,
            ),
            unique_ptr_c5d1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_smi_13_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Delete_smi_13_Test,
                >::internal_new_90185(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Delete_smi_13_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_num_13_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_num_13_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_num_13_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_num_13_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_num_13_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_num_13_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_num_13_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_num_13_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_num_13_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_num_13_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_num_13_Test_vtable {
        destroy: IdentityMapTest_Delete_num_13_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_num_13_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_num_13_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_num_13_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_num_13_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        IdentityMapTester::TestFindDelete(
            &raw mut t,
            DirectHandle::<Object>::internal_new_T_674_f08ef(IdentityMapTest::num(this as *mut IdentityMapTest, 13.1)),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ) as *mut rt::c_void,
            DirectHandle::<Object>::internal_new_T_674_f08ef(IdentityMapTest::num(this as *mut IdentityMapTest, 17.1)),
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ) as *mut rt::c_void,
        );
        rt::check!(IdentityMapBase::empty(&raw const t.map.base), V8_Fatal, c"t.map.empty()");
    }
}

pub static IdentityMapTest_Delete_num_13_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_num_13_Test_test_info_() {
    *IdentityMapTest_Delete_num_13_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a826);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Delete_num_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_a826::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_num_13_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Delete_num_13_Test,
                >::internal_new_1bece(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Delete_num_13_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_17m_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_17m_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GetFind_smi_17m_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GetFind_smi_17m_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GetFind_smi_17m_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GetFind_smi_17m_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GetFind_smi_17m_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GetFind_smi_17m_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GetFind_smi_17m_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GetFind_smi_17m_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GetFind_smi_17m_Test_vtable {
        destroy: IdentityMapTest_GetFind_smi_17m_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GetFind_smi_17m_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GetFind_smi_17m_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GetFind_smi_17m_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GetFind_smi_17m_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kInterval: i32 = 17;
        let kShift: i32 = 1099;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        let mut i: i32 = 1;
        while i < 100 {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                i.wrapping_add(kShift) as usize as *mut rt::c_void,
            );
            i = i.wrapping_add(kInterval);
        }
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapTester::CheckFind(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                i.wrapping_add(kShift) as usize as *mut rt::c_void,
            );
            i = i.wrapping_add(kInterval);
        }
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapTester::CheckFindOrInsert(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                i.wrapping_add(kShift) as usize as *mut rt::c_void,
            );
            i = i.wrapping_add(kInterval);
        }
        for i in 1..100i32 {
            let entry = internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(
                &raw const t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
            );
            if i % kInterval != 1 {
                rt::check!(entry.is_null(), V8_Fatal, c"(entry) == nullptr");
            } else {
                rt::check!(!entry.is_null(), V8_Fatal, c"(entry) != nullptr");
                let _cmp = CmpEQImpl_void_ptr_void_ptr(i.wrapping_add(kShift) as usize as *mut rt::c_void, *entry);
                rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(i + kShift) == *entry");
            }
        }
    }
}

pub static IdentityMapTest_GetFind_smi_17m_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GetFind_smi_17m_Test_test_info_() {
    *IdentityMapTest_GetFind_smi_17m_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da14);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetFind_smi_17m".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                325,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                325,
            ),
            unique_ptr_da14::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GetFind_smi_17m_Test>>(TestFactoryImpl::<
                        IdentityMapTest_GetFind_smi_17m_Test,
                    >::internal_new_a46c1(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_GetFind_smi_17m_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_17m_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_17m_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_smi_17m_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_smi_17m_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_smi_17m_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_smi_17m_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_smi_17m_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_smi_17m_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_smi_17m_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_smi_17m_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_smi_17m_Test_vtable {
        destroy: IdentityMapTest_Delete_smi_17m_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_smi_17m_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_smi_17m_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_smi_17m_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_smi_17m_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kInterval: i32 = 17;
        let kShift: i32 = 1099;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        let mut i: i32 = 1;
        while i < 100 {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                i.wrapping_add(kShift) as usize as *mut rt::c_void,
            );
            i = i.wrapping_add(kInterval);
        }
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapTester::CheckFind(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                i.wrapping_add(kShift) as usize as *mut rt::c_void,
            );
            i = i.wrapping_add(kInterval);
        }
        let mut i: i32 = 1;
        while i < 100 {
            IdentityMapTester::CheckDelete(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                i.wrapping_add(kShift) as usize as *mut rt::c_void,
            );
            let mut j: i32 = 1;
            while j < 100 {
                let entry = internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(
                    &raw const t.map,
                    DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, j)),
                );
                if j <= i {
                    rt::check!(entry.is_null(), V8_Fatal, c"(entry) == nullptr");
                } else {
                    rt::check!(!entry.is_null(), V8_Fatal, c"(entry) != nullptr");
                    let _cmp = CmpEQImpl_void_ptr_void_ptr(j.wrapping_add(kShift) as usize as *mut rt::c_void, *entry);
                    rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(j + kShift) == *entry");
                }
                j = j.wrapping_add(kInterval);
            }
            i = i.wrapping_add(kInterval);
        }
    }
}

pub static IdentityMapTest_Delete_smi_17m_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_smi_17m_Test_test_info_() {
    *IdentityMapTest_Delete_smi_17m_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5599);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Delete_smi_17m".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                353,
            ),
            unique_ptr_5599::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_smi_17m_Test>>(TestFactoryImpl::<
                        IdentityMapTest_Delete_smi_17m_Test,
                    >::internal_new_424ff(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Delete_smi_17m_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_num_1000_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_num_1000_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GetFind_num_1000_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GetFind_num_1000_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GetFind_num_1000_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GetFind_num_1000_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GetFind_num_1000_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GetFind_num_1000_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GetFind_num_1000_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GetFind_num_1000_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GetFind_num_1000_Test_vtable {
        destroy: IdentityMapTest_GetFind_num_1000_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GetFind_num_1000_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GetFind_num_1000_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GetFind_num_1000_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GetFind_num_1000_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPrime: i32 = 137;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        let mut val1: i32 = 0;
        let mut val2: i32 = 0;
        for i in 0..1000i32 {
            IdentityMapTester::TestInsertFind(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i.wrapping_mul(kPrime),
                )),
                &raw mut val1 as *mut rt::c_void,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i.wrapping_mul(kPrime).wrapping_add(1),
                )),
                &raw mut val2 as *mut rt::c_void,
            );
        }
    }
}

pub static IdentityMapTest_GetFind_num_1000_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GetFind_num_1000_Test_test_info_() {
    *IdentityMapTest_GetFind_num_1000_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_436d);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetFind_num_1000".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                380,
            ),
            unique_ptr_436d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GetFind_num_1000_Test>>(TestFactoryImpl::<
                        IdentityMapTest_GetFind_num_1000_Test,
                    >::internal_new_e176e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_GetFind_num_1000_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_num_1000_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_num_1000_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_num_1000_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_num_1000_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_num_1000_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_num_1000_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_num_1000_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_num_1000_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_num_1000_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_num_1000_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_num_1000_Test_vtable {
        destroy: IdentityMapTest_Delete_num_1000_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_num_1000_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_num_1000_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_num_1000_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_num_1000_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPrime: i32 = 137;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        for i in 0..1000i32 {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i.wrapping_mul(kPrime),
                )),
                i.wrapping_mul(kPrime) as usize as *mut rt::c_void,
            );
        }
        // Delete every second value in reverse.
        let mut i: i32 = 999;
        while i >= 0 {
            let mut entry = std::ptr::null_mut::<rt::c_void>();
            rt::check!(
                internal_IdentityMap_77165::<*mut rt::c_void>::Delete_DirectHandle_Object(
                    &raw mut t.map,
                    DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        i.wrapping_mul(kPrime)
                    )),
                    &raw mut entry
                ),
                V8_Fatal,
                c"t.map.Delete(smi(i * kPrime), &entry)"
            );
            let _cmp = CmpEQImpl_void_ptr_void_ptr(i.wrapping_mul(kPrime) as usize as *mut rt::c_void, entry);
            rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(i * kPrime) == entry");
            i = i.wrapping_sub(2);
        }
        for i in 0..1000i32 {
            let mut entry = internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(
                &raw const t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i.wrapping_mul(kPrime),
                )),
            );
            if i % 2 != 0 {
                rt::check!(entry.is_null(), V8_Fatal, c"(entry) == nullptr");
            } else {
                rt::check!(!entry.is_null(), V8_Fatal, c"(entry) != nullptr");
                let _cmp = CmpEQImpl_void_ptr_void_ptr(i.wrapping_mul(kPrime) as usize as *mut rt::c_void, *entry);
                rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(i * kPrime) == *entry");
            }
        }
        // Delete the rest.
        let mut i: i32 = 0;
        while i < 1000 {
            let mut entry = std::ptr::null_mut::<rt::c_void>();
            rt::check!(
                internal_IdentityMap_77165::<*mut rt::c_void>::Delete_DirectHandle_Object(
                    &raw mut t.map,
                    DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        i.wrapping_mul(kPrime)
                    )),
                    &raw mut entry
                ),
                V8_Fatal,
                c"t.map.Delete(smi(i * kPrime), &entry)"
            );
            let _cmp = CmpEQImpl_void_ptr_void_ptr(i.wrapping_mul(kPrime) as usize as *mut rt::c_void, entry);
            rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(i * kPrime) == entry");
            i = i.wrapping_add(2);
        }
        for i in 0..1000i32 {
            let mut entry = internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(
                &raw const t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    i.wrapping_mul(kPrime),
                )),
            );
            rt::check!(entry.is_null(), V8_Fatal, c"(entry) == nullptr");
        }
    }
}

pub static IdentityMapTest_Delete_num_1000_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_num_1000_Test_test_info_() {
    *IdentityMapTest_Delete_num_1000_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_519d);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Delete_num_1000".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_519d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_num_1000_Test>>(TestFactoryImpl::<
                        IdentityMapTest_Delete_num_1000_Test,
                    >::internal_new_04831(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Delete_num_1000_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_gc_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_gc_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GetFind_smi_gc_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GetFind_smi_gc_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GetFind_smi_gc_Test_vtable {
        destroy: IdentityMapTest_GetFind_smi_gc_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GetFind_smi_gc_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GetFind_smi_gc_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GetFind_smi_gc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GetFind_smi_gc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kKey: i32 = 33;
        let kShift: i32 = 1211;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
            &raw mut t.map,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, kKey)),
            &raw mut t as *mut rt::c_void,
        );
        IdentityMapTester::SimulateGCByIncrementingSmisBy(&raw mut t, kShift);
        IdentityMapTester::CheckFind(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                kKey.wrapping_add(kShift),
            )),
            &raw mut t as *mut rt::c_void,
        );
        IdentityMapTester::CheckFindOrInsert(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                kKey.wrapping_add(kShift),
            )),
            &raw mut t as *mut rt::c_void,
        );
    }
}

pub static IdentityMapTest_GetFind_smi_gc_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GetFind_smi_gc_Test_test_info_() {
    *IdentityMapTest_GetFind_smi_gc_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f997_2f997);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetFind_smi_gc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                429,
            ),
            __Cr_unique_ptr_f997_2f997::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GetFind_smi_gc_Test>>(TestFactoryImpl::<
                        IdentityMapTest_GetFind_smi_gc_Test,
                    >::internal_new_35816(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_GetFind_smi_gc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_gc_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_gc_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_smi_gc_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_smi_gc_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_smi_gc_Test_vtable {
        destroy: IdentityMapTest_Delete_smi_gc_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_smi_gc_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_smi_gc_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_smi_gc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_smi_gc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kKey: i32 = 33;
        let kShift: i32 = 1211;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
            &raw mut t.map,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, kKey)),
            &raw mut t as *mut rt::c_void,
        );
        IdentityMapTester::SimulateGCByIncrementingSmisBy(&raw mut t, kShift);
        IdentityMapTester::CheckDelete(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                kKey.wrapping_add(kShift),
            )),
            &raw mut t as *mut rt::c_void,
        );
    }
}

pub static IdentityMapTest_Delete_smi_gc_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_smi_gc_Test_test_info_() {
    *IdentityMapTest_Delete_smi_gc_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b30d);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Delete_smi_gc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                440,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                440,
            ),
            unique_ptr_b30d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_smi_gc_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Delete_smi_gc_Test,
                >::internal_new_69aaa(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Delete_smi_gc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_gc2_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_gc2_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc2_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc2_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc2_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc2_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc2_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GetFind_smi_gc2_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GetFind_smi_gc2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GetFind_smi_gc2_Test_vtable {
        destroy: IdentityMapTest_GetFind_smi_gc2_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GetFind_smi_gc2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GetFind_smi_gc2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GetFind_smi_gc2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GetFind_smi_gc2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut kKey1: i32 = 1;
        let mut kKey2: i32 = 33;
        let kShift: i32 = 1211;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
            &raw mut t.map,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, kKey1)),
            &raw mut kKey1 as *mut rt::c_void,
        );
        internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
            &raw mut t.map,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, kKey2)),
            &raw mut kKey2 as *mut rt::c_void,
        );
        IdentityMapTester::SimulateGCByIncrementingSmisBy(&raw mut t, kShift);
        IdentityMapTester::CheckFind(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                kKey1.wrapping_add(kShift),
            )),
            &raw mut kKey1 as *mut rt::c_void,
        );
        IdentityMapTester::CheckFindOrInsert(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                kKey1.wrapping_add(kShift),
            )),
            &raw mut kKey1 as *mut rt::c_void,
        );
        IdentityMapTester::CheckFind(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                kKey2.wrapping_add(kShift),
            )),
            &raw mut kKey2 as *mut rt::c_void,
        );
        IdentityMapTester::CheckFindOrInsert(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                kKey2.wrapping_add(kShift),
            )),
            &raw mut kKey2 as *mut rt::c_void,
        );
    }
}

pub static IdentityMapTest_GetFind_smi_gc2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GetFind_smi_gc2_Test_test_info_() {
    *IdentityMapTest_GetFind_smi_gc2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_499c);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetFind_smi_gc2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                450,
            ),
            unique_ptr_499c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GetFind_smi_gc2_Test>>(TestFactoryImpl::<
                        IdentityMapTest_GetFind_smi_gc2_Test,
                    >::internal_new_79098(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_GetFind_smi_gc2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_gc2_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_gc2_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_smi_gc2_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_smi_gc2_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_smi_gc2_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_smi_gc2_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_smi_gc2_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_smi_gc2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_smi_gc2_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_smi_gc2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_smi_gc2_Test_vtable {
        destroy: IdentityMapTest_Delete_smi_gc2_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_smi_gc2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_smi_gc2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_smi_gc2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_smi_gc2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut kKey1: i32 = 1;
        let mut kKey2: i32 = 33;
        let kShift: i32 = 1211;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
            &raw mut t.map,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, kKey1)),
            &raw mut kKey1 as *mut rt::c_void,
        );
        internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
            &raw mut t.map,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, kKey2)),
            &raw mut kKey2 as *mut rt::c_void,
        );
        IdentityMapTester::SimulateGCByIncrementingSmisBy(&raw mut t, kShift);
        IdentityMapTester::CheckDelete(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                kKey1.wrapping_add(kShift),
            )),
            &raw mut kKey1 as *mut rt::c_void,
        );
        IdentityMapTester::CheckDelete(
            &raw mut t,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                this as *mut IdentityMapTest,
                kKey2.wrapping_add(kShift),
            )),
            &raw mut kKey2 as *mut rt::c_void,
        );
    }
}

pub static IdentityMapTest_Delete_smi_gc2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_smi_gc2_Test_test_info_() {
    *IdentityMapTest_Delete_smi_gc2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a04b);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Delete_smi_gc2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                465,
            ),
            unique_ptr_a04b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_smi_gc2_Test>>(TestFactoryImpl::<
                        IdentityMapTest_Delete_smi_gc2_Test,
                    >::internal_new_c4e98(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Delete_smi_gc2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_gc_n_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_gc_n_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_n_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_n_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_n_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_n_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_n_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GetFind_smi_gc_n_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GetFind_smi_gc_n_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GetFind_smi_gc_n_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GetFind_smi_gc_n_Test_vtable {
        destroy: IdentityMapTest_GetFind_smi_gc_n_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GetFind_smi_gc_n_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GetFind_smi_gc_n_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GetFind_smi_gc_n_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GetFind_smi_gc_n_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kShift: i32 = 12011;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        let mut keys: [i32; 12] = [1, 2, 7, 8, 15, 23, 1 + 32, 2 + 32, 7 + 32, 8 + 32, 15 + 32, 23 + 32];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < rt::len(&raw const keys) {
            IdentityMapTester::TestInsertFind(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut keys as *mut i32).add(i),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut keys as *mut i32).add(i.wrapping_add(1)),
                )),
                (&raw mut keys as *mut i32).add(i.wrapping_add(1)) as *mut rt::c_void,
            );
            i = i.wrapping_add(2);
        }
        // Check the above initialization.
        let mut i: usize = 0;
        while i < rt::len(&raw const keys) {
            IdentityMapTester::CheckFind(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut keys as *mut i32).add(i),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Simulate a GC by "moving" the smis in the internal keys array.
        IdentityMapTester::SimulateGCByIncrementingSmisBy(&raw mut t, kShift);
        // Check that searching for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < rt::len(&raw const keys) {
            IdentityMapTester::CheckFind(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut keys as *mut i32).add(i)).wrapping_add(kShift),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Check that searching for the incremented smis gets the same values.
        let mut i: usize = 0;
        while i < rt::len(&raw const keys) {
            IdentityMapTester::CheckFindOrInsert(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut keys as *mut i32).add(i)).wrapping_add(kShift),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static IdentityMapTest_GetFind_smi_gc_n_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GetFind_smi_gc_n_Test_test_info_() {
    *IdentityMapTest_GetFind_smi_gc_n_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_81bf);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetFind_smi_gc_n".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                478,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                478,
            ),
            unique_ptr_81bf::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GetFind_smi_gc_n_Test>>(TestFactoryImpl::<
                        IdentityMapTest_GetFind_smi_gc_n_Test,
                    >::internal_new_72f3f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_GetFind_smi_gc_n_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_gc_n_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_gc_n_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_n_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_n_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_n_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_n_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_n_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_smi_gc_n_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_smi_gc_n_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_smi_gc_n_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_smi_gc_n_Test_vtable {
        destroy: IdentityMapTest_Delete_smi_gc_n_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_smi_gc_n_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_smi_gc_n_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_smi_gc_n_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_smi_gc_n_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kShift: i32 = 12011;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        let mut keys: [i32; 12] = [1, 2, 7, 8, 15, 23, 1 + 32, 2 + 32, 7 + 32, 8 + 32, 15 + 32, 23 + 32];
        // Initialize the map first.
        let mut i: usize = 0;
        while i < rt::len(&raw const keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut keys as *mut i32).add(i),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Simulate a GC by "moving" the smis in the internal keys array.
        IdentityMapTester::SimulateGCByIncrementingSmisBy(&raw mut t, kShift);
        // Check that deleting for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < rt::len(&raw const keys) {
            IdentityMapTester::CheckDelete(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut keys as *mut i32).add(i)).wrapping_add(kShift),
                )),
                (&raw mut keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static IdentityMapTest_Delete_smi_gc_n_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_smi_gc_n_Test_test_info_() {
    *IdentityMapTest_Delete_smi_gc_n_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a14c);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Delete_smi_gc_n".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                503,
            ),
            unique_ptr_a14c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_smi_gc_n_Test>>(TestFactoryImpl::<
                        IdentityMapTest_Delete_smi_gc_n_Test,
                    >::internal_new_63627(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Delete_smi_gc_n_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_num_gc_n_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GetFind_smi_num_gc_n_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GetFind_smi_num_gc_n_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GetFind_smi_num_gc_n_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GetFind_smi_num_gc_n_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GetFind_smi_num_gc_n_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GetFind_smi_num_gc_n_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GetFind_smi_num_gc_n_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GetFind_smi_num_gc_n_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GetFind_smi_num_gc_n_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GetFind_smi_num_gc_n_Test_vtable {
        destroy: IdentityMapTest_GetFind_smi_num_gc_n_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GetFind_smi_num_gc_n_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GetFind_smi_num_gc_n_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GetFind_smi_num_gc_n_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GetFind_smi_num_gc_n_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kShift: i32 = 12019;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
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
        while i < rt::len(&raw const smi_keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const num_keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Check the above initialization.
        let mut i: usize = 0;
        while i < rt::len(&raw const smi_keys) {
            IdentityMapTester::CheckFind(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const num_keys) {
            IdentityMapTester::CheckFind(
                &raw mut t,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Simulate a GC by moving SMIs.
        // Ironically the SMIs "move", but the heap numbers don't!
        IdentityMapTester::SimulateGCByIncrementingSmisBy(&raw mut t, kShift);
        // Check that searching for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < rt::len(&raw const smi_keys) {
            IdentityMapTester::CheckFind(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut smi_keys as *mut i32).add(i)).wrapping_add(kShift),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            IdentityMapTester::CheckFindOrInsert(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut smi_keys as *mut i32).add(i)).wrapping_add(kShift),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Check that searching for the numbers finds the same values.
        let mut i: usize = 0;
        while i < rt::len(&raw const num_keys) {
            IdentityMapTester::CheckFind(
                &raw mut t,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            IdentityMapTester::CheckFindOrInsert(
                &raw mut t,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static IdentityMapTest_GetFind_smi_num_gc_n_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GetFind_smi_num_gc_n_Test_test_info_() {
    *IdentityMapTest_GetFind_smi_num_gc_n_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b613);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetFind_smi_num_gc_n".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    520,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    520,
                ),
                unique_ptr_b613::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GetFind_smi_num_gc_n_Test>>(
                        TestFactoryImpl::<IdentityMapTest_GetFind_smi_num_gc_n_Test>::internal_new_5d291(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_GetFind_smi_num_gc_n_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_num_gc_n_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_num_gc_n_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_smi_num_gc_n_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_smi_num_gc_n_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_smi_num_gc_n_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_smi_num_gc_n_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_smi_num_gc_n_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_smi_num_gc_n_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_smi_num_gc_n_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_smi_num_gc_n_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_smi_num_gc_n_Test_vtable {
        destroy: IdentityMapTest_Delete_smi_num_gc_n_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_smi_num_gc_n_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_smi_num_gc_n_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_smi_num_gc_n_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_smi_num_gc_n_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kShift: i32 = 12019;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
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
        while i < rt::len(&raw const smi_keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const num_keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Simulate a GC by moving SMIs.
        // Ironically the SMIs "move", but the heap numbers don't!
        IdentityMapTester::SimulateGCByIncrementingSmisBy(&raw mut t, kShift);
        // Check that deleting for the incremented smis finds the same values.
        let mut i: usize = 0;
        while i < rt::len(&raw const smi_keys) {
            IdentityMapTester::CheckDelete(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    (*(&raw mut smi_keys as *mut i32).add(i)).wrapping_add(kShift),
                )),
                (&raw mut smi_keys as *mut i32).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Check that deleting the numbers finds the same values.
        let mut i: usize = 0;
        while i < rt::len(&raw const num_keys) {
            IdentityMapTester::CheckDelete(
                &raw mut t,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static IdentityMapTest_Delete_smi_num_gc_n_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_smi_num_gc_n_Test_test_info_() {
    *IdentityMapTest_Delete_smi_num_gc_n_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_30f5);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Delete_smi_num_gc_n".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    559,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    559,
                ),
                unique_ptr_30f5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_smi_num_gc_n_Test>>(
                        TestFactoryImpl::<IdentityMapTest_Delete_smi_num_gc_n_Test>::internal_new_785d7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_Delete_smi_num_gc_n_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_resizes_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Delete_smi_resizes_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Delete_smi_resizes_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Delete_smi_resizes_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Delete_smi_resizes_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Delete_smi_resizes_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Delete_smi_resizes_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Delete_smi_resizes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Delete_smi_resizes_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Delete_smi_resizes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Delete_smi_resizes_Test_vtable {
        destroy: IdentityMapTest_Delete_smi_resizes_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Delete_smi_resizes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Delete_smi_resizes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Delete_smi_resizes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Delete_smi_resizes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kKeyCount: i32 = 1024;
        let kValueOffset: i32 = 27;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        // Insert one element to initialize map.
        internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
            &raw mut t.map,
            DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, 0)),
            kValueOffset as usize as *mut rt::c_void,
        );
        let initial_capacity = IdentityMapBase::capacity(&raw const t.map.base);
        let _cmp = CmpLTImpl_i32_i32(initial_capacity, kKeyCount);
        rt::check!(_cmp, V8_Fatal, c"initial_capacity < kKeyCount");
        // Insert another kKeyCount - 1 keys.
        for i in 1..kKeyCount {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                i.wrapping_add(kValueOffset) as usize as *mut rt::c_void,
            );
        }
        // Check capacity increased.
        let _cmp = CmpGTImpl_i32_i32(IdentityMapBase::capacity(&raw const t.map.base), initial_capacity);
        rt::check!(_cmp, V8_Fatal, c"t.map.capacity() > initial_capacity");
        let _cmp = CmpGEImpl_i32_i32(IdentityMapBase::capacity(&raw const t.map.base), kKeyCount);
        rt::check!(_cmp, V8_Fatal, c"t.map.capacity() >= kKeyCount");
        // Delete all the keys.
        for i in 0..kKeyCount {
            IdentityMapTester::CheckDelete(
                &raw mut t,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, i)),
                i.wrapping_add(kValueOffset) as usize as *mut rt::c_void,
            );
        }
        // Should resize back to initial capacity.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(IdentityMapBase::capacity(&raw const t.map.base), initial_capacity);
        rt::check!(_cmp, V8_Fatal, c"t.map.capacity() == initial_capacity");
    }
}

pub static IdentityMapTest_Delete_smi_resizes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Delete_smi_resizes_Test_test_info_() {
    *IdentityMapTest_Delete_smi_resizes_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6b03);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Delete_smi_resizes".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    589,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    589,
                ),
                unique_ptr_6b03::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Delete_smi_resizes_Test>>(
                        TestFactoryImpl::<IdentityMapTest_Delete_smi_resizes_Test>::internal_new_7b807(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_Delete_smi_resizes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Iterator_smi_num_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Iterator_smi_num_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Iterator_smi_num_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Iterator_smi_num_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Iterator_smi_num_Test_vtable {
        destroy: IdentityMapTest_Iterator_smi_num_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Iterator_smi_num_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Iterator_smi_num_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Iterator_smi_num_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Iterator_smi_num_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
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
        while i < rt::len(&raw const smi_keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                i as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const num_keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                i.wrapping_add(5) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Check iterator sees all values once.
        rt::local!(seen, set_isize);
        set_isize::ctor(seen);
        let _seen = rt::guard(seen);
        {
            let mut it_scope = IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::new(&raw mut t.map);
            let _it_scope = rt::guard(&raw mut it_scope);
            let mut it = IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::begin(&raw mut it_scope);
            while it.op_ne(IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::end(&raw mut it_scope)) {
                rt::check!(
                    __Cr_op_eq_T_T_750d1::<isize, __Cr___tree_node_c55ed<isize, isize>>(
                        set_isize::find_isize_ref(
                            seen,
                            &(*IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::op_deref(&raw mut it) as usize
                                as isize)
                        ),
                        set_isize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<isize, isize>>(seen)
                    ),
                    V8_Fatal,
                    c"seen.find(reinterpret_cast<intptr_t>(**it)) == seen.end()"
                );
                set_isize::__Cr_insert_isize_ref_1f364(
                    seen,
                    &mut (*IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::op_deref(&raw mut it) as usize
                        as isize),
                );
                IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::op_inc(&raw mut it);
            }
        }
        let mut i: isize = 0;
        while i < 15 {
            rt::check!(
                __Cr_op_ne_T_T_76893::<isize, __Cr___tree_node_c55ed<isize, isize>>(
                    set_isize::find_isize_ref(seen, &raw const i),
                    set_isize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<isize, isize>>(seen)
                ),
                V8_Fatal,
                c"seen.find(i) != seen.end()"
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static IdentityMapTest_Iterator_smi_num_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Iterator_smi_num_Test_test_info_() {
    *IdentityMapTest_Iterator_smi_num_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_80ea);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Iterator_smi_num".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                618,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                618,
            ),
            unique_ptr_80ea::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Iterator_smi_num_Test>>(TestFactoryImpl::<
                        IdentityMapTest_Iterator_smi_num_Test,
                    >::internal_new_0c91e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Iterator_smi_num_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Iterator_smi_num_gc_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Iterator_smi_num_gc_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_gc_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_gc_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_gc_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_gc_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_gc_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Iterator_smi_num_gc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Iterator_smi_num_gc_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_Iterator_smi_num_gc_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Iterator_smi_num_gc_Test_vtable {
        destroy: IdentityMapTest_Iterator_smi_num_gc_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Iterator_smi_num_gc_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Iterator_smi_num_gc_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Iterator_smi_num_gc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Iterator_smi_num_gc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kShift: i32 = 16039;
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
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
        while i < rt::len(&raw const smi_keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                    this as *mut IdentityMapTest,
                    *(&raw mut smi_keys as *mut i32).add(i),
                )),
                i as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const num_keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                i.wrapping_add(5) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Simulate GC by moving the SMIs.
        IdentityMapTester::SimulateGCByIncrementingSmisBy(&raw mut t, kShift);
        // Check iterator sees all values.
        rt::local!(seen, set_isize);
        set_isize::ctor(seen);
        let _seen = rt::guard(seen);
        {
            let mut it_scope = IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::new(&raw mut t.map);
            let _it_scope = rt::guard(&raw mut it_scope);
            let mut it = IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::begin(&raw mut it_scope);
            while it.op_ne(IdentityMap_void_ptr_ZoneAllocationPolicy_IteratableScope::end(&raw mut it_scope)) {
                rt::check!(
                    __Cr_op_eq_T_T_750d1::<isize, __Cr___tree_node_c55ed<isize, isize>>(
                        set_isize::find_isize_ref(
                            seen,
                            &(*IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::op_deref(&raw mut it) as usize
                                as isize)
                        ),
                        set_isize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<isize, isize>>(seen)
                    ),
                    V8_Fatal,
                    c"seen.find(reinterpret_cast<intptr_t>(**it)) == seen.end()"
                );
                set_isize::__Cr_insert_isize_ref_1f364(
                    seen,
                    &mut (*IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::op_deref(&raw mut it) as usize
                        as isize),
                );
                IdentityMap_void_ptr_ZoneAllocationPolicy_Iterator_::op_inc(&raw mut it);
            }
        }
        let mut i: isize = 0;
        while i < 15 {
            rt::check!(
                __Cr_op_ne_T_T_76893::<isize, __Cr___tree_node_c55ed<isize, isize>>(
                    set_isize::find_isize_ref(seen, &raw const i),
                    set_isize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<isize, isize>>(seen)
                ),
                V8_Fatal,
                c"seen.find(i) != seen.end()"
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static IdentityMapTest_Iterator_smi_num_gc_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Iterator_smi_num_gc_Test_test_info_() {
    *IdentityMapTest_Iterator_smi_num_gc_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2208);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Iterator_smi_num_gc".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    646,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    646,
                ),
                unique_ptr_2208::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Iterator_smi_num_gc_Test>>(
                        TestFactoryImpl::<IdentityMapTest_Iterator_smi_num_gc_Test>::internal_new_0d573(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_Iterator_smi_num_gc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_1_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_1_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_IterateCollisions_1_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_IterateCollisions_1_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_IterateCollisions_1_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_IterateCollisions_1_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_IterateCollisions_1_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_IterateCollisions_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_IterateCollisions_1_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_IterateCollisions_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_IterateCollisions_1_Test_vtable {
        destroy: IdentityMapTest_IterateCollisions_1_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_IterateCollisions_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_IterateCollisions_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_IterateCollisions_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_IterateCollisions_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { IdentityMapTest::IterateCollisionTest(this as *mut IdentityMapTest, 1); }
}

pub static IdentityMapTest_IterateCollisions_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_IterateCollisions_1_Test_test_info_() {
    *IdentityMapTest_IterateCollisions_1_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1bd5);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IterateCollisions_1".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    678,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    678,
                ),
                unique_ptr_1bd5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_IterateCollisions_1_Test>>(
                        TestFactoryImpl::<IdentityMapTest_IterateCollisions_1_Test>::internal_new_1dda1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_IterateCollisions_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_2_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_2_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_IterateCollisions_2_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_IterateCollisions_2_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_IterateCollisions_2_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_IterateCollisions_2_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_IterateCollisions_2_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_IterateCollisions_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_IterateCollisions_2_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_IterateCollisions_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_IterateCollisions_2_Test_vtable {
        destroy: IdentityMapTest_IterateCollisions_2_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_IterateCollisions_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_IterateCollisions_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_IterateCollisions_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_IterateCollisions_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { IdentityMapTest::IterateCollisionTest(this as *mut IdentityMapTest, 2); }
}

pub static IdentityMapTest_IterateCollisions_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_IterateCollisions_2_Test_test_info_() {
    *IdentityMapTest_IterateCollisions_2_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_76c9_776c9);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IterateCollisions_2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    679,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    679,
                ),
                __Cr_unique_ptr_76c9_776c9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_IterateCollisions_2_Test>>(
                        TestFactoryImpl::<IdentityMapTest_IterateCollisions_2_Test>::internal_new_7469e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_IterateCollisions_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_3_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_3_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_IterateCollisions_3_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_IterateCollisions_3_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_IterateCollisions_3_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_IterateCollisions_3_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_IterateCollisions_3_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_IterateCollisions_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_IterateCollisions_3_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_IterateCollisions_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_IterateCollisions_3_Test_vtable {
        destroy: IdentityMapTest_IterateCollisions_3_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_IterateCollisions_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_IterateCollisions_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_IterateCollisions_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_IterateCollisions_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { IdentityMapTest::IterateCollisionTest(this as *mut IdentityMapTest, 3); }
}

pub static IdentityMapTest_IterateCollisions_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_IterateCollisions_3_Test_test_info_() {
    *IdentityMapTest_IterateCollisions_3_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f636);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IterateCollisions_3".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    680,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    680,
                ),
                unique_ptr_f636::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_IterateCollisions_3_Test>>(
                        TestFactoryImpl::<IdentityMapTest_IterateCollisions_3_Test>::internal_new_71ba9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_IterateCollisions_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_5_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_5_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_IterateCollisions_5_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_IterateCollisions_5_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_IterateCollisions_5_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_IterateCollisions_5_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_IterateCollisions_5_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_IterateCollisions_5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_IterateCollisions_5_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_IterateCollisions_5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_IterateCollisions_5_Test_vtable {
        destroy: IdentityMapTest_IterateCollisions_5_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_IterateCollisions_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_IterateCollisions_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_IterateCollisions_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_IterateCollisions_5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { IdentityMapTest::IterateCollisionTest(this as *mut IdentityMapTest, 5); }
}

pub static IdentityMapTest_IterateCollisions_5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_IterateCollisions_5_Test_test_info_() {
    *IdentityMapTest_IterateCollisions_5_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2291);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IterateCollisions_5".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    681,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    681,
                ),
                unique_ptr_2291::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_IterateCollisions_5_Test>>(
                        TestFactoryImpl::<IdentityMapTest_IterateCollisions_5_Test>::internal_new_6c769(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_IterateCollisions_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_7_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_IterateCollisions_7_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_IterateCollisions_7_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_IterateCollisions_7_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_IterateCollisions_7_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_IterateCollisions_7_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_IterateCollisions_7_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_IterateCollisions_7_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_IterateCollisions_7_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_IterateCollisions_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_IterateCollisions_7_Test_vtable {
        destroy: IdentityMapTest_IterateCollisions_7_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_IterateCollisions_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_IterateCollisions_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_IterateCollisions_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_IterateCollisions_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { IdentityMapTest::IterateCollisionTest(this as *mut IdentityMapTest, 7); }
}

pub static IdentityMapTest_IterateCollisions_7_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_IterateCollisions_7_Test_test_info_() {
    *IdentityMapTest_IterateCollisions_7_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7bf4);
            string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IterateCollisions_7".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_IdentityMapTest(),
                SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    682,
                ),
                SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                    682,
                ),
                unique_ptr_7bf4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_IterateCollisions_7_Test>>(
                        TestFactoryImpl::<IdentityMapTest_IterateCollisions_7_Test>::internal_new_f989e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IdentityMapTest_IterateCollisions_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_1_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_1_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Collisions_1_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Collisions_1_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Collisions_1_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Collisions_1_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Collisions_1_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Collisions_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Collisions_1_Test_VTABLE: rt::Const<
    (rt::VTable<IdentityMapTest_Collisions_1_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Collisions_1_Test_vtable {
        destroy: IdentityMapTest_Collisions_1_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Collisions_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Collisions_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Collisions_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Collisions_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        IdentityMapTest::CollisionTest(this as *mut IdentityMapTest, 1, false, false);
    }
}

pub static IdentityMapTest_Collisions_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Collisions_1_Test_test_info_() {
    *IdentityMapTest_Collisions_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f5aa_10870d1ab6b5f5aa);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Collisions_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                684,
            ),
            __Cr_unique_ptr_f5aa_10870d1ab6b5f5aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Collisions_1_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Collisions_1_Test,
                >::internal_new_f1d0c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Collisions_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_2_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_2_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Collisions_2_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Collisions_2_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Collisions_2_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Collisions_2_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Collisions_2_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Collisions_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Collisions_2_Test_VTABLE: rt::Const<
    (rt::VTable<IdentityMapTest_Collisions_2_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Collisions_2_Test_vtable {
        destroy: IdentityMapTest_Collisions_2_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Collisions_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Collisions_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Collisions_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Collisions_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        IdentityMapTest::CollisionTest(this as *mut IdentityMapTest, 2, false, false);
    }
}

pub static IdentityMapTest_Collisions_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Collisions_2_Test_test_info_() {
    *IdentityMapTest_Collisions_2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e48);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Collisions_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                685,
            ),
            unique_ptr_1e48::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Collisions_2_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Collisions_2_Test,
                >::internal_new_5526b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Collisions_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_3_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_3_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Collisions_3_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Collisions_3_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Collisions_3_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Collisions_3_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Collisions_3_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Collisions_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Collisions_3_Test_VTABLE: rt::Const<
    (rt::VTable<IdentityMapTest_Collisions_3_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Collisions_3_Test_vtable {
        destroy: IdentityMapTest_Collisions_3_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Collisions_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Collisions_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Collisions_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Collisions_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        IdentityMapTest::CollisionTest(this as *mut IdentityMapTest, 3, false, false);
    }
}

pub static IdentityMapTest_Collisions_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Collisions_3_Test_test_info_() {
    *IdentityMapTest_Collisions_3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c999);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Collisions_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                686,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                686,
            ),
            unique_ptr_c999::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Collisions_3_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Collisions_3_Test,
                >::internal_new_5d5cf(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Collisions_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_5_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_5_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Collisions_5_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Collisions_5_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Collisions_5_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Collisions_5_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Collisions_5_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Collisions_5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Collisions_5_Test_VTABLE: rt::Const<
    (rt::VTable<IdentityMapTest_Collisions_5_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Collisions_5_Test_vtable {
        destroy: IdentityMapTest_Collisions_5_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Collisions_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Collisions_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Collisions_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Collisions_5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        IdentityMapTest::CollisionTest(this as *mut IdentityMapTest, 5, false, false);
    }
}

pub static IdentityMapTest_Collisions_5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Collisions_5_Test_test_info_() {
    *IdentityMapTest_Collisions_5_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6213_c6213);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Collisions_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                687,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                687,
            ),
            __Cr_unique_ptr_6213_c6213::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Collisions_5_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Collisions_5_Test,
                >::internal_new_06a98(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Collisions_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_7_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Collisions_7_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Collisions_7_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Collisions_7_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Collisions_7_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Collisions_7_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Collisions_7_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Collisions_7_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Collisions_7_Test_VTABLE: rt::Const<
    (rt::VTable<IdentityMapTest_Collisions_7_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_Collisions_7_Test_vtable {
        destroy: IdentityMapTest_Collisions_7_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_Collisions_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_Collisions_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_Collisions_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_Collisions_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        IdentityMapTest::CollisionTest(this as *mut IdentityMapTest, 7, false, false);
    }
}

pub static IdentityMapTest_Collisions_7_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Collisions_7_Test_test_info_() {
    *IdentityMapTest_Collisions_7_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cabf_7cabf);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Collisions_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                688,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                688,
            ),
            __Cr_unique_ptr_cabf_7cabf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Collisions_7_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Collisions_7_Test,
                >::internal_new_d7224(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Collisions_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Resize_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Resize_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Resize_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Resize_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Resize_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Resize_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Resize_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Resize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Resize_Test_VTABLE: rt::Const<(rt::VTable<IdentityMapTest_Resize_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IdentityMapTest_Resize_Test_vtable {
            destroy: IdentityMapTest_Resize_Test::dtor,
            delete: |p0| unsafe {
                IdentityMapTest_Resize_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: IdentityMapTest_Resize_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IdentityMapTest_Resize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) = &raw const IdentityMapTest_Resize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        IdentityMapTest::CollisionTest(this as *mut IdentityMapTest, 9, false, true);
    }
}

pub static IdentityMapTest_Resize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Resize_Test_test_info_() {
    *IdentityMapTest_Resize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc7b);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Resize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                689,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                689,
            ),
            unique_ptr_cc7b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Resize_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Resize_Test,
                >::internal_new_04440(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Resize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Rehash_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_Rehash_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_Rehash_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_Rehash_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_Rehash_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_Rehash_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_Rehash_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_Rehash_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_Rehash_Test_VTABLE: rt::Const<(rt::VTable<IdentityMapTest_Rehash_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IdentityMapTest_Rehash_Test_vtable {
            destroy: IdentityMapTest_Rehash_Test::dtor,
            delete: |p0| unsafe {
                IdentityMapTest_Rehash_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: IdentityMapTest_Rehash_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IdentityMapTest_Rehash_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) = &raw const IdentityMapTest_Rehash_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        IdentityMapTest::CollisionTest(this as *mut IdentityMapTest, 11, true, false);
    }
}

pub static IdentityMapTest_Rehash_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_Rehash_Test_test_info_() {
    *IdentityMapTest_Rehash_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_07a6_bfea3650c3bb07a6);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Rehash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                690,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                690,
            ),
            __Cr_unique_ptr_07a6_bfea3650c3bb07a6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_Rehash_Test>>(TestFactoryImpl::<
                    IdentityMapTest_Rehash_Test,
                >::internal_new_c6950(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_Rehash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_ExplicitGC_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_ExplicitGC_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_ExplicitGC_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_ExplicitGC_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_ExplicitGC_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_ExplicitGC_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_ExplicitGC_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_ExplicitGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_ExplicitGC_Test_VTABLE: rt::Const<(rt::VTable<IdentityMapTest_ExplicitGC_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IdentityMapTest_ExplicitGC_Test_vtable {
            destroy: IdentityMapTest_ExplicitGC_Test::dtor,
            delete: |p0| unsafe {
                IdentityMapTest_ExplicitGC_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: IdentityMapTest_ExplicitGC_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IdentityMapTest_ExplicitGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_ExplicitGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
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
        while i < rt::len(&raw const num_keys) {
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
        // Do an explicit, real GC.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        // Check that searching for the numbers finds the same values.
        let mut i: usize = 0;
        while i < rt::len(&raw const num_keys) {
            IdentityMapTester::CheckFind(
                &raw mut t,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            IdentityMapTester::CheckFindOrInsert(
                &raw mut t,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*(&raw mut num_keys as *mut Handle<Object>).add(i)),
                (&raw mut num_keys as *mut Handle<Object>).add(i) as *mut rt::c_void,
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static IdentityMapTest_ExplicitGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_ExplicitGC_Test_test_info_() {
    *IdentityMapTest_ExplicitGC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d678);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExplicitGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                692,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                692,
            ),
            unique_ptr_d678::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTest_ExplicitGC_Test>>(TestFactoryImpl::<
                    IdentityMapTest_ExplicitGC_Test,
                >::internal_new_1e825(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_ExplicitGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GCShortCutting_Test {
    pub base: IdentityMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTest_GCShortCutting_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTest_GCShortCutting_Test),
    pub delete: unsafe fn(*mut IdentityMapTest_GCShortCutting_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTest_GCShortCutting_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTest_GCShortCutting_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTest_GCShortCutting_Test),
    pub Setup: unsafe fn(*mut IdentityMapTest_GCShortCutting_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTest_GCShortCutting_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTest_GCShortCutting_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTest_GCShortCutting_Test_vtable {
        destroy: IdentityMapTest_GCShortCutting_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTest_GCShortCutting_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTest_GCShortCutting_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTest_GCShortCutting_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IdentityMapTest::ctor(this as *mut IdentityMapTest);
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTest_GCShortCutting_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        // We don't create ThinStrings immediately when using the forwarding table.
        if FlagValues::always_use_string_forwarding_table.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).shortcut_strings_with_stack, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).scavenger_precise_object_pinning, false);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut t = IdentityMapTester::new(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _t = rt::guard(&raw mut t);
        let factory = Isolate::factory(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        ));
        let kDummyValue: i32 = 0;
        for i in 0..16i32 {
            // Insert a varying number of Smis as padding to ensure some tests straddle
            // a boundary where the thin string short cutting will cause size_ to be
            // greater to capacity_ if not corrected by IdentityMap
            // (see crbug.com/704132).
            for j in 0..i {
                internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                    &raw mut t.map,
                    DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(this as *mut IdentityMapTest, j)),
                    kDummyValue as usize as *mut rt::c_void,
                );
            }
            let mut thin_string =
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    factory as *mut FactoryBase<Factory>,
                    c"thin_string".as_ptr(),
                    allocation_type::kYoung,
                );
            let mut internalized_string = Factory::InternalizeString_String_(factory, thin_string);
            // Insert both keys into the map.
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(thin_string),
                &raw mut thin_string as *mut rt::c_void,
            );
            internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                &raw mut t.map,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(internalized_string),
                &raw mut internalized_string as *mut rt::c_void,
            );
            // Do an explicit, real GC, this should short-cut the thin string to point
            // to the internalized string (this is not implemented for MinorMS).
            {
                // If CSS pins a this string, it will not be considered as a candidate
                // for shortcutting.
                rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    no_stack_scanning,
                    Isolate::heap(
                        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        ),
                    ),
                );
                let _no_stack_scanning = rt::guard(no_stack_scanning);
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    std::ptr::null_mut::<Isolate>(),
                );
            }
            // Check that getting the object points to one of the handles.
            let thin_string_entry = internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(
                &raw const t.map,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(thin_string),
            );
            rt::check!(
                *thin_string_entry == &raw mut thin_string as *mut rt::c_void
                    || *thin_string_entry == &raw mut internalized_string as *mut rt::c_void,
                V8_Fatal,
                c"*thin_string_entry == &thin_string || *thin_string_entry == &internalized_string"
            );
            let internalized_string_entry = internal_IdentityMap_77165::<*mut rt::c_void>::Find_DirectHandle_Object(
                &raw const t.map,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(internalized_string),
            );
            rt::check!(
                *internalized_string_entry == &raw mut thin_string as *mut rt::c_void
                    || *internalized_string_entry == &raw mut internalized_string as *mut rt::c_void,
                V8_Fatal,
                c"*internalized_string_entry == &thin_string || *internalized_string_entry == &internalized_string"
            );
            // Trigger resize.
            for j in 0..16i32 {
                internal_IdentityMap_77165::<*mut rt::c_void>::Insert_DirectHandle_Object(
                    &raw mut t.map,
                    DirectHandle::<Object>::new_T_669::<Smi>(IdentityMapTest::smi(
                        this as *mut IdentityMapTest,
                        j.wrapping_add(16),
                    )),
                    kDummyValue as usize as *mut rt::c_void,
                );
            }
            internal_IdentityMap_77165::<*mut rt::c_void>::Clear(&raw mut t.map);
        }
    }
}

pub static IdentityMapTest_GCShortCutting_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IdentityMapTest_GCShortCutting_Test_test_info_() {
    *IdentityMapTest_GCShortCutting_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b430);
        string::ctor_0(t_1.p(), c"IdentityMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GCShortCutting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_IdentityMapTest(),
            SuiteApiResolver::<IdentityMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                713,
            ),
            SuiteApiResolver::<IdentityMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(),
                713,
            ),
            unique_ptr_b430::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IdentityMapTest_GCShortCutting_Test>>(TestFactoryImpl::<
                        IdentityMapTest_GCShortCutting_Test,
                    >::internal_new_584c8(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IdentityMapTest_GCShortCutting_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IdentityMapTest::dtor(this as *mut IdentityMapTest); }
}

// In multi-cage mode we create one cage per isolate
// and we don't share objects between cages.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapper {
    pub isolate: *mut crate::include::v8_isolate::Isolate,
}

impl rt::Destroy for IsolateWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateWrapper) { IsolateWrapper::dtor(this) }
}

impl IsolateWrapper {
    #[inline]
    pub unsafe fn new(isolate: *mut crate::include::v8_isolate::Isolate) -> Self { Self { isolate } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { crate::include::v8_isolate::Isolate::Dispose((*this).isolate); }
}

pub unsafe fn NewClientIsolate() -> *mut crate::include::v8_isolate::Isolate {
    let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
    let _allocator = rt::guard(&raw mut allocator);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = allocator.get();
    crate::include::v8_isolate::Isolate::New(create_params)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapOnClientThread {
    pub base: ParkingThread,
    pub shared_string_: Handle<String_>,
    pub sema_ready_: *mut ParkingSemaphore,
    pub sema_gc_done_: *mut ParkingSemaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapOnClientThread_vtable {
    pub destroy: unsafe fn(*mut IdentityMapOnClientThread),
    pub delete: unsafe fn(*mut IdentityMapOnClientThread),
    pub Run: unsafe fn(*mut IdentityMapOnClientThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut IdentityMapOnClientThread),
    pub Dispatch: unsafe fn(*mut IdentityMapOnClientThread),
}

pub static IdentityMapOnClientThread_VTABLE: rt::Const<(rt::VTable<IdentityMapOnClientThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IdentityMapOnClientThread_vtable {
            destroy: IdentityMapOnClientThread::dtor,
            delete: |p0| unsafe {
                IdentityMapOnClientThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: IdentityMapOnClientThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl IdentityMapOnClientThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        shared_string: Handle<String_>,
        sema_ready: *mut ParkingSemaphore,
        sema_gc_done: *mut ParkingSemaphore,
    ) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"IdentityMapOnClientThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = &raw const IdentityMapOnClientThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_string_ = shared_string;
        (*this).sema_ready_ = sema_ready;
        (*this).sema_gc_done_ = sema_gc_done;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut isolate_wrapper = IsolateWrapper::new(NewClientIsolate());
        let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
        let i_client = isolate_wrapper.isolate as *mut Isolate;
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate_wrapper.isolate));
            let _scope = rt::scoped(HandleScope::new(i_client));
            rt::local!(zone, Zone);
            Zone::ctor(zone, Isolate::allocator(i_client), c"identity-map-test".as_ptr());
            let _zone = rt::guard(zone);
            let mut map = internal_IdentityMap_77165::<i32>::internal_new_Heap_ptr_ZoneAllocationPolicy_a6b14(
                Isolate::heap(i_client),
                ZoneAllocationPolicy::new_Zone_ptr(zone),
            );
            let _map = rt::guard(&raw mut map);
            // Insert the shared string into the IdentityMap.
            internal_IdentityMap_77165::<i32>::Insert(
                &raw mut map,
                Tagged_Object::new_TaggedImpl_1_usize((*this).shared_string_.internal_op_deref_const_a21ff().base.base),
                42,
            );
            // Verify it can be found before GC.
            let mut entry = internal_IdentityMap_77165::<i32>::Find(
                &raw const map,
                Tagged_Object::new_TaggedImpl_1_usize((*this).shared_string_.internal_op_deref_const_a21ff().base.base),
            );
            rt::check!(!entry.is_null(), V8_Fatal, c"(entry) != nullptr");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(42, *entry);
            rt::check!(_cmp, V8_Fatal, c"42 == *entry");
            // Signal the main thread that we're ready.
            Semaphore::Signal((*this).sema_ready_ as *mut Semaphore);
            // Verify the map is not invalidated yet.
            // CHECK(!map.IsInvalidatedForTesting());

            // Wait for main thread to perform GC.
            ParkingSemaphore::ParkedWait_LocalIsolate_ptr(
                (*this).sema_gc_done_,
                Isolate::main_thread_local_isolate(i_client),
            );
            // Verify the map was invalidated by GC.
            // CHECK(map.IsInvalidatedForTesting());

            // Verify the string is still in the IdentityMap after GC.
            // Note: Find() triggers rehash and clears the invalidated flag.
            entry = internal_IdentityMap_77165::<i32>::Find(
                &raw const map,
                Tagged_Object::new_TaggedImpl_1_usize((*this).shared_string_.internal_op_deref_const_a21ff().base.base),
            );
            rt::check!(!entry.is_null(), V8_Fatal, c"(entry) != nullptr");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(42, *entry);
            rt::check!(_cmp, V8_Fatal, c"42 == *entry");
            internal_IdentityMap_77165::<i32>::Clear(&raw mut map);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test {
    pub base: WithHeapInternals_TestJSSharedMemoryWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_vtable {
    pub destroy: unsafe fn(*mut IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test),
    pub delete: unsafe fn(*mut IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test),
    pub SetUp: unsafe fn(*mut IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test),
    pub TearDown: unsafe fn(*mut IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test),
    pub TestBody: unsafe fn(*mut IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test),
    pub Setup: unsafe fn(
        *mut IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_VTABLE: rt::Const<(
    rt::VTable<IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_vtable {
        destroy: IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test::dtor,
        delete: |p0| unsafe {
            IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithHeapInternals_TestJSSharedMemoryWithIsolate::internal_ctor_447a8(
            this as *mut WithHeapInternals_TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            &raw const IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !FlagValues::shared_string_table.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).manual_evacuation_candidates_selection, true);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        )));
        // Ensure that shared space allocation doesn't land on never_evacuate() page.
        WithHeapInternals_TestJSSharedMemoryWithIsolate::SimulateFullSpace(Heap::shared_space(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
        )) as *mut PagedSpace);
        // Create a shared string.
        let shared_string = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                )) as *mut FactoryBase<Factory>,
                IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_TestBody_raw_one_byte.p() as *const i8,
                allocation_type::kSharedOld,
            ),
        );
        rt::local!(sema_ready, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_ready, 0);
        let _sema_ready = rt::guard(sema_ready);
        rt::local!(sema_gc_done, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_gc_done, 0);
        let _sema_gc_done = rt::guard(sema_gc_done);
        let mut threads = vector_1b15::new();
        let _threads = rt::guard(&raw mut threads);
        let mut thread = make_unique_IdentityMapOnClientThread_0(
            indirect_handle_Isolate_ptr::<String_>(
                shared_string,
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
            sema_ready,
            sema_gc_done,
        );
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        vector_1b15::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        // Wait for the client isolate thread to set up its IdentityMap.
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
            WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        ));
        ParkingSemaphore::ParkedWait_LocalIsolate_ptr(sema_ready, local_isolate);
        // Mark the page containing the shared string for compaction.
        BasePage::set_forced_evacuation_candidate_for_testing(
            MutablePage::FromHeapObject(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
                shared_string.internal_op_deref_const_6bcd5().base,
            ) as *mut BasePage,
            true,
        );
        // Perform a shared GC to relocate the shared string.
        Heap::CollectGarbageShared(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            )),
            LocalIsolate::heap(local_isolate),
            garbage_collection_reason::kTesting,
        );
        // Signal the client isolate  thread that GC is done.
        Semaphore::Signal(sema_gc_done as *mut Semaphore);
        ParkingThread::ParkedJoinAll_293a(local_isolate, &raw const threads);
    }
}

pub static IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_test_info_() {
    *IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a56);
        string::ctor_0(t_1.p(), c"IdentityMapTestWithSharedHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"IdentityMapOnClientIsolate".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 855);
            t_2.live()
        }, GetTypeId_cf03(), SuiteApiResolver::<WithHeapInternals_TestJSSharedMemoryWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(), 855), SuiteApiResolver::<WithHeapInternals_TestJSSharedMemoryWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/utils/identity-map-unittest.cc".as_ptr(), 855), unique_ptr_1a56::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test>>(TestFactoryImpl::<IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test>::internal_new_26769());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithHeapInternals_TestJSSharedMemoryWithIsolate::internal_dtor_61e9f(
            this as *mut WithHeapInternals_TestJSSharedMemoryWithIsolate,
        );
    }
}

/// Create a shared string.
pub static IdentityMapTestWithSharedHeap_IdentityMapOnClientIsolate_Test_TestBody_raw_one_byte: rt::Const<[i8; 19]> =
    rt::Const::new(rt::chars(b"test_shared_string"));
