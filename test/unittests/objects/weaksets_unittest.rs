// Copyright 2011 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/objects/weaksets-unittest.cc

use crate::instance_types;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::memory::{
    UniquePtrWeakSetsTestWeakSetRegress2060aTest, UniquePtrWeakSetsTestWeakSetRegress2060bTest,
    UniquePtrWeakSetsTestWeakSetShrinkingTest, UniquePtrWeakSetsTestWeakSetWeaknessTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::utility::{PairObjectHandlePtr, PairValuePersistentPtr};
use crate::src::base::logging::{check, check_3, check_eq, cmp_eq_impl_i32_2, v8_fatal};
use crate::src::common::globals::{AllocationType, MinimumCapacity, NewJSObjectType};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakSet};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_weak_sets_test;
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope,
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithCppHeap,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakSetsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) = &raw const WEAK_SETS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }

    #[inline]
    pub unsafe fn allocate_js_weak_set(this: *mut Self) -> Handle<JSWeakSet> {
        let factory =
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_WEAK_SET_TYPE,
            JSWeakCollection::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        let weakset_obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_from_map(
            factory,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weakset = Handle::<JSWeakSet>::with_object(
            cast::<Tagged<JSObject>, Tagged<JSWeakSet>, JSWeakSet, JSObject>(weakset_obj.deref()),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
        );
        // Do not leak handles for the hash table, it would make entries strong.
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
            let table = DirectHandle::<EphemeronHashTable>::from_handle(HashTable::<
                EphemeronHashTable,
                EphemeronHashTableShape,
            >::make(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                1,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
            JSWeakCollection::set_table(
                weakset.arrow().arrow() as *mut JSWeakCollection,
                TaggedObject::from_tagged_impl(table.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        weakset
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestVtable {
    pub destroy: unsafe fn(*mut WeakSetsTest),
    pub delete: unsafe fn(*mut WeakSetsTest),
    pub set_up: unsafe fn(*mut WeakSetsTest),
    pub tear_down: unsafe fn(*mut WeakSetsTest),
    pub test_body: unsafe fn(*mut WeakSetsTest),
    pub setup: unsafe fn(*mut WeakSetsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_SETS_TEST_VTABLE: rt::Const<(rt::VTable<WeakSetsTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTestVtable {
        destroy: WeakSetsTest::destroy,
        delete: |p0| unsafe {
            WeakSetsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static NUMBER_OF_WEAK_CALLS: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn weak_pointer_callback(data: *const WeakCallbackInfo<(), rt::c_void>) {
    let p = WeakCallbackInfo::<(), rt::c_void>::get_parameter(data) as *mut PairValuePersistentPtr;
    check_eq!(1234, (*p).second, c"1234 == p->second");
    *NUMBER_OF_WEAK_CALLS.p() = (*NUMBER_OF_WEAK_CALLS.p()).wrapping_add(1);
    PersistentBase::<Value>::reset((*p).first as *mut PersistentBase<Value>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetWeaknessTest {
    pub base: WeakSetsTest,
}

impl WeakSetsTestWeakSetWeaknessTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).incremental_marking, false);
        let factory =
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        )));
        let weakset = WeakSetsTest::allocate_js_weak_set(this as *mut WeakSetsTest);
        let global_handles = Isolate::global_handles(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        ));
        // Keep global reference to the key.
        let mut key: Handle<Object> = {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
            let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                factory,
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
            let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_from_map(
                factory,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            Handle::<Object>::from_handle::<JSObject>(GlobalHandles::create::<JSObject>(global_handles, object.deref()))
        };
        check!(!GlobalHandles::is_weak(key.base.location()), c"!global_handles->IsWeak(key.location())");
        // Put entry into weak set.
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
            let smi = DirectHandle::<Smi>::with_object_smi(
                Smi::from_int(23),
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            );
            let hash = Object::get_or_create_hash(
                key.deref_object(),
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            )
            .value();
            JSWeakCollection::set(
                DirectHandle::<JSWeakCollection>::from_handle_js_weak_set(weakset),
                DirectHandle::<Object>::from_handle(key),
                DirectHandle::<Object>::from_direct_handle_smi(smi),
                hash,
            );
        }
        let _cmp = cmp_eq_impl_i32_2(
            1,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"1 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        // Force a full GC.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check_eq!(0, *NUMBER_OF_WEAK_CALLS.p(), c"0 == NumberOfWeakCalls");
        let _cmp = cmp_eq_impl_i32_2(
            1,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"1 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        let _cmp = cmp_eq_impl_i32_2(
            0,
            HashTableBase::number_of_deleted_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()");
        // Make the global reference to the key weak.
        let mut handle_and_id = PairObjectHandlePtr::with_u1(&raw mut key, 1234);
        GlobalHandles::make_weak_usize(
            key.base.location(),
            &raw mut handle_and_id as *mut rt::c_void,
            Some(weak_pointer_callback),
            WeakCallbackType::Parameter,
        );
        check!(GlobalHandles::is_weak(key.base.location()), c"global_handles->IsWeak(key.location())");
        // We need to invoke GC without stack here, otherwise the object may survive.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    >
                ))
            )
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check_eq!(1, *NUMBER_OF_WEAK_CALLS.p(), c"1 == NumberOfWeakCalls");
        let _cmp = cmp_eq_impl_i32_2(
            0,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        let _cmp = cmp_eq_impl_i32_2(
            1,
            HashTableBase::number_of_deleted_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"1 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakSetsTestWeakSetWeaknessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakSetsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakSet_Weakness".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            get_type_id_weak_sets_test(),
            SuiteApiResolver::<WeakSetsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<WeakSetsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrWeakSetsTestWeakSetWeaknessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WeakSetsTestWeakSetWeaknessTest>>(
                    TestFactoryImplVtable::<WeakSetsTestWeakSetWeaknessTest>::new_weak_sets_test_weak_set_weakness_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakSetsTestWeakSetWeaknessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakSetsTest::construct(this as *mut WeakSetsTest);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_SETS_TEST_WEAK_SET_WEAKNESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakSetsTest::destroy(this as *mut WeakSetsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetWeaknessTestVtable {
    pub destroy: unsafe fn(*mut WeakSetsTestWeakSetWeaknessTest),
    pub delete: unsafe fn(*mut WeakSetsTestWeakSetWeaknessTest),
    pub set_up: unsafe fn(*mut WeakSetsTestWeakSetWeaknessTest),
    pub tear_down: unsafe fn(*mut WeakSetsTestWeakSetWeaknessTest),
    pub test_body: unsafe fn(*mut WeakSetsTestWeakSetWeaknessTest),
    pub setup: unsafe fn(*mut WeakSetsTestWeakSetWeaknessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_SETS_TEST_WEAK_SET_WEAKNESS_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakSetsTestWeakSetWeaknessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTestWeakSetWeaknessTestVtable {
        destroy: WeakSetsTestWeakSetWeaknessTest::destroy,
        delete: |p0| unsafe {
            WeakSetsTestWeakSetWeaknessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakSetsTestWeakSetWeaknessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetShrinkingTest {
    pub base: WeakSetsTest,
}

impl WeakSetsTestWeakSetShrinkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory =
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        )));
        let weakset =
            DirectHandle::<JSWeakSet>::from_handle(WeakSetsTest::allocate_js_weak_set(this as *mut WeakSetsTest));
        // Check initial capacity.
        let _cmp = cmp_eq_impl_i32_2(
            32,
            HashTableBase::capacity(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"32 == Cast<EphemeronHashTable>(weakset->table())->Capacity()");
        // Fill up weak set to trigger capacity change.
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
            let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                factory,
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
            for i in 0..32i32 {
                let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_from_map(
                    factory,
                    map,
                    AllocationType::Young,
                    MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                ));
                let smi = DirectHandle::<Smi>::with_object_smi(
                    Smi::from_int(i),
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    ),
                );
                let hash = Object::get_or_create_hash(
                    TaggedObject::from_tagged_impl(object.deref().base.base),
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    ),
                )
                .value();
                JSWeakCollection::set(
                    DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_set(weakset),
                    DirectHandle::<Object>::from_direct_handle_js_object(object),
                    DirectHandle::<Object>::from_direct_handle_smi(smi),
                    hash,
                );
            }
        }
        // Check increased capacity.
        let _cmp = cmp_eq_impl_i32_2(
            128,
            HashTableBase::capacity(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"128 == Cast<EphemeronHashTable>(weakset->table())->Capacity()");
        // Force a full GC.
        let _cmp = cmp_eq_impl_i32_2(
            32,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"32 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        let _cmp = cmp_eq_impl_i32_2(
            0,
            HashTableBase::number_of_deleted_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()");
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let _cmp = cmp_eq_impl_i32_2(
            0,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        let _cmp = cmp_eq_impl_i32_2(
            32,
            HashTableBase::number_of_deleted_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"32 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()");
        // Check shrunk capacity.
        let _cmp = cmp_eq_impl_i32_2(
            32,
            HashTableBase::capacity(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakset.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"32 == Cast<EphemeronHashTable>(weakset->table())->Capacity()");
    }
}

pub static WEAK_SETS_TEST_WEAK_SET_SHRINKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_sets_test_weak_set_shrinking_test_test_info() {
    *WEAK_SETS_TEST_WEAK_SET_SHRINKING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakSetsTestWeakSetShrinkingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakSetsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakSet_Shrinking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            get_type_id_weak_sets_test(),
            SuiteApiResolver::<WeakSetsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<WeakSetsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrWeakSetsTestWeakSetShrinkingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WeakSetsTestWeakSetShrinkingTest>>(TestFactoryImplVtable::<WeakSetsTestWeakSetShrinkingTest>::new_weak_sets_test_weak_set_shrinking_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakSetsTestWeakSetShrinkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakSetsTest::construct(this as *mut WeakSetsTest);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_SETS_TEST_WEAK_SET_SHRINKING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakSetsTest::destroy(this as *mut WeakSetsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetShrinkingTestVtable {
    pub destroy: unsafe fn(*mut WeakSetsTestWeakSetShrinkingTest),
    pub delete: unsafe fn(*mut WeakSetsTestWeakSetShrinkingTest),
    pub set_up: unsafe fn(*mut WeakSetsTestWeakSetShrinkingTest),
    pub tear_down: unsafe fn(*mut WeakSetsTestWeakSetShrinkingTest),
    pub test_body: unsafe fn(*mut WeakSetsTestWeakSetShrinkingTest),
    pub setup: unsafe fn(*mut WeakSetsTestWeakSetShrinkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_SETS_TEST_WEAK_SET_SHRINKING_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakSetsTestWeakSetShrinkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTestWeakSetShrinkingTestVtable {
        destroy: WeakSetsTestWeakSetShrinkingTest::destroy,
        delete: |p0| unsafe {
            WeakSetsTestWeakSetShrinkingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakSetsTestWeakSetShrinkingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that weak set values on an evacuation candidate which are not reachable
/// by other paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetRegress2060aTest {
    pub base: WeakSetsTest,
}

impl WeakSetsTestWeakSetRegress2060aTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).compact.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).compact_on_every_full_gc, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false); // For simulate_full_space.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let factory =
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let heap =
            Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        )));
        let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::function_string_2::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let key = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weakset =
            DirectHandle::<JSWeakSet>::from_handle(WeakSetsTest::allocate_js_weak_set(this as *mut WeakSetsTest));
        // Start second old-space page so that values land on evacuation candidate.
        let object_2 = Heap::old_space(heap) as *mut PagedSpaceBase;
        let first_page: *mut NormalPage = PagedSpaceBase::first_page(object_2);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_full_space(Heap::old_space(heap) as *mut PagedSpace);
        // Fill up weak set with values on an evacuation candidate.
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
            for _ in 0..32i32 {
                let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
                    factory,
                    function,
                    AllocationType::Old,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                ));
                check!(
                    !HeapLayout::in_young_generation_heap_object(object.deref().base),
                    c"!HeapLayout::InYoungGeneration(*object)"
                );
                check!(
                    !BasePage::contains(
                        first_page as *const BasePage,
                        HeapObject::address(object.arrow().arrow().arrow() as *const HeapObject)
                    ),
                    c"!first_page->Contains(object->address())"
                );
                let hash = Object::get_or_create_hash(
                    TaggedObject::from_tagged_impl(key.deref().base.base),
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    ),
                )
                .value();
                JSWeakCollection::set(
                    DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_set(weakset),
                    DirectHandle::<Object>::from_direct_handle_js_object(key),
                    DirectHandle::<Object>::from_direct_handle_js_object(object),
                    hash,
                );
            }
        }
        // Force compacting garbage collection.
        check_3!((*V8_FLAGS.p()).compact_on_every_full_gc, c"v8_flags.compact_on_every_full_gc");
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

pub static WEAK_SETS_TEST_WEAK_SET_REGRESS2060A_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_sets_test_weak_set_regress2060a_test_test_info() {
    *WEAK_SETS_TEST_WEAK_SET_REGRESS2060A_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakSetsTestWeakSetRegress2060aTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakSetsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakSet_Regress2060a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            get_type_id_weak_sets_test(),
            SuiteApiResolver::<WeakSetsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<WeakSetsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrWeakSetsTestWeakSetRegress2060aTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WeakSetsTestWeakSetRegress2060aTest>>(TestFactoryImplVtable::<WeakSetsTestWeakSetRegress2060aTest>::new_weak_sets_test_weak_set_regress2060a_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakSetsTestWeakSetRegress2060aTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakSetsTest::construct(this as *mut WeakSetsTest);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_SETS_TEST_WEAK_SET_REGRESS2060A_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that weak set values on an evacuation candidate which are not reachable
        // by other paths are correctly recorded in the slots buffer.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakSetsTest::destroy(this as *mut WeakSetsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetRegress2060aTestVtable {
    pub destroy: unsafe fn(*mut WeakSetsTestWeakSetRegress2060aTest),
    pub delete: unsafe fn(*mut WeakSetsTestWeakSetRegress2060aTest),
    pub set_up: unsafe fn(*mut WeakSetsTestWeakSetRegress2060aTest),
    pub tear_down: unsafe fn(*mut WeakSetsTestWeakSetRegress2060aTest),
    pub test_body: unsafe fn(*mut WeakSetsTestWeakSetRegress2060aTest),
    pub setup: unsafe fn(*mut WeakSetsTestWeakSetRegress2060aTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_SETS_TEST_WEAK_SET_REGRESS2060A_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakSetsTestWeakSetRegress2060aTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTestWeakSetRegress2060aTestVtable {
        destroy: WeakSetsTestWeakSetRegress2060aTest::destroy,
        delete: |p0| unsafe {
            WeakSetsTestWeakSetRegress2060aTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakSetsTestWeakSetRegress2060aTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that weak set keys on an evacuation candidate which are reachable by
/// other strong paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetRegress2060bTest {
    pub base: WeakSetsTest,
}

impl WeakSetsTestWeakSetRegress2060bTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).compact.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).compact_on_every_full_gc, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false); // For simulate_full_space.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let factory =
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let heap =
            Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        )));
        let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::function_string_2::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
        ));
        // Start second old-space page so that keys land on evacuation candidate.
        let object = Heap::old_space(heap) as *mut PagedSpaceBase;
        let first_page: *mut NormalPage = PagedSpaceBase::first_page(object);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_full_space(Heap::old_space(heap) as *mut PagedSpace);
        // Fill up weak set with keys on an evacuation candidate.
        rt::local!(keys, [Handle<JSObject>; 32]);
        rt::construct_array(keys as *mut Handle<JSObject>, rt::len(keys), |e_2| *e_2 = Handle::<JSObject>::new());
        for i in 0..32i32 {
            *(keys as *mut Handle<JSObject>).offset(i as isize) = Factory::new_js_object(
                factory,
                function,
                AllocationType::Old,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            check!(
                !HeapLayout::in_young_generation_heap_object(
                    (*(keys as *mut Handle<JSObject>).offset(i as isize)).deref().base
                ),
                c"!HeapLayout::InYoungGeneration(*keys[i])"
            );
            check!(
                !BasePage::contains(
                    first_page as *const BasePage,
                    HeapObject::address(
                        (*(keys as *mut Handle<JSObject>).offset(i as isize)).arrow().arrow() as *const HeapObject
                    )
                ),
                c"!first_page->Contains(keys[i]->address())"
            );
        }
        let weakset =
            DirectHandle::<JSWeakSet>::from_handle(WeakSetsTest::allocate_js_weak_set(this as *mut WeakSetsTest));
        for i in 0..32i32 {
            let smi = DirectHandle::<Smi>::with_object_smi(
                Smi::from_int(i),
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            );
            let hash = Object::get_or_create_hash(
                TaggedObject::from_tagged_impl((*(keys as *mut Handle<JSObject>).offset(i as isize)).deref().base.base),
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            )
            .value();
            JSWeakCollection::set(
                DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_set(weakset),
                DirectHandle::<Object>::from_handle_js_object(*(keys as *mut Handle<JSObject>).offset(i as isize)),
                DirectHandle::<Object>::from_direct_handle_smi(smi),
                hash,
            );
        }
        // Force compacting garbage collection. The subsequent collections are used
        // to verify that key references were actually updated.
        check_3!((*V8_FLAGS.p()).compact_on_every_full_gc, c"v8_flags.compact_on_every_full_gc");
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

pub static WEAK_SETS_TEST_WEAK_SET_REGRESS2060B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_sets_test_weak_set_regress2060b_test_test_info() {
    *WEAK_SETS_TEST_WEAK_SET_REGRESS2060B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakSetsTestWeakSetRegress2060bTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakSetsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakSet_Regress2060b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_weak_sets_test(),
            SuiteApiResolver::<WeakSetsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WeakSetsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrWeakSetsTestWeakSetRegress2060bTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WeakSetsTestWeakSetRegress2060bTest>>(TestFactoryImplVtable::<WeakSetsTestWeakSetRegress2060bTest>::new_weak_sets_test_weak_set_regress2060b_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakSetsTestWeakSetRegress2060bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakSetsTest::construct(this as *mut WeakSetsTest);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_SETS_TEST_WEAK_SET_REGRESS2060B_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that weak set keys on an evacuation candidate which are reachable by
        // other strong paths are correctly recorded in the slots buffer.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakSetsTest::destroy(this as *mut WeakSetsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetRegress2060bTestVtable {
    pub destroy: unsafe fn(*mut WeakSetsTestWeakSetRegress2060bTest),
    pub delete: unsafe fn(*mut WeakSetsTestWeakSetRegress2060bTest),
    pub set_up: unsafe fn(*mut WeakSetsTestWeakSetRegress2060bTest),
    pub tear_down: unsafe fn(*mut WeakSetsTestWeakSetRegress2060bTest),
    pub test_body: unsafe fn(*mut WeakSetsTestWeakSetRegress2060bTest),
    pub setup: unsafe fn(*mut WeakSetsTestWeakSetRegress2060bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_SETS_TEST_WEAK_SET_REGRESS2060B_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakSetsTestWeakSetRegress2060bTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTestWeakSetRegress2060bTestVtable {
        destroy: WeakSetsTestWeakSetRegress2060bTest::destroy,
        delete: |p0| unsafe {
            WeakSetsTestWeakSetRegress2060bTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakSetsTestWeakSetRegress2060bTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
