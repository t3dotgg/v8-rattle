// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/js-weak-refs-unittest.cc

use crate::builtin::__va_list_tag;
use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_04d9_504d9, __Cr_unique_ptr_4763_74763, __Cr_unique_ptr_796b_d796b, __Cr_unique_ptr_8f75_f8f75,
    __Cr_unique_ptr_afa7_fafa7, __Cr_unique_ptr_d934_7abdd51f55efd934, make_unique_T_712, unique_ptr_03ec,
    unique_ptr_0e7c, unique_ptr_1d8a, unique_ptr_204d, unique_ptr_2c6a, unique_ptr_3544, unique_ptr_76b2,
    unique_ptr_c003, unique_ptr_cfd6, unique_ptr_d9ce, unique_ptr_ee8a, unique_ptr_fa97, unique_ptr_ff07,
};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_62d8f, base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::vector::base_VectorOf_T_256_260ef;
use crate::src::common::globals::{allocation_type, garbage_collection_reason, garbage_collector, new_js_object_type};
use crate::src::copies::base::logging::{CmpEQImpl_5af9, CmpGEImpl_i32_i32};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_2837b,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{collection_type, marking_config_is_forced_gc};
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::gc_tracer::{GCTracer, gc_tracer_marking_type};
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dictionary::{Dictionary, SimpleNumberDictionary, SimpleNumberDictionaryShape};
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{HeapObject, IsWeakCell};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSFinalizationRegistry_Flags, JSWeakRef, WeakCell};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{
    ReadOnly, Tagged_HeapObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::union::{JSAny, JSCallable, Union_Symbol_JSReceiver_Undefined, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithHeapInternalsAndContext;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn ConstructJSFinalizationRegistry(isolate: *mut Isolate) -> DirectHandle<JSFinalizationRegistry> {
    let factory = Isolate::factory(isolate);
    let finalization_registry_name =
        DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<21>(
            factory,
            c"FinalizationRegistry".as_ptr() as *const [i8; 21],
            allocation_type::kYoung,
        ));
    let global = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSGlobalObject>(
        NativeContext::global_object(Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let finalization_registry_fun =
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSFunction,
        >(
            Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSGlobalObject>(global),
                DirectHandle::<Name>::new_T_669::<String_>(finalization_registry_name),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
    let finalization_registry = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSFinalizationRegistry>(
        JSObject::New(
            finalization_registry_fun,
            DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(finalization_registry_fun),
            DirectHandle::<AllocationSite>::internal_new_T_674_f08ef(Handle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    );
    // JSObject::New filled all of the internal fields with undefined. Some of
    // them have more restrictive types, so set those now.
    JSFinalizationRegistry::set_native_context(
        finalization_registry.internal_op_arrow_const_e867b().op_arrow(),
        Isolate::native_context(isolate).internal_op_deref_const_a21ff(),
        UPDATE_WRITE_BARRIER,
    );
    JSFinalizationRegistry::set_cleanup(
        finalization_registry.internal_op_arrow_const_e867b().op_arrow(),
        internal_Tagged_351e1::<JSCallable, Tagged_HeapObject>::internal_new_T_674_418ab::<JSFunction>(
            Context::empty_function(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
        ),
        UPDATE_WRITE_BARRIER,
    );
    JSFinalizationRegistry::set_flags(
        finalization_registry.internal_op_arrow_const_e867b().op_arrow(),
        JSFinalizationRegistry_Flags::new(0),
    );
    DirectHandle::<JSFinalizationRegistry>::internal_new_T_674_f08ef(finalization_registry)
}

pub unsafe fn ConstructJSWeakRef(target: DirectHandle<JSReceiver>, isolate: *mut Isolate) -> Handle<JSWeakRef> {
    let factory = Isolate::factory(isolate);
    let weak_ref_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_WeakRef_string_4ca72(factory as *mut FactoryBase<Factory>),
    );
    let global = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSGlobalObject>(
        NativeContext::global_object(Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let weak_ref_fun =
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSFunction,
        >(
            Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSGlobalObject>(global),
                DirectHandle::<Name>::new_T_669::<String_>(weak_ref_name),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
    let weak_ref = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSWeakRef>(
        JSObject::New(
            weak_ref_fun,
            DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(weak_ref_fun),
            DirectHandle::<AllocationSite>::internal_new_T_674_f08ef(Handle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    );
    JSWeakRef::set_target(
        weak_ref.internal_op_arrow_const_e867b().op_arrow(),
        internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_418ab::<
            JSReceiver,
        >(target.internal_op_deref_const_6bcd5()),
        UPDATE_WRITE_BARRIER,
    );
    weak_ref
}

pub unsafe fn CreateKey(key_prop_value: *const i8, isolate: *mut Isolate) -> DirectHandle<JSObject> {
    let factory = Isolate::factory(isolate);
    let key_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<11>(
        factory,
        c"key_string".as_ptr() as *const [i8; 11],
        allocation_type::kYoung,
    ));
    let key = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        key,
        DirectHandle::<Name>::new_T_669::<String_>(key_string),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                key_prop_value,
                allocation_type::kYoung,
            ),
        ),
        NONE,
    );
    key
}

pub unsafe fn FinalizationRegistryRegister_DirectHandle_Object(
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
    target: DirectHandle<JSObject>,
    held_value: DirectHandle<Object>,
    unregister_token: DirectHandle<Object>,
    isolate: *mut Isolate,
) -> DirectHandle<WeakCell> {
    let factory = Isolate::factory(isolate);
    let regfunc = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        Object,
        JSFunction,
    >(
        Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSFinalizationRegistry>(finalization_registry),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::NewStringFromStaticChars::<9>(
                factory,
                c"register".as_ptr() as *const [i8; 9],
                allocation_type::kYoung,
            )),
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut args: [DirectHandle<Object>; 3] =
        [DirectHandle::<Object>::new_T_669::<JSObject>(target), held_value, unregister_token];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(regfunc),
        DirectHandle::<Object>::new_T_669::<JSFinalizationRegistry>(finalization_registry),
        base_VectorOf_T_256_260ef::<DirectHandle<Object>, 3>(&raw mut args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .ToHandleChecked();
    rt::check!(
        IsWeakCell(
            JSFinalizationRegistry::active_cells(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            )
            .base
        ),
        V8_Fatal,
        c"IsWeakCell(finalization_registry->active_cells())"
    );
    let weak_cell = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WeakCell>(
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::active_cells(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    weak_cell
}

pub unsafe fn FinalizationRegistryRegister(
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
    target: DirectHandle<JSObject>,
    isolate: *mut Isolate,
) -> DirectHandle<WeakCell> {
    let undefined =
        DirectHandle::<Object>::new_T_669::<ReadOnly<Undefined>>(internal_direct_handle_T_Isolate_ptr_140_2837b::<
            Undefined,
        >(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            isolate,
        ));
    FinalizationRegistryRegister_DirectHandle_Object(finalization_registry, target, undefined, undefined, isolate)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeAtomicPauseScope {
    pub heap_: *mut Heap,
    pub tracer_: *mut GCTracer,
}

impl rt::Destroy for FakeAtomicPauseScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut FakeAtomicPauseScope) { FakeAtomicPauseScope::dtor(this) }
}

impl FakeAtomicPauseScope {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { heap_: heap, tracer_: std::ptr::null_mut::<GCTracer>() };
        this.tracer_ = Heap::tracer(this.heap_);
        GCTracer::StartObservablePause(this.tracer_, TimeTicks::Now());
        GCTracer::StartCycle(
            this.tracer_,
            garbage_collector::MARK_COMPACTOR,
            garbage_collection_reason::kTesting,
            c"heap unittest".as_ptr(),
            gc_tracer_marking_type::kAtomic,
        );
        GCTracer::StartAtomicPause(this.tracer_);
        Heap::SetGCState(this.heap_, Heap::MARK_COMPACT);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Heap::SetGCState((*this).heap_, Heap::NOT_IN_GC);
        GCTracer::StopAtomicPause((*this).tracer_);
        GCTracer::StopObservablePause((*this).tracer_, garbage_collector::MARK_COMPACTOR, TimeTicks::Now());
        let cpp_heap = CppHeap::From(Heap::cpp_heap((*this).heap_));
        ObjectAllocator::ResetLinearAllocationBuffers(HeapBase::object_allocator(cpp_heap as *mut HeapBase));
        let stats_collector = HeapBase::stats_collector(cpp_heap as *mut HeapBase);
        StatsCollector::NotifyMarkingStarted(
            stats_collector,
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollector::NotifyMarkingCompleted(stats_collector, 0);
        StatsCollector::NotifySweepingCompleted(stats_collector, heap_sweeping_type::kAtomic);
        GCTracer::NotifyFullSweepingCompletedAndStopCycleIfFinished((*this).tracer_);
    }
}

pub unsafe fn NullifyWeakCell(weak_cell: DirectHandle<WeakCell>, isolate: *mut Isolate) {
    let empty_func = NullifyWeakCell_Lambda { _empty: 0 };
    let _fake_atomic_pause_scope = rt::scoped(FakeAtomicPauseScope::new(Isolate::heap(isolate)));
    WeakCell::internal_Nullify_Lambda_Isolate_ptr_Lambda_306_76f06(
        weak_cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        empty_func,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullifyWeakCell_Lambda {
    pub _empty: u8,
}

impl NullifyWeakCell_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_Object,
    ) {
    }
}

pub unsafe fn PopClearedCellHoldings(
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let mut may_need_key_map_shrink = false;
    let weak_cell = JSFinalizationRegistry::PopClearedCell(
        finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        &raw mut may_need_key_map_shrink,
    );
    WeakCell::holdings(weak_cell.op_arrow()).base
}

/// Usage: VerifyWeakCellChain(isolate, list_head, n, cell1, cell2, ..., celln);
/// verifies that list_head == cell1 and cell1, cell2, ..., celln. form a list.
pub unsafe fn VerifyWeakCellChain(isolate: *mut Isolate, list_head: Tagged_Object, n_args: i32, va_: rt::Varargs) {
    let _cmp = CmpGEImpl_i32_i32(n_args, 0);
    rt::check!(_cmp, V8_Fatal, c"n_args >= 0");
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    if n_args == 0 {
        // Verify empty list
        rt::check!(IsUndefined(list_head), V8_Fatal, c"IsUndefined(list_head)");
    } else {
        let mut current = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakCell>(
            Tagged_Object::new_usize(rt::va_arg::<usize>(&raw mut args as *mut rt::VaList)),
            SourceLocation::CurrentIfDebug(),
        );
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<WeakCell>(current, list_head);
        rt::check!(_cmp, V8_Fatal, c"current == list_head");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(current.op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(current->prev())"
        );
        let mut i: i32 = 1;
        while i < n_args {
            let next = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakCell>(
                Tagged_Object::new_usize(rt::va_arg::<usize>(&raw mut args as *mut rt::VaList)),
                SourceLocation::CurrentIfDebug(),
            );
            let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
                WeakCell::next(current.op_arrow()),
                next,
            );
            rt::check!(_cmp, V8_Fatal, c"current->next() == next");
            let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
                WeakCell::prev(next.op_arrow()),
                current,
            );
            rt::check!(_cmp, V8_Fatal, c"next->prev() == current");
            current = next;
            i = i.wrapping_add(1);
        }
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(current.op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(current->next())"
        );
    }
}

/// Like VerifyWeakCellChain but verifies the chain created with key_list_prev
/// and key_list_next instead of prev and next.
pub unsafe fn VerifyWeakCellKeyChain(
    isolate: *mut Isolate,
    key_map: internal_Tagged_c3d49<SimpleNumberDictionary, Tagged_HeapObject>,
    unregister_token: Tagged_Object,
    n_args: i32,
    va_: rt::Varargs,
) {
    let _cmp = CmpGEImpl_i32_i32(n_args, 0);
    rt::check!(_cmp, V8_Fatal, c"n_args >= 0");
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    let hash = Object::GetHash(unregister_token);
    let mut entry = InternalIndex::NotFound();
    if !IsUndefined(hash) {
        let key = Smi::ToInt(hash) as u32;
        entry = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::FindEntry::<
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            key_map.op_arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            isolate,
            key,
        );
    }
    if n_args == 0 {
        // Verify empty list
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
    } else {
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let mut current = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakCell>(
            Tagged_Object::new_usize(rt::va_arg::<usize>(&raw mut args as *mut rt::VaList)),
            SourceLocation::CurrentIfDebug(),
        );
        let list_head = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAt::<
            { SimpleNumberDictionary::kEntryValueIndex },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            entry,
        );
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<WeakCell>(current, list_head);
        rt::check!(_cmp, V8_Fatal, c"current == list_head");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::key_list_prev(current.op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(current->key_list_prev())"
        );
        let mut i: i32 = 1;
        while i < n_args {
            let next = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakCell>(
                Tagged_Object::new_usize(rt::va_arg::<usize>(&raw mut args as *mut rt::VaList)),
                SourceLocation::CurrentIfDebug(),
            );
            let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
                WeakCell::key_list_next(current.op_arrow()),
                next,
            );
            rt::check!(_cmp, V8_Fatal, c"current->key_list_next() == next");
            let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
                WeakCell::key_list_prev(next.op_arrow()),
                current,
            );
            rt::check!(_cmp, V8_Fatal, c"next->key_list_prev() == current");
            current = next;
            i = i.wrapping_add(1);
        }
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::key_list_next(current.op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(current->key_list_next())"
        );
    }
}

pub unsafe fn MakeWeakRefAndKeepDuringJob(isolate: *mut Isolate) -> Handle<JSWeakRef> {
    let mut inner_scope = HandleScope::new(isolate);
    let _inner_scope = rt::guard(&raw mut inner_scope);
    let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let inner_weak_ref = ConstructJSWeakRef(DirectHandle::<JSReceiver>::new_T_669::<JSObject>(js_object), isolate);
    Heap::KeepDuringJob(Isolate::heap(isolate), DirectHandle::<HeapObject>::new_T_669::<JSObject>(js_object));
    HandleScope::internal_CloseAndEscape_T_254_d0f9d::<JSWeakRef>(&raw mut inner_scope, inner_weak_ref)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRegister_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRegister_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestRegister_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestRegister_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestRegister_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestRegister_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestRegister_Test),
    pub Setup: unsafe fn(*mut JSWeakRefsTest_TestRegister_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestRegister_Test_VTABLE: rt::Const<(rt::VTable<JSWeakRefsTest_TestRegister_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSWeakRefsTest_TestRegister_Test_vtable {
            destroy: JSWeakRefsTest_TestRegister_Test::dtor,
            delete: |p0| unsafe {
                JSWeakRefsTest_TestRegister_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JSWeakRefsTest_TestRegister_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JSWeakRefsTest_TestRegister_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestRegister_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // Register a weak reference and verify internal data structures.
        let weak_cell1 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell1.internal_op_deref_const_6bcd5()
            )),
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::key_list_prev(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->key_list_prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::key_list_next(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->key_list_next())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
        // No key was used during registration, key-based map stays uninitialized.
        rt::check!(
            IsUndefined(JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            )),
            V8_Fatal,
            c"IsUndefined(finalization_registry->key_map())"
        );
        // Register another weak reference and verify internal data structures.
        let weak_cell2 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1.internal_op_deref_const_6bcd5()
                )
            ),
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::key_list_prev(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->key_list_prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::key_list_next(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->key_list_next())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
        rt::check!(
            IsUndefined(JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            )),
            V8_Fatal,
            c"IsUndefined(finalization_registry->key_map())"
        );
    }
}

pub static JSWeakRefsTest_TestRegister_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestRegister_Test_test_info_() {
    *JSWeakRefsTest_TestRegister_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c6a);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestRegister".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 251);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 251), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 251), unique_ptr_2c6a::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestRegister_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestRegister_Test>::internal_new_4213c());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestRegister_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRegisterWithKey_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRegisterWithKey_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestRegisterWithKey_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestRegisterWithKey_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestRegisterWithKey_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestRegisterWithKey_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestRegisterWithKey_Test),
    pub Setup: unsafe fn(*mut JSWeakRefsTest_TestRegisterWithKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestRegisterWithKey_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestRegisterWithKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestRegisterWithKey_Test_vtable {
        destroy: JSWeakRefsTest_TestRegisterWithKey_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestRegisterWithKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestRegisterWithKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestRegisterWithKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestRegisterWithKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let token2 = CreateKey(c"token2".as_ptr(), isolate);
        let undefined =
            DirectHandle::<Object>::new_T_669::<ReadOnly<Undefined>>(internal_direct_handle_T_Isolate_ptr_140_2837b::<
                Undefined,
            >(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                isolate,
            ));
        // Register a weak reference with a key and verify internal data structures.
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell1.internal_op_deref_const_6bcd5()
            )),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.internal_op_deref_const_6bcd5().base.base),
            0,
            rt::va!(),
        );
        // Register another weak reference with a different key and verify internal
        // data structures.
        let weak_cell2 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token2),
            isolate,
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell1.internal_op_deref_const_6bcd5()
            )),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.internal_op_deref_const_6bcd5().base.base),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell2.internal_op_deref_const_6bcd5()
            )),
        );
        // Register another weak reference with token1 and verify internal data
        // structures.
        let weak_cell3 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell3.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.internal_op_deref_const_6bcd5().base.base),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell2.internal_op_deref_const_6bcd5()
            )),
        );
    }
}

