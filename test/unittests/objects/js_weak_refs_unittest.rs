// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/js-weak-refs-unittest.cc

use std::ptr;
use crate::builtin::__va_list_tag;
use crate::include::v8_local_handle;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::lib::memory::{
    UniquePtrJSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test,
    UniquePtrJSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test,
    UniquePtrJSWeakRefsTestTestJSWeakRefIncrementalMarkingTest,
    UniquePtrJSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest,
    UniquePtrJSWeakRefsTestTestJSWeakRefKeepDuringJobTest, UniquePtrJSWeakRefsTestTestJSWeakRefMinorGCTest,
    UniquePtrJSWeakRefsTestTestJSWeakRefTest, UniquePtrJSWeakRefsTestTestRegisterTest,
    UniquePtrJSWeakRefsTestTestRegisterWithKeyTest, UniquePtrJSWeakRefsTestTestRemoveUnregisterTokenTest,
    UniquePtrJSWeakRefsTestTestUnregisterActiveAndClearedCellsTest,
    UniquePtrJSWeakRefsTestTestUnregisterActiveCellsTest, UniquePtrJSWeakRefsTestTestWeakCellNullify1Test,
    UniquePtrJSWeakRefsTestTestWeakCellNullify2Test, UniquePtrJSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest,
    UniquePtrJSWeakRefsTestTestWeakCellUnregisterPoppedTest, UniquePtrJSWeakRefsTestTestWeakCellUnregisterTwiceTest,
    UniquePtrJSWeakRefsTestUnregisterTokenHeapVerifierTest,
    UniquePtrJSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_ge, cmp_eq_impl_tagged_object, cmp_eq_impl_union, v8_fatal};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::vector::vector_of_2;
use crate::src::common::globals::{AllocationType, GarbageCollectionReason, GarbageCollector, NewJSObjectType};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_object_object;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerMarkingType};
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap, HeapState};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::dictionary::{NumberDictionaryBaseShape, SimpleNumberDictionary, SimpleNumberDictionaryShape};
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{HeapObject, is_weak_cell};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_weak_refs::{
    JSFinalizationRegistry, JSFinalizationRegistryFlags, JSWeakRef, RemoveUnregisterTokenMode, WeakCell,
};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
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

pub unsafe fn construct_js_finalization_registry(isolate: Ptr<Isolate>) -> DirectHandle<JSFinalizationRegistry> {
    let factory = isolate.factory();
    let finalization_registry_name =
        <DirectHandle<String>>::from_handle(factory.new_string_from_static_chars::<21>(
            Ptr::new(rt::literal(b"FinalizationRegistry\0")),
            AllocationType::Young,
        ));
    let global = direct_handle_tagged::<JSGlobalObject, _, Handle_2<JSGlobalObject>>(
        isolate.native_context().global_object(),
        isolate,
    );
    let finalization_registry_fun =
        <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_global_object(global),
                DirectHandle::from_direct_handle(finalization_registry_name),
            )
            .to_handle_checked_2(),
        ));
    let finalization_registry = cast::<JSFinalizationRegistry, JSObject, _, Handle_2<JSFinalizationRegistry>>(
        JSObject::make(
            finalization_registry_fun,
            DirectHandle::from_direct_handle_js_function(finalization_registry_fun),
            DirectHandle::from_handle(Handle_2::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
        .to_handle_checked(),
    );
    // JSObject::New filled all of the internal fields with undefined. Some of
    // them have more restrictive types, so set those now.
    finalization_registry.set_native_context(isolate.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    finalization_registry.set_cleanup(
        TaggedUnion::from_tagged(isolate.native_context().empty_function()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    finalization_registry.set_flags(JSFinalizationRegistryFlags::new(0));
    DirectHandle::from_handle(finalization_registry)
}

pub unsafe fn construct_js_weak_ref(target: DirectHandle<JSReceiver>, isolate: Ptr<Isolate>) -> Handle_2<JSWeakRef> {
    let factory = isolate.factory();
    let weak_ref_name = <DirectHandle<String>>::from_handle_internalized_string(factory.weak_ref_string());
    let global = direct_handle_tagged::<JSGlobalObject, _, Handle_2<JSGlobalObject>>(
        isolate.native_context().global_object(),
        isolate,
    );
    let weak_ref_fun = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
        Object::get_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_global_object(global),
            DirectHandle::from_direct_handle(weak_ref_name),
        )
        .to_handle_checked_2(),
    ));
    let weak_ref = cast::<JSWeakRef, JSObject, _, Handle_2<JSWeakRef>>(
        JSObject::make(
            weak_ref_fun,
            DirectHandle::from_direct_handle_js_function(weak_ref_fun),
            DirectHandle::from_handle(Handle_2::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
        .to_handle_checked(),
    );
    weak_ref.set_target(TaggedUnion::from_tagged(target.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    weak_ref
}

pub unsafe fn create_key(key_prop_value: Ptr<i8>, isolate: Ptr<Isolate>) -> DirectHandle<JSObject> {
    let factory = isolate.factory();
    let key_string = <DirectHandle<String>>::from_handle(
        factory.new_string_from_static_chars::<11>(Ptr::new(rt::literal(b"key_string\0")), AllocationType::Young),
    );
    let key = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::add_property(
        isolate,
        key,
        DirectHandle::from_direct_handle(key_string),
        DirectHandle::from_handle_string(factory.new_string_from_ascii_checked(key_prop_value, AllocationType::Young)),
        NONE,
    );
    key
}

pub unsafe fn finalization_registry_register_object(
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
    target: DirectHandle<JSObject>,
    held_value: DirectHandle<Object, Handle<Object>>,
    unregister_token: DirectHandle<Object, Handle<Object>>,
    isolate: Ptr<Isolate>,
) -> DirectHandle<WeakCell> {
    let factory = isolate.factory();
    let regfunc = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
        Object::get_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_finalization_registry(finalization_registry),
            DirectHandle::from_handle_string(
                factory.new_string_from_static_chars::<9>(Ptr::new(rt::literal(b"register\0")), AllocationType::Young),
            ),
        )
        .to_handle_checked_2(),
    ));
    let mut args: [DirectHandle<Object, Handle<Object>>; 3] =
        [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(target), held_value, unregister_token];
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(regfunc),
        DirectHandle::from_direct_handle_js_finalization_registry(finalization_registry),
        vector_of_2(args.p()).to_vector(),
    )
    .to_handle_checked_2();
    check!(
        is_weak_cell(finalization_registry.active_cells().base),
        c"IsWeakCell(finalization_registry->active_cells())"
    );
    let weak_cell = direct_handle_tagged::<WeakCell, _, Handle_2<WeakCell>>(
        cast::<WeakCell, Union<WeakCell, Undefined>, _, Tagged<WeakCell>>(finalization_registry.active_cells()),
        isolate,
    );
    weak_cell
}

pub unsafe fn finalization_registry_register(
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
    target: DirectHandle<JSObject>,
    isolate: Ptr<Isolate>,
) -> DirectHandle<WeakCell> {
    let undefined = DirectHandle::<Object, Handle<Object>>::from_direct_handle_undefined_read_only(
        direct_handle_tagged(ReadOnlyRoots::from_isolate(isolate).undefined_value(), isolate),
    );
    finalization_registry_register_object(finalization_registry, target, undefined, undefined, isolate)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeAtomicPauseScope {
    pub heap: Ptr<Heap>,
    pub tracer: Ptr<GCTracer>,
}

impl FakeAtomicPauseScope {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let mut this = Self { heap, tracer: Ptr::null() };
        this.tracer = this.heap.tracer();
        this.tracer.start_observable_pause(TimeTicks::now());
        this.tracer.start_cycle(
            GarbageCollector::MARK_COMPACTOR,
            GarbageCollectionReason::Testing,
            c"heap unittest".p(),
            GCTracerMarkingType::Atomic,
        );
        this.tracer.start_atomic_pause();
        this.heap.set_gc_state(HeapState::MARK_COMPACT);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.heap.set_gc_state(HeapState::NOT_IN_GC);
        self.tracer.stop_atomic_pause();
        self.tracer.stop_observable_pause(GarbageCollector::MARK_COMPACTOR, TimeTicks::now());
        let cpp_heap = CppHeap::from(self.heap.cpp_heap());
        cpp_heap.object_allocator().reset_linear_allocation_buffers();
        let stats_collector = cpp_heap.stats_collector();
        stats_collector.notify_marking_started(CollectionType::Major, HeapMarkingType::Atomic, IsForcedGC::NotForced);
        stats_collector.notify_marking_completed(0);
        stats_collector.notify_sweeping_completed(HeapSweepingType::Atomic);
        self.tracer.notify_full_sweeping_completed_and_stop_cycle_if_finished();
    }
}

impl rt::Destroy for FakeAtomicPauseScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut FakeAtomicPauseScope) { FakeAtomicPauseScope::destroy(&*this) }
}

