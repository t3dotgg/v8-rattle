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

use std::ptr;
use crate::instance_types;
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::memory::{
    UniquePtrWeakSetsTestWeakSetRegress2060aTest, UniquePtrWeakSetsTestWeakSetRegress2060bTest,
    UniquePtrWeakSetsTestWeakSetShrinkingTest, UniquePtrWeakSetsTestWeakSetWeaknessTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::base::logging::{check, check_3, check_eq, check_eq_4};
use crate::src::common::globals::{AllocationType, MinimumCapacity, NewJSObjectType};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, HashTable};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakSet};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_weak_sets_test;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithInternalIsolateMixinWithCppHeap,
    WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakSetsTest, base: TestWithHeapInternalsAndContext);

impl WeakSetsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WEAK_SETS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }

    #[inline]
    pub unsafe fn allocate_js_weak_set(&self) -> Handle_2<JSWeakSet> {
        let factory = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .factory();
        let map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_WEAK_SET_TYPE,
            JSWeakCollection::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        let weakset_obj = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weakset =
            Handle_2::with_object(
                cast::<JSWeakSet, JSObject, _, Tagged<JSWeakSet>>(weakset_obj.deref()),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            );
        // Do not leak handles for the hash table, it would make entries strong.
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            let table = <DirectHandle<EphemeronHashTable>>::from_handle(HashTable::<
                EphemeronHashTable,
                EphemeronHashTableShape,
            >::make(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                1,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
            weakset.set_table(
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
    type_info: ptr::null(),
    slots: WeakSetsTestVtable {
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

pub static NUMBER_OF_WEAK_CALLS: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn weak_pointer_callback(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {
    let p = data.get_parameter().cast::<pair<Ptr<Persistent<Value>>, i32>>();
    check_eq!(1234, p.second, c"1234 == p->second");
    *NUMBER_OF_WEAK_CALLS.p().m() = (*NUMBER_OF_WEAK_CALLS.p()).wrapping_add(1);
    p.first.reset();
}

pub unsafe fn weak_pointer_callback_plain(p0: *const WeakCallbackInfo<(), rt::c_void>) {
    weak_pointer_callback(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetWeaknessTest {
    pub base: WeakSetsTest,
}

rt::derives!(WeakSetsTestWeakSetWeaknessTest, base: WeakSetsTest);

impl WeakSetsTestWeakSetWeaknessTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.incremental_marking.set(false);
        let factory = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)));
        let weakset = self.allocate_js_weak_set();
        let global_handles = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .global_handles();
        // Keep global reference to the key.
        let mut key: Handle<Object> = {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            let map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
            let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            Handle::<Object>::from_handle(global_handles.create(object.deref()))
        };
        check!(!GlobalHandles::is_weak(key.location()), c"!global_handles->IsWeak(key.location())");
        // Put entry into weak set.
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            let smi = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(
                Smi::from_int(23),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            );
            let hash = Object::get_or_create_hash(
                key.deref_object(),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            )
            .value();
            JSWeakCollection::set(
                <DirectHandle<JSWeakCollection>>::from_handle_js_weak_set(weakset),
                DirectHandle::from_handle(key),
                DirectHandle::from_direct_handle_smi(smi),
                hash,
            );
        }
        check_eq_4!(
            1,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table()).number_of_elements(),
            c"1 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()"
        );
        // Force a full GC.
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        check_eq!(0, *NUMBER_OF_WEAK_CALLS.p(), c"0 == NumberOfWeakCalls");
        check_eq_4!(
            1,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table()).number_of_elements(),
            c"1 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()"
        );
        check_eq_4!(
            0,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table())
                .number_of_deleted_elements(),
            c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()"
        );
        // Make the global reference to the key weak.
        let mut handle_and_id = pair::<Ptr<Handle<Object>>, i32>::with_u1(key.p(), 1234);
        GlobalHandles::make_weak_usize(
            key.location(),
            handle_and_id.p().cast(),
            Some(weak_pointer_callback_plain),
            WeakCallbackType::Parameter,
        );
        check!(GlobalHandles::is_weak(key.location()), c"global_handles->IsWeak(key.location())");
        // We need to invoke GC without stack here, otherwise the object may survive.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self).heap_mut()
            )
        );
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        check_eq!(1, *NUMBER_OF_WEAK_CALLS.p(), c"1 == NumberOfWeakCalls");
        check_eq_4!(
            0,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table()).number_of_elements(),
            c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()"
        );
        check_eq_4!(
            1,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table())
                .number_of_deleted_elements(),
            c"1 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WeakSetsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"WeakSet_Weakness".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/weaksets-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    76,
                ))
                .0,
            ),
            get_type_id_weak_sets_test(),
            SuiteApiResolver::<WeakSetsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".p(),
                76,
            ),
            SuiteApiResolver::<WeakSetsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".p(),
                76,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWeakSetsTestWeakSetWeaknessTest>(
                    TestFactoryImpl::<WeakSetsTestWeakSetWeaknessTest>::new_weak_sets_test_weak_set_weakness_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WeakSetsTestWeakSetWeaknessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakSetsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WEAK_SETS_TEST_WEAK_SET_WEAKNESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakSetsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WeakSetsTestWeakSetWeaknessTestVtable {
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
pub struct WeakSetsTestWeakSetShrinkingTest {
    pub base: WeakSetsTest,
}

rt::derives!(WeakSetsTestWeakSetShrinkingTest, base: WeakSetsTest);

impl WeakSetsTestWeakSetShrinkingTest {
    pub unsafe fn test_body(&self) {
        let factory = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .factory();
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)));
        let weakset = DirectHandle::<JSWeakSet, Handle_2<JSWeakSet>>::from_handle(self.allocate_js_weak_set());
        // Check initial capacity.
        check_eq_4!(
            32,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table()).capacity(),
            c"32 == Cast<EphemeronHashTable>(weakset->table())->Capacity()"
        );
        // Fill up weak set to trigger capacity change.
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            let map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
            for i in 0..32i32 {
                let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_from_map(
                    map,
                    AllocationType::Young,
                    MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                ));
                let smi = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(
                    Smi::from_int(i),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(self),
                );
                let hash = Object::get_or_create_hash(
                    TaggedObject::from_tagged_impl(object.deref().base.base),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(self),
                )
                .value();
                JSWeakCollection::set(
                    <DirectHandle<JSWeakCollection>>::from_direct_handle_js_weak_set(weakset),
                    DirectHandle::from_direct_handle_js_object(object),
                    DirectHandle::from_direct_handle_smi(smi),
                    hash,
                );
            }
        }
        // Check increased capacity.
        check_eq_4!(
            128,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table()).capacity(),
            c"128 == Cast<EphemeronHashTable>(weakset->table())->Capacity()"
        );
        // Force a full GC.
        check_eq_4!(
            32,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table()).number_of_elements(),
            c"32 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()"
        );
        check_eq_4!(
            0,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table())
                .number_of_deleted_elements(),
            c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()"
        );
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        check_eq_4!(
            0,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table()).number_of_elements(),
            c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()"
        );
        check_eq_4!(
            32,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table())
                .number_of_deleted_elements(),
            c"32 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()"
        );
        // Check shrunk capacity.
        check_eq_4!(
            32,
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weakset.table()).capacity(),
            c"32 == Cast<EphemeronHashTable>(weakset->table())->Capacity()"
        );
    }
}