pub static JSWeakRefsTest_TestRegisterWithKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestRegisterWithKey_Test_test_info_() {
    *JSWeakRefsTest_TestRegisterWithKey_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_04d9_504d9);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestRegisterWithKey".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 286);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 286), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 286), __Cr_unique_ptr_04d9_504d9::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestRegisterWithKey_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestRegisterWithKey_Test>::internal_new_0aa23());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestRegisterWithKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellNullify1_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellNullify1_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify1_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify1_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify1_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify1_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify1_Test),
    pub Setup: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestWeakCellNullify1_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestWeakCellNullify1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestWeakCellNullify1_Test_vtable {
        destroy: JSWeakRefsTest_TestWeakCellNullify1_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestWeakCellNullify1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestWeakCellNullify1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestWeakCellNullify1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellNullify1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weak_cell1 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        let weak_cell2 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        // Nullify the first WeakCell and verify internal data structures.
        NullifyWeakCell(weak_cell1, isolate);
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::active_cells(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            weak_cell2.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->active_cells() == *weak_cell2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::prev(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::next(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->next())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::cleared_cells(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            weak_cell1.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->cleared_cells() == *weak_cell1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::prev(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::next(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->next())"
        );
        // Nullify the second WeakCell and verify internal data structures.
        NullifyWeakCell(weak_cell2, isolate);
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->active_cells())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::cleared_cells(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            weak_cell2.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->cleared_cells() == *weak_cell2");
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            WeakCell::next(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            weak_cell1.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"weak_cell2->next() == *weak_cell1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::prev(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->prev())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            WeakCell::prev(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            weak_cell2.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"weak_cell1->prev() == *weak_cell2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::next(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->next())"
        );
    }
}

pub static JSWeakRefsTest_TestWeakCellNullify1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestWeakCellNullify1_Test_test_info_() {
    *JSWeakRefsTest_TestWeakCellNullify1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c003);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestWeakCellNullify1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 336);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 336), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 336), unique_ptr_c003::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestWeakCellNullify1_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestWeakCellNullify1_Test>::internal_new_bc518());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestWeakCellNullify1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellNullify2_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellNullify2_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify2_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify2_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify2_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify2_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify2_Test),
    pub Setup: unsafe fn(*mut JSWeakRefsTest_TestWeakCellNullify2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestWeakCellNullify2_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestWeakCellNullify2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestWeakCellNullify2_Test_vtable {
        destroy: JSWeakRefsTest_TestWeakCellNullify2_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestWeakCellNullify2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestWeakCellNullify2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestWeakCellNullify2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellNullify2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weak_cell1 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        let weak_cell2 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        // Like TestWeakCellNullify1 but nullify the WeakCells in opposite order.
        NullifyWeakCell(weak_cell2, isolate);
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::active_cells(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            weak_cell1.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->active_cells() == *weak_cell1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::prev(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::next(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->next())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::cleared_cells(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            weak_cell2.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->cleared_cells() == *weak_cell2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::prev(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::next(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->next())"
        );
        NullifyWeakCell(weak_cell1, isolate);
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->active_cells())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            JSFinalizationRegistry::cleared_cells(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            weak_cell1.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->cleared_cells() == *weak_cell1");
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            WeakCell::next(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            weak_cell2.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"weak_cell1->next() == *weak_cell2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::prev(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->prev())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_62d8f::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            WeakCell::prev(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            weak_cell1.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"weak_cell2->prev() == *weak_cell1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::next(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->next())"
        );
    }
}

pub static JSWeakRefsTest_TestWeakCellNullify2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestWeakCellNullify2_Test_test_info_() {
    *JSWeakRefsTest_TestWeakCellNullify2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d8a);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestWeakCellNullify2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 369);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 369), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 369), unique_ptr_1d8a::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestWeakCellNullify2_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestWeakCellNullify2_Test>::internal_new_d8330());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestWeakCellNullify2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test),
    pub Setup: unsafe fn(
        *mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test_vtable {
        destroy: JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let undefined =
            DirectHandle::<Object>::new_T_669::<ReadOnly<Undefined>>(internal_direct_handle_T_Isolate_ptr_140_2837b::<
                Undefined,
            >(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                isolate,
            ));
        let holdings1 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"holdings1".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings1,
            undefined,
            isolate,
        );
        let holdings2 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"holdings2".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let weak_cell2 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings2,
            undefined,
            isolate,
        );
        let holdings3 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"holdings3".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let weak_cell3 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings3,
            undefined,
            isolate,
        );
        NullifyWeakCell(weak_cell2, isolate);
        NullifyWeakCell(weak_cell3, isolate);
        rt::check!(
            JSFinalizationRegistry::NeedsCleanup(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared1 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared1, holdings3.internal_op_deref_const_1a7e3());
        rt::check!(_cmp, V8_Fatal, c"cleared1 == *holdings3");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::prev(weak_cell3.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell3->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::next(weak_cell3.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell3->next())"
        );
        rt::check!(
            JSFinalizationRegistry::NeedsCleanup(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared2 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared2, holdings2.internal_op_deref_const_1a7e3());
        rt::check!(_cmp, V8_Fatal, c"cleared2 == *holdings2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::prev(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::next(weak_cell2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell2->next())"
        );
        rt::check!(
            !JSFinalizationRegistry::NeedsCleanup(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"!finalization_registry->NeedsCleanup()"
        );
        NullifyWeakCell(weak_cell1, isolate);
        rt::check!(
            JSFinalizationRegistry::NeedsCleanup(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared3 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared3, holdings1.internal_op_deref_const_1a7e3());
        rt::check!(_cmp, V8_Fatal, c"cleared3 == *holdings1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::prev(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                WeakCell::next(weak_cell1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(weak_cell1->next())"
        );
        rt::check!(
            !JSFinalizationRegistry::NeedsCleanup(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"!finalization_registry->NeedsCleanup()"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->active_cells())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
    }
}

pub static JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test_test_info_() {
    *JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cfd6);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestJSFinalizationRegistryPopClearedCellHoldings1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 401);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 401), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 401), unique_ptr_cfd6::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test>::internal_new_2c037());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test),
    pub Setup: unsafe fn(
        *mut JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test_vtable {
        destroy: JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that when all WeakCells for a key are popped, the key is removed from
        // the key map.
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let holdings1 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"holdings1".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings1,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let holdings2 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"holdings2".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let weak_cell2 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings2,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        NullifyWeakCell(weak_cell1, isolate);
        NullifyWeakCell(weak_cell2, isolate);
        // Nullifying doesn't affect the key chains (just moves WeakCells from
        // active_cells to cleared_cells).
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1.internal_op_deref_const_6bcd5()
                )
            ),
        );
        let cleared1 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared1, holdings2.internal_op_deref_const_1a7e3());
        rt::check!(_cmp, V8_Fatal, c"cleared1 == *holdings2");
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell1.internal_op_deref_const_6bcd5()
            )),
        );
        let cleared2 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared2, holdings1.internal_op_deref_const_1a7e3());
        rt::check!(_cmp, V8_Fatal, c"cleared2 == *holdings1");
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test_test_info_() {
    *JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_796b_d796b);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestJSFinalizationRegistryPopClearedCellHoldings2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 459);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 459), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 459), __Cr_unique_ptr_796b_d796b::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test>::internal_new_338fd());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestUnregisterActiveCells_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestUnregisterActiveCells_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveCells_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveCells_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveCells_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveCells_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveCells_Test),
    pub Setup: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveCells_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestUnregisterActiveCells_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestUnregisterActiveCells_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestUnregisterActiveCells_Test_vtable {
        destroy: JSWeakRefsTest_TestUnregisterActiveCells_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestUnregisterActiveCells_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestUnregisterActiveCells_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestUnregisterActiveCells_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestUnregisterActiveCells_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let token2 = CreateKey(c"token2".as_ptr(), isolate);
        let undefined =
            DirectHandle::<Object>::new_T_669::<ReadOnly<Undefined>>(internal_direct_handle_T_Isolate_ptr_140_2837b::<
                Undefined,
            >(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                isolate,
            ));
        let weak_cell1a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let weak_cell1b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let weak_cell2a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token2),
            isolate,
        );
        let weak_cell2b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token2),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            4,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2a.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            0,
            rt::va!(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        // Both weak_cell1a and weak_cell1b removed from active_cells.
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
    }
}

