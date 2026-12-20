// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/js-weak-refs-unittest.cc

use crate::builtin::__va_list_tag;
use crate::include::{v8_isolate, v8_local_handle};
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
use crate::src::base::logging::{check, check_ge, cmp_eq_impl_tagged_object_2, cmp_eq_impl_union, v8_fatal};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::vector::vector_of_array_ref;
use crate::src::common::globals::{AllocationType, GarbageCollectionReason, GarbageCollector, NewJSObjectType};
use crate::src::copies::base::logging::cmp_eq_impl_object_object;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerMarkingType};
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap, HeapState};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dictionary::{
    Dictionary, NumberDictionaryBaseShape, SimpleNumberDictionary, SimpleNumberDictionaryShape,
};
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{HeapObject, is_weak_cell};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_weak_refs::{
    JSFinalizationRegistry, JSFinalizationRegistryFlags, JSWeakRef, RemoveUnregisterTokenMode, WeakCell,
};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedUnion};
use crate::src::objects::union::{JSAny, JSCallable, Union, Union3};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn construct_js_finalization_registry(isolate: *mut Isolate) -> DirectHandle<JSFinalizationRegistry> {
    let factory = Isolate::factory(isolate);
    let finalization_registry_name = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<21>(
        factory,
        rt::literal(b"FinalizationRegistry\0"),
        AllocationType::Young,
    ));
    let global = direct_handle_tagged::<Tagged<JSGlobalObject>, JSGlobalObject>(
        NativeContext::global_object(Isolate::native_context(isolate).arrow().arrow()),
        isolate,
    );
    let finalization_registry_fun =
        DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Object::get_property_isolate(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_global_object(global),
                DirectHandle::<Name>::from_direct_handle(finalization_registry_name),
            )
            .to_handle_checked(),
        ));
    let finalization_registry =
        cast::<Handle<JSObject>, Handle<JSFinalizationRegistry>, JSFinalizationRegistry, JSObject>(
            JSObject::make(
                finalization_registry_fun,
                DirectHandle::<JSReceiver>::from_direct_handle_js_function(finalization_registry_fun),
                DirectHandle::<AllocationSite>::from_handle(Handle::<AllocationSite>::null()),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )
            .to_handle_checked(),
        );
    // JSObject::New filled all of the internal fields with undefined. Some of
    // them have more restrictive types, so set those now.
    JSFinalizationRegistry::set_native_context(
        finalization_registry.arrow().arrow(),
        Isolate::native_context(isolate).deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    JSFinalizationRegistry::set_cleanup(
        finalization_registry.arrow().arrow(),
        <TaggedUnion<JSCallable>>::from_tagged::<JSFunction>(Context::empty_function(
            Isolate::native_context(isolate).arrow().arrow() as *const Context,
        )),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    JSFinalizationRegistry::set_flags(finalization_registry.arrow().arrow(), JSFinalizationRegistryFlags::new(0));
    DirectHandle::from_handle(finalization_registry)
}

pub unsafe fn construct_js_weak_ref(target: DirectHandle<JSReceiver>, isolate: *mut Isolate) -> Handle<JSWeakRef> {
    let factory = Isolate::factory(isolate);
    let weak_ref_name = DirectHandle::<String>::from_handle_internalized_string(
        FactoryBase::<Factory>::weak_ref_string::<Isolate>(factory as *mut FactoryBase<Factory>),
    );
    let global = direct_handle_tagged::<Tagged<JSGlobalObject>, JSGlobalObject>(
        NativeContext::global_object(Isolate::native_context(isolate).arrow().arrow()),
        isolate,
    );
    let weak_ref_fun =
        DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Object::get_property_isolate(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_global_object(global),
                DirectHandle::<Name>::from_direct_handle(weak_ref_name),
            )
            .to_handle_checked(),
        ));
    let weak_ref = cast::<Handle<JSObject>, Handle<JSWeakRef>, JSWeakRef, JSObject>(
        JSObject::make(
            weak_ref_fun,
            DirectHandle::<JSReceiver>::from_direct_handle_js_function(weak_ref_fun),
            DirectHandle::<AllocationSite>::from_handle(Handle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
        .to_handle_checked(),
    );
    JSWeakRef::set_target(
        weak_ref.arrow().arrow(),
        <TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>>::from_tagged::<JSReceiver>(target.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    weak_ref
}

pub unsafe fn create_key(key_prop_value: *const i8, isolate: *mut Isolate) -> DirectHandle<JSObject> {
    let factory = Isolate::factory(isolate);
    let key_string = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<11>(
        factory,
        rt::literal(b"key_string\0"),
        AllocationType::Young,
    ));
    let key = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::add_property(
        isolate,
        key,
        DirectHandle::<Name>::from_direct_handle(key_string),
        DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            key_prop_value,
            AllocationType::Young,
        )),
        NONE,
    );
    key
}

pub unsafe fn finalization_registry_register_object(
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
    target: DirectHandle<JSObject>,
    held_value: DirectHandle<Object>,
    unregister_token: DirectHandle<Object>,
    isolate: *mut Isolate,
) -> DirectHandle<WeakCell> {
    let factory = Isolate::factory(isolate);
    let regfunc =
        DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Object::get_property_isolate(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_finalization_registry(finalization_registry),
                DirectHandle::<Name>::from_handle_string(Factory::new_string_from_static_chars::<9>(
                    factory,
                    rt::literal(b"register\0"),
                    AllocationType::Young,
                )),
            )
            .to_handle_checked(),
        ));
    let mut args: [DirectHandle<Object>; 3] =
        [DirectHandle::<Object>::from_direct_handle_js_object(target), held_value, unregister_token];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(regfunc),
        DirectHandle::<Object>::from_direct_handle_js_finalization_registry(finalization_registry),
        vector_of_array_ref::<DirectHandle<Object>, 3>(&raw mut args).to_object_direct_handle_vector(),
    )
    .to_handle_checked();
    check!(
        is_weak_cell(JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base),
        c"IsWeakCell(finalization_registry->active_cells())"
    );
    let weak_cell = direct_handle_tagged::<Tagged<WeakCell>, WeakCell>(
        cast::<TaggedUnion<Union<WeakCell, Undefined>>, Tagged<WeakCell>, WeakCell, Union<WeakCell, Undefined>>(
            JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()),
        ),
        isolate,
    );
    weak_cell
}

