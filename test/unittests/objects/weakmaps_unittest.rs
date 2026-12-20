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
// From test/unittests/objects/weakmaps-unittest.cc

use crate::instance_types;
use crate::include::{v8_local_handle, v8_object};
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::memory::{
    UniquePtrWeakMapsTestRegress2060aTest, UniquePtrWeakMapsTestRegress2060bTest,
    UniquePtrWeakMapsTestRegress399527Test, UniquePtrWeakMapsTestShrinkingTest,
    UniquePtrWeakMapsTestWeakMapPromotionMarkCompactTest, UniquePtrWeakMapsTestWeakMapScavengeTest,
    UniquePtrWeakMapsTestWeakMapsWithChainedEntriesTest, UniquePtrWeakMapsTestWeaknessTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::utility::{PairObjectHandlePtr, PairValuePersistentPtr};
use crate::opaque::GCEpochTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_3, check_eq, cmp_eq_impl_i32_2, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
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
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
use crate::test_::unittests::heap::heap_utils::{
    HeapInternalsBase, ManualGCScope,
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithCppHeap, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static NUMBER_OF_WEAK_CALLS: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn weak_pointer_callback(data: *const WeakCallbackInfo<(), rt::c_void>) {
    let p = WeakCallbackInfo::<(), rt::c_void>::get_parameter(data) as *mut PairValuePersistentPtr;
    check_eq!(1234, (*p).second, c"1234 == p->second");
    *NUMBER_OF_WEAK_CALLS.p() = (*NUMBER_OF_WEAK_CALLS.p()).wrapping_add(1);
    PersistentBase::<Value>::reset((*p).first as *mut PersistentBase<Value>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestWeaknessTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakMapsTestWeaknessTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).incremental_marking, false);
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let weakmap = Factory::new_js_weak_map(Isolate::factory(isolate));
        let global_handles = Isolate::global_handles(isolate);
        // Keep global reference to the key.
        let mut key: Handle<Object> = {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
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
        // Put two chained entries into weak map.
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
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
            let smi = DirectHandle::<Smi>::with_object_smi(Smi::from_int(23), isolate);
            let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
            JSWeakCollection::set(
                DirectHandle::<JSWeakCollection>::from_handle_js_weak_map(weakmap),
                DirectHandle::<Object>::from_handle(key),
                DirectHandle::<Object>::from_direct_handle_js_object(object),
                hash,
            );
            let object_hash =
                Object::get_or_create_hash(TaggedObject::from_tagged_impl(object.deref().base.base), isolate).value();
            JSWeakCollection::set(
                DirectHandle::<JSWeakCollection>::from_handle_js_weak_map(weakmap),
                DirectHandle::<Object>::from_direct_handle_js_object(object),
                DirectHandle::<Object>::from_direct_handle_smi(smi),
                object_hash,
            );
        }
        // Put a symbol key into weak map.
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
            let smi = DirectHandle::<Smi>::with_object_smi(Smi::from_int(23), isolate);
            JSWeakCollection::set(
                DirectHandle::<JSWeakCollection>::from_handle_js_weak_map(weakmap),
                DirectHandle::<Object>::from_direct_handle_symbol(symbol),
                DirectHandle::<Object>::from_direct_handle_smi(smi),
                Name::hash(symbol.arrow().arrow().arrow() as *const Name) as i32,
            );
        }
        let _cmp = cmp_eq_impl_i32_2(
            3,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"3 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        // Force a full GC.
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(isolate))
            );
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        }
        check_eq!(0, *NUMBER_OF_WEAK_CALLS.p(), c"0 == NumberOfWeakCalls");
        // Symbol key should be deleted.
        let _cmp = cmp_eq_impl_i32_2(
            2,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"2 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        let _cmp = cmp_eq_impl_i32_2(
            1,
            HashTableBase::number_of_deleted_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"1 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfDeletedElements()");
        // Make the global reference to the key weak.
        let mut handle_and_id = PairObjectHandlePtr::with_u1(&raw mut key, 1234);
        GlobalHandles::make_weak_usize(
            key.base.location(),
            &raw mut handle_and_id as *mut rt::c_void,
            Some(weak_pointer_callback),
            WeakCallbackType::Parameter,
        );
        check!(GlobalHandles::is_weak(key.base.location()), c"global_handles->IsWeak(key.location())");
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(isolate))
            );
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        }
        check_eq!(1, *NUMBER_OF_WEAK_CALLS.p(), c"1 == NumberOfWeakCalls");
        let _cmp = cmp_eq_impl_i32_2(
            0,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"0 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        let _cmp = cmp_eq_impl_i32_2(
            3,
            HashTableBase::number_of_deleted_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"3 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfDeletedElements()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakMapsTestWeaknessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"Weakness".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 58);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 58), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 58), UniquePtrWeakMapsTestWeaknessTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakMapsTestWeaknessTest>>(TestFactoryImplVtable::<WeakMapsTestWeaknessTest>::new_weak_maps_test_weakness_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTestWeaknessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) = &raw const WEAK_MAPS_TEST_WEAKNESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestWeaknessTestVtable {
    pub destroy: unsafe fn(*mut WeakMapsTestWeaknessTest),
    pub delete: unsafe fn(*mut WeakMapsTestWeaknessTest),
    pub set_up: unsafe fn(*mut WeakMapsTestWeaknessTest),
    pub tear_down: unsafe fn(*mut WeakMapsTestWeaknessTest),
    pub test_body: unsafe fn(*mut WeakMapsTestWeaknessTest),
    pub setup: unsafe fn(*mut WeakMapsTestWeaknessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_MAPS_TEST_WEAKNESS_TEST_VTABLE: rt::Const<(rt::VTable<WeakMapsTestWeaknessTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTestWeaknessTestVtable {
            destroy: WeakMapsTestWeaknessTest::destroy,
            delete: |p0| unsafe {
                WeakMapsTestWeaknessTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WeakMapsTestWeaknessTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestShrinkingTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakMapsTestShrinkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let factory = Isolate::factory(isolate);
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(isolate))
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let weakmap = DirectHandle::<JSWeakMap>::from_handle(Factory::new_js_weak_map(Isolate::factory(isolate)));
        // Check initial capacity.
        let _cmp = cmp_eq_impl_i32_2(
            32,
            HashTableBase::capacity(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"32 == Cast<EphemeronHashTable>(weakmap->table())->Capacity()");
        // Fill up weak map to trigger capacity change.
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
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
                let smi = DirectHandle::<Smi>::with_object_smi(Smi::from_int(i), isolate);
                let object_hash =
                    Object::get_or_create_hash(TaggedObject::from_tagged_impl(object.deref().base.base), isolate)
                        .value();
                JSWeakCollection::set(
                    DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_map(weakmap),
                    DirectHandle::<Object>::from_direct_handle_js_object(object),
                    DirectHandle::<Object>::from_direct_handle_smi(smi),
                    object_hash,
                );
            }
        }
        // Check increased capacity.
        let _cmp = cmp_eq_impl_i32_2(
            128,
            HashTableBase::capacity(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"128 == Cast<EphemeronHashTable>(weakmap->table())->Capacity()");
        // Force a full GC.
        let _cmp = cmp_eq_impl_i32_2(
            32,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"32 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        let _cmp = cmp_eq_impl_i32_2(
            0,
            HashTableBase::number_of_deleted_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"0 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfDeletedElements()");
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let _cmp = cmp_eq_impl_i32_2(
            0,
            HashTableBase::number_of_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"0 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        let _cmp = cmp_eq_impl_i32_2(
            32,
            HashTableBase::number_of_deleted_elements(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"32 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfDeletedElements()");
        // Check shrunk capacity.
        let _cmp = cmp_eq_impl_i32_2(
            32,
            HashTableBase::capacity(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection,
                ))
                .arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"32 == Cast<EphemeronHashTable>(weakmap->table())->Capacity()");
    }
}

pub static WEAK_MAPS_TEST_SHRINKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_maps_test_shrinking_test_test_info() {
    *WEAK_MAPS_TEST_SHRINKING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakMapsTestShrinkingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"Shrinking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 132);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 132), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 132), UniquePtrWeakMapsTestShrinkingTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakMapsTestShrinkingTest>>(TestFactoryImplVtable::<WeakMapsTestShrinkingTest>::new_weak_maps_test_shrinking_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTestShrinkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_MAPS_TEST_SHRINKING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestShrinkingTestVtable {
    pub destroy: unsafe fn(*mut WeakMapsTestShrinkingTest),
    pub delete: unsafe fn(*mut WeakMapsTestShrinkingTest),
    pub set_up: unsafe fn(*mut WeakMapsTestShrinkingTest),
    pub tear_down: unsafe fn(*mut WeakMapsTestShrinkingTest),
    pub test_body: unsafe fn(*mut WeakMapsTestShrinkingTest),
    pub setup: unsafe fn(*mut WeakMapsTestShrinkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_MAPS_TEST_SHRINKING_TEST_VTABLE: rt::Const<(rt::VTable<WeakMapsTestShrinkingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTestShrinkingTestVtable {
            destroy: WeakMapsTestShrinkingTest::destroy,
            delete: |p0| unsafe {
                WeakMapsTestShrinkingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WeakMapsTestShrinkingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn ephemeron_hash_table_contains_key(table: Tagged<EphemeronHashTable>, key: TaggedHeapObject) -> bool {
    let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        let i = InternalIndex::deref(&raw mut begin);
        if HashTable::<EphemeronHashTable, EphemeronHashTableShape>::key_at(
            table.arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>,
            i,
        )
        .base
        .eq(key.base)
        {
            return true;
        }
        InternalIndex::inc(&raw mut begin);
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestWeakMapPromotionMarkCompactTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakMapsTestWeakMapPromotionMarkCompactTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let weakmap = DirectHandle::<JSWeakMap>::from_handle(Factory::new_js_weak_map(Isolate::factory(isolate)));
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            !HeapLayout::in_young_generation(JSWeakCollection::table(
                weakmap.arrow().arrow().arrow() as *const JSWeakCollection
            )),
            c"!HeapLayout::InYoungGeneration(weakmap->table())"
        );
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
        let smi = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let object_hash =
            Object::get_or_create_hash(TaggedObject::from_tagged_impl(object.deref().base.base), isolate).value();
        JSWeakCollection::set(
            DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_map(weakmap),
            DirectHandle::<Object>::from_direct_handle_js_object(object),
            DirectHandle::<Object>::from_direct_handle_smi(smi),
            object_hash,
        );
        check!(
            ephemeron_hash_table_contains_key(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection
                )),
                object.deref().base
            ),
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            !HeapLayout::in_young_generation_heap_object(object.deref().base),
            c"!HeapLayout::InYoungGeneration(*object)"
        );
        check!(
            !HeapLayout::in_young_generation(JSWeakCollection::table(
                weakmap.arrow().arrow().arrow() as *const JSWeakCollection
            )),
            c"!HeapLayout::InYoungGeneration(weakmap->table())"
        );
        check!(
            ephemeron_hash_table_contains_key(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection
                )),
                object.deref().base
            ),
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            !HeapLayout::in_young_generation_heap_object(object.deref().base),
            c"!HeapLayout::InYoungGeneration(*object)"
        );
        check!(
            !HeapLayout::in_young_generation(JSWeakCollection::table(
                weakmap.arrow().arrow().arrow() as *const JSWeakCollection
            )),
            c"!HeapLayout::InYoungGeneration(weakmap->table())"
        );
        check!(
            ephemeron_hash_table_contains_key(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow().arrow() as *const JSWeakCollection
                )),
                object.deref().base
            ),
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
    }
}