pub static JSWeakRefsTest_TestUnregisterActiveCells_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestUnregisterActiveCells_Test_test_info_() {
    *JSWeakRefsTest_TestUnregisterActiveCells_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_03ec);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestUnregisterActiveCells".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 514);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 514), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 514), unique_ptr_03ec::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestUnregisterActiveCells_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestUnregisterActiveCells_Test>::internal_new_30dfa());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestUnregisterActiveCells_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test),
    pub Setup: unsafe fn(
        *mut JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test_vtable {
        destroy: JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let token2 = CreateKey(c"token2".as_ptr(), isolate);
        let undefined =
            DirectHandle::<Object>::new_T_669::<ReadOnly<Undefined>>(internal_direct_handle_T_Isolate_ptr_140_2837b::<
                Undefined,
            >(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                isolate,
            ));
        let weak_cell1a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let weak_cell1b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let weak_cell2a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token2),
            isolate,
        );
        let weak_cell2b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token2),
            isolate,
        );
        NullifyWeakCell(weak_cell2a, isolate);
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            3,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell2a.internal_op_deref_const_6bcd5()
            )),
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::new_T_669::<JSObject>(token2),
            isolate,
        );
        // Both weak_cell2a and weak_cell2b removed.
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.internal_op_deref_const_6bcd5().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test_test_info_() {
    *JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa97);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestUnregisterActiveAndClearedCells".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 564);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 564), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 564), unique_ptr_fa97::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test>::internal_new_56989());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellUnregisterTwice_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellUnregisterTwice_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterTwice_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterTwice_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterTwice_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterTwice_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterTwice_Test),
    pub Setup:
        unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterTwice_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestWeakCellUnregisterTwice_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestWeakCellUnregisterTwice_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestWeakCellUnregisterTwice_Test_vtable {
        destroy: JSWeakRefsTest_TestWeakCellUnregisterTwice_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestWeakCellUnregisterTwice_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestWeakCellUnregisterTwice_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestWeakCellUnregisterTwice_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellUnregisterTwice_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let undefined =
            DirectHandle::<Object>::new_T_669::<ReadOnly<Undefined>>(internal_direct_handle_T_Isolate_ptr_140_2837b::<
                Undefined,
            >(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                isolate,
            ));
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell1.internal_op_deref_const_6bcd5()
            )),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell1.internal_op_deref_const_6bcd5()
            )),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::new_T_669::<JSObject>(token1),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            0,
            rt::va!(),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::new_T_669::<JSObject>(token1),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JSWeakRefsTest_TestWeakCellUnregisterTwice_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestWeakCellUnregisterTwice_Test_test_info_() {
    *JSWeakRefsTest_TestWeakCellUnregisterTwice_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d9ce);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestWeakCellUnregisterTwice".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 618);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 618), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 618), unique_ptr_d9ce::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestWeakCellUnregisterTwice_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestWeakCellUnregisterTwice_Test>::internal_new_cd68f());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestWeakCellUnregisterTwice_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellUnregisterPopped_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellUnregisterPopped_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterPopped_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterPopped_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterPopped_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterPopped_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterPopped_Test),
    pub Setup:
        unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterPopped_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestWeakCellUnregisterPopped_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestWeakCellUnregisterPopped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestWeakCellUnregisterPopped_Test_vtable {
        destroy: JSWeakRefsTest_TestWeakCellUnregisterPopped_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestWeakCellUnregisterPopped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestWeakCellUnregisterPopped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestWeakCellUnregisterPopped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellUnregisterPopped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let holdings1 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"holdings1".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings1,
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        NullifyWeakCell(weak_cell1, isolate);
        rt::check!(
            JSFinalizationRegistry::NeedsCleanup(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared1 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared1, holdings1.internal_op_deref_const_1a7e3());
        rt::check!(_cmp, V8_Fatal, c"cleared1 == *holdings1");
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            0,
            rt::va!(),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::new_T_669::<JSObject>(token1),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            0,
            rt::va!(),
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JSWeakRefsTest_TestWeakCellUnregisterPopped_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestWeakCellUnregisterPopped_Test_test_info_() {
    *JSWeakRefsTest_TestWeakCellUnregisterPopped_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4763_74763);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestWeakCellUnregisterPopped".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 663);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 663), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 663), __Cr_unique_ptr_4763_74763::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestWeakCellUnregisterPopped_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestWeakCellUnregisterPopped_Test>::internal_new_05c22());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestWeakCellUnregisterPopped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test),
    pub Setup: unsafe fn(
        *mut JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test_vtable {
        destroy: JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle::<HeapObject>::new_T_669::<JSObject>(token1),
            isolate,
        );
    }
}

pub static JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test_test_info_() {
    *JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76b2);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestWeakCellUnregisterNonexistentKey".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 704);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 704), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 704), unique_ptr_76b2::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test>::internal_new_011e5());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRef_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRef_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRef_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRef_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRef_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRef_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRef_Test),
    pub Setup: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRef_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestJSWeakRef_Test_VTABLE: rt::Const<
    (rt::VTable<JSWeakRefsTest_TestJSWeakRef_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestJSWeakRef_Test_vtable {
        destroy: JSWeakRefsTest_TestJSWeakRef_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestJSWeakRef_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestJSWeakRef_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestJSWeakRef_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSWeakRef_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref: Handle<JSWeakRef> = {
            let mut inner_scope = HandleScope::new(isolate);
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let js_object = Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the KeepDuringJob set.
            let inner_weak_ref = ConstructJSWeakRef(
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(js_object),
                isolate,
            );
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                !IsUndefined_Tagged_HeapObject(
                    JSWeakRef::target(inner_weak_ref.internal_op_arrow_const_e867b().op_arrow()).base
                ),
                V8_Fatal,
                c"!IsUndefined(inner_weak_ref->target())"
            );
            HandleScope::internal_CloseAndEscape_T_254_d0f9d::<JSWeakRef>(&raw mut inner_scope, inner_weak_ref)
        };
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_ref->target())"
        );
    }
}