pub unsafe fn nullify_weak_cell(weak_cell: DirectHandle<WeakCell>, isolate: Ptr<Isolate>) {
    let empty_func = |object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedObject| {};
    let _fake_atomic_pause_scope = rt::scoped(FakeAtomicPauseScope::new(isolate.heap_mut()));
    weak_cell.nullify_isolate(isolate, empty_func);
}

pub unsafe fn pop_cleared_cell_holdings(
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let mut may_need_key_map_shrink = false;
    let weak_cell = finalization_registry.pop_cleared_cell(isolate, may_need_key_map_shrink.p());
    weak_cell.holdings().base
}

/// Usage: verify_weak_cell_chain(isolate, list_head, n, cell1, cell2, ..., celln);
/// verifies that list_head == cell1 and cell1, cell2, ..., celln. form a list.
pub unsafe fn verify_weak_cell_chain(isolate: Ptr<Isolate>, list_head: TaggedObject, n_args: i32, va_: rt::Varargs) {
    check_ge!(n_args, 0, c"n_args >= 0");
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    if n_args == 0 {
        // Verify empty list
        check!(is_undefined_object(list_head), c"IsUndefined(list_head)");
    } else {
        let mut current = cast::<WeakCell, Object, _, Tagged<WeakCell>>(TaggedObject::with_usize(rt::va_arg::<usize>(
            args.p().cast(),
        )));
        let _cmp = cmp_eq_impl_tagged_object(current, list_head);
        rt::check!(_cmp, v8_fatal, c"current == list_head");
        check!(is_undefined(current.prev().base), c"IsUndefined(current->prev())");
        let mut i: i32 = 1;
        while i < n_args {
            let next = cast::<WeakCell, Object, _, Tagged<WeakCell>>(TaggedObject::with_usize(rt::va_arg::<usize>(
                args.p().cast(),
            )));
            let _cmp = cmp_eq_impl_union(current.next(), next);
            rt::check!(_cmp, v8_fatal, c"current->next() == next");
            let _cmp = cmp_eq_impl_union(next.prev(), current);
            rt::check!(_cmp, v8_fatal, c"next->prev() == current");
            current = next;
            i += 1;
        }
        check!(is_undefined(current.next().base), c"IsUndefined(current->next())");
    }
}

