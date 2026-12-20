// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-utils.cc, test/unittests/heap/cppgc-js/unified-heap-utils.h

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::heap::{Heap_SweepingType, heap_sweeping_type};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    EscapableHandleScope, Local_Context, Local_Data, Local_Function, Local_FunctionTemplate, Local_Object,
    Local_Signature, MaybeLocal_Function, MaybeLocal_Object, MaybeLocal_String_,
};
use crate::include::v8_object::side_effect_type;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_void_ptr_void_ptr, V8_Fatal};
use crate::src::copies::base::logging::CmpEQImpl_InstanceType_InstanceType;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::{EmbedderStackStateScope, Heap, embedder_stack_state_origin};
use crate::src::objects::casting::Cast_JSObject_JSReceiver_Tagged;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::JS_API_OBJECT_TYPE;
use crate::src::objects::map::Map;
use crate::src::sandbox::cppheap_pointer_tag::kTagForTesting;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{GCedWithJSRef, WrappedContext};
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithHeapInternals_bd92};
use crate::test_::unittests::test_utils::{
    TestWithHeapInternalsAndContext, WithContextMixin_0480, WithContextMixin_1866, WithContextMixin_5831,
    WithInternalIsolateMixin_091f, WithInternalIsolateMixin_9c7e, WithInternalIsolateMixin_b23e,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};