pub static JSWeakRefsTest_TestJSWeakRef_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestJSWeakRef_Test_test_info_() {
    *JSWeakRefsTest_TestJSWeakRef_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_afa7_fafa7);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestJSWeakRef".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 714);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 714), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 714), __Cr_unique_ptr_afa7_fafa7::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestJSWeakRef_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestJSWeakRef_Test>::internal_new_661e7());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestJSWeakRef_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefMinorGC_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefMinorGC_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefMinorGC_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefMinorGC_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefMinorGC_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefMinorGC_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefMinorGC_Test),
    pub Setup: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefMinorGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestJSWeakRefMinorGC_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestJSWeakRefMinorGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestJSWeakRefMinorGC_Test_vtable {
        destroy: JSWeakRefsTest_TestJSWeakRefMinorGC_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestJSWeakRefMinorGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestJSWeakRefMinorGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestJSWeakRefMinorGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSWeakRefMinorGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This test assumes objects reside in the young generation, so that minor GCs
        // can handle them. If scavenger chaos mode is enabled, object may randomly
        // move to the old generation, which will make the test fail.
        if FlagValues::single_generation.to_bool()
            || !(*v8_flags.p()).handle_weak_ref_weakly_in_minor_gc.to_bool()
            || (*v8_flags.p()).scavenger_chaos_mode.to_bool()
        {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref: Handle<JSWeakRef> = {
            let mut inner_scope = HandleScope::new(isolate);
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let js_object = Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the KeepDuringJob set.
            let inner_weak_ref = ConstructJSWeakRef(
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(js_object),
                isolate,
            );
            TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                !IsUndefined_Tagged_HeapObject(
                    JSWeakRef::target(inner_weak_ref.internal_op_arrow_const_e867b().op_arrow()).base
                ),
                V8_Fatal,
                c"!IsUndefined(inner_weak_ref->target())"
            );
            HandleScope::internal_CloseAndEscape_T_254_d0f9d::<JSWeakRef>(&raw mut inner_scope, inner_weak_ref)
        };
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_ref->target())"
        );
    }
}