/// Like verify_weak_cell_chain but verifies the chain created with key_list_prev
/// and key_list_next instead of prev and next.
pub unsafe fn verify_weak_cell_key_chain(
    isolate: Ptr<Isolate>,
    key_map: Tagged<SimpleNumberDictionary>,
    unregister_token: TaggedObject,
    n_args: i32,
    va_: rt::Varargs,
) {
    check_ge!(n_args, 0, c"n_args >= 0");
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    let hash = Object::get_hash(unregister_token);
    let mut entry = InternalIndex::not_found();
    if !is_undefined_object(hash) {
        let key = Smi::to_int(hash) as u32;
        entry = key_map.find_entry::<Isolate, u32, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, key);
    }
    if n_args == 0 {
        // Verify empty list
        check!(entry.is_not_found(), c"entry.is_not_found()");
    } else {
        check!(entry.is_found(), c"entry.is_found()");
        let mut current = cast::<WeakCell, Object, _, Tagged<WeakCell>>(TaggedObject::with_usize(rt::va_arg::<usize>(
            args.p().cast(),
        )));
        let list_head = key_map.value_at(entry);
        let _cmp = cmp_eq_impl_tagged_object(current, list_head);
        rt::check!(_cmp, v8_fatal, c"current == list_head");
        check!(is_undefined(current.key_list_prev().base), c"IsUndefined(current->key_list_prev())");
        let mut i: i32 = 1;
        while i < n_args {
            let next = cast::<WeakCell, Object, _, Tagged<WeakCell>>(TaggedObject::with_usize(rt::va_arg::<usize>(
                args.p().cast(),
            )));
            let _cmp = cmp_eq_impl_union(current.key_list_next(), next);
            rt::check!(_cmp, v8_fatal, c"current->key_list_next() == next");
            let _cmp = cmp_eq_impl_union(next.key_list_prev(), current);
            rt::check!(_cmp, v8_fatal, c"next->key_list_prev() == current");
            current = next;
            i += 1;
        }
        check!(is_undefined(current.key_list_next().base), c"IsUndefined(current->key_list_next())");
    }
}

