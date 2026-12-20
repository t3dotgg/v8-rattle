// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/js-weak-refs-unittest.cc

use crate::builtin::__va_list_tag;
use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::vector::base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_a369b;
use crate::src::common::globals::{allocation_type, garbage_collection_reason, garbage_collector, new_js_object_type};
use crate::src::copies::base::logging::{CmpEQImpl_5af9, CmpGEImpl_i32_i32};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_HeapObject, DirectHandle_JSAny, DirectHandle_JSFinalizationRegistry,
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_String_, DirectHandle_WeakCell, HandleScope, Handle_AllocationSite, Handle_JSWeakRef,
    direct_handle_JSGlobalObject, direct_handle_ReadOnly_Undefined,
};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{collection_type, marking_config_is_forced_gc};
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::gc_tracer::{GCTracer, gc_tracer_marking_type};
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::objects::casting::{
    Cast_0ecc, Cast_JSFunction_Object_Handle, Cast_WeakCell_38d4, Cast_WeakCell_Object_Tagged,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dictionary::Dictionary_ffec;
use crate::src::objects::hash_table::HashTable_ae69;
use crate::src::objects::heap_object::IsWeakCell;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSFinalizationRegistry_Flags, JSWeakRef, WeakCell};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_JSCallable, Tagged_Object, Tagged_SimpleNumberDictionary, Tagged_WeakCell, Tagged_af7b,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_2ed9_712_b2ed9, __Cr_make_unique_47e4_712_b47e4, __Cr_make_unique_605c_712_9605c,
    __Cr_make_unique_b7d6_712_9b7d6, __Cr_unique_ptr_04d9_504d9, __Cr_unique_ptr_796b_d796b,
    __Cr_unique_ptr_afa7_fafa7, __Cr_unique_ptr_d934_7abdd51f55efd934, make_unique_2485, make_unique_266e,
    make_unique_322c, make_unique_3978, make_unique_4449, make_unique_538e, make_unique_551d, make_unique_5bc6,
    make_unique_724f, make_unique_8f38, make_unique_94ad, make_unique_b2fd, make_unique_cec7, make_unique_ee1c,
    make_unique_f7ca, unique_ptr_03ec, unique_ptr_0e7c, unique_ptr_1d8a, unique_ptr_204d, unique_ptr_2c6a,
    unique_ptr_3544, unique_ptr_4763, unique_ptr_76b2, unique_ptr_8f75, unique_ptr_c003, unique_ptr_cfd6,
    unique_ptr_d9ce, unique_ptr_ee8a, unique_ptr_fa97, unique_ptr_ff07,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_7ea7, CmpEQImpl_d30f};
use crate::test_::unittests::copies::src::handles::handles::direct_handle_WeakCell;
use crate::test_::unittests::copies::src::objects::casting::{
    Cast_JSReceiver_JSObject_Tagged, Cast_JSWeakRef_JSObject_Handle, Cast_c98d,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithHeapInternalsAndContext, SuiteApiResolver_TestWithHeapInternalsAndContext,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals};