pub static JSWeakRefsTest_TestJSWeakRefMinorGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestJSWeakRefMinorGC_Test_test_info_() {
    *JSWeakRefsTest_TestJSWeakRefMinorGC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3544);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestJSWeakRefMinorGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 741);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 741), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 741), unique_ptr_3544::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestJSWeakRefMinorGC_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestJSWeakRefMinorGC_Test>::internal_new_bb4ef());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestJSWeakRefMinorGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test),
    pub Setup:
        unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test_vtable {
        destroy: JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref: Handle<JSWeakRef> = {
            let mut inner_scope = HandleScope::new(isolate);
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let js_object = Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the KeepDuringJob set.
            let inner_weak_ref = ConstructJSWeakRef(
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(js_object),
                isolate,
            );
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                !IsUndefined_Tagged_HeapObject(
                    JSWeakRef::target(inner_weak_ref.internal_op_arrow_const_e867b().op_arrow()).base
                ),
                V8_Fatal,
                c"!IsUndefined(inner_weak_ref->target())"
            );
            HandleScope::internal_CloseAndEscape_T_254_d0f9d::<JSWeakRef>(&raw mut inner_scope, inner_weak_ref)
        };
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_ref->target())"
        );
    }
}

pub static JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test_test_info_() {
    *JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e7c);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestJSWeakRefIncrementalMarking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 778);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 778), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 778), unique_ptr_0e7c::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test>::internal_new_f4d9e());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test),
    pub Setup:
        unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test_vtable {
        destroy: JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let mut weak_ref = MakeWeakRefAndKeepDuringJob(isolate);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        // Clears the KeepDuringJob set.
        crate::include::v8_isolate::Isolate::ClearKeptObjects(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_ref->target())"
        );
        weak_ref = MakeWeakRefAndKeepDuringJob(isolate);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        // ClearKeptObjects should be called by PerformMicrotasksCheckpoint.
        crate::include::v8_isolate::Isolate::PerformMicrotaskCheckpoint(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_ref->target())"
        );
        weak_ref = MakeWeakRefAndKeepDuringJob(isolate);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        // ClearKeptObjects should be called by MicrotasksScope::PerformCheckpoint.
        MicrotasksScope::PerformCheckpoint(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_ref->target())"
        );
    }
}