pub unsafe fn finalization_registry_register(
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
    target: DirectHandle<JSObject>,
    isolate: *mut Isolate,
) -> DirectHandle<WeakCell> {
    let undefined = DirectHandle::<Object>::from_direct_handle_undefined_read_only(direct_handle_tagged::<
        TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
        ReadOnly<Undefined>,
    >(
        ReadOnlyRoots::from_isolate(isolate).undefined_value(),
        isolate,
    ));
    finalization_registry_register_object(finalization_registry, target, undefined, undefined, isolate)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeAtomicPauseScope {
    pub heap: *mut Heap,
    pub tracer: *mut GCTracer,
}

impl FakeAtomicPauseScope {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { heap, tracer: std::ptr::null_mut::<GCTracer>() };
        this.tracer = Heap::tracer(this.heap);
        GCTracer::start_observable_pause(this.tracer, TimeTicks::now());
        GCTracer::start_cycle(
            this.tracer,
            GarbageCollector::MARK_COMPACTOR,
            GarbageCollectionReason::Testing,
            c"heap unittest".as_ptr(),
            GCTracerMarkingType::Atomic,
        );
        GCTracer::start_atomic_pause(this.tracer);
        Heap::set_gc_state(this.heap, HeapState::MARK_COMPACT);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Heap::set_gc_state((*this).heap, HeapState::NOT_IN_GC);
        GCTracer::stop_atomic_pause((*this).tracer);
        GCTracer::stop_observable_pause((*this).tracer, GarbageCollector::MARK_COMPACTOR, TimeTicks::now());
        let cpp_heap = CppHeap::from(Heap::cpp_heap((*this).heap));
        ObjectAllocator::reset_linear_allocation_buffers(HeapBase::object_allocator(cpp_heap as *mut HeapBase));
        let stats_collector = HeapBase::stats_collector(cpp_heap as *mut HeapBase);
        StatsCollector::notify_marking_started(
            stats_collector,
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollector::notify_marking_completed(stats_collector, 0);
        StatsCollector::notify_sweeping_completed(stats_collector, HeapSweepingType::Atomic);
        GCTracer::notify_full_sweeping_completed_and_stop_cycle_if_finished((*this).tracer);
    }
}

impl rt::Destroy for FakeAtomicPauseScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut FakeAtomicPauseScope) { FakeAtomicPauseScope::destroy(this) }
}

pub unsafe fn nullify_weak_cell(weak_cell: DirectHandle<WeakCell>, isolate: *mut Isolate) {
    let empty_func = |object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedObject| {};
    let _fake_atomic_pause_scope = rt::scoped(FakeAtomicPauseScope::new(Isolate::heap_mut(isolate)));
    WeakCell::nullify_isolate(weak_cell.arrow().arrow().arrow(), isolate, empty_func);
}

pub unsafe fn pop_cleared_cell_holdings(
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let mut may_need_key_map_shrink = false;
    let weak_cell = JSFinalizationRegistry::pop_cleared_cell(
        finalization_registry.arrow().arrow().arrow(),
        isolate,
        &raw mut may_need_key_map_shrink,
    );
    WeakCell::holdings(weak_cell.arrow()).base
}

/// Usage: verify_weak_cell_chain(isolate, list_head, n, cell1, cell2, ..., celln);
/// verifies that list_head == cell1 and cell1, cell2, ..., celln. form a list.
pub unsafe fn verify_weak_cell_chain(isolate: *mut Isolate, list_head: TaggedObject, n_args: i32, va_: rt::Varargs) {
    check_ge!(n_args, 0, c"n_args >= 0");
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    if n_args == 0 {
        // Verify empty list
        check!(is_undefined_object(list_head), c"IsUndefined(list_head)");
    } else {
        let mut current =
            cast::<TaggedObject, Tagged<WeakCell>, WeakCell, Object>(TaggedObject::with_o(rt::va_arg::<usize>(
                &raw mut args as *mut rt::VaList,
            )));
        let _cmp = cmp_eq_impl_tagged_object_2::<WeakCell>(current, list_head);
        rt::check!(_cmp, v8_fatal, c"current == list_head");
        check!(is_undefined(WeakCell::prev(current.arrow()).base), c"IsUndefined(current->prev())");
        let mut i: i32 = 1;
        while i < n_args {
            let next =
                cast::<TaggedObject, Tagged<WeakCell>, WeakCell, Object>(TaggedObject::with_o(rt::va_arg::<usize>(
                    &raw mut args as *mut rt::VaList,
                )));
            let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(WeakCell::next(current.arrow()), next);
            rt::check!(_cmp, v8_fatal, c"current->next() == next");
            let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(WeakCell::prev(next.arrow()), current);
            rt::check!(_cmp, v8_fatal, c"next->prev() == current");
            current = next;
            i += 1;
        }
        check!(is_undefined(WeakCell::next(current.arrow()).base), c"IsUndefined(current->next())");
    }
}

