// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-utils.cc, test/unittests/heap/cppgc-js/unified-heap-utils.h

use crate::instance_types;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::heap::{Heap_SweepingType, heap_sweeping_type};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, Local, MaybeLocal};
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, Signature, constructor_behavior};
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_void_ptr_void_ptr, V8_Fatal, base_CmpEQImpl_T_T_424_eb435};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::{EmbedderStackStateScope, Heap, embedder_stack_state_origin};
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d1ea1;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::sandbox::cppheap_pointer_tag::kTagForTesting;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithHeapInternals};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithInternalIsolateMixin, WithInternalIsolateMixin_4ce3, WithInternalIsolateMixin_9c7e,
    WithInternalIsolateMixin_b23e, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};

impl WrapperHelper {
    /// Sets up a V8 API object so that it points back to a C++ object. The setup
    /// used is recognized by the GC and references will be followed for liveness
    /// analysis (marking) as well as tooling (snapshot).
    pub unsafe fn CreateWrapper(
        context: Local<Context>,
        wrappable_object: *mut rt::c_void,
        class_name: *const i8,
    ) -> Local<Object> {
        let isolate = Isolate::GetCurrent();
        rt::local!(scope, EscapableHandleScope);
        EscapableHandleScope::ctor(scope, isolate);
        let _scope = rt::guard(scope);
        let function_t = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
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
                Local::<FunctionTemplate>::op_arrow(&raw const function_t),
                MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    class_name,
                    new_string_type::kNormal,
                    -1,
                )),
            );
        }
        let function = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const function_t),
            context,
        ));
        let instance = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&raw const function),
            context,
        ));
        Self::SetWrappableConnection(isolate, instance, wrappable_object);
        rt::check!(!instance.base.base.IsEmpty(), V8_Fatal, c"!instance.IsEmpty()");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(wrappable_object, Self::ReadWrappablePointer(isolate, instance));
        rt::check!(_cmp, V8_Fatal, c"wrappable_object == ReadWrappablePointer(isolate, instance)");
        let js_obj = Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const instance), false);
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            instance_types::JS_API_OBJECT_TYPE,
            Map::instance_type(
                HeapObject::map(js_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"i::JS_API_OBJECT_TYPE == js_obj->map()->instance_type()");
        EscapableHandleScope::Escape::<Object>(scope, instance)
    }

    /// Resets the connection of a wrapper (JS) to its wrappable (C++), meaning
    /// that the wrappable object is not longer kept alive by the wrapper object.
    pub unsafe fn ResetWrappableConnection(isolate: *mut Isolate, api_object: Local<Object>) {
        let js_obj = Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const api_object), false);
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new(internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                js_obj.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )),
            IsolateForPointerCompression::new_Isolate(isolate as *mut crate::src::execution::isolate::Isolate),
            std::ptr::null_mut::<rt::c_void>(),
            kTagForTesting,
        );
    }

    /// Sets up the connection of a wrapper (JS) to its wrappable (C++). Does not
    /// emit any possibly needed write barrier.
    pub unsafe fn SetWrappableConnection(isolate: *mut Isolate, api_object: Local<Object>, instance: *mut rt::c_void) {
        let js_obj = Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const api_object), false);
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new(internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                js_obj.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )),
            IsolateForPointerCompression::new_Isolate(isolate as *mut crate::src::execution::isolate::Isolate),
            instance,
            kTagForTesting,
        );
    }

    pub unsafe fn ReadWrappablePointer(isolate: *mut Isolate, api_object: Local<Object>) -> *mut rt::c_void {
        let js_obj = Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const api_object), false);
        CppHeapObjectWrapper::new(internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            js_obj.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        ))
        .GetCppHeapWrappable(
            IsolateForPointerCompression::new_Isolate(isolate as *mut crate::src::execution::isolate::Isolate),
            kAnyCppHeapPointer,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeap<TMixin> {
    pub base: TMixin,
}

pub type WithUnifiedHeap_2329 = WithUnifiedHeap<WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_9c7e>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeap_vtable<TMixin> {
    pub destroy: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub delete: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub SetUp: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub TearDown: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub TestBody: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub Setup: unsafe fn(*mut WithUnifiedHeap<TMixin>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub type WithUnifiedHeap_2329_vtable =
    WithUnifiedHeap_vtable<WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_9c7e>>>;

pub static WithUnifiedHeap_2329_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeap_2329_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithUnifiedHeap_2329_vtable {
            destroy: WithUnifiedHeap_2329::internal_dtor_8bba3,
            delete: |p0| unsafe {
                WithUnifiedHeap_2329::internal_dtor_8bba3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

pub static UnifiedHeapTest_VTABLE: rt::Const<(
    rt::VTable<WithUnifiedHeap_vtable<WithContextMixin<TestWithHeapInternals>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithUnifiedHeap_vtable::<WithContextMixin<TestWithHeapInternals>> {
        destroy: WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71,
        delete: |p0| unsafe {
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub type WithUnifiedHeap_8bcf = WithUnifiedHeap<WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_4ce3>>>;

pub type WithUnifiedHeap_8bcf_vtable =
    WithUnifiedHeap_vtable<WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_4ce3>>>;

pub static WithUnifiedHeap_8bcf_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeap_8bcf_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithUnifiedHeap_8bcf_vtable {
            destroy: WithUnifiedHeap_8bcf::internal_dtor_c6a4d,
            delete: |p0| unsafe {
                WithUnifiedHeap_8bcf::internal_dtor_c6a4d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

pub type WithUnifiedHeap_89ff = WithUnifiedHeap<WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_b23e>>>;

pub type WithUnifiedHeap_89ff_vtable =
    WithUnifiedHeap_vtable<WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_b23e>>>;

pub static WithUnifiedHeap_89ff_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeap_89ff_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithUnifiedHeap_89ff_vtable {
            destroy: WithUnifiedHeap_89ff::internal_dtor_3b2fa,
            delete: |p0| unsafe {
                WithUnifiedHeap_89ff::internal_dtor_3b2fa(p0);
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
    pub unsafe fn internal_ctor_bb43b(this: *mut Self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixin_9c7e>>::v8_ctor_33ae9(
            this as *mut WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_9c7e>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithUnifiedHeap_2329_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_8bba3(this: *mut Self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixin_9c7e>>::v8_dtor_45ab2(
            this as *mut WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_9c7e>>,
        );
    }
}

impl WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>> {
    #[inline]
    pub unsafe fn internal_ctor_f1083(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) = &raw const UnifiedHeapTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_17a71(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }

    #[inline]
    pub unsafe fn CollectGarbageWithEmbedderStack(this: *mut Self, sweeping_type: Heap_SweepingType) {
        rt::local!(stack_scope, EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            stack_scope,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kMayContainHeapPointers,
        );
        let _stack_scope = rt::guard(stack_scope);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        if sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(HeapBase::sweeper(CppHeap::AsBase(Self::cpp_heap(this))));
        }
    }

    #[inline]
    pub unsafe fn CollectYoungGarbageWithEmbedderStack(this: *mut Self, sweeping_type: Heap_SweepingType) {
        rt::local!(stack_scope, EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            stack_scope,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kMayContainHeapPointers,
        );
        let _stack_scope = rt::guard(stack_scope);
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        if sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(HeapBase::sweeper(CppHeap::AsBase(Self::cpp_heap(this))));
        }
    }

    #[inline]
    pub unsafe fn CollectYoungGarbageWithoutEmbedderStack(this: *mut Self, sweeping_type: Heap_SweepingType) {
        rt::local!(stack_scope, EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            stack_scope,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kNoHeapPointers,
        );
        let _stack_scope = rt::guard(stack_scope);
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        if sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(HeapBase::sweeper(CppHeap::AsBase(Self::cpp_heap(this))));
        }
    }
}

impl WithUnifiedHeap_8bcf {
    #[inline]
    pub unsafe fn internal_ctor_28f31(this: *mut Self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixin_4ce3>>::v8_ctor_4c953(
            this as *mut WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_4ce3>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithUnifiedHeap_8bcf_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_c6a4d(this: *mut Self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixin_4ce3>>::v8_dtor_5e00b(
            this as *mut WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_4ce3>>,
        );
    }
}

impl WithUnifiedHeap_89ff {
    #[inline]
    pub unsafe fn internal_ctor_080dc(this: *mut Self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixin_b23e>>::v8_ctor_78271(
            this as *mut WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_b23e>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithUnifiedHeap_89ff_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_3b2fa(this: *mut Self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixin_b23e>>::v8_dtor_61b0f(
            this as *mut WithContextMixin<WithHeapInternals<WithInternalIsolateMixin_b23e>>,
        );
    }
}

impl<T: Copy>
    WithUnifiedHeap<
        WithContextMixin<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T>>>>>,
    >
{
    #[inline]
    pub unsafe fn CollectGarbageWithoutEmbedderStack(this: *mut Self, sweeping_type: Heap_SweepingType) {
        rt::local!(stack_scope, EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            stack_scope,
            WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T>>>>::heap(
                this as *const WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T>>>>,
            ),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kNoHeapPointers,
        );
        let _stack_scope = rt::guard(stack_scope);
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T>>>>::InvokeMajorGC(
            this as *mut WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T>>>>,
        );
        if sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(HeapBase::sweeper(CppHeap::AsBase(Self::cpp_heap(this))));
        }
    }

    #[inline]
    pub unsafe fn cpp_heap(this: *const Self) -> *mut CppHeap {
        CppHeap::From(Heap::cpp_heap(crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<T>>,
        >::isolate::<T, 0>(
            this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T>>>,
        ))))
    }

    #[inline]
    pub unsafe fn allocation_handle(this: *mut Self) -> *mut AllocationHandle {
        HeapBase::object_allocator(Self::cpp_heap(this) as *mut HeapBase) as *mut AllocationHandle
    }
}

/// Helpers for managed wrappers using a single header field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperHelper {
    pub _empty: u8,
}

impl WrapperHelper {
    #[inline]
    pub unsafe fn UnwrapAs<T: Copy>(isolate: *mut Isolate, api_object: Local<Object>) -> *mut T {
        Self::ReadWrappablePointer(isolate, api_object) as *mut T
    }
}