pub static WEAK_SETS_TEST_WEAK_SET_SHRINKING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_sets_test_weak_set_shrinking_test_test_info() {
    *WEAK_SETS_TEST_WEAK_SET_SHRINKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WeakSetsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"WeakSet_Shrinking".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/weaksets-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    127,
                ))
                .0,
            ),
            get_type_id_weak_sets_test(),
            SuiteApiResolver::<WeakSetsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".p(),
                127,
            ),
            SuiteApiResolver::<WeakSetsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weaksets-unittest.cc".p(),
                127,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWeakSetsTestWeakSetShrinkingTest>(
                    TestFactoryImpl::<WeakSetsTestWeakSetShrinkingTest>::new_weak_sets_test_weak_set_shrinking_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WeakSetsTestWeakSetShrinkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakSetsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WEAK_SETS_TEST_WEAK_SET_SHRINKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakSetsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WeakSetsTestWeakSetShrinkingTestVtable {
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

/// Test that weak set values on an evacuation candidate which are not reachable
/// by other paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetRegress2060aTest {
    pub base: WeakSetsTest,
}

rt::derives!(WeakSetsTestWeakSetRegress2060aTest, base: WeakSetsTest);

impl WeakSetsTestWeakSetRegress2060aTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.compact.to_value() {
            return;
        }
        V8_FLAGS.compact_on_every_full_gc.set(true);
        V8_FLAGS.stress_concurrent_allocation.set(false); // For simulate_full_space.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let factory = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .factory();
        let heap = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .heap_mut();
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)));
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory
                .new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.function_string_2())),
        );
        let key = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weakset = DirectHandle::<JSWeakSet, Handle_2<JSWeakSet>>::from_handle(self.allocate_js_weak_set());
        // Start second old-space page so that values land on evacuation candidate.
        let first_page = heap.old_space().first_page_mut();
        TestWithHeapInternals::simulate_full_space(heap.old_space().cast());
        // Fill up weak set with values on an evacuation candidate.
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            for _ in 0..32i32 {
                let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
                    function,
                    AllocationType::Old,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                ));
                check!(
                    !HeapLayout::in_young_generation_heap_object(object.deref().base),
                    c"!HeapLayout::InYoungGeneration(*object)"
                );
                check!(!first_page.contains(HeapObject::address(&object)), c"!first_page->Contains(object->address())");
                let hash = Object::get_or_create_hash(
                    TaggedObject::from_tagged_impl(key.deref().base.base),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(self),
                )
                .value();
                JSWeakCollection::set(
                    <DirectHandle<JSWeakCollection>>::from_direct_handle_js_weak_set(weakset),
                    DirectHandle::from_direct_handle_js_object(key),
                    DirectHandle::from_direct_handle_js_object(object),
                    hash,
                );
            }
        }
        // Force compacting garbage collection.
        check_3!(V8_FLAGS.compact_on_every_full_gc, c"v8_flags.compact_on_every_full_gc");
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
        TestWithHeapInternals::invoke_major_gc(self);
    }
}