/// Like verify_weak_cell_chain but verifies the chain created with key_list_prev
/// and key_list_next instead of prev and next.
pub unsafe fn verify_weak_cell_key_chain(
    isolate: *mut Isolate,
    key_map: Tagged<SimpleNumberDictionary>,
    unregister_token: TaggedObject,
    n_args: i32,
    va_: rt::Varargs,
) {
    check_ge!(n_args, 0, c"n_args >= 0");
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    let hash = Object::get_hash(unregister_token);
    let mut entry = InternalIndex::not_found();
    if !is_undefined_object(hash) {
        let key = Smi::to_int(hash) as u32;
        entry = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::find_entry::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            NumberDictionaryBaseShape,
        >(
            key_map.arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>, isolate, key
        );
    }
    if n_args == 0 {
        // Verify empty list
        check!(entry.is_not_found(), c"entry.is_not_found()");
    } else {
        check!(entry.is_found(), c"entry.is_found()");
        let mut current =
            cast::<TaggedObject, Tagged<WeakCell>, WeakCell, Object>(TaggedObject::with_o(rt::va_arg::<usize>(
                &raw mut args as *mut rt::VaList,
            )));
        let list_head = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::value_at::<
            { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
        >(
            key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            entry,
        );
        let _cmp = cmp_eq_impl_tagged_object_2::<WeakCell>(current, list_head);
        rt::check!(_cmp, v8_fatal, c"current == list_head");
        check!(is_undefined(WeakCell::key_list_prev(current.arrow()).base), c"IsUndefined(current->key_list_prev())");
        let mut i: i32 = 1;
        while i < n_args {
            let next =
                cast::<TaggedObject, Tagged<WeakCell>, WeakCell, Object>(TaggedObject::with_o(rt::va_arg::<usize>(
                    &raw mut args as *mut rt::VaList,
                )));
            let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
                WeakCell::key_list_next(current.arrow()),
                next,
            );
            rt::check!(_cmp, v8_fatal, c"current->key_list_next() == next");
            let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
                WeakCell::key_list_prev(next.arrow()),
                current,
            );
            rt::check!(_cmp, v8_fatal, c"next->key_list_prev() == current");
            current = next;
            i += 1;
        }
        check!(is_undefined(WeakCell::key_list_next(current.arrow()).base), c"IsUndefined(current->key_list_next())");
    }
}