pub static JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test_test_info_() {
    *JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d934_7abdd51f55efd934);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestJSWeakRefKeepDuringJob".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 812);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 812), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 812), __Cr_unique_ptr_d934_7abdd51f55efd934::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test>::internal_new_48bee());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test),
    pub Setup: unsafe fn(
        *mut JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test_vtable {
        destroy: JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref = MakeWeakRefAndKeepDuringJob(isolate);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        // Clears the KeepDuringJob set.
        crate::include::v8_isolate::Isolate::ClearKeptObjects(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_ref->target())"
        );
    }
}

pub static JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test_test_info_() {
    *JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff07);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestJSWeakRefKeepDuringJobIncrementalMarking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 848);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 848), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 848), unique_ptr_ff07::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test>::internal_new_cdb57());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRemoveUnregisterToken_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRemoveUnregisterToken_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_TestRemoveUnregisterToken_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_TestRemoveUnregisterToken_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_TestRemoveUnregisterToken_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_TestRemoveUnregisterToken_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_TestRemoveUnregisterToken_Test),
    pub Setup: unsafe fn(*mut JSWeakRefsTest_TestRemoveUnregisterToken_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_TestRemoveUnregisterToken_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_TestRemoveUnregisterToken_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_TestRemoveUnregisterToken_Test_vtable {
        destroy: JSWeakRefsTest_TestRemoveUnregisterToken_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_TestRemoveUnregisterToken_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_TestRemoveUnregisterToken_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_TestRemoveUnregisterToken_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestRemoveUnregisterToken_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let token2 = CreateKey(c"token2".as_ptr(), isolate);
        let undefined = DirectHandle::<HeapObject>::new_T_669::<ReadOnly<Undefined>>(
            internal_direct_handle_T_Isolate_ptr_140_2837b::<Undefined>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                isolate,
            ),
        );
        let weak_cell1a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            DirectHandle::<Object>::new_T_669::<HeapObject>(undefined),
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let weak_cell1b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            DirectHandle::<Object>::new_T_669::<HeapObject>(undefined),
            DirectHandle::<Object>::new_T_669::<JSObject>(token1),
            isolate,
        );
        let weak_cell2a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            DirectHandle::<Object>::new_T_669::<HeapObject>(undefined),
            DirectHandle::<Object>::new_T_669::<JSObject>(token2),
            isolate,
        );
        let weak_cell2b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            DirectHandle::<Object>::new_T_669::<HeapObject>(undefined),
            DirectHandle::<Object>::new_T_669::<JSObject>(token2),
            isolate,
        );
        NullifyWeakCell(weak_cell2a, isolate);
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            3,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell2a.internal_op_deref_const_6bcd5()
            )),
        );
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        JSFinalizationRegistry::RemoveUnregisterToken::<JSWeakRefsTest_TestRemoveUnregisterToken_Test_TestBody_Lambda>(
            finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSReceiver>(
                token2.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )
            .base,
            isolate,
            JSFinalizationRegistry::kKeepMatchedCellsInRegistry,
            JSWeakRefsTest_TestRemoveUnregisterToken_Test_TestBody_Lambda { _empty: 0 },
            UPDATE_WRITE_BARRIER,
        );
        // Both weak_cell2a and weak_cell2b remain on the weak cell chains.
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            3,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell2b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            1,
            rt::va!(rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                weak_cell2a.internal_op_deref_const_6bcd5()
            )),
        );
        // But both weak_cell2a and weak_cell2b are removed from the key chain.
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            JSFinalizationRegistry::key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.internal_op_deref_const_6bcd5().base.base),
            2,
            rt::va!(
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1b.internal_op_deref_const_6bcd5()
                ),
                rt::word_of::<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>>(
                    weak_cell1a.internal_op_deref_const_6bcd5()
                )
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.internal_op_deref_const_6bcd5().base.base),
            0,
            rt::va!(),
        );
    }
}