impl WrapperHelper {
    // static
    pub unsafe fn CreateWrapper(
        context: Local_Context,
        wrappable_object: *mut rt::c_void,
        class_name: *const i8,
    ) -> Local_Object {
        let isolate = Isolate::GetCurrent();
        let mut scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut scope, isolate);
        let _scope = rt::guard(&raw mut scope);
        let function_t = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        if !class_name.is_null() && rt::strlen(class_name) != 0 {
            FunctionTemplate::SetClassName(
                Local_FunctionTemplate::op_arrow(&raw const function_t),
                MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    class_name,
                    new_string_type::kNormal,
                    -1,
                )),
            );
        }
        let function = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const function_t),
            context,
        ));
        let instance = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const function),
            context,
        ));
        Self::SetWrappableConnection(isolate, instance, wrappable_object);
        rt::check!(!instance.base.base.IsEmpty(), V8_Fatal, c"!instance.IsEmpty()");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(wrappable_object, Self::ReadWrappablePointer(isolate, instance));
        rt::check!(_cmp, V8_Fatal, c"wrappable_object == ReadWrappablePointer(isolate, instance)");
        let js_obj = Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const instance), false);
        let _cmp = CmpEQImpl_InstanceType_InstanceType(
            JS_API_OBJECT_TYPE,
            Map::instance_type(
                HeapObject::map(js_obj.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"i::JS_API_OBJECT_TYPE == js_obj->map()->instance_type()");
        EscapableHandleScope::Escape_Object(&raw mut scope, instance)
    }

    // static
    pub unsafe fn ResetWrappableConnection(isolate: *mut Isolate, api_object: Local_Object) {
        let js_obj = Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const api_object), false);
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new(Cast_JSObject_JSReceiver_Tagged(
                js_obj.op_deref(),
                SourceLocation::CurrentIfDebug(),
            )),
            IsolateForPointerCompression::new_Isolate(isolate as *mut crate::src::execution::isolate::Isolate),
            std::ptr::null_mut::<rt::c_void>(),
            kTagForTesting,
        );
    }

    // static
    pub unsafe fn SetWrappableConnection(isolate: *mut Isolate, api_object: Local_Object, instance: *mut rt::c_void) {
        let js_obj = Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const api_object), false);
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new(Cast_JSObject_JSReceiver_Tagged(
                js_obj.op_deref(),
                SourceLocation::CurrentIfDebug(),
            )),
            IsolateForPointerCompression::new_Isolate(isolate as *mut crate::src::execution::isolate::Isolate),
            instance,
            kTagForTesting,
        );
    }

    // static
    pub unsafe fn ReadWrappablePointer(isolate: *mut Isolate, api_object: Local_Object) -> *mut rt::c_void {
        let js_obj = Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const api_object), false);
        CppHeapObjectWrapper::new(Cast_JSObject_JSReceiver_Tagged(js_obj.op_deref(), SourceLocation::CurrentIfDebug()))
            .GetCppHeapWrappable(
                IsolateForPointerCompression::new_Isolate(isolate as *mut crate::src::execution::isolate::Isolate),
                kAnyCppHeapPointer,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeap_2329 {
    pub base: WithContextMixin_1866,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeap_2329_vtable {
    pub destroy: unsafe fn(*mut WithUnifiedHeap_2329),
    pub delete: unsafe fn(*mut WithUnifiedHeap_2329),
    pub SetUp: unsafe fn(*mut WithUnifiedHeap_2329),
    pub TearDown: unsafe fn(*mut WithUnifiedHeap_2329),
    pub TestBody: unsafe fn(*mut WithUnifiedHeap_2329),
    pub Setup: unsafe fn(*mut WithUnifiedHeap_2329) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithUnifiedHeap_2329_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeap_2329_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithUnifiedHeap_2329_vtable {
            destroy: WithUnifiedHeap_2329::dtor,
            delete: |p0| unsafe {
                WithUnifiedHeap_2329::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest),
    pub delete: unsafe fn(*mut UnifiedHeapTest),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest),
    pub Setup: unsafe fn(*mut UnifiedHeapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_VTABLE: rt::Const<(rt::VTable<UnifiedHeapTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_vtable {
        destroy: UnifiedHeapTest::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeap_8bcf {
    pub base: WithContextMixin_5831,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeap_8bcf_vtable {
    pub destroy: unsafe fn(*mut WithUnifiedHeap_8bcf),
    pub delete: unsafe fn(*mut WithUnifiedHeap_8bcf),
    pub SetUp: unsafe fn(*mut WithUnifiedHeap_8bcf),
    pub TearDown: unsafe fn(*mut WithUnifiedHeap_8bcf),
    pub TestBody: unsafe fn(*mut WithUnifiedHeap_8bcf),
    pub Setup: unsafe fn(*mut WithUnifiedHeap_8bcf) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithUnifiedHeap_8bcf_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeap_8bcf_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithUnifiedHeap_8bcf_vtable {
            destroy: WithUnifiedHeap_8bcf::dtor,
            delete: |p0| unsafe {
                WithUnifiedHeap_8bcf::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeap_89ff {
    pub base: WithContextMixin_0480,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeap_89ff_vtable {
    pub destroy: unsafe fn(*mut WithUnifiedHeap_89ff),
    pub delete: unsafe fn(*mut WithUnifiedHeap_89ff),
    pub SetUp: unsafe fn(*mut WithUnifiedHeap_89ff),
    pub TearDown: unsafe fn(*mut WithUnifiedHeap_89ff),
    pub TestBody: unsafe fn(*mut WithUnifiedHeap_89ff),
    pub Setup: unsafe fn(*mut WithUnifiedHeap_89ff) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithUnifiedHeap_89ff_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeap_89ff_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithUnifiedHeap_89ff_vtable {
            destroy: WithUnifiedHeap_89ff::dtor,
            delete: |p0| unsafe {
                WithUnifiedHeap_89ff::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithUnifiedHeap_2329 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_1866::ctor(this as *mut WithContextMixin_1866);
        *(this as *mut *const rt::Table) = &raw const WithUnifiedHeap_2329_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl UnifiedHeapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) = &raw const UnifiedHeapTest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithUnifiedHeap_8bcf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_5831::ctor(this as *mut WithContextMixin_5831);
        *(this as *mut *const rt::Table) = &raw const WithUnifiedHeap_8bcf_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithUnifiedHeap_89ff {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_0480::ctor(this as *mut WithContextMixin_0480);
        *(this as *mut *const rt::Table) = &raw const WithUnifiedHeap_89ff_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithUnifiedHeap_2329 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_1866::dtor(this as *mut WithContextMixin_1866); }
}

impl UnifiedHeapTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

impl WithUnifiedHeap_8bcf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_5831::dtor(this as *mut WithContextMixin_5831); }
}

impl WithUnifiedHeap_89ff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_0480::dtor(this as *mut WithContextMixin_0480); }
}

impl UnifiedHeapTest {
    #[inline]
    pub unsafe fn CollectGarbageWithEmbedderStack(this: *mut Self, sweeping_type: Heap_SweepingType) {
        let mut stack_scope = rt::room!(EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            &raw mut stack_scope,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kMayContainHeapPointers,
        );
        let _stack_scope = rt::guard(&raw mut stack_scope);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        if sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(HeapBase::sweeper(CppHeap::AsBase(Self::cpp_heap(this))));
        }
    }
}

impl WithUnifiedHeap_2329 {
    #[inline]
    pub unsafe fn CollectGarbageWithoutEmbedderStack(this: *mut Self, sweeping_type: Heap_SweepingType) {
        let mut stack_scope = rt::room!(EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            &raw mut stack_scope,
            WithHeapInternals_bd92::heap(this as *const WithHeapInternals_bd92),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kNoHeapPointers,
        );
        let _stack_scope = rt::guard(&raw mut stack_scope);
        WithHeapInternals_bd92::InvokeMajorGC(this as *mut WithHeapInternals_bd92);
        if sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(HeapBase::sweeper(CppHeap::AsBase(Self::cpp_heap(this))));
        }
    }
}

impl UnifiedHeapTest {
    #[inline]
    pub unsafe fn CollectGarbageWithoutEmbedderStack(this: *mut Self, sweeping_type: Heap_SweepingType) {
        let mut stack_scope = rt::room!(EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            &raw mut stack_scope,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kNoHeapPointers,
        );
        let _stack_scope = rt::guard(&raw mut stack_scope);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        if sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(HeapBase::sweeper(CppHeap::AsBase(Self::cpp_heap(this))));
        }
    }

    #[inline]
    pub unsafe fn CollectYoungGarbageWithEmbedderStack(this: *mut Self, sweeping_type: Heap_SweepingType) {
        let mut stack_scope = rt::room!(EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            &raw mut stack_scope,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kMayContainHeapPointers,
        );
        let _stack_scope = rt::guard(&raw mut stack_scope);
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        if sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(HeapBase::sweeper(CppHeap::AsBase(Self::cpp_heap(this))));
        }
    }

    #[inline]
    pub unsafe fn CollectYoungGarbageWithoutEmbedderStack(this: *mut Self, sweeping_type: Heap_SweepingType) {
        let mut stack_scope = rt::room!(EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            &raw mut stack_scope,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kNoHeapPointers,
        );
        let _stack_scope = rt::guard(&raw mut stack_scope);
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        if sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(HeapBase::sweeper(CppHeap::AsBase(Self::cpp_heap(this))));
        }
    }
}

impl WithUnifiedHeap_2329 {
    #[inline]
    pub unsafe fn cpp_heap(this: *const Self) -> *mut CppHeap {
        CppHeap::From(Heap::cpp_heap(crate::src::execution::isolate::Isolate::heap(
            WithInternalIsolateMixin_9c7e::isolate(this as *const WithInternalIsolateMixin_9c7e),
        )))
    }
}

impl UnifiedHeapTest {
    #[inline]
    pub unsafe fn cpp_heap(this: *const Self) -> *mut CppHeap {
        CppHeap::From(Heap::cpp_heap(crate::src::execution::isolate::Isolate::heap(
            WithInternalIsolateMixin_091f::isolate(this as *const WithInternalIsolateMixin_091f),
        )))
    }
}

impl WithUnifiedHeap_89ff {
    #[inline]
    pub unsafe fn cpp_heap(this: *const Self) -> *mut CppHeap {
        CppHeap::From(Heap::cpp_heap(crate::src::execution::isolate::Isolate::heap(
            WithInternalIsolateMixin_b23e::isolate(this as *const WithInternalIsolateMixin_b23e),
        )))
    }
}

impl WithUnifiedHeap_2329 {
    #[inline]
    pub unsafe fn allocation_handle(this: *mut Self) -> *mut AllocationHandle {
        HeapBase::object_allocator(Self::cpp_heap(this) as *mut HeapBase) as *mut AllocationHandle
    }
}

impl UnifiedHeapTest {
    #[inline]
    pub unsafe fn allocation_handle(this: *mut Self) -> *mut AllocationHandle {
        HeapBase::object_allocator(Self::cpp_heap(this) as *mut HeapBase) as *mut AllocationHandle
    }
}

impl WithUnifiedHeap_89ff {
    #[inline]
    pub unsafe fn allocation_handle(this: *mut Self) -> *mut AllocationHandle {
        HeapBase::object_allocator(Self::cpp_heap(this) as *mut HeapBase) as *mut AllocationHandle
    }
}

// Helpers for managed wrappers using a single header field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperHelper {
    pub _empty: u8,
}

impl WrapperHelper {
    #[inline]
    pub unsafe fn UnwrapAs_GCedWithJSRef(isolate: *mut Isolate, api_object: Local_Object) -> *mut GCedWithJSRef {
        Self::ReadWrappablePointer(isolate, api_object) as *mut GCedWithJSRef
    }

    #[inline]
    pub unsafe fn UnwrapAs_WrappedContext(isolate: *mut Isolate, api_object: Local_Object) -> *mut WrappedContext {
        Self::ReadWrappablePointer(isolate, api_object) as *mut WrappedContext
    }
}