use crate::test_::unittests::test_utils::{
    TestWithHeapInternalsAndContext, WithInternalIsolateMixin_091f, WithIsolateMixin_WithCppHeap_TestWithPlatform,
    WithIsolateScopeMixin_0583,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn ConstructJSFinalizationRegistry(isolate: *mut Isolate) -> DirectHandle_JSFinalizationRegistry {
    let factory = Isolate::factory(isolate);
    let finalization_registry_name = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_21(
        factory,
        c"FinalizationRegistry".as_ptr() as *const [i8; 21],
        allocation_type::kYoung,
    ));
    let global = direct_handle_JSGlobalObject(
        NativeContext::global_object(Isolate::native_context(isolate).op_arrow().op_arrow()),
        isolate,
    );
    let finalization_registry_fun = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
        Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
            DirectHandle_Name::new_String__DirectHandle_String_(finalization_registry_name),
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    ));
    let finalization_registry = Cast_c98d(
        JSObject::New(
            finalization_registry_fun,
            DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(finalization_registry_fun),
            DirectHandle_AllocationSite::new_AllocationSite(Handle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    );
    // JSObject::New filled all of the internal fields with undefined. Some of
    // them have more restrictive types, so set those now.
    JSFinalizationRegistry::set_native_context(
        finalization_registry.op_arrow().op_arrow(),
        Isolate::native_context(isolate).op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    JSFinalizationRegistry::set_cleanup(
        finalization_registry.op_arrow().op_arrow(),
        Tagged_JSCallable::new_JSFunction(Context::empty_function(
            Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context,
        )),
        UPDATE_WRITE_BARRIER,
    );
    JSFinalizationRegistry::set_flags(
        finalization_registry.op_arrow().op_arrow(),
        JSFinalizationRegistry_Flags::new(0),
    );
    DirectHandle_JSFinalizationRegistry::new_JSFinalizationRegistry(finalization_registry)
}

pub unsafe fn ConstructJSWeakRef(target: DirectHandle_JSReceiver, isolate: *mut Isolate) -> Handle_JSWeakRef {
    let factory = Isolate::factory(isolate);
    let weak_ref_name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::WeakRef_string(
        factory as *mut FactoryBase_Factory,
    ));
    let global = direct_handle_JSGlobalObject(
        NativeContext::global_object(Isolate::native_context(isolate).op_arrow().op_arrow()),
        isolate,
    );
    let weak_ref_fun = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
        Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
            DirectHandle_Name::new_String__DirectHandle_String_(weak_ref_name),
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    ));
    let weak_ref = Cast_JSWeakRef_JSObject_Handle(
        JSObject::New(
            weak_ref_fun,
            DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(weak_ref_fun),
            DirectHandle_AllocationSite::new_AllocationSite(Handle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    );
    JSWeakRef::set_target(
        weak_ref.op_arrow().op_arrow(),
        Tagged_af7b::new_JSReceiver(target.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    weak_ref
}

pub unsafe fn CreateKey(key_prop_value: *const i8, isolate: *mut Isolate) -> DirectHandle_JSObject {
    let factory = Isolate::factory(isolate);
    let key_string = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_11(
        factory,
        c"key_string".as_ptr() as *const [i8; 11],
        allocation_type::kYoung,
    ));
    let key = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        key,
        DirectHandle_Name::new_String__DirectHandle_String_(key_string),
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            key_prop_value,
            allocation_type::kYoung,
        )),
        NONE,
    );
    key
}