pub static WEAK_SETS_TEST_WEAK_SET_REGRESS2060A_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_sets_test_weak_set_regress2060a_test_test_info() {
    *WEAK_SETS_TEST_WEAK_SET_REGRESS2060A_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakSetsTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakSet_Regress2060a".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/weaksets-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 167)).0), get_type_id_weak_sets_test(), SuiteApiResolver::<WeakSetsTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/weaksets-unittest.cc".p(), 167), SuiteApiResolver::<WeakSetsTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weaksets-unittest.cc".p(), 167), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakSetsTestWeakSetRegress2060aTest>(TestFactoryImpl::<WeakSetsTestWeakSetRegress2060aTest>::new_weak_sets_test_weak_set_regress2060a_test())).0).release().cast())
    };
}

impl WeakSetsTestWeakSetRegress2060aTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakSetsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WEAK_SETS_TEST_WEAK_SET_REGRESS2060A_TEST_VTABLE));
        // Test that weak set values on an evacuation candidate which are not reachable
        // by other paths are correctly recorded in the slots buffer.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakSetsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WeakSetsTestWeakSetRegress2060aTestVtable {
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

/// Test that weak set keys on an evacuation candidate which are reachable by
/// other strong paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTestWeakSetRegress2060bTest {
    pub base: WeakSetsTest,
}