pub static WEAK_MAPS_TEST_WEAK_MAP_PROMOTION_MARK_COMPACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_maps_test_weak_map_promotion_mark_compact_test_test_info() {
    *WEAK_MAPS_TEST_WEAK_MAP_PROMOTION_MARK_COMPACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakMapsTestWeakMapPromotionMarkCompactTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakMapPromotionMarkCompact".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 183);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 183), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 183), UniquePtrWeakMapsTestWeakMapPromotionMarkCompactTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakMapsTestWeakMapPromotionMarkCompactTest>>(TestFactoryImplVtable::<WeakMapsTestWeakMapPromotionMarkCompactTest>::new_weak_maps_test_weak_map_promotion_mark_compact_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTestWeakMapPromotionMarkCompactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_MAPS_TEST_WEAK_MAP_PROMOTION_MARK_COMPACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestWeakMapPromotionMarkCompactTestVtable {
    pub destroy: unsafe fn(*mut WeakMapsTestWeakMapPromotionMarkCompactTest),
    pub delete: unsafe fn(*mut WeakMapsTestWeakMapPromotionMarkCompactTest),
    pub set_up: unsafe fn(*mut WeakMapsTestWeakMapPromotionMarkCompactTest),
    pub tear_down: unsafe fn(*mut WeakMapsTestWeakMapPromotionMarkCompactTest),
    pub test_body: unsafe fn(*mut WeakMapsTestWeakMapPromotionMarkCompactTest),
    pub setup: unsafe fn(*mut WeakMapsTestWeakMapPromotionMarkCompactTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_MAPS_TEST_WEAK_MAP_PROMOTION_MARK_COMPACT_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakMapsTestWeakMapPromotionMarkCompactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapsTestWeakMapPromotionMarkCompactTestVtable {
        destroy: WeakMapsTestWeakMapPromotionMarkCompactTest::destroy,
        delete: |p0| unsafe {
            WeakMapsTestWeakMapPromotionMarkCompactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakMapsTestWeakMapPromotionMarkCompactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestWeakMapScavengeTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakMapsTestWeakMapScavengeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        if (*V8_FLAGS.p()).scavenger_chaos_mode.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).scavenger_precise_object_pinning, false);
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let weakmap = Factory::new_js_weak_map(Isolate::factory(isolate));
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            HeapLayout::in_young_generation(
                JSWeakCollection::table(weakmap.arrow().arrow() as *const JSWeakCollection)
            ),
            c"HeapLayout::InYoungGeneration(weakmap->table())"
        );
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        let object = Factory::new_js_object_from_map(
            factory,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let smi = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let object_hash =
            Object::get_or_create_hash(TaggedObject::from_tagged_impl(object.deref().base.base), isolate).value();
        JSWeakCollection::set(
            DirectHandle::<JSWeakCollection>::from_handle_js_weak_map(weakmap),
            DirectHandle::<Object>::from_handle_js_object(object),
            DirectHandle::<Object>::from_direct_handle_smi(smi),
            object_hash,
        );
        check!(
            ephemeron_hash_table_contains_key(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow() as *const JSWeakCollection
                )),
                object.deref().base
            ),
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
        if !(*V8_FLAGS.p()).minor_ms.to_bool() {
            // CSS prevents promoting objects to the old generation.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(isolate))
            );
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
            check!(
                HeapLayout::in_young_generation_heap_object(object.deref().base),
                c"HeapLayout::InYoungGeneration(*object)"
            );
            check!(
                !HeapLayout::in_young_generation(JSWeakCollection::table(
                    weakmap.arrow().arrow() as *const JSWeakCollection
                )),
                c"!HeapLayout::InYoungGeneration(weakmap->table())"
            );
            check!(
                ephemeron_hash_table_contains_key(
                    cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(
                        JSWeakCollection::table(weakmap.arrow().arrow() as *const JSWeakCollection)
                    ),
                    object.deref().base
                ),
                c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
            );
        }
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            !HeapLayout::in_young_generation_heap_object(object.deref().base),
            c"!HeapLayout::InYoungGeneration(*object)"
        );
        check!(
            !HeapLayout::in_young_generation(JSWeakCollection::table(
                weakmap.arrow().arrow() as *const JSWeakCollection
            )),
            c"!HeapLayout::InYoungGeneration(weakmap->table())"
        );
        check!(
            ephemeron_hash_table_contains_key(
                cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(JSWeakCollection::table(
                    weakmap.arrow().arrow() as *const JSWeakCollection
                )),
                object.deref().base
            ),
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
    }
}