pub unsafe fn make_weak_ref_and_keep_during_job(isolate: *mut Isolate) -> Handle<JSWeakRef> {
    rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
    let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let inner_weak_ref =
        construct_js_weak_ref(DirectHandle::<JSReceiver>::from_direct_handle_js_object(js_object), isolate);
    Heap::keep_during_job(
        Isolate::heap_mut(isolate),
        DirectHandle::<HeapObject>::from_direct_handle_js_object(js_object),
    );
    HandleScope::close_and_escape::<JSWeakRef>(&raw mut inner_scope, inner_weak_ref)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestRegisterTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestRegisterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // Register a weak reference and verify internal data structures.
        let weak_cell1 = finalization_registry_register(finalization_registry, js_object, isolate);
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        check!(
            is_undefined(WeakCell::key_list_prev(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->key_list_prev())"
        );
        check!(
            is_undefined(WeakCell::key_list_next(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->key_list_next())"
        );
        check!(
            is_undefined(JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base),
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
        // No key was used during registration, key-based map stays uninitialized.
        check!(
            is_undefined_object(JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow())),
            c"IsUndefined(finalization_registry->key_map())"
        );
        // Register another weak reference and verify internal data structures.
        let weak_cell2 = finalization_registry_register(finalization_registry, js_object, isolate);
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())
            ),
        );
        check!(
            is_undefined(WeakCell::key_list_prev(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->key_list_prev())"
        );
        check!(
            is_undefined(WeakCell::key_list_next(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->key_list_next())"
        );
        check!(
            is_undefined(JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base),
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
        check!(
            is_undefined_object(JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow())),
            c"IsUndefined(finalization_registry->key_map())"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TestRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                251,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                251,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                251,
            ),
            UniquePtrJSWeakRefsTestTestRegisterTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JSWeakRefsTestTestRegisterTest>,
                    UniquePtrJSWeakRefsTestTestRegisterTest,
                >(
                    TestFactoryImpl::<JSWeakRefsTestTestRegisterTest>::new_js_weak_refs_test_test_register_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTestTestRegisterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_REGISTER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
        type_info: std::ptr::null(),
        slots: JSWeakRefsTestTestRegisterTestVtable {
            destroy: JSWeakRefsTestTestRegisterTest::destroy,
            delete: |p0| unsafe {
                JSWeakRefsTestTestRegisterTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JSWeakRefsTestTestRegisterTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestRegisterWithKeyTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestRegisterWithKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".as_ptr(), isolate);
        let token2 = create_key(c"token2".as_ptr(), isolate);
        let undefined = DirectHandle::<Object>::from_direct_handle_undefined_read_only(direct_handle_tagged::<
            TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
            ReadOnly<Undefined>,
        >(
            ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            isolate,
        ));
        // Register a weak reference with a key and verify internal data structures.
        let weak_cell1 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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
            DirectHandle::<Object>::from_direct_handle_js_object(token2),
            isolate,
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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

pub static JS_WEAK_REFS_TEST_TEST_REGISTER_WITH_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_register_with_key_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_REGISTER_WITH_KEY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestRegisterWithKey".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 286)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 286), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 286), UniquePtrJSWeakRefsTestTestRegisterWithKeyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestRegisterWithKeyTest>, UniquePtrJSWeakRefsTestTestRegisterWithKeyTest>(TestFactoryImpl::<JSWeakRefsTestTestRegisterWithKeyTest>::new_js_weak_refs_test_test_register_with_key_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestRegisterWithKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_REGISTER_WITH_KEY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestRegisterWithKeyTestVtable {
        destroy: JSWeakRefsTestTestRegisterWithKeyTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestRegisterWithKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestRegisterWithKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellNullify1Test {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestWeakCellNullify1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weak_cell1 = finalization_registry_register(finalization_registry, js_object, isolate);
        let weak_cell2 = finalization_registry_register(finalization_registry, js_object, isolate);
        // Nullify the first WeakCell and verify internal data structures.
        nullify_weak_cell(weak_cell1, isolate);
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()),
            weak_cell2.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"finalization_registry->active_cells() == *weak_cell2");
        check!(
            is_undefined(WeakCell::prev(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->prev())"
        );
        check!(
            is_undefined(WeakCell::next(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->next())"
        );
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()),
            weak_cell1.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"finalization_registry->cleared_cells() == *weak_cell1");
        check!(
            is_undefined(WeakCell::prev(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->prev())"
        );
        check!(
            is_undefined(WeakCell::next(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->next())"
        );
        // Nullify the second WeakCell and verify internal data structures.
        nullify_weak_cell(weak_cell2, isolate);
        check!(
            is_undefined(JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base),
            c"IsUndefined(finalization_registry->active_cells())"
        );
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()),
            weak_cell2.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"finalization_registry->cleared_cells() == *weak_cell2");
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            WeakCell::next(weak_cell2.arrow().arrow().arrow()),
            weak_cell1.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"weak_cell2->next() == *weak_cell1");
        check!(
            is_undefined(WeakCell::prev(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->prev())"
        );
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            WeakCell::prev(weak_cell1.arrow().arrow().arrow()),
            weak_cell2.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"weak_cell1->prev() == *weak_cell2");
        check!(
            is_undefined(WeakCell::next(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->next())"
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_nullify1_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestWeakCellNullify1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 336)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 336), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 336), UniquePtrJSWeakRefsTestTestWeakCellNullify1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestWeakCellNullify1Test>, UniquePtrJSWeakRefsTestTestWeakCellNullify1Test>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellNullify1Test>::new_js_weak_refs_test_test_weak_cell_nullify1_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestWeakCellNullify1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestWeakCellNullify1TestVtable {
        destroy: JSWeakRefsTestTestWeakCellNullify1Test::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestWeakCellNullify1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestWeakCellNullify1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellNullify2Test {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestWeakCellNullify2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weak_cell1 = finalization_registry_register(finalization_registry, js_object, isolate);
        let weak_cell2 = finalization_registry_register(finalization_registry, js_object, isolate);
        // Like TestWeakCellNullify1 but nullify the WeakCells in opposite order.
        nullify_weak_cell(weak_cell2, isolate);
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()),
            weak_cell1.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"finalization_registry->active_cells() == *weak_cell1");
        check!(
            is_undefined(WeakCell::prev(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->prev())"
        );
        check!(
            is_undefined(WeakCell::next(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->next())"
        );
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()),
            weak_cell2.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"finalization_registry->cleared_cells() == *weak_cell2");
        check!(
            is_undefined(WeakCell::prev(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->prev())"
        );
        check!(
            is_undefined(WeakCell::next(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->next())"
        );
        nullify_weak_cell(weak_cell1, isolate);
        check!(
            is_undefined(JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base),
            c"IsUndefined(finalization_registry->active_cells())"
        );
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()),
            weak_cell1.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"finalization_registry->cleared_cells() == *weak_cell1");
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            WeakCell::next(weak_cell1.arrow().arrow().arrow()),
            weak_cell2.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"weak_cell1->next() == *weak_cell2");
        check!(
            is_undefined(WeakCell::prev(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->prev())"
        );
        let _cmp = cmp_eq_impl_union::<Union<WeakCell, Undefined>, WeakCell>(
            WeakCell::prev(weak_cell2.arrow().arrow().arrow()),
            weak_cell1.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"weak_cell2->prev() == *weak_cell1");
        check!(
            is_undefined(WeakCell::next(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->next())"
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_nullify2_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestWeakCellNullify2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 369)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 369), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 369), UniquePtrJSWeakRefsTestTestWeakCellNullify2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestWeakCellNullify2Test>, UniquePtrJSWeakRefsTestTestWeakCellNullify2Test>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellNullify2Test>::new_js_weak_refs_test_test_weak_cell_nullify2_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestWeakCellNullify2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_NULLIFY2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestWeakCellNullify2TestVtable {
        destroy: JSWeakRefsTestTestWeakCellNullify2Test::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestWeakCellNullify2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestWeakCellNullify2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let factory = Isolate::factory(isolate);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let undefined = DirectHandle::<Object>::from_direct_handle_undefined_read_only(direct_handle_tagged::<
            TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
            ReadOnly<Undefined>,
        >(
            ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            isolate,
        ));
        let holdings1 =
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"holdings1".as_ptr(),
                AllocationType::Young,
            ));
        let weak_cell1 =
            finalization_registry_register_object(finalization_registry, js_object, holdings1, undefined, isolate);
        let holdings2 =
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"holdings2".as_ptr(),
                AllocationType::Young,
            ));
        let weak_cell2 =
            finalization_registry_register_object(finalization_registry, js_object, holdings2, undefined, isolate);
        let holdings3 =
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"holdings3".as_ptr(),
                AllocationType::Young,
            ));
        let weak_cell3 =
            finalization_registry_register_object(finalization_registry, js_object, holdings3, undefined, isolate);
        nullify_weak_cell(weak_cell2, isolate);
        nullify_weak_cell(weak_cell3, isolate);
        check!(
            JSFinalizationRegistry::needs_cleanup(finalization_registry.arrow().arrow().arrow()),
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared1 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_object_object(cleared1, holdings3.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared1 == *holdings3");
        check!(
            is_undefined(WeakCell::prev(weak_cell3.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell3->prev())"
        );
        check!(
            is_undefined(WeakCell::next(weak_cell3.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell3->next())"
        );
        check!(
            JSFinalizationRegistry::needs_cleanup(finalization_registry.arrow().arrow().arrow()),
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared2 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_object_object(cleared2, holdings2.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared2 == *holdings2");
        check!(
            is_undefined(WeakCell::prev(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->prev())"
        );
        check!(
            is_undefined(WeakCell::next(weak_cell2.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell2->next())"
        );
        check!(
            !JSFinalizationRegistry::needs_cleanup(finalization_registry.arrow().arrow().arrow()),
            c"!finalization_registry->NeedsCleanup()"
        );
        nullify_weak_cell(weak_cell1, isolate);
        check!(
            JSFinalizationRegistry::needs_cleanup(finalization_registry.arrow().arrow().arrow()),
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared3 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_object_object(cleared3, holdings1.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared3 == *holdings1");
        check!(
            is_undefined(WeakCell::prev(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->prev())"
        );
        check!(
            is_undefined(WeakCell::next(weak_cell1.arrow().arrow().arrow()).base),
            c"IsUndefined(weak_cell1->next())"
        );
        check!(
            !JSFinalizationRegistry::needs_cleanup(finalization_registry.arrow().arrow().arrow()),
            c"!finalization_registry->NeedsCleanup()"
        );
        check!(
            is_undefined(JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base),
            c"IsUndefined(finalization_registry->active_cells())"
        );
        check!(
            is_undefined(JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base),
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_finalization_registry_pop_cleared_cell_holdings1_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestJSFinalizationRegistryPopClearedCellHoldings1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 401)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 401), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 401), UniquePtrJSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test>, UniquePtrJSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test>(TestFactoryImpl::<JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test>::new_js_weak_refs_test_test_js_finalization_registry_pop_cleared_cell_holdings1_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1TestVtable {
        destroy: JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that when all WeakCells for a key are popped, the key is removed from
        // the key map.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let factory = Isolate::factory(isolate);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".as_ptr(), isolate);
        let holdings1 =
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"holdings1".as_ptr(),
                AllocationType::Young,
            ));
        let weak_cell1 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            holdings1,
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        let holdings2 =
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"holdings2".as_ptr(),
                AllocationType::Young,
            ));
        let weak_cell2 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            holdings2,
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        nullify_weak_cell(weak_cell1, isolate);
        nullify_weak_cell(weak_cell2, isolate);
        // Nullifying doesn't affect the key chains (just moves WeakCells from
        // active_cells to cleared_cells).
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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
        let _cmp = cmp_eq_impl_object_object(cleared1, holdings2.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared1 == *holdings2");
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        let cleared2 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_object_object(cleared2, holdings1.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared2 == *holdings1");
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_finalization_registry_pop_cleared_cell_holdings2_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestJSFinalizationRegistryPopClearedCellHoldings2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 459)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 459), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 459), UniquePtrJSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test>, UniquePtrJSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test>(TestFactoryImpl::<JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test>::new_js_weak_refs_test_test_js_finalization_registry_pop_cleared_cell_holdings2_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(JS_WEAK_REFS_TEST_TEST_JS_FINALIZATION_REGISTRY_POP_CLEARED_CELL_HOLDINGS2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2TestVtable {
        destroy: JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestJSFinalizationRegistryPopClearedCellHoldings2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestUnregisterActiveCellsTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestUnregisterActiveCellsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".as_ptr(), isolate);
        let token2 = create_key(c"token2".as_ptr(), isolate);
        let undefined = DirectHandle::<Object>::from_direct_handle_undefined_read_only(direct_handle_tagged::<
            TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
            ReadOnly<Undefined>,
        >(
            ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            isolate,
        ));
        let weak_cell1a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell1b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell2a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token2),
            isolate,
        );
        let weak_cell2b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token2),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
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
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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
            DirectHandle::<HeapObject>::from_direct_handle_js_object(token1),
            isolate,
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_CELLS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_unregister_active_cells_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_CELLS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestUnregisterActiveCells".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 514)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 514), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 514), UniquePtrJSWeakRefsTestTestUnregisterActiveCellsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestUnregisterActiveCellsTest>, UniquePtrJSWeakRefsTestTestUnregisterActiveCellsTest>(TestFactoryImpl::<JSWeakRefsTestTestUnregisterActiveCellsTest>::new_js_weak_refs_test_test_unregister_active_cells_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestUnregisterActiveCellsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_CELLS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestUnregisterActiveCellsTestVtable {
        destroy: JSWeakRefsTestTestUnregisterActiveCellsTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestUnregisterActiveCellsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestUnregisterActiveCellsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".as_ptr(), isolate);
        let token2 = create_key(c"token2".as_ptr(), isolate);
        let undefined = DirectHandle::<Object>::from_direct_handle_undefined_read_only(direct_handle_tagged::<
            TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
            ReadOnly<Undefined>,
        >(
            ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            isolate,
        ));
        let weak_cell1a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell1b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell2a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token2),
            isolate,
        );
        let weak_cell2b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token2),
            isolate,
        );
        nullify_weak_cell(weak_cell2a, isolate);
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            3,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())),
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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
            DirectHandle::<HeapObject>::from_direct_handle_js_object(token2),
            isolate,
        );
        // Both weak_cell2a and weak_cell2b removed.
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            2,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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