rt::derives!(WeakSetsTestWeakSetRegress2060bTest, base: WeakSetsTest);

impl WeakSetsTestWeakSetRegress2060bTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.compact.to_value() {
            return;
        }
        V8_FLAGS.compact_on_every_full_gc.set(true);
        V8_FLAGS.stress_concurrent_allocation.set(false); // For simulate_full_space.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let factory = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .factory();
        let heap = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .heap_mut();
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)));
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory
                .new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.function_string_2())),
        );
        // Start second old-space page so that keys land on evacuation candidate.
        let first_page = heap.old_space().first_page_mut();
        TestWithHeapInternals::simulate_full_space(heap.old_space().cast());
        // Fill up weak set with keys on an evacuation candidate.
        rt::local!(keys, [Handle_2<JSObject>; 32]);
        rt::construct_array(keys.cast::<Handle_2<JSObject>>(), rt::len(keys), |e_1| {
            *e_1.m() = Handle_2::<JSObject>::new()
        });
        for i in 0..32i32 {
            *keys.cast::<Handle_2<JSObject>>().offset(i as isize).m() = factory.new_js_object(
                function,
                AllocationType::Old,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            check!(
                !HeapLayout::in_young_generation_heap_object(
                    (*keys.cast::<Handle_2<JSObject>>().offset(i as isize)).deref().base
                ),
                c"!HeapLayout::InYoungGeneration(*keys[i])"
            );
            check!(
                !first_page.contains(keys.cast::<Handle_2<JSObject>>().offset(i as isize).address()),
                c"!first_page->Contains(keys[i]->address())"
            );
        }
        let weakset = DirectHandle::<JSWeakSet, Handle_2<JSWeakSet>>::from_handle(self.allocate_js_weak_set());
        for i in 0..32i32 {
            let smi = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(
                Smi::from_int(i),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            );
            let hash = Object::get_or_create_hash(
                TaggedObject::from_tagged_impl(
                    (*keys.cast::<Handle_2<JSObject>>().offset(i as isize)).deref().base.base,
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            )
            .value();
            JSWeakCollection::set(
                <DirectHandle<JSWeakCollection>>::from_direct_handle_js_weak_set(weakset),
                DirectHandle::from_handle_js_object(*keys.cast::<Handle_2<JSObject>>().offset(i as isize)),
                DirectHandle::from_direct_handle_smi(smi),
                hash,
            );
        }
        // Force compacting garbage collection. The subsequent collections are used
        // to verify that key references were actually updated.
        check_3!(V8_FLAGS.compact_on_every_full_gc, c"v8_flags.compact_on_every_full_gc");
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
        TestWithHeapInternals::invoke_major_gc(self);
        TestWithHeapInternals::invoke_major_gc(self);
        TestWithHeapInternals::invoke_major_gc(self);
    }
}

pub static WEAK_SETS_TEST_WEAK_SET_REGRESS2060B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_sets_test_weak_set_regress2060b_test_test_info() {
    *WEAK_SETS_TEST_WEAK_SET_REGRESS2060B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakSetsTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakSet_Regress2060b".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/weaksets-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_weak_sets_test(), SuiteApiResolver::<WeakSetsTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/weaksets-unittest.cc".p(), 206), SuiteApiResolver::<WeakSetsTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weaksets-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakSetsTestWeakSetRegress2060bTest>(TestFactoryImpl::<WeakSetsTestWeakSetRegress2060bTest>::new_weak_sets_test_weak_set_regress2060b_test())).0).release().cast())
    };
}

impl WeakSetsTestWeakSetRegress2060bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakSetsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WEAK_SETS_TEST_WEAK_SET_REGRESS2060B_TEST_VTABLE));
        // Test that weak set keys on an evacuation candidate which are reachable by
        // other strong paths are correctly recorded in the slots buffer.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakSetsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WeakSetsTestWeakSetRegress2060bTestVtable {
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