pub static JSWeakRefsTest_TestRemoveUnregisterToken_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_TestRemoveUnregisterToken_Test_test_info_() {
    *JSWeakRefsTest_TestRemoveUnregisterToken_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_204d);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestRemoveUnregisterToken".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 874);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 874), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 874), unique_ptr_204d::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_TestRemoveUnregisterToken_Test>>(TestFactoryImpl::<JSWeakRefsTest_TestRemoveUnregisterToken_Test>::internal_new_54d30());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_TestRemoveUnregisterToken_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRemoveUnregisterToken_Test_TestBody_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_UnregisterTokenHeapVerifier_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_UnregisterTokenHeapVerifier_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_UnregisterTokenHeapVerifier_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_UnregisterTokenHeapVerifier_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_UnregisterTokenHeapVerifier_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_UnregisterTokenHeapVerifier_Test),
    pub Setup:
        unsafe fn(*mut JSWeakRefsTest_UnregisterTokenHeapVerifier_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_vtable {
        destroy: JSWeakRefsTest_UnregisterTokenHeapVerifier_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_UnregisterTokenHeapVerifier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_UnregisterTokenHeapVerifier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_UnregisterTokenHeapVerifier_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _outer_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        {
            // Make a new FinalizationRegistry and register two objects with the same
            // unregister token that's unreachable after the IIFE returns.
            let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::RunJS::<Object, WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>, c"var token = {}; var registry = new FinalizationRegistry(function ()  {}); (function () {   let o1 = {};   let o2 = {};   registry.register(o1, {}, token);   registry.register(o2, {}, token); })();".as_ptr());
        }
        // GC so the WeakCell corresponding to o is moved from the active_cells to
        // cleared_cells.
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        {
            // Override the unregister token to make the original object collectible.
            let _scope_2 = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::RunJS::<
                Object,
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *mut WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
                c"token = 0;".as_ptr(),
            );
        }
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        // Pump message loop to run the finalizer task, then the incremental marking
        // task. The finalizer task will pop the WeakCell from the cleared list. This
        // should make the unregister_token slot undefined. That slot is iterated as a
        // custom weak pointer, so if it is not made undefined, the verifier as part
        // of the incremental marking task will crash.
        WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::EmptyMessageQueues(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
    }
}