pub unsafe fn FinalizationRegistryRegister_DirectHandle_Object(
    finalization_registry: DirectHandle_JSFinalizationRegistry,
    target: DirectHandle_JSObject,
    held_value: DirectHandle_Object,
    unregister_token: DirectHandle_Object,
    isolate: *mut Isolate,
) -> DirectHandle_WeakCell {
    let factory = Isolate::factory(isolate);
    let regfunc = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
        Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSFinalizationRegistry(finalization_registry),
            DirectHandle_Name::new_String_(Factory::NewStringFromStaticChars_9(
                factory,
                c"register".as_ptr() as *const [i8; 9],
                allocation_type::kYoung,
            )),
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut args: [DirectHandle_Object; 3] =
        [DirectHandle_Object::new_JSObject_DirectHandle_JSObject(target), held_value, unregister_token];
    Execution::Call(
        isolate,
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(regfunc),
        DirectHandle_Object::new_JSFinalizationRegistry(finalization_registry),
        base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_a369b(&raw mut args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .ToHandleChecked();
    rt::check!(
        IsWeakCell(JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base),
        V8_Fatal,
        c"IsWeakCell(finalization_registry->active_cells())"
    );
    let weak_cell = direct_handle_WeakCell(
        Cast_WeakCell_38d4(
            JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    weak_cell
}

pub unsafe fn FinalizationRegistryRegister(
    finalization_registry: DirectHandle_JSFinalizationRegistry,
    target: DirectHandle_JSObject,
    isolate: *mut Isolate,
) -> DirectHandle_WeakCell {
    let undefined = DirectHandle_Object::new_ReadOnly_Undefined(direct_handle_ReadOnly_Undefined(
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

pub unsafe fn NullifyWeakCell(weak_cell: DirectHandle_WeakCell, isolate: *mut Isolate) {
    let empty_func = NullifyWeakCell_Lambda { _empty: 0 };
    let _fake_atomic_pause_scope = rt::scoped(FakeAtomicPauseScope::new(Isolate::heap(isolate)));
    WeakCell::internal_Nullify_Lambda_Isolate_ptr_Lambda_306_76f06(
        weak_cell.op_arrow().op_arrow().op_arrow(),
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
    finalization_registry: DirectHandle_JSFinalizationRegistry,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let mut may_need_key_map_shrink: bool = false;
    let weak_cell = JSFinalizationRegistry::PopClearedCell(
        finalization_registry.op_arrow().op_arrow().op_arrow(),
        isolate,
        &raw mut may_need_key_map_shrink,
    );
    WeakCell::holdings(weak_cell.op_arrow()).base
}

// Usage: VerifyWeakCellChain(isolate, list_head, n, cell1, cell2, ..., celln);
// verifies that list_head == cell1 and cell1, cell2, ..., celln. form a list.
pub unsafe fn VerifyWeakCellChain(isolate: *mut Isolate, list_head: Tagged_Object, n_args: i32, va_: rt::Varargs) {
    let _cmp = CmpGEImpl_i32_i32(n_args, 0);
    rt::check!(_cmp, V8_Fatal, c"n_args >= 0");
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    if n_args == 0 {
        rt::check!(IsUndefined(list_head), V8_Fatal, c"IsUndefined(list_head)");
    } else {
        let mut current = Cast_WeakCell_Object_Tagged(
            Tagged_Object::new_usize(rt::va_arg::<usize>(&raw mut args as *mut rt::VaList)),
            SourceLocation::CurrentIfDebug(),
        );
        let _cmp = CmpEQImpl_d30f(current, list_head);
        rt::check!(_cmp, V8_Fatal, c"current == list_head");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(current.op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(current->prev())"
        );
        let mut i: i32 = 1;
        while i < n_args {
            let next = Cast_WeakCell_Object_Tagged(
                Tagged_Object::new_usize(rt::va_arg::<usize>(&raw mut args as *mut rt::VaList)),
                SourceLocation::CurrentIfDebug(),
            );
            let _cmp = CmpEQImpl_7ea7(WeakCell::next(current.op_arrow()), next);
            rt::check!(_cmp, V8_Fatal, c"current->next() == next");
            let _cmp = CmpEQImpl_7ea7(WeakCell::prev(next.op_arrow()), current);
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

// Like VerifyWeakCellChain but verifies the chain created with key_list_prev
// and key_list_next instead of prev and next.
pub unsafe fn VerifyWeakCellKeyChain(
    isolate: *mut Isolate,
    key_map: Tagged_SimpleNumberDictionary,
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
        entry = HashTable_ae69::FindEntry_Isolate(&raw mut (*key_map.op_arrow()).base.base, isolate, key);
    }
    if n_args == 0 {
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
    } else {
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let mut current = Cast_WeakCell_Object_Tagged(
            Tagged_Object::new_usize(rt::va_arg::<usize>(&raw mut args as *mut rt::VaList)),
            SourceLocation::CurrentIfDebug(),
        );
        let list_head = Dictionary_ffec::ValueAt(key_map.op_arrow() as *mut Dictionary_ffec, entry);
        let _cmp = CmpEQImpl_d30f(current, list_head);
        rt::check!(_cmp, V8_Fatal, c"current == list_head");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::key_list_prev(current.op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(current->key_list_prev())"
        );
        let mut i: i32 = 1;
        while i < n_args {
            let next = Cast_WeakCell_Object_Tagged(
                Tagged_Object::new_usize(rt::va_arg::<usize>(&raw mut args as *mut rt::VaList)),
                SourceLocation::CurrentIfDebug(),
            );
            let _cmp = CmpEQImpl_7ea7(WeakCell::key_list_next(current.op_arrow()), next);
            rt::check!(_cmp, V8_Fatal, c"current->key_list_next() == next");
            let _cmp = CmpEQImpl_7ea7(WeakCell::key_list_prev(next.op_arrow()), current);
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

pub unsafe fn MakeWeakRefAndKeepDuringJob(isolate: *mut Isolate) -> Handle_JSWeakRef {
    let mut inner_scope = HandleScope::new(isolate);
    let _inner_scope = rt::guard(&raw mut inner_scope);
    let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let inner_weak_ref =
        ConstructJSWeakRef(DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(js_object), isolate);
    Heap::KeepDuringJob(Isolate::heap(isolate), DirectHandle_HeapObject::new_JSObject(js_object));
    HandleScope::CloseAndEscape_JSWeakRef_Handle(&raw mut inner_scope, inner_weak_ref)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRegister_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestRegister_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // Register a weak reference and verify internal data structures.
        let weak_cell1 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell1.op_deref())),
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::key_list_prev(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell1->key_list_prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::key_list_next(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell1->key_list_next())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
        rt::check!(
            IsUndefined(JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow())),
            V8_Fatal,
            c"IsUndefined(finalization_registry->key_map())"
        );
        // Register another weak reference and verify internal data structures.
        let weak_cell2 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1.op_deref())
            ),
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::key_list_prev(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell2->key_list_prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::key_list_next(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell2->key_list_next())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->cleared_cells())"
        );
        rt::check!(
            IsUndefined(JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow())),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    251,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                251,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                251,
            ),
            unique_ptr_2c6a::release({
                *t_4.p() = make_unique_f7ca();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestRegister_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRegisterWithKey_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestRegisterWithKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let token2 = CreateKey(c"token2".as_ptr(), isolate);
        let undefined = DirectHandle_Object::new_ReadOnly_Undefined(direct_handle_ReadOnly_Undefined(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            isolate,
        ));
        // Register a weak reference with a key and verify internal data structures.
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell1.op_deref())),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.op_deref().base.base),
            0,
            rt::va!(),
        );
        // Register another weak reference with a different key and verify internal
        // data structures.
        let weak_cell2 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token2),
            isolate,
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell1.op_deref())),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.op_deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell2.op_deref())),
        );
        // Register another weak reference with token1 and verify internal data
        // structures.
        let weak_cell3 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell3.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1.op_deref())
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.op_deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell2.op_deref())),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestRegisterWithKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    286,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                286,
            ),
            __Cr_unique_ptr_04d9_504d9::release({
                *t_4.p() = __Cr_make_unique_605c_712_9605c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestRegisterWithKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellNullify1_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellNullify1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weak_cell1 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        let weak_cell2 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        // Nullify the first WeakCell and verify internal data structures.
        NullifyWeakCell(weak_cell1, isolate);
        let _cmp = CmpEQImpl_7ea7(
            JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()),
            weak_cell2.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->active_cells() == *weak_cell2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell2->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell2->next())"
        );
        let _cmp = CmpEQImpl_7ea7(
            JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()),
            weak_cell1.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->cleared_cells() == *weak_cell1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell1->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell1->next())"
        );
        // Nullify the second WeakCell and verify internal data structures.
        NullifyWeakCell(weak_cell2, isolate);
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->active_cells())"
        );
        let _cmp = CmpEQImpl_7ea7(
            JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()),
            weak_cell2.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->cleared_cells() == *weak_cell2");
        let _cmp = CmpEQImpl_7ea7(WeakCell::next(weak_cell2.op_arrow().op_arrow().op_arrow()), weak_cell1.op_deref());
        rt::check!(_cmp, V8_Fatal, c"weak_cell2->next() == *weak_cell1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell2->prev())"
        );
        let _cmp = CmpEQImpl_7ea7(WeakCell::prev(weak_cell1.op_arrow().op_arrow().op_arrow()), weak_cell2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"weak_cell1->prev() == *weak_cell2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestWeakCellNullify1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    336,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                336,
            ),
            unique_ptr_c003::release({
                *t_4.p() = make_unique_538e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestWeakCellNullify1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellNullify2_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellNullify2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weak_cell1 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        let weak_cell2 = FinalizationRegistryRegister(finalization_registry, js_object, isolate);
        // Like TestWeakCellNullify1 but nullify the WeakCells in opposite order.
        NullifyWeakCell(weak_cell2, isolate);
        let _cmp = CmpEQImpl_7ea7(
            JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()),
            weak_cell1.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->active_cells() == *weak_cell1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell1->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell1->next())"
        );
        let _cmp = CmpEQImpl_7ea7(
            JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()),
            weak_cell2.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->cleared_cells() == *weak_cell2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell2->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell2->next())"
        );
        NullifyWeakCell(weak_cell1, isolate);
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->active_cells())"
        );
        let _cmp = CmpEQImpl_7ea7(
            JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()),
            weak_cell1.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"finalization_registry->cleared_cells() == *weak_cell1");
        let _cmp = CmpEQImpl_7ea7(WeakCell::next(weak_cell1.op_arrow().op_arrow().op_arrow()), weak_cell2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"weak_cell1->next() == *weak_cell2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell1->prev())"
        );
        let _cmp = CmpEQImpl_7ea7(WeakCell::prev(weak_cell2.op_arrow().op_arrow().op_arrow()), weak_cell1.op_deref());
        rt::check!(_cmp, V8_Fatal, c"weak_cell2->prev() == *weak_cell1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestWeakCellNullify2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                369,
            ),
            unique_ptr_1d8a::release({
                *t_4.p() = make_unique_cec7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestWeakCellNullify2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let factory = Isolate::factory(isolate);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let undefined = DirectHandle_Object::new_ReadOnly_Undefined(direct_handle_ReadOnly_Undefined(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            isolate,
        ));
        let holdings1 = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"holdings1".as_ptr(),
            allocation_type::kYoung,
        ));
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings1,
            undefined,
            isolate,
        );
        let holdings2 = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"holdings2".as_ptr(),
            allocation_type::kYoung,
        ));
        let weak_cell2 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings2,
            undefined,
            isolate,
        );
        let holdings3 = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"holdings3".as_ptr(),
            allocation_type::kYoung,
        ));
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
            JSFinalizationRegistry::NeedsCleanup(finalization_registry.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared1 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared1, holdings3.op_deref());
        rt::check!(_cmp, V8_Fatal, c"cleared1 == *holdings3");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(weak_cell3.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell3->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(weak_cell3.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell3->next())"
        );
        rt::check!(
            JSFinalizationRegistry::NeedsCleanup(finalization_registry.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared2 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared2, holdings2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"cleared2 == *holdings2");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell2->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(weak_cell2.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell2->next())"
        );
        rt::check!(
            !JSFinalizationRegistry::NeedsCleanup(finalization_registry.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!finalization_registry->NeedsCleanup()"
        );
        NullifyWeakCell(weak_cell1, isolate);
        rt::check!(
            JSFinalizationRegistry::NeedsCleanup(finalization_registry.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared3 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared3, holdings1.op_deref());
        rt::check!(_cmp, V8_Fatal, c"cleared3 == *holdings1");
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::prev(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell1->prev())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(WeakCell::next(weak_cell1.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_cell1->next())"
        );
        rt::check!(
            !JSFinalizationRegistry::NeedsCleanup(finalization_registry.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!finalization_registry->NeedsCleanup()"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base
            ),
            V8_Fatal,
            c"IsUndefined(finalization_registry->active_cells())"
        );
        rt::check!(
            IsUndefined_Tagged_HeapObject(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJSFinalizationRegistryPopClearedCellHoldings1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    401,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                401,
            ),
            unique_ptr_cfd6::release({
                *t_4.p() = make_unique_4449();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that when all WeakCells for a key are popped, the key is removed from
        // the key map.
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let factory = Isolate::factory(isolate);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let holdings1 = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"holdings1".as_ptr(),
            allocation_type::kYoung,
        ));
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings1,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        let holdings2 = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"holdings2".as_ptr(),
            allocation_type::kYoung,
        ));
        let weak_cell2 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings2,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        NullifyWeakCell(weak_cell1, isolate);
        NullifyWeakCell(weak_cell2, isolate);
        // Nullifying doesn't affect the key chains (just moves WeakCells from
        // active_cells to cleared_cells).
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1.op_deref())
            ),
        );
        let cleared1 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared1, holdings2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"cleared1 == *holdings2");
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell1.op_deref())),
        );
        let cleared2 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared2, holdings1.op_deref());
        rt::check!(_cmp, V8_Fatal, c"cleared2 == *holdings1");
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJSFinalizationRegistryPopClearedCellHoldings2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    459,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                459,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                459,
            ),
            __Cr_unique_ptr_796b_d796b::release({
                *t_4.p() = make_unique_8f38();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestJSFinalizationRegistryPopClearedCellHoldings2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestUnregisterActiveCells_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestUnregisterActiveCells_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let token2 = CreateKey(c"token2".as_ptr(), isolate);
        let undefined = DirectHandle_Object::new_ReadOnly_Undefined(direct_handle_ReadOnly_Undefined(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            isolate,
        ));
        let weak_cell1a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        let weak_cell1b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        let weak_cell2a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token2),
            isolate,
        );
        let weak_cell2b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token2),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            4,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell2a.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell2a.op_deref())
            ),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle_HeapObject::new_JSObject(token1),
            isolate,
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            0,
            rt::va!(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell2a.op_deref())
            ),
        );
        // Both weak_cell1a and weak_cell1b removed from active_cells.
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell2a.op_deref())
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestUnregisterActiveCells".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    514,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                514,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                514,
            ),
            unique_ptr_03ec::release({
                *t_4.p() = __Cr_make_unique_b7d6_712_9b7d6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestUnregisterActiveCells_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let token2 = CreateKey(c"token2".as_ptr(), isolate);
        let undefined = DirectHandle_Object::new_ReadOnly_Undefined(direct_handle_ReadOnly_Undefined(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            isolate,
        ));
        let weak_cell1a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        let weak_cell1b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        let weak_cell2a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token2),
            isolate,
        );
        let weak_cell2b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token2),
            isolate,
        );
        NullifyWeakCell(weak_cell2a, isolate);
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            3,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell2a.op_deref())),
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell2a.op_deref())
            ),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle_HeapObject::new_JSObject(token2),
            isolate,
        );
        // Both weak_cell2a and weak_cell2b removed.
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.op_deref().base.base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestUnregisterActiveAndClearedCells".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    564,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                564,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                564,
            ),
            unique_ptr_fa97::release({
                *t_4.p() = make_unique_322c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestUnregisterActiveAndClearedCells_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellUnregisterTwice_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellUnregisterTwice_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let undefined = DirectHandle_Object::new_ReadOnly_Undefined(direct_handle_ReadOnly_Undefined(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            isolate,
        ));
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            undefined,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell1.op_deref())),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell1.op_deref())),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle_HeapObject::new_JSObject(token1),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            0,
            rt::va!(),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle_HeapObject::new_JSObject(token1),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestWeakCellUnregisterTwice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    618,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                618,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                618,
            ),
            unique_ptr_d9ce::release({
                *t_4.p() = make_unique_ee1c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestWeakCellUnregisterTwice_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellUnregisterPopped_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellUnregisterPopped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let factory = Isolate::factory(isolate);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let holdings1 = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"holdings1".as_ptr(),
            allocation_type::kYoung,
        ));
        let weak_cell1 = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            holdings1,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        NullifyWeakCell(weak_cell1, isolate);
        rt::check!(
            JSFinalizationRegistry::NeedsCleanup(finalization_registry.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"finalization_registry->NeedsCleanup()"
        );
        let cleared1 = PopClearedCellHoldings(finalization_registry, isolate);
        let _cmp = CmpEQImpl_5af9(cleared1, holdings1.op_deref());
        rt::check!(_cmp, V8_Fatal, c"cleared1 == *holdings1");
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            0,
            rt::va!(),
        );
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle_HeapObject::new_JSObject(token1),
            isolate,
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            0,
            rt::va!(),
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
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
        rt::temp!(t_4, unique_ptr_4763);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestWeakCellUnregisterPopped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    663,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                663,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                663,
            ),
            unique_ptr_4763::release({
                *t_4.p() = __Cr_make_unique_2ed9_712_b2ed9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestWeakCellUnregisterPopped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        JSFinalizationRegistry::Unregister(
            finalization_registry,
            DirectHandle_HeapObject::new_JSObject(token1),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestWeakCellUnregisterNonexistentKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    704,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                704,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                704,
            ),
            unique_ptr_76b2::release({
                *t_4.p() = make_unique_551d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestWeakCellUnregisterNonexistentKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRef_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSWeakRef_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let mut weak_ref = Handle_JSWeakRef::new();
        {
            let mut inner_scope = HandleScope::new(isolate);
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let js_object = Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the KeepDuringJob set.
            let inner_weak_ref = ConstructJSWeakRef(DirectHandle_JSReceiver::new_JSObject(js_object), isolate);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                !IsUndefined_Tagged_HeapObject(JSWeakRef::target(inner_weak_ref.op_arrow().op_arrow()).base),
                V8_Fatal,
                c"!IsUndefined(inner_weak_ref->target())"
            );
            weak_ref = HandleScope::CloseAndEscape_JSWeakRef_Handle(&raw mut inner_scope, inner_weak_ref);
        }
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJSWeakRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    714,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                714,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                714,
            ),
            __Cr_unique_ptr_afa7_fafa7::release({
                *t_4.p() = make_unique_94ad();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestJSWeakRef_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefMinorGC_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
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
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let mut weak_ref = Handle_JSWeakRef::new();
        {
            let mut inner_scope = HandleScope::new(isolate);
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let js_object = Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the KeepDuringJob set.
            let inner_weak_ref = ConstructJSWeakRef(DirectHandle_JSReceiver::new_JSObject(js_object), isolate);
            TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                !IsUndefined_Tagged_HeapObject(JSWeakRef::target(inner_weak_ref.op_arrow().op_arrow()).base),
                V8_Fatal,
                c"!IsUndefined(inner_weak_ref->target())"
            );
            weak_ref = HandleScope::CloseAndEscape_JSWeakRef_Handle(&raw mut inner_scope, inner_weak_ref);
        }
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJSWeakRefMinorGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    741,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                741,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                741,
            ),
            unique_ptr_3544::release({
                *t_4.p() = make_unique_266e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestJSWeakRefMinorGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let mut weak_ref = Handle_JSWeakRef::new();
        {
            let mut inner_scope = HandleScope::new(isolate);
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let js_object = Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            // This doesn't add the target into the KeepDuringJob set.
            let inner_weak_ref = ConstructJSWeakRef(DirectHandle_JSReceiver::new_JSObject(js_object), isolate);
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                !IsUndefined_Tagged_HeapObject(JSWeakRef::target(inner_weak_ref.op_arrow().op_arrow()).base),
                V8_Fatal,
                c"!IsUndefined(inner_weak_ref->target())"
            );
            weak_ref = HandleScope::CloseAndEscape_JSWeakRef_Handle(&raw mut inner_scope, inner_weak_ref);
        }
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJSWeakRefIncrementalMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    778,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                778,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                778,
            ),
            unique_ptr_0e7c::release({
                *t_4.p() = __Cr_make_unique_47e4_712_b47e4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestJSWeakRefIncrementalMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let mut weak_ref = MakeWeakRefAndKeepDuringJob(isolate);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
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
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_ref->target())"
        );
        weak_ref = MakeWeakRefAndKeepDuringJob(isolate);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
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
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsUndefined(weak_ref->target())"
        );
        weak_ref = MakeWeakRefAndKeepDuringJob(isolate);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        // ClearKeptObjects should be called by MicrotasksScope::PerformCheckpoint.
        MicrotasksScope::PerformCheckpoint(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJSWeakRefKeepDuringJob".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    812,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                812,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                812,
            ),
            __Cr_unique_ptr_d934_7abdd51f55efd934::release({
                *t_4.p() = make_unique_3978();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestJSWeakRefKeepDuringJob_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let weak_ref = MakeWeakRefAndKeepDuringJob(isolate);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
            V8_Fatal,
            c"!IsUndefined(weak_ref->target())"
        );
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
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
            IsUndefined_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow().op_arrow()).base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJSWeakRefKeepDuringJobIncrementalMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    848,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                848,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                848,
            ),
            unique_ptr_ff07::release({
                *t_4.p() = make_unique_5bc6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestJSWeakRefKeepDuringJobIncrementalMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_TestRemoveUnregisterToken_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_TestRemoveUnregisterToken_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _outer_scope = rt::scoped(HandleScope::new(isolate));
        let finalization_registry = ConstructJSFinalizationRegistry(isolate);
        let js_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let token1 = CreateKey(c"token1".as_ptr(), isolate);
        let token2 = CreateKey(c"token2".as_ptr(), isolate);
        let undefined = DirectHandle_HeapObject::new_ReadOnly_Undefined(direct_handle_ReadOnly_Undefined(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            isolate,
        ));
        let weak_cell1a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(undefined),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        let weak_cell1b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(undefined),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token1),
            isolate,
        );
        let weak_cell2a = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(undefined),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token2),
            isolate,
        );
        let weak_cell2b = FinalizationRegistryRegister_DirectHandle_Object(
            finalization_registry,
            js_object,
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(undefined),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(token2),
            isolate,
        );
        NullifyWeakCell(weak_cell2a, isolate);
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            3,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell2a.op_deref())),
        );
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell2a.op_deref())
            ),
        );
        JSFinalizationRegistry::internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_a25ab(finalization_registry.op_arrow().op_arrow().op_arrow(), Cast_JSReceiver_JSObject_Tagged(token2.op_deref(), SourceLocation::CurrentIfDebug()).base, isolate, JSFinalizationRegistry::kKeepMatchedCellsInRegistry, JSWeakRefsTest_TestRemoveUnregisterToken_Test_TestBody_Lambda { _empty: 0 }, UPDATE_WRITE_BARRIER);
        // Both weak_cell2a and weak_cell2b remain on the weak cell chains.
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::active_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            3,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell2b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellChain(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFinalizationRegistry::cleared_cells(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            1,
            rt::va!(rt::word_of::<Tagged_WeakCell>(weak_cell2a.op_deref())),
        );
        // But both weak_cell2a and weak_cell2b are removed from the key chain.
        let key_map = Cast_0ecc(
            JSFinalizationRegistry::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token1.op_deref().base.base),
            2,
            rt::va!(
                rt::word_of::<Tagged_WeakCell>(weak_cell1b.op_deref()),
                rt::word_of::<Tagged_WeakCell>(weak_cell1a.op_deref())
            ),
        );
        VerifyWeakCellKeyChain(
            isolate,
            key_map,
            Tagged_Object::new_TaggedImpl_1_usize(token2.op_deref().base.base),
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
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestRemoveUnregisterToken".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    874,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                874,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                874,
            ),
            unique_ptr_204d::release({
                *t_4.p() = make_unique_724f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_TestRemoveUnregisterToken_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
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
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let _outer_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        {
            // Make a new FinalizationRegistry and register two objects with the same
            // unregister token that's unreachable after the IIFE returns.
            let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixin_091f::RunJS_Object(this as *mut WithInternalIsolateMixin_091f, c"var token = {}; var registry = new FinalizationRegistry(function ()  {}); (function () {   let o1 = {};   let o2 = {};   registry.register(o1, {}, token);   registry.register(o2, {}, token); })();".as_ptr());
        }
        // GC so the WeakCell corresponding to o is moved from the active_cells to
        // cleared_cells.
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        {
            // Override the unregister token to make the original object collectible.
            let _scope_2 = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixin_091f::RunJS_Object(
                this as *mut WithInternalIsolateMixin_091f,
                c"token = 0;".as_ptr(),
            );
        }
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        // Pump message loop to run the finalizer task, then the incremental marking
        // task. The finalizer task will pop the WeakCell from the cleared list. This
        // should make the unregister_token slot undefined. That slot is iterated as a
        // custom weak pointer, so if it is not made undefined, the verifier as part
        // of the incremental marking task will crash.
        WithIsolateScopeMixin_0583::EmptyMessageQueues(this as *mut WithIsolateScopeMixin_0583);
    }
}