pub static JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_AND_CLEARED_CELLS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_unregister_active_and_cleared_cells_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_AND_CLEARED_CELLS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TestUnregisterActiveAndClearedCells".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                564,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                564,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                564,
            ),
            UniquePtrJSWeakRefsTestTestUnregisterActiveAndClearedCellsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest>,
                    UniquePtrJSWeakRefsTestTestUnregisterActiveAndClearedCellsTest,
                >(TestFactoryImpl::<
                    JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest,
                >::new_js_weak_refs_test_test_unregister_active_and_cleared_cells_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(JS_WEAK_REFS_TEST_TEST_UNREGISTER_ACTIVE_AND_CLEARED_CELLS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestUnregisterActiveAndClearedCellsTestVtable {
        destroy: JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestUnregisterActiveAndClearedCellsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellUnregisterTwiceTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestWeakCellUnregisterTwiceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".as_ptr(), isolate);
        let undefined = DirectHandle::<Object>::from_direct_handle_undefined_read_only(direct_handle_tagged::<
            TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
            ReadOnly<Undefined>,
        >(
            ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            isolate,
        ));
        let weak_cell1 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell1.deref())),
        );
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::from_direct_handle_js_object(token1),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::from_direct_handle_js_object(token1),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_TWICE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_unregister_twice_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_TWICE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestWeakCellUnregisterTwice".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 618)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 618), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 618), UniquePtrJSWeakRefsTestTestWeakCellUnregisterTwiceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestWeakCellUnregisterTwiceTest>, UniquePtrJSWeakRefsTestTestWeakCellUnregisterTwiceTest>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellUnregisterTwiceTest>::new_js_weak_refs_test_test_weak_cell_unregister_twice_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestWeakCellUnregisterTwiceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_TWICE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestWeakCellUnregisterTwiceTestVtable {
        destroy: JSWeakRefsTestTestWeakCellUnregisterTwiceTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestWeakCellUnregisterTwiceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestWeakCellUnregisterTwiceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellUnregisterPoppedTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestWeakCellUnregisterPoppedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let factory = Isolate::factory(isolate);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".as_ptr(), isolate);
        let holdings1 =
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"holdings1".as_ptr(),
                AllocationType::Young,
            ));
        let weak_cell1 = finalization_registry_register_object(
            finalization_registry,
            js_object,
            holdings1,
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        nullify_weak_cell(weak_cell1, isolate);
        check!(
            JSFinalizationRegistry::needs_cleanup(finalization_registry.arrow().arrow().arrow()),
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared1 = pop_cleared_cell_holdings(finalization_registry, isolate);
        let _cmp = cmp_eq_impl_object_object(cleared1, holdings1.deref_object());
        rt::check!(_cmp, v8_fatal, c"cleared1 == *holdings1");
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::from_direct_handle_js_object(token1),
            isolate,
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
        verify_weak_cell_key_chain(
            isolate,
            key_map,
            TaggedObject::from_tagged_impl(token1.deref().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_POPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_unregister_popped_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_POPPED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestWeakCellUnregisterPopped".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 663)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 663), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 663), UniquePtrJSWeakRefsTestTestWeakCellUnregisterPoppedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestWeakCellUnregisterPoppedTest>, UniquePtrJSWeakRefsTestTestWeakCellUnregisterPoppedTest>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellUnregisterPoppedTest>::new_js_weak_refs_test_test_weak_cell_unregister_popped_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestWeakCellUnregisterPoppedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_POPPED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestWeakCellUnregisterPoppedTestVtable {
        destroy: JSWeakRefsTestTestWeakCellUnregisterPoppedTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestWeakCellUnregisterPoppedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestWeakCellUnregisterPoppedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let token1 = create_key(c"token1".as_ptr(), isolate);
        JSFinalizationRegistry::unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::from_direct_handle_js_object(token1),
            isolate,
        );
    }
}

pub static JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_NONEXISTENT_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_weak_cell_unregister_nonexistent_key_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_NONEXISTENT_KEY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestWeakCellUnregisterNonexistentKey".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 704)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 704), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 704), UniquePtrJSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest>, UniquePtrJSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest>(TestFactoryImpl::<JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest>::new_js_weak_refs_test_test_weak_cell_unregister_nonexistent_key_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(JS_WEAK_REFS_TEST_TEST_WEAK_CELL_UNREGISTER_NONEXISTENT_KEY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTestVtable {
        destroy: JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestWeakCellUnregisterNonexistentKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestJSWeakRefTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref: Handle<JSWeakRef> = {
            rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
            let js_object = Factory::new_js_object(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the keep_during_job set.
            let inner_weak_ref =
                construct_js_weak_ref(DirectHandle::<JSReceiver>::from_handle_js_object(js_object), isolate);
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            check!(
                !is_undefined(JSWeakRef::target(inner_weak_ref.arrow().arrow()).base),
                c"!IsUndefined(inner_weak_ref->target())"
            );
            HandleScope::close_and_escape::<JSWeakRef>(&raw mut inner_scope, inner_weak_ref)
        };
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TestJSWeakRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                714,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                714,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                714,
            ),
            UniquePtrJSWeakRefsTestTestJSWeakRefTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JSWeakRefsTestTestJSWeakRefTest>,
                    UniquePtrJSWeakRefsTestTestJSWeakRefTest,
                >(
                    TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefTest>::new_js_weak_refs_test_test_js_weak_ref_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTestTestJSWeakRefTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefTestVtable {
        destroy: JSWeakRefsTestTestJSWeakRefTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestJSWeakRefTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestJSWeakRefTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefMinorGCTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestJSWeakRefMinorGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test assumes objects reside in the young generation, so that minor GCs
        // can handle them. If scavenger chaos mode is enabled, object may randomly
        // move to the old generation, which will make the test fail.
        if FlagValues::SINGLE_GENERATION.to_bool()
            || !V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.to_bool()
            || V8_FLAGS.scavenger_chaos_mode.to_bool()
        {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref: Handle<JSWeakRef> = {
            rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
            let js_object = Factory::new_js_object(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the keep_during_job set.
            let inner_weak_ref =
                construct_js_weak_ref(DirectHandle::<JSReceiver>::from_handle_js_object(js_object), isolate);
            TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
            check!(
                !is_undefined(JSWeakRef::target(inner_weak_ref.arrow().arrow()).base),
                c"!IsUndefined(inner_weak_ref->target())"
            );
            HandleScope::close_and_escape::<JSWeakRef>(&raw mut inner_scope, inner_weak_ref)
        };
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
        check!(is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_MINOR_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_minor_gc_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_MINOR_GC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestJSWeakRefMinorGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 741)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 741), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 741), UniquePtrJSWeakRefsTestTestJSWeakRefMinorGCTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestJSWeakRefMinorGCTest>, UniquePtrJSWeakRefsTestTestJSWeakRefMinorGCTest>(TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefMinorGCTest>::new_js_weak_refs_test_test_js_weak_ref_minor_gc_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestJSWeakRefMinorGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_MINOR_GC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefMinorGCTestVtable {
        destroy: JSWeakRefsTestTestJSWeakRefMinorGCTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestJSWeakRefMinorGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestJSWeakRefMinorGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref: Handle<JSWeakRef> = {
            rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
            let js_object = Factory::new_js_object(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the keep_during_job set.
            let inner_weak_ref =
                construct_js_weak_ref(DirectHandle::<JSReceiver>::from_handle_js_object(js_object), isolate);
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            check!(
                !is_undefined(JSWeakRef::target(inner_weak_ref.arrow().arrow()).base),
                c"!IsUndefined(inner_weak_ref->target())"
            );
            HandleScope::close_and_escape::<JSWeakRef>(&raw mut inner_scope, inner_weak_ref)
        };
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_INCREMENTAL_MARKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_incremental_marking_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_INCREMENTAL_MARKING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestJSWeakRefIncrementalMarking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 778)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 778), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 778), UniquePtrJSWeakRefsTestTestJSWeakRefIncrementalMarkingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest>, UniquePtrJSWeakRefsTestTestJSWeakRefIncrementalMarkingTest>(TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest>::new_js_weak_refs_test_test_js_weak_ref_incremental_marking_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_INCREMENTAL_MARKING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefIncrementalMarkingTestVtable {
        destroy: JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestJSWeakRefIncrementalMarkingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefKeepDuringJobTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestJSWeakRefKeepDuringJobTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let mut weak_ref = make_weak_ref_and_keep_during_job(isolate);
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        // Clears the keep_during_job set.
        v8_isolate::Isolate::clear_kept_objects(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"IsUndefined(weak_ref->target())");
        weak_ref = make_weak_ref_and_keep_during_job(isolate);
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        // clear_kept_objects should be called by PerformMicrotasksCheckpoint.
        v8_isolate::Isolate::perform_microtask_checkpoint(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"IsUndefined(weak_ref->target())");
        weak_ref = make_weak_ref_and_keep_during_job(isolate);
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        // clear_kept_objects should be called by MicrotasksScope::perform_checkpoint.
        MicrotasksScope::perform_checkpoint(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_keep_during_job_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestJSWeakRefKeepDuringJob".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 812)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 812), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 812), UniquePtrJSWeakRefsTestTestJSWeakRefKeepDuringJobTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestJSWeakRefKeepDuringJobTest>, UniquePtrJSWeakRefsTestTestJSWeakRefKeepDuringJobTest>(TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefKeepDuringJobTest>::new_js_weak_refs_test_test_js_weak_ref_keep_during_job_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestJSWeakRefKeepDuringJobTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefKeepDuringJobTestVtable {
        destroy: JSWeakRefsTestTestJSWeakRefKeepDuringJobTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestJSWeakRefKeepDuringJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestJSWeakRefKeepDuringJobTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref = make_weak_ref_and_keep_during_job(isolate);
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(!is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"!IsUndefined(weak_ref->target())");
        // Clears the keep_during_job set.
        v8_isolate::Isolate::clear_kept_objects(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(is_undefined(JSWeakRef::target(weak_ref.arrow().arrow()).base), c"IsUndefined(weak_ref->target())");
    }
}

pub static JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_INCREMENTAL_MARKING_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_js_weak_ref_keep_during_job_incremental_marking_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_INCREMENTAL_MARKING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestJSWeakRefKeepDuringJobIncrementalMarking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 848)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 848), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 848), UniquePtrJSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest>, UniquePtrJSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest>(TestFactoryImpl::<JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest>::new_js_weak_refs_test_test_js_weak_ref_keep_during_job_incremental_marking_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(JS_WEAK_REFS_TEST_TEST_JS_WEAK_REF_KEEP_DURING_JOB_INCREMENTAL_MARKING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTestVtable {
        destroy: JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestJSWeakRefKeepDuringJobIncrementalMarkingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestTestRemoveUnregisterTokenTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestTestRemoveUnregisterTokenTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = construct_js_finalization_registry(isolate);
        let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = create_key(c"token1".as_ptr(), isolate);
        let token2 = create_key(c"token2".as_ptr(), isolate);
        let undefined = DirectHandle::<HeapObject>::from_direct_handle_undefined_read_only(direct_handle_tagged::<
            TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
            ReadOnly<Undefined>,
        >(
            ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            isolate,
        ));
        let weak_cell1a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            DirectHandle::<Object>::from_direct_handle_heap_object(undefined),
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell1b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            DirectHandle::<Object>::from_direct_handle_heap_object(undefined),
            DirectHandle::<Object>::from_direct_handle_js_object(token1),
            isolate,
        );
        let weak_cell2a = finalization_registry_register_object(
            finalization_registry,
            js_object,
            DirectHandle::<Object>::from_direct_handle_heap_object(undefined),
            DirectHandle::<Object>::from_direct_handle_js_object(token2),
            isolate,
        );
        let weak_cell2b = finalization_registry_register_object(
            finalization_registry,
            js_object,
            DirectHandle::<Object>::from_direct_handle_heap_object(undefined),
            DirectHandle::<Object>::from_direct_handle_js_object(token2),
            isolate,
        );
        nullify_weak_cell(weak_cell2a, isolate);
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            3,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())),
        );
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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
        JSFinalizationRegistry::remove_unregister_token_heap_object(
            finalization_registry.arrow().arrow().arrow(),
            cast::<Tagged<JSObject>, Tagged<JSReceiver>, JSReceiver, JSObject>(token2.deref()).base,
            isolate,
            RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry,
            |_: TaggedHeapObject, _: CompressedObjectSlot, _: TaggedObject| {},
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Both weak_cell2a and weak_cell2b remain on the weak cell chains.
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::active_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            3,
            rt::va!(
                rt::word_of::<Tagged<WeakCell>>(weak_cell2b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1b.deref()),
                rt::word_of::<Tagged<WeakCell>>(weak_cell1a.deref())
            ),
        );
        verify_weak_cell_chain(
            isolate,
            TaggedObject::from_tagged_impl(
                JSFinalizationRegistry::cleared_cells(finalization_registry.arrow().arrow().arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged<WeakCell>>(weak_cell2a.deref())),
        );
        // But both weak_cell2a and weak_cell2b are removed from the key chain.
        let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
            JSFinalizationRegistry::key_map(finalization_registry.arrow().arrow().arrow()),
        );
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

pub static JS_WEAK_REFS_TEST_TEST_REMOVE_UNREGISTER_TOKEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_test_remove_unregister_token_test_test_info() {
    *JS_WEAK_REFS_TEST_TEST_REMOVE_UNREGISTER_TOKEN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestRemoveUnregisterToken".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 874)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 874), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 874), UniquePtrJSWeakRefsTestTestRemoveUnregisterTokenTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestTestRemoveUnregisterTokenTest>, UniquePtrJSWeakRefsTestTestRemoveUnregisterTokenTest>(TestFactoryImpl::<JSWeakRefsTestTestRemoveUnregisterTokenTest>::new_js_weak_refs_test_test_remove_unregister_token_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestTestRemoveUnregisterTokenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_TEST_REMOVE_UNREGISTER_TOKEN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestTestRemoveUnregisterTokenTestVtable {
        destroy: JSWeakRefsTestTestRemoveUnregisterTokenTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestTestRemoveUnregisterTokenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestTestRemoveUnregisterTokenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestUnregisterTokenHeapVerifierTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestUnregisterTokenHeapVerifierTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let _outer_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        {
            // Make a new FinalizationRegistry and register two objects with the same
            // unregister token that's unreachable after the IIFE returns.
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixinWithCppHeap::run_js_object(this as *mut WithInternalIsolateMixinWithCppHeap, c"var token = {}; var registry = new FinalizationRegistry(function ()  {}); (function () {   let o1 = {};   let o2 = {};   registry.register(o1, {}, token);   registry.register(o2, {}, token); })();".as_ptr());
        }
        // GC so the WeakCell corresponding to o is moved from the active_cells to
        // cleared_cells.
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        {
            // Override the unregister token to make the original object collectible.
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixinWithCppHeap::run_js_object(
                this as *mut WithInternalIsolateMixinWithCppHeap,
                c"token = 0;".as_ptr(),
            );
        }
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
        // Pump message loop to run the finalizer task, then the incremental marking
        // task. The finalizer task will pop the WeakCell from the cleared list. This
        // should make the unregister_token slot undefined. That slot is iterated as a
        // custom weak pointer, so if it is not made undefined, the verifier as part
        // of the incremental marking task will crash.
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::empty_message_queues(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>);
    }
}