pub unsafe fn make_weak_ref_and_keep_during_job(isolate: Ptr<Isolate>) -> Handle_2<JSWeakRef> {
    rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
    let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let inner_weak_ref = construct_js_weak_ref(DirectHandle::from_direct_handle_js_object(js_object), isolate);
    isolate.heap_mut().keep_during_job(DirectHandle::from_direct_handle_js_object(js_object));
    inner_scope.close_and_escape(inner_weak_ref)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestRegisterTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestRegisterTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestRegisterTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // Register a weak reference and verify internal data structures.
        let weak_cell1 = finalization_registry_register(finalization_registry, js_object, isolate);
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        check!(is_undefined(weak_cell1.key_list_prev().base), c"IsUndefined(weak_cell1->key_list_prev())");
        check!(is_undefined(weak_cell1.key_list_next().base), c"IsUndefined(weak_cell1->key_list_next())");
        check!(
            is_undefined(finalization_registry.cleared_cells().base),
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
        // No key was used during registration, key-based map stays uninitialized.
        check!(is_undefined_object(finalization_registry.key_map()), c"IsUndefined(finalization_registry->key_map())");
        // Register another weak reference and verify internal data structures.
        let weak_cell2 = finalization_registry_register(finalization_registry, js_object, isolate);
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())
            ),
        );
        check!(is_undefined(weak_cell2.key_list_prev().base), c"IsUndefined(weak_cell2->key_list_prev())");
        check!(is_undefined(weak_cell2.key_list_next().base), c"IsUndefined(weak_cell2->key_list_next())");
        check!(
            is_undefined(finalization_registry.cleared_cells().base),
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
        check!(is_undefined_object(finalization_registry.key_map()), c"IsUndefined(finalization_registry->key_map())");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestRegister".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    251,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(),
                251,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(),
                251,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestRegisterTest>(
                    TestFactoryImpl::<JSWeakRefsTestTestRegisterTest>::new_js_weak_refs_test_test_register_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JSWeakRefsTestTestRegisterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_REGISTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestRegisterTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestRegisterTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestRegisterTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestRegisterTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestRegisterTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestRegisterTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestRegisterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_REGISTER_TEST_VTABLE: rt::Const<(rt::VTable<JSWeakRefsTestTestRegisterTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSWeakRefsTestTestRegisterTestVtable {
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
pub struct JSWeakRefsTestTestRegisterWithKeyTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestRegisterWithKeyTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestRegisterWithKeyTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".p(), isolate);
        let token2 = create_key(c"token2".p(), isolate);
        let undefined = DirectHandle::<Object, Handle<Object>>::from_direct_handle_undefined_read_only(
            direct_handle_tagged(ReadOnlyRoots::from_isolate(isolate).undefined_value(), isolate),
        );
        // Register a weak reference with a key and verify internal data structures.
        let weak_cell1 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token2.deref().base.base),
            0,
            rt::va!(),
        );
        // Register another weak reference with a different key and verify internal
        // data structures.
        let weak_cell2 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token2),
            isolate,
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token2.deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell2.deref())),
        );
        // Register another weak reference with token1 and verify internal data
        // structures.
        let weak_cell3 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell3.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())
            ),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token2.deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell2.deref())),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_REGISTER_WITH_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_register_with_key_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_REGISTER_WITH_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestRegisterWithKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 286)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 286), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 286), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestRegisterWithKeyTest>(TestFactoryImpl::<JSWeakRefsTestTestRegisterWithKeyTest>::new_js_weak_refs_test_test_register_with_key_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestRegisterWithKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_REGISTER_WITH_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestRegisterWithKeyTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestRegisterWithKeyTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestRegisterWithKeyTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestRegisterWithKeyTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestRegisterWithKeyTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestRegisterWithKeyTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestRegisterWithKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_REGISTER_WITH_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestRegisterWithKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestRegisterWithKeyTestVtable {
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
pub struct JSWeakRefsTestTestWeakCellNullify1Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestWeakCellNullify1Test, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestWeakCellNullify1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weak_cell1 = finalization_registry_register(finalization_registry, js_object, isolate);
        let weak_cell2 = finalization_registry_register(finalization_registry, js_object, isolate);
        // Nullify the first WeakCell and verify internal data structures.
        nullify_weak_cell(weak_cell1, isolate);
        let _cmp = cmp_eq_impl_union(finalization_registry.active_cells(), weak_cell2.deref());
        rt::check!(_cmp, v8_fatal, c"finalization_registry->active_cells() == *weak_cell2");
        check!(is_undefined(weak_cell2.prev().base), c"IsUndefined(weak_cell2->prev())");
        check!(is_undefined(weak_cell2.next().base), c"IsUndefined(weak_cell2->next())");
        let _cmp = cmp_eq_impl_union(finalization_registry.cleared_cells(), weak_cell1.deref());
        rt::check!(_cmp, v8_fatal, c"finalization_registry->cleared_cells() == *weak_cell1");
        check!(is_undefined(weak_cell1.prev().base), c"IsUndefined(weak_cell1->prev())");
        check!(is_undefined(weak_cell1.next().base), c"IsUndefined(weak_cell1->next())");
        // Nullify the second WeakCell and verify internal data structures.
        nullify_weak_cell(weak_cell2, isolate);
        check!(
            is_undefined(finalization_registry.active_cells().base),
            c"IsUndefined(finalization_registry->active_cells())"
        );
        let _cmp = cmp_eq_impl_union(finalization_registry.cleared_cells(), weak_cell2.deref());
        rt::check!(_cmp, v8_fatal, c"finalization_registry->cleared_cells() == *weak_cell2");
        let _cmp = cmp_eq_impl_union(weak_cell2.next(), weak_cell1.deref());
        rt::check!(_cmp, v8_fatal, c"weak_cell2->next() == *weak_cell1");
        check!(is_undefined(weak_cell2.prev().base), c"IsUndefined(weak_cell2->prev())");
        let _cmp = cmp_eq_impl_union(weak_cell1.prev(), weak_cell2.deref());
        rt::check!(_cmp, v8_fatal, c"weak_cell1->prev() == *weak_cell2");
        check!(is_undefined(weak_cell1.next().base), c"IsUndefined(weak_cell1->next())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_nullify1_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestWeakCellNullify1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 336)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 336), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 336), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestWeakCellNullify1Test>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellNullify1Test>::new_js_weak_refs_test_test_weak_cell_nullify1_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestWeakCellNullify1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellNullify1TestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify1Test),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify1Test),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify1Test),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify1Test),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify1Test),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestWeakCellNullify1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestWeakCellNullify1TestVtable {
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
pub struct JSWeakRefsTestTestWeakCellNullify2Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestWeakCellNullify2Test, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestWeakCellNullify2Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weak_cell1 = finalization_registry_register(finalization_registry, js_object, isolate);
        let weak_cell2 = finalization_registry_register(finalization_registry, js_object, isolate);
        // Like TestWeakCellNullify1 but nullify the WeakCells in opposite order.
        nullify_weak_cell(weak_cell2, isolate);
        let _cmp = cmp_eq_impl_union(finalization_registry.active_cells(), weak_cell1.deref());
        rt::check!(_cmp, v8_fatal, c"finalization_registry->active_cells() == *weak_cell1");
        check!(is_undefined(weak_cell1.prev().base), c"IsUndefined(weak_cell1->prev())");
        check!(is_undefined(weak_cell1.next().base), c"IsUndefined(weak_cell1->next())");
        let _cmp = cmp_eq_impl_union(finalization_registry.cleared_cells(), weak_cell2.deref());
        rt::check!(_cmp, v8_fatal, c"finalization_registry->cleared_cells() == *weak_cell2");
        check!(is_undefined(weak_cell2.prev().base), c"IsUndefined(weak_cell2->prev())");
        check!(is_undefined(weak_cell2.next().base), c"IsUndefined(weak_cell2->next())");
        nullify_weak_cell(weak_cell1, isolate);
        check!(
            is_undefined(finalization_registry.active_cells().base),
            c"IsUndefined(finalization_registry->active_cells())"
        );
        let _cmp = cmp_eq_impl_union(finalization_registry.cleared_cells(), weak_cell1.deref());
        rt::check!(_cmp, v8_fatal, c"finalization_registry->cleared_cells() == *weak_cell1");
        let _cmp = cmp_eq_impl_union(weak_cell1.next(), weak_cell2.deref());
        rt::check!(_cmp, v8_fatal, c"weak_cell1->next() == *weak_cell2");
        check!(is_undefined(weak_cell1.prev().base), c"IsUndefined(weak_cell1->prev())");
        let _cmp = cmp_eq_impl_union(weak_cell2.prev(), weak_cell1.deref());
        rt::check!(_cmp, v8_fatal, c"weak_cell2->prev() == *weak_cell1");
        check!(is_undefined(weak_cell2.next().base), c"IsUndefined(weak_cell2->next())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_nullify2_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestWeakCellNullify2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 369)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 369), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 369), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestWeakCellNullify2Test>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellNullify2Test>::new_js_weak_refs_test_test_weak_cell_nullify2_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestWeakCellNullify2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellNullify2TestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify2Test),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify2Test),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify2Test),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify2Test),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify2Test),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestWeakCellNullify2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY2_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestWeakCellNullify2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestWeakCellNullify2TestVtable {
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
pub struct JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let factory = isolate.factory();
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let undefined = DirectHandle::<Object, Handle<Object>>::from_direct_handle_undefined_read_only(
            direct_handle_tagged(ReadOnlyRoots::from_isolate(isolate).undefined_value(), isolate),
        );
        let holdings1 = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            factory.new_string_from_ascii_checked(c"holdings1".p(), AllocationType::Young),
        );
        let weak_cell1 =
            finalization_registry_register_object(finalization_registry, js_object, holdings1, undefined, isolate);
        let holdings2 = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            factory.new_string_from_ascii_checked(c"holdings2".p(), AllocationType::Young),
        );
        let weak_cell2 =
            finalization_registry_register_object(finalization_registry, js_object, holdings2, undefined, isolate);
        let holdings3 = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            factory.new_string_from_ascii_checked(c"holdings3".p(), AllocationType::Young),
        );
        let weak_cell3 =
            finalization_registry_register_object(finalization_registry, js_object, holdings3, undefined, isolate);
        nullify_weak_cell(weak_cell2, isolate);
        nullify_weak_cell(weak_cell3, isolate);
        check!(finalization_registry.needs_cleanup(), c"finalization_registry->NeedsCleanup()");
        let cleared1 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_lhs_object_object(cleared1, holdings3.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared1 == *holdings3");
        check!(is_undefined(weak_cell3.prev().base), c"IsUndefined(weak_cell3->prev())");
        check!(is_undefined(weak_cell3.next().base), c"IsUndefined(weak_cell3->next())");
        check!(finalization_registry.needs_cleanup(), c"finalization_registry->NeedsCleanup()");
        let cleared2 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_lhs_object_object(cleared2, holdings2.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared2 == *holdings2");
        check!(is_undefined(weak_cell2.prev().base), c"IsUndefined(weak_cell2->prev())");
        check!(is_undefined(weak_cell2.next().base), c"IsUndefined(weak_cell2->next())");
        check!(!finalization_registry.needs_cleanup(), c"!finalization_registry->NeedsCleanup()");
        nullify_weak_cell(weak_cell1, isolate);
        check!(finalization_registry.needs_cleanup(), c"finalization_registry->NeedsCleanup()");
        let cleared3 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_lhs_object_object(cleared3, holdings1.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared3 == *holdings1");
        check!(is_undefined(weak_cell1.prev().base), c"IsUndefined(weak_cell1->prev())");
        check!(is_undefined(weak_cell1.next().base), c"IsUndefined(weak_cell1->next())");
        check!(!finalization_registry.needs_cleanup(), c"!finalization_registry->NeedsCleanup()");
        check!(
            is_undefined(finalization_registry.active_cells().base),
            c"IsUndefined(finalization_registry->active_cells())"
        );
        check!(
            is_undefined(finalization_registry.cleared_cells().base),
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS1_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_finalization_registry_pop_cleared_cell_holdings1_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestJSFinalizationRegistryPopClearedCellHoldings1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 401)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 401), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 401), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test>(TestFactoryImpl::<JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test>::new_js_weak_refs_test_test_js_finalization_registry_pop_cleared_cell_holdings1_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS1_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1TestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test),
    pub setup: unsafe fn(
        *mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1TestVtable {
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
pub struct JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test {
    pub unsafe fn test_body(&self) {
        // Test that when all WeakCells for a key are popped, the key is removed from
        // the key map.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let factory = isolate.factory();
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".p(), isolate);
        let holdings1 = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            factory.new_string_from_ascii_checked(c"holdings1".p(), AllocationType::Young),
        );
        let weak_cell1 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            holdings1,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let holdings2 = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            factory.new_string_from_ascii_checked(c"holdings2".p(), AllocationType::Young),
        );
        let weak_cell2 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            holdings2,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        nullify_weak_cell(weak_cell1, isolate);
        nullify_weak_cell(weak_cell2, isolate);
        // Nullifying doesn't affect the key chains (just moves WeakCells from
        // active_cells to cleared_cells).
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())
            ),
        );
        let cleared1 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_lhs_object_object(cleared1, holdings2.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared1 == *holdings2");
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        let cleared2 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_lhs_object_object(cleared2, holdings1.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared2 == *holdings1");
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_finalization_registry_pop_cleared_cell_holdings2_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestJSFinalizationRegistryPopClearedCellHoldings2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 459)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 459), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 459), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test>(TestFactoryImpl::<JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test>::new_js_weak_refs_test_test_js_finalization_registry_pop_cleared_cell_holdings2_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS2_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2TestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test),
    pub setup: unsafe fn(
        *mut JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS2_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2TestVtable {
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
pub struct JSWeakRefsTestTestUnregisterActiveCellsTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestUnregisterActiveCellsTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestUnregisterActiveCellsTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".p(), isolate);
        let token2 = create_key(c"token2".p(), isolate);
        let undefined = DirectHandle::<Object, Handle<Object>>::from_direct_handle_undefined_read_only(
            direct_handle_tagged(ReadOnlyRoots::from_isolate(isolate).undefined_value(), isolate),
        );
        let weak_cell1a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell1b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell2a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token2),
            isolate,
        );
        let weak_cell2b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token2),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            4,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            0,
            rt::va!(),
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token2.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())
            ),
        );
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token2.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())
            ),
        );
        // Both weak_cell1a and weak_cell1b removed from active_cells.
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_CELLS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_unregister_active_cells_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_CELLS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestUnregisterActiveCells".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 514)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 514), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 514), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestUnregisterActiveCellsTest>(TestFactoryImpl::<JSWeakRefsTestTestUnregisterActiveCellsTest>::new_js_weak_refs_test_test_unregister_active_cells_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestUnregisterActiveCellsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_CELLS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestUnregisterActiveCellsTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveCellsTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveCellsTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveCellsTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveCellsTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveCellsTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveCellsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_CELLS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestUnregisterActiveCellsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestUnregisterActiveCellsTestVtable {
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
pub struct JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".p(), isolate);
        let token2 = create_key(c"token2".p(), isolate);
        let undefined = DirectHandle::<Object, Handle<Object>>::from_direct_handle_undefined_read_only(
            direct_handle_tagged(ReadOnlyRoots::from_isolate(isolate).undefined_value(), isolate),
        );
        let weak_cell1a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell1b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell2a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token2),
            isolate,
        );
        let weak_cell2b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token2),
            isolate,
        );
        nullify_weak_cell(weak_cell2a, isolate);
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            3,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())),
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token2.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())
            ),
        );
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::from_direct_handle_js_object(token2),
            isolate,
        );
        // Both weak_cell2a and weak_cell2b removed.
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            0,
            rt::va!(),
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token2.deref().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_AND_CLEARED_CELLS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_unregister_active_and_cleared_cells_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_AND_CLEARED_CELLS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestUnregisterActiveAndClearedCells".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 564)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 564), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 564), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestUnregisterActiveAndClearedCellsTest>(TestFactoryImpl::<JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest>::new_js_weak_refs_test_test_unregister_active_and_cleared_cells_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_AND_CLEARED_CELLS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestUnregisterActiveAndClearedCellsTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest),
    pub setup:
        unsafe fn(*mut JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_AND_CLEARED_CELLS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestUnregisterActiveAndClearedCellsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestUnregisterActiveAndClearedCellsTestVtable {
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
pub struct JSWeakRefsTestTestWeakCellUnregisterTwiceTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestWeakCellUnregisterTwiceTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestWeakCellUnregisterTwiceTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".p(), isolate);
        let undefined = DirectHandle::<Object, Handle<Object>>::from_direct_handle_undefined_read_only(
            direct_handle_tagged(ReadOnlyRoots::from_isolate(isolate).undefined_value(), isolate),
        );
        let weak_cell1 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            0,
            rt::va!(),
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            0,
            rt::va!(),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            0,
            rt::va!(),
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            0,
            rt::va!(),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            0,
            rt::va!(),
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_TWICE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_unregister_twice_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_TWICE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestWeakCellUnregisterTwice".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 618)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 618), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 618), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestWeakCellUnregisterTwiceTest>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellUnregisterTwiceTest>::new_js_weak_refs_test_test_weak_cell_unregister_twice_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestWeakCellUnregisterTwiceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_TWICE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellUnregisterTwiceTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterTwiceTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterTwiceTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterTwiceTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterTwiceTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterTwiceTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterTwiceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_TWICE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestWeakCellUnregisterTwiceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestWeakCellUnregisterTwiceTestVtable {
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
pub struct JSWeakRefsTestTestWeakCellUnregisterPoppedTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestWeakCellUnregisterPoppedTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestWeakCellUnregisterPoppedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let factory = isolate.factory();
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".p(), isolate);
        let holdings1 = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            factory.new_string_from_ascii_checked(c"holdings1".p(), AllocationType::Young),
        );
        let weak_cell1 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            holdings1,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        nullify_weak_cell(weak_cell1, isolate);
        check!(finalization_registry.needs_cleanup(), c"finalization_registry->NeedsCleanup()");
        let cleared1 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_lhs_object_object(cleared1, holdings1.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared1 == *holdings1");
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            0,
            rt::va!(),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            0,
            rt::va!(),
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            0,
            rt::va!(),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            0,
            rt::va!(),
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_POPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_unregister_popped_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_POPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestWeakCellUnregisterPopped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 663)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 663), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 663), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestWeakCellUnregisterPoppedTest>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellUnregisterPoppedTest>::new_js_weak_refs_test_test_weak_cell_unregister_popped_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestWeakCellUnregisterPoppedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_POPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellUnregisterPoppedTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterPoppedTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterPoppedTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterPoppedTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterPoppedTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterPoppedTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterPoppedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_POPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestWeakCellUnregisterPoppedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestWeakCellUnregisterPoppedTestVtable {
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
pub struct JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let token1 = create_key(c"token1".p(), isolate);
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_NONEXISTENT_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_unregister_nonexistent_key_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_NONEXISTENT_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestWeakCellUnregisterNonexistentKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 704)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 704), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 704), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest>::new_js_weak_refs_test_test_weak_cell_unregister_nonexistent_key_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_NONEXISTENT_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest),
    pub setup:
        unsafe fn(*mut JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_NONEXISTENT_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTestVtable {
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
pub struct JSWeakRefsTestTestJSWeakRefTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestJSWeakRefTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestJSWeakRefTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref: Handle_2<JSWeakRef> = {
            rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
            let js_object = isolate.factory().new_js_object(
                DirectHandle::from_handle(isolate.object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the keep_during_job set.
            let inner_weak_ref = construct_js_weak_ref(DirectHandle::from_handle_js_object(js_object), isolate);
            TestWithHeapInternals::invoke_major_gc(self);
            check!(!is_undefined(inner_weak_ref.target().base), c"!IsUndefined(inner_weak_ref->target())");
            inner_scope.close_and_escape(inner_weak_ref)
        };
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_major_gc(self);
        check!(is_undefined(weak_ref.target().base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestJSWeakRef".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    714,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(),
                714,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(),
                714,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestJSWeakRefTest>(
                    TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefTest>::new_js_weak_refs_test_test_js_weak_ref_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JSWeakRefsTestTestJSWeakRefTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestJSWeakRefTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefTestVtable {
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
pub struct JSWeakRefsTestTestJSWeakRefMinorGCTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestJSWeakRefMinorGCTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestJSWeakRefMinorGCTest {
    pub unsafe fn test_body(&self) {
        // This test assumes objects reside in the young generation, so that minor GCs
        // can handle them. If scavenger chaos mode is enabled, object may randomly
        // move to the old generation, which will make the test fail.
        if FlagValues::SINGLE_GENERATION.to_value()
            || !V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.to_value()
            || V8_FLAGS.scavenger_chaos_mode.to_value()
        {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref: Handle_2<JSWeakRef> = {
            rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
            let js_object = isolate.factory().new_js_object(
                DirectHandle::from_handle(isolate.object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the keep_during_job set.
            let inner_weak_ref = construct_js_weak_ref(DirectHandle::from_handle_js_object(js_object), isolate);
            TestWithHeapInternals::invoke_minor_gc(self);
            check!(!is_undefined(inner_weak_ref.target().base), c"!IsUndefined(inner_weak_ref->target())");
            inner_scope.close_and_escape(inner_weak_ref)
        };
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_minor_gc(self);
        check!(is_undefined(weak_ref.target().base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_MINOR_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_minor_gc_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_MINOR_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestJSWeakRefMinorGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 741)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 741), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 741), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestJSWeakRefMinorGCTest>(TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefMinorGCTest>::new_js_weak_refs_test_test_js_weak_ref_minor_gc_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestJSWeakRefMinorGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_MINOR_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefMinorGCTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefMinorGCTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefMinorGCTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefMinorGCTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefMinorGCTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefMinorGCTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefMinorGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_MINOR_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestJSWeakRefMinorGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefMinorGCTestVtable {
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
pub struct JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref: Handle_2<JSWeakRef> = {
            rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
            let js_object = isolate.factory().new_js_object(
                DirectHandle::from_handle(isolate.object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the keep_during_job set.
            let inner_weak_ref = construct_js_weak_ref(DirectHandle::from_handle_js_object(js_object), isolate);
            TestWithHeapInternals::simulate_incremental_marking(self, true);
            TestWithHeapInternals::invoke_major_gc(self);
            check!(!is_undefined(inner_weak_ref.target().base), c"!IsUndefined(inner_weak_ref->target())");
            inner_scope.close_and_escape(inner_weak_ref)
        };
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        TestWithHeapInternals::invoke_major_gc(self);
        check!(is_undefined(weak_ref.target().base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_INCREMENTAL_MARKING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_incremental_marking_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_INCREMENTAL_MARKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestJSWeakRefIncrementalMarking".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 778)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 778), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 778), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestJSWeakRefIncrementalMarkingTest>(TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest>::new_js_weak_refs_test_test_js_weak_ref_incremental_marking_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_INCREMENTAL_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefIncrementalMarkingTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_INCREMENTAL_MARKING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestJSWeakRefIncrementalMarkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefIncrementalMarkingTestVtable {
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
pub struct JSWeakRefsTestTestJSWeakRefKeepDuringJobTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestJSWeakRefKeepDuringJobTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestJSWeakRefKeepDuringJobTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let mut weak_ref = make_weak_ref_and_keep_during_job(isolate);
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_major_gc(self);
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        // Clears the keep_during_job set.
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .clear_kept_objects();
        TestWithHeapInternals::invoke_major_gc(self);
        check!(is_undefined(weak_ref.target().base), c"IsUndefined(weak_ref->target())");
        weak_ref = make_weak_ref_and_keep_during_job(isolate);
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_major_gc(self);
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        // clear_kept_objects should be called by PerformMicrotasksCheckpoint.
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .perform_microtask_checkpoint();
        TestWithHeapInternals::invoke_major_gc(self);
        check!(is_undefined(weak_ref.target().base), c"IsUndefined(weak_ref->target())");
        weak_ref = make_weak_ref_and_keep_during_job(isolate);
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_major_gc(self);
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        // clear_kept_objects should be called by MicrotasksScope::perform_checkpoint.
        MicrotasksScope::perform_checkpoint(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
        TestWithHeapInternals::invoke_major_gc(self);
        check!(is_undefined(weak_ref.target().base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_keep_during_job_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestJSWeakRefKeepDuringJob".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 812)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 812), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 812), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestJSWeakRefKeepDuringJobTest>(TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefKeepDuringJobTest>::new_js_weak_refs_test_test_js_weak_ref_keep_during_job_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestJSWeakRefKeepDuringJobTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefKeepDuringJobTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestJSWeakRefKeepDuringJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefKeepDuringJobTestVtable {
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
pub struct JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref = make_weak_ref_and_keep_during_job(isolate);
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        TestWithHeapInternals::invoke_major_gc(self);
        check!(!is_undefined(weak_ref.target().base), c"!IsUndefined(weak_ref->target())");
        // Clears the keep_during_job set.
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .clear_kept_objects();
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        TestWithHeapInternals::invoke_major_gc(self);
        check!(is_undefined(weak_ref.target().base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_INCREMENTAL_MARKING_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_keep_during_job_incremental_marking_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_INCREMENTAL_MARKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestJSWeakRefKeepDuringJobIncrementalMarking".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 848)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 848), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 848), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest>(TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest>::new_js_weak_refs_test_test_js_weak_ref_keep_during_job_incremental_marking_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_INCREMENTAL_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest),
    pub setup: unsafe fn(
        *mut JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_INCREMENTAL_MARKING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTestVtable {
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
pub struct JSWeakRefsTestTestRemoveUnregisterTokenTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestTestRemoveUnregisterTokenTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestTestRemoveUnregisterTokenTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".p(), isolate);
        let token2 = create_key(c"token2".p(), isolate);
        let undefined = <DirectHandle<HeapObject>>::from_direct_handle_undefined_read_only(direct_handle_tagged(
            ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            isolate,
        ));
        let weak_cell1a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(undefined),
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell1b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(undefined),
            DirectHandle::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell2a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(undefined),
            DirectHandle::from_direct_handle_js_object(token2),
            isolate,
        );
        let weak_cell2b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(undefined),
            DirectHandle::from_direct_handle_js_object(token2),
            isolate,
        );
        nullify_weak_cell(weak_cell2a, isolate);
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            3,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())),
        );
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token2.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())
            ),
        );
        finalization_registry.remove_unregister_token(
            cast::<JSReceiver, JSObject, _, Tagged<JSReceiver>>(token2.deref()).base,
            isolate,
            RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry,
            |_: TaggedHeapObject, _: CompressedObjectSlot, _: TaggedObject| {},
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Both weak_cell2a and weak_cell2b remain on the weak cell chains.
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.active_cells().base.base),
            3,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(finalization_registry.cleared_cells().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())),
        );
        // But both weak_cell2a and weak_cell2b are removed from the key chain.
        let key_map =
            cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(finalization_registry.key_map());
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token2.deref().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_REMOVE_UNREGISTER_TOKEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_remove_unregister_token_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_REMOVE_UNREGISTER_TOKEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestRemoveUnregisterToken".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 874)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 874), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 874), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestTestRemoveUnregisterTokenTest>(TestFactoryImpl::<JSWeakRefsTestTestRemoveUnregisterTokenTest>::new_js_weak_refs_test_test_remove_unregister_token_test())).0).release().cast())
    };
}

impl JSWeakRefsTestTestRemoveUnregisterTokenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_TEST_REMOVE_UNREGISTER_TOKEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestRemoveUnregisterTokenTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestTestRemoveUnregisterTokenTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestTestRemoveUnregisterTokenTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestTestRemoveUnregisterTokenTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestTestRemoveUnregisterTokenTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestTestRemoveUnregisterTokenTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestTestRemoveUnregisterTokenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_TEST_REMOVE_UNREGISTER_TOKEN_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestTestRemoveUnregisterTokenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestTestRemoveUnregisterTokenTestVtable {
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
pub struct JSWeakRefsTestUnregisterTokenHeapVerifierTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestUnregisterTokenHeapVerifierTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestUnregisterTokenHeapVerifierTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let _outer_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        {
            // Make a new FinalizationRegistry and register two objects with the same
            // unregister token that's unreachable after the IIFE returns.
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixinWithCppHeap::run_js_object(self, c"var token = {}; var registry = new FinalizationRegistry(function ()  {}); (function () {   let o1 = {};   let o2 = {};   registry.register(o1, {}, token);   registry.register(o2, {}, token); })();".p());
        }
        // GC so the WeakCell corresponding to o is moved from the active_cells to
        // cleared_cells.
        TestWithHeapInternals::invoke_major_gc(self);
        TestWithHeapInternals::invoke_major_gc(self);
        {
            // Override the unregister token to make the original object collectible.
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixinWithCppHeap::run_js_object(self, c"token = 0;".p());
        }
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        // Pump message loop to run the finalizer task, then the incremental marking
        // task. The finalizer task will pop the WeakCell from the cleared list. This
        // should make the unregister_token slot undefined. That slot is iterated as a
        // custom weak pointer, so if it is not made undefined, the verifier as part
        // of the incremental marking task will crash.
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::empty_message_queues(self);
    }
}

pub static JS_WEAK_REFS_TEST_UNREGISTER_TOKEN_HEAP_VERIFIER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_unregister_token_heap_verifier_test_test_info() {
    *JS_WEAK_REFS_TEST_UNREGISTER_TOKEN_HEAP_VERIFIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnregisterTokenHeapVerifier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 934)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 934), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 934), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestUnregisterTokenHeapVerifierTest>(TestFactoryImpl::<JSWeakRefsTestUnregisterTokenHeapVerifierTest>::new_js_weak_refs_test_unregister_token_heap_verifier_test())).0).release().cast())
    };
}

impl JSWeakRefsTestUnregisterTokenHeapVerifierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_UNREGISTER_TOKEN_HEAP_VERIFIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestUnregisterTokenHeapVerifierTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestUnregisterTokenHeapVerifierTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestUnregisterTokenHeapVerifierTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestUnregisterTokenHeapVerifierTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestUnregisterTokenHeapVerifierTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestUnregisterTokenHeapVerifierTest),
    pub setup: unsafe fn(*mut JSWeakRefsTestUnregisterTokenHeapVerifierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_UNREGISTER_TOKEN_HEAP_VERIFIER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestUnregisterTokenHeapVerifierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestUnregisterTokenHeapVerifierTestVtable {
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
pub struct JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest, base: TestWithHeapInternalsAndContext);

impl JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let _outer_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        {
            // Make a new FinalizationRegistry and register an object with a token.
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixinWithCppHeap::run_js_object(self, c"var token = {}; var registry = new FinalizationRegistry(function () {}); registry.register({}, undefined, token);".p());
        }
        // Start incremental marking to activate the marking barrier.
        TestWithHeapInternals::simulate_incremental_marking(self, false);
        {
            // Make a WeakCell list with length >1, then unregister with the token to
            // the WeakCell from the registry. The linked list manipulation keeps the
            // unregistered WeakCell alive (i.e. not put into cleared_cells) due to the
            // marking barrier from incremental marking. Then make the original token
            // collectible.
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixinWithCppHeap::run_js_object(
                self,
                c"registry.register({}); registry.unregister(token); token = 0;".p(),
            );
        }
        // Trigger GC.
        TestWithHeapInternals::invoke_major_gc(self);
        TestWithHeapInternals::invoke_major_gc(self);
        // Pump message loop to run the finalizer task, then the incremental marking
        // task. The verifier will verify that live WeakCells don't point to dead
        // unregister tokens.
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::empty_message_queues(self);
    }
}

pub static JS_WEAK_REFS_TEST_UNREGISTERED_AND_UNCLEARED_CELL_HEAP_VERIFIER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_unregistered_and_uncleared_cell_heap_verifier_test_test_info() {
    *JS_WEAK_REFS_TEST_UNREGISTERED_AND_UNCLEARED_CELL_HEAP_VERIFIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSWeakRefsTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnregisteredAndUnclearedCellHeapVerifier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 981)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 981), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".p(), 981), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest>(TestFactoryImpl::<JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest>::new_js_weak_refs_test_unregistered_and_uncleared_cell_heap_verifier_test())).0).release().cast())
    };
}

impl JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_WEAK_REFS_TEST_UNREGISTERED_AND_UNCLEARED_CELL_HEAP_VERIFIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTestVtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest),
    pub delete: unsafe fn(*mut JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest),
    pub set_up: unsafe fn(*mut JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest),
    pub tear_down: unsafe fn(*mut JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest),
    pub test_body: unsafe fn(*mut JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest),
    pub setup: unsafe fn(
        *mut JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_WEAK_REFS_TEST_UNREGISTERED_AND_UNCLEARED_CELL_HEAP_VERIFIER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTestVtable {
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