pub static JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_test_info_() {
    *JSWeakRefsTest_UnregisterTokenHeapVerifier_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee8a);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnregisterTokenHeapVerifier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    934,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                934,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                934,
            ),
            unique_ptr_ee8a::release({
                *t_4.p() = make_unique_2485();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_UnregisterTokenHeapVerifier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test {
    pub base: TestWithHeapInternalsAndContext,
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
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let _outer_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        {
            // Make a new FinalizationRegistry and register an object with a token.
            let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            WithInternalIsolateMixin_091f::RunJS_Object(this as *mut WithInternalIsolateMixin_091f, c"var token = {}; var registry = new FinalizationRegistry(function () {}); registry.register({}, undefined, token);".as_ptr());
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
            WithInternalIsolateMixin_091f::RunJS_Object(
                this as *mut WithInternalIsolateMixin_091f,
                c"registry.register({}); registry.unregister(token); token = 0;".as_ptr(),
            );
        }
        // Trigger GC.
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        // Pump message loop to run the finalizer task, then the incremental marking
        // task. The verifier will verify that live WeakCells don't point to dead
        // unregister tokens.
        WithIsolateScopeMixin_0583::EmptyMessageQueues(this as *mut WithIsolateScopeMixin_0583);
    }
}

pub static JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_test_info_() {
    *JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f75);
        string::ctor_0(t_1.p(), c"JSWeakRefsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnregisteredAndUnclearedCellHeapVerifier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    981,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                981,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/js-weak-refs-unittest.cc".as_ptr(),
                981,
            ),
            unique_ptr_8f75::release({
                *t_4.p() = make_unique_b2fd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSWeakRefsTest_UnregisteredAndUnclearedCellHeapVerifier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}