pub static JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_test_info_() {
    *JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee8a);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"UnregisterTokenHeapVerifier".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 934);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 934), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 934), unique_ptr_ee8a::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_UnregisterTokenHeapVerifier_Test>>(TestFactoryImpl::<JSWeakRefsTest_UnregisterTokenHeapVerifier_Test>::internal_new_dd1a1());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_UnregisterTokenHeapVerifier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_vtable {
    pub destroy: unsafe fn(*mut JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test),
    pub delete: unsafe fn(*mut JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test),
    pub SetUp: unsafe fn(*mut JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test),
    pub TearDown: unsafe fn(*mut JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test),
    pub TestBody: unsafe fn(*mut JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test),
    pub Setup: unsafe fn(
        *mut JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_VTABLE: rt::Const<(
    rt::VTable<JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_vtable {
        destroy: JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test::dtor,
        delete: |p0| unsafe {
            JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _outer_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        {
            // Make a new FinalizationRegistry and register an object with a token.
            let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::RunJS::<Object, WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>, c"var token = {}; var registry = new FinalizationRegistry(function () {}); registry.register({}, undefined, token);".as_ptr());
        }
        // Start incremental marking to activate the marking barrier.
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, false);
        {
            // Make a WeakCell list with length >1, then unregister with the token to
            // the WeakCell from the registry. The linked list manipulation keeps the
            // unregistered WeakCell alive (i.e. not put into cleared_cells) due to the
            // marking barrier from incremental marking. Then make the original token
            // collectible.
            let _scope_2 = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::RunJS::<
                Object,
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *mut WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
                c"registry.register({}); registry.unregister(token); token = 0;".as_ptr(),
            );
        }
        // Trigger GC.
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        // Pump message loop to run the finalizer task, then the incremental marking
        // task. The verifier will verify that live WeakCells don't point to dead
        // unregister tokens.
        WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::EmptyMessageQueues(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
    }
}

pub static JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_test_info_() {
    *JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8f75_f8f75);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"UnregisteredAndUnclearedCellHeapVerifier".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 981);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 981), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(), 981), __Cr_unique_ptr_8f75_f8f75::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test>>(TestFactoryImpl::<JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test>::internal_new_14d20());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}