pub static JS_WEAK_REFS_TEST_UNREGISTER_TOKEN_HEAP_VERIFIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_unregister_token_heap_verifier_test_test_info() {
    *JS_WEAK_REFS_TEST_UNREGISTER_TOKEN_HEAP_VERIFIER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UnregisterTokenHeapVerifier".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 934)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 934), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 934), UniquePtrJSWeakRefsTestUnregisterTokenHeapVerifierTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestUnregisterTokenHeapVerifierTest>, UniquePtrJSWeakRefsTestUnregisterTokenHeapVerifierTest>(TestFactoryImpl::<JSWeakRefsTestUnregisterTokenHeapVerifierTest>::new_js_weak_refs_test_unregister_token_heap_verifier_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestUnregisterTokenHeapVerifierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(JS_WEAK_REFS_TEST_UNREGISTER_TOKEN_HEAP_VERIFIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestUnregisterTokenHeapVerifierTestVtable {
        destroy: JSWeakRefsTestUnregisterTokenHeapVerifierTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestUnregisterTokenHeapVerifierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestUnregisterTokenHeapVerifierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let _outer_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        {
            // Make a new FinalizationRegistry and register an object with a token.
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixinWithCppHeap::run_js_object(this as *mut WithInternalIsolateMixinWithCppHeap, c"var token = {}; var registry = new FinalizationRegistry(function () {}); registry.register({}, undefined, token);".as_ptr());
        }
        // Start incremental marking to activate the marking barrier.
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, false);
        {
            // Make a WeakCell list with length >1, then unregister with the token to
            // the WeakCell from the registry. The linked list manipulation keeps the
            // unregistered WeakCell alive (i.e. not put into cleared_cells) due to the
            // marking barrier from incremental marking. Then make the original token
            // collectible.
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixinWithCppHeap::run_js_object(
                this as *mut WithInternalIsolateMixinWithCppHeap,
                c"registry.register({}); registry.unregister(token); token = 0;".as_ptr(),
            );
        }
        // Trigger GC.
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        // Pump message loop to run the finalizer task, then the incremental marking
        // task. The verifier will verify that live WeakCells don't point to dead
        // unregister tokens.
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::empty_message_queues(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>);
    }
}

pub static JS_WEAK_REFS_TEST_UNREGISTERED_AND_UNCLEARED_CELL_HEAP_VERIFIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_weak_refs_test_unregistered_and_uncleared_cell_heap_verifier_test_test_info() {
    *JS_WEAK_REFS_TEST_UNREGISTERED_AND_UNCLEARED_CELL_HEAP_VERIFIER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UnregisteredAndUnclearedCellHeapVerifier".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 981)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 981), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 981), UniquePtrJSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest>, UniquePtrJSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest>(TestFactoryImpl::<JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest>::new_js_weak_refs_test_unregistered_and_uncleared_cell_heap_verifier_test())).0) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(JS_WEAK_REFS_TEST_UNREGISTERED_AND_UNCLEARED_CELL_HEAP_VERIFIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTestVtable {
        destroy: JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest::destroy,
        delete: |p0| unsafe {
            JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSWeakRefsTestUnregisteredAndUnclearedCellHeapVerifierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