pub static WEAK_MAPS_TEST_WEAK_MAP_SCAVENGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_maps_test_weak_map_scavenge_test_test_info() {
    *WEAK_MAPS_TEST_WEAK_MAP_SCAVENGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakMapsTestWeakMapScavengeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakMapScavenge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 217);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 217), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 217), UniquePtrWeakMapsTestWeakMapScavengeTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakMapsTestWeakMapScavengeTest>>(TestFactoryImplVtable::<WeakMapsTestWeakMapScavengeTest>::new_weak_maps_test_weak_map_scavenge_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTestWeakMapScavengeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_MAPS_TEST_WEAK_MAP_SCAVENGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestWeakMapScavengeTestVtable {
    pub destroy: unsafe fn(*mut WeakMapsTestWeakMapScavengeTest),
    pub delete: unsafe fn(*mut WeakMapsTestWeakMapScavengeTest),
    pub set_up: unsafe fn(*mut WeakMapsTestWeakMapScavengeTest),
    pub tear_down: unsafe fn(*mut WeakMapsTestWeakMapScavengeTest),
    pub test_body: unsafe fn(*mut WeakMapsTestWeakMapScavengeTest),
    pub setup: unsafe fn(*mut WeakMapsTestWeakMapScavengeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_MAPS_TEST_WEAK_MAP_SCAVENGE_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakMapsTestWeakMapScavengeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapsTestWeakMapScavengeTestVtable {
        destroy: WeakMapsTestWeakMapScavengeTest::destroy,
        delete: |p0| unsafe {
            WeakMapsTestWeakMapScavengeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakMapsTestWeakMapScavengeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that weak map values on an evacuation candidate which are not reachable
/// by other paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestRegress2060aTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakMapsTestRegress2060aTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).compact.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).compact_on_every_full_gc, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false); // For simulate_full_space.
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let factory = Isolate::factory(isolate);
        let heap = Isolate::heap(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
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
        let weakmap = DirectHandle::<JSWeakMap>::from_handle(Factory::new_js_weak_map(Isolate::factory(isolate)));
        // Start second old-space page so that values land on evacuation candidate.
        let object_2 = Heap::old_space(heap) as *mut PagedSpaceBase;
        let first_page: *mut NormalPage = PagedSpaceBase::first_page(object_2);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_full_space(Heap::old_space(heap) as *mut PagedSpace);
        // Fill up weak map with values on an evacuation candidate.
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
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
                let hash =
                    Object::get_or_create_hash(TaggedObject::from_tagged_impl(key.deref().base.base), isolate).value();
                JSWeakCollection::set(
                    DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_map(weakmap),
                    DirectHandle::<Object>::from_direct_handle_js_object(key),
                    DirectHandle::<Object>::from_direct_handle_js_object(object),
                    hash,
                );
            }
        }
        // Force compacting garbage collection.
        check_3!((*V8_FLAGS.p()).compact_on_every_full_gc, c"v8_flags.compact_on_every_full_gc");
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

pub static WEAK_MAPS_TEST_REGRESS2060A_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_maps_test_regress2060a_test_test_info() {
    *WEAK_MAPS_TEST_REGRESS2060A_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakMapsTestRegress2060aTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"Regress2060a".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 261);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 261), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 261), UniquePtrWeakMapsTestRegress2060aTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakMapsTestRegress2060aTest>>(TestFactoryImplVtable::<WeakMapsTestRegress2060aTest>::new_weak_maps_test_regress2060a_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTestRegress2060aTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_MAPS_TEST_REGRESS2060A_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that weak map values on an evacuation candidate which are not reachable
        // by other paths are correctly recorded in the slots buffer.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestRegress2060aTestVtable {
    pub destroy: unsafe fn(*mut WeakMapsTestRegress2060aTest),
    pub delete: unsafe fn(*mut WeakMapsTestRegress2060aTest),
    pub set_up: unsafe fn(*mut WeakMapsTestRegress2060aTest),
    pub tear_down: unsafe fn(*mut WeakMapsTestRegress2060aTest),
    pub test_body: unsafe fn(*mut WeakMapsTestRegress2060aTest),
    pub setup: unsafe fn(*mut WeakMapsTestRegress2060aTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_MAPS_TEST_REGRESS2060A_TEST_VTABLE: rt::Const<(rt::VTable<WeakMapsTestRegress2060aTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTestRegress2060aTestVtable {
            destroy: WeakMapsTestRegress2060aTest::destroy,
            delete: |p0| unsafe {
                WeakMapsTestRegress2060aTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WeakMapsTestRegress2060aTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Test that weak map keys on an evacuation candidate which are reachable by
/// other strong paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestRegress2060bTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakMapsTestRegress2060bTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).compact.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).compact_on_every_full_gc, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false); // For simulate_full_space.
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let factory = Isolate::factory(isolate);
        let heap = Isolate::heap(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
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
        // Fill up weak map with keys on an evacuation candidate.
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
        let weakmap = DirectHandle::<JSWeakMap>::from_handle(Factory::new_js_weak_map(Isolate::factory(isolate)));
        for i in 0..32i32 {
            let smi = DirectHandle::<Smi>::with_object_smi(Smi::from_int(i), isolate);
            let hash = Object::get_or_create_hash(
                TaggedObject::from_tagged_impl((*(keys as *mut Handle<JSObject>).offset(i as isize)).deref().base.base),
                isolate,
            )
            .value();
            JSWeakCollection::set(
                DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_map(weakmap),
                DirectHandle::<Object>::from_handle_js_object(*(keys as *mut Handle<JSObject>).offset(i as isize)),
                DirectHandle::<Object>::from_direct_handle_smi(smi),
                hash,
            );
        }
        // Force compacting garbage collection. The subsequent collections are used
        // to verify that key references were actually updated.
        check_3!((*V8_FLAGS.p()).compact_on_every_full_gc, c"v8_flags.compact_on_every_full_gc");
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

pub static WEAK_MAPS_TEST_REGRESS2060B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_maps_test_regress2060b_test_test_info() {
    *WEAK_MAPS_TEST_REGRESS2060B_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakMapsTestRegress2060bTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"Regress2060b".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 299);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 299), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 299), UniquePtrWeakMapsTestRegress2060bTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakMapsTestRegress2060bTest>>(TestFactoryImplVtable::<WeakMapsTestRegress2060bTest>::new_weak_maps_test_regress2060b_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTestRegress2060bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_MAPS_TEST_REGRESS2060B_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that weak map keys on an evacuation candidate which are reachable by
        // other strong paths are correctly recorded in the slots buffer.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestRegress2060bTestVtable {
    pub destroy: unsafe fn(*mut WeakMapsTestRegress2060bTest),
    pub delete: unsafe fn(*mut WeakMapsTestRegress2060bTest),
    pub set_up: unsafe fn(*mut WeakMapsTestRegress2060bTest),
    pub tear_down: unsafe fn(*mut WeakMapsTestRegress2060bTest),
    pub test_body: unsafe fn(*mut WeakMapsTestRegress2060bTest),
    pub setup: unsafe fn(*mut WeakMapsTestRegress2060bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_MAPS_TEST_REGRESS2060B_TEST_VTABLE: rt::Const<(rt::VTable<WeakMapsTestRegress2060bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTestRegress2060bTestVtable {
            destroy: WeakMapsTestRegress2060bTest::destroy,
            delete: |p0| unsafe {
                WeakMapsTestRegress2060bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WeakMapsTestRegress2060bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestRegress399527Test {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakMapsTestRegress399527Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        let _scope =
            rt::scoped(v8_local_handle::HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            )));
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let heap = Isolate::heap(isolate);
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            Factory::new_js_weak_map(Isolate::factory(isolate));
            HeapInternalsBase::simulate_incremental_marking(this as *mut HeapInternalsBase, heap, true);
        }
        // The weak map is marked black here but leaving the handle scope will make
        // the object unreachable. Aborting incremental marking will clear all the
        // marking bits which makes the weak map garbage.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

pub static WEAK_MAPS_TEST_REGRESS399527_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_maps_test_regress399527_test_test_info() {
    *WEAK_MAPS_TEST_REGRESS399527_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakMapsTestRegress399527Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"Regress399527".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 341);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 341), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 341), UniquePtrWeakMapsTestRegress399527Test::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakMapsTestRegress399527Test>>(TestFactoryImplVtable::<WeakMapsTestRegress399527Test>::new_weak_maps_test_regress399527_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTestRegress399527Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_MAPS_TEST_REGRESS399527_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestRegress399527TestVtable {
    pub destroy: unsafe fn(*mut WeakMapsTestRegress399527Test),
    pub delete: unsafe fn(*mut WeakMapsTestRegress399527Test),
    pub set_up: unsafe fn(*mut WeakMapsTestRegress399527Test),
    pub tear_down: unsafe fn(*mut WeakMapsTestRegress399527Test),
    pub test_body: unsafe fn(*mut WeakMapsTestRegress399527Test),
    pub setup: unsafe fn(*mut WeakMapsTestRegress399527Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_MAPS_TEST_REGRESS399527_TEST_VTABLE: rt::Const<(rt::VTable<WeakMapsTestRegress399527TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTestRegress399527TestVtable {
            destroy: WeakMapsTestRegress399527Test::destroy,
            delete: |p0| unsafe {
                WeakMapsTestRegress399527Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WeakMapsTestRegress399527Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestWeakMapsWithChainedEntriesTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakMapsTestWeakMapsWithChainedEntriesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let isolate = WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
                )
            ))
        );
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        let initial_gc_count = Heap::gc_count(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        )));
        let weakmap1 = DirectHandle::<JSWeakMap>::from_handle(Factory::new_js_weak_map(Isolate::factory(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
        )));
        let weakmap2 = DirectHandle::<JSWeakMap>::from_handle(Factory::new_js_weak_map(Isolate::factory(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
        )));
        rt::scoped!(Global<v8_object::Object>, g1 = Global::<v8_object::Object>::new());
        rt::scoped!(Global<v8_object::Object>, g2 = Global::<v8_object::Object>::new());
        {
            let _inner_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            let o1 = v8_object::Object::make(isolate);
            PersistentBase::<v8_object::Object>::reset_with_isolate(&raw mut g1.base, isolate, &raw const o1);
            PersistentBase::<v8_object::Object>::set_weak(&raw mut g1.base);
            let o2 = v8_object::Object::make(isolate);
            PersistentBase::<v8_object::Object>::reset_with_isolate(&raw mut g2.base, isolate, &raw const o2);
            PersistentBase::<v8_object::Object>::set_weak(&raw mut g2.base);
            let i_o1 =
                DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
                    v8_object::Object,
                >::deref(
                    &raw const o1,
                )));
            let i_o2 =
                DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
                    v8_object::Object,
                >::deref(
                    &raw const o2,
                )));
            let hash1 = Object::get_or_create_hash(
                i_o1.deref_object(),
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            )
            .value();
            let hash2 = Object::get_or_create_hash(
                i_o2.deref_object(),
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            )
            .value();
            JSWeakCollection::set(
                DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_map(weakmap1),
                i_o1,
                i_o2,
                hash1,
            );
            JSWeakCollection::set(
                DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_map(weakmap2),
                i_o2,
                i_o1,
                hash2,
            );
        }
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(g1.base.base.is_empty(), c"g1.IsEmpty()");
        check!(g2.base.base.is_empty(), c"g2.IsEmpty()");
        let _cmp = cmp_eq_impl_i32_2(
            1,
            (*StrongAlias::<GCEpochTag, u32>::value_2(&mut Heap::gc_count(Isolate::heap(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            ))))
            .wrapping_sub(*StrongAlias::<GCEpochTag, u32>::value_const(&raw const initial_gc_count)),
        );
        rt::check!(_cmp, v8_fatal, c"1 == i_isolate()->heap()->gc_count().value() - initial_gc_count.value()");
    }
}

pub static WEAK_MAPS_TEST_WEAK_MAPS_WITH_CHAINED_ENTRIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_maps_test_weak_maps_with_chained_entries_test_test_info() {
    *WEAK_MAPS_TEST_WEAK_MAPS_WITH_CHAINED_ENTRIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakMapsTestWeakMapsWithChainedEntriesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakMapsWithChainedEntries".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 357);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 357), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 357), UniquePtrWeakMapsTestWeakMapsWithChainedEntriesTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakMapsTestWeakMapsWithChainedEntriesTest>>(TestFactoryImplVtable::<WeakMapsTestWeakMapsWithChainedEntriesTest>::new_weak_maps_test_weak_maps_with_chained_entries_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTestWeakMapsWithChainedEntriesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_MAPS_TEST_WEAK_MAPS_WITH_CHAINED_ENTRIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTestWeakMapsWithChainedEntriesTestVtable {
    pub destroy: unsafe fn(*mut WeakMapsTestWeakMapsWithChainedEntriesTest),
    pub delete: unsafe fn(*mut WeakMapsTestWeakMapsWithChainedEntriesTest),
    pub set_up: unsafe fn(*mut WeakMapsTestWeakMapsWithChainedEntriesTest),
    pub tear_down: unsafe fn(*mut WeakMapsTestWeakMapsWithChainedEntriesTest),
    pub test_body: unsafe fn(*mut WeakMapsTestWeakMapsWithChainedEntriesTest),
    pub setup: unsafe fn(*mut WeakMapsTestWeakMapsWithChainedEntriesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_MAPS_TEST_WEAK_MAPS_WITH_CHAINED_ENTRIES_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakMapsTestWeakMapsWithChainedEntriesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapsTestWeakMapsWithChainedEntriesTestVtable {
        destroy: WeakMapsTestWeakMapsWithChainedEntriesTest::destroy,
        delete: |p0| unsafe {
            WeakMapsTestWeakMapsWithChainedEntriesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakMapsTestWeakMapsWithChainedEntriesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
