// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-utils.cc, test/unittests/heap/cppgc-js/unified-heap-utils.h

use std::ptr;
use crate::instance_types;
use crate::include::v8_isolate;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{EscapableHandleScope, Local};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::execution::isolate;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope};
use crate::src::objects::casting::cast;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::sandbox::cppheap_pointer_tag::TAG_FOR_TESTING;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::test_::unittests::heap::heap_utils::{
    TestWithHeapInternals, WithHeapInternals, WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap,
    WithHeapInternalsWithCppHeapWithCustomSpace, WithHeapInternalsWithCppHeapWithCustomSpace_2,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, WithContextMixin, WithInternalIsolateMixin, WithIsolateMixin,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeap<TMixin> {
    pub base: TMixin,
}

rt::derives!([TMixin: Copy] WithUnifiedHeap<TMixin>, base: TMixin);

pub type UnifiedHeapTest = WithUnifiedHeap<TestWithHeapInternalsAndContext>;

impl WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithContextMixin::<WithHeapInternalsWithCppHeapWithCustomSpace>::construct_test_with_platform_with_cpp_heap_with_custom_space(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
    }
}

impl UnifiedHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_UNIFIED_HEAP_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE));
    }

    #[inline]
    pub unsafe fn collect_garbage_with_embedder_stack(&self, sweeping_type: HeapSweepingType) {
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                TestWithHeapInternals::heap(self),
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::MayContainHeapPointers
            )
        );
        TestWithHeapInternals::invoke_major_gc(self);
        if matches!(sweeping_type, HeapSweepingType::Atomic) {
            self.cpp_heap().as_base().sweeper_mut().finish_if_running();
        }
    }

    #[inline]
    pub unsafe fn collect_young_garbage_with_embedder_stack(&self, sweeping_type: HeapSweepingType) {
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                TestWithHeapInternals::heap(self),
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::MayContainHeapPointers
            )
        );
        TestWithHeapInternals::invoke_minor_gc(self);
        if matches!(sweeping_type, HeapSweepingType::Atomic) {
            self.cpp_heap().as_base().sweeper_mut().finish_if_running();
        }
    }

    #[inline]
    pub unsafe fn collect_young_garbage_without_embedder_stack(&self, sweeping_type: HeapSweepingType) {
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                TestWithHeapInternals::heap(self),
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::NoHeapPointers
            )
        );
        TestWithHeapInternals::invoke_minor_gc(self);
        if matches!(sweeping_type, HeapSweepingType::Atomic) {
            self.cpp_heap().as_base().sweeper_mut().finish_if_running();
        }
    }
}

impl WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithContextMixin::<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>::construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        ));
    }
}

impl WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2>> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithContextMixin::<WithHeapInternalsWithCppHeapWithCustomSpace_2>::construct_test_with_platform_with_cpp_heap_with_custom_space(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE
        ));
    }
}

impl<T: Copy>
    WithUnifiedHeap<
        WithContextMixin<
            WithHeapInternals<
                WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        WithContextMixin<
            WithHeapInternals<
                WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
                >,
            >,
        >: Destroy,
    {
        <WithContextMixin<
            WithHeapInternals<
                WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
                >,
            >,
        > as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn collect_garbage_without_embedder_stack(&self, sweeping_type: HeapSweepingType)
    where
        WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>:
            Isolate,
    {
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                self.heap(),
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::NoHeapPointers
            )
        );
        self.invoke_major_gc();
        if matches!(sweeping_type, HeapSweepingType::Atomic) {
            self.cpp_heap().as_base().sweeper_mut().finish_if_running();
        }
    }

    #[inline]
    pub unsafe fn cpp_heap(&self) -> Ptr<CppHeap>
    where
        WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>:
            Isolate,
    {
        CppHeap::from(<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>> as Isolate>::isolate(self, ).heap_mut().cpp_heap())
    }

    #[inline]
    pub unsafe fn allocation_handle(&self) -> Ptr<AllocationHandle>
    where
        WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>:
            Isolate,
    {
        self.cpp_heap().object_allocator().cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeapVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub delete: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub set_up: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub tear_down: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub test_body: unsafe fn(*mut WithUnifiedHeap<TMixin>),
    pub setup: unsafe fn(*mut WithUnifiedHeap<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<WithUnifiedHeapVtable<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithUnifiedHeapVtable::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>> {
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

pub type UnifiedHeapTestVtable = WithUnifiedHeapVtable<TestWithHeapInternalsAndContext>;

pub static WITH_UNIFIED_HEAP_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnifiedHeapTestVtable {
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

pub static WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE:
    rt::Const<(
        rt::VTable<
            WithUnifiedHeapVtable<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithUnifiedHeapVtable::<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>> {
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

pub static WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<WithUnifiedHeapVtable<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithUnifiedHeapVtable::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2>> {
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

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

pub trait Isolate: Sized {
    unsafe fn isolate(&self) -> Ptr<isolate::Isolate>;
}

/// Helpers for managed wrappers using a single header field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperHelper {
    pub _empty: u8,
}

impl WrapperHelper {
    #[inline]
    pub unsafe fn unwrap_as<T: Copy>(isolate: Ptr<v8_isolate::Isolate>, api_object: Local<Object>) -> Ptr<T> {
        Self::read_wrappable_pointer(isolate, api_object).cast()
    }

    /// Sets up a V8 API object so that it points back to a C++ object. The setup
    /// used is recognized by the GC and references will be followed for liveness
    /// analysis (marking) as well as tooling (snapshot).
    pub unsafe fn create_wrapper(
        context: Local<Context>,
        wrappable_object: Ptr<rt::c_void>,
        class_name: Ptr<i8>,
    ) -> Local<Object> {
        let isolate = v8_isolate::Isolate::get_current();
        rt::object!(scope = EscapableHandleScope::construct(isolate));
        let function_t = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        if !class_name.is_null() && rt::strlen(class_name) != 0 {
            function_t.set_class_name(
                Ptr::to(&mut String::new_from_utf8(isolate, class_name, NewStringType::Normal, -1)).to_local_checked(),
            );
        }
        let function = Ptr::to(&mut function_t.get_function(context)).to_local_checked();
        let instance = Ptr::to(&mut function.new_instance(context)).to_local_checked();
        Self::set_wrappable_connection(isolate, instance, wrappable_object);
        check!(!instance.base.is_empty(), c"!instance.IsEmpty()");
        check_eq!(
            wrappable_object,
            Self::read_wrappable_pointer(isolate, instance),
            c"wrappable_object == ReadWrappablePointer(isolate, instance)"
        );
        let js_obj = Utils::open_direct_handle_object(instance.deref());
        check_eq!(
            instance_types::JS_API_OBJECT_TYPE,
            js_obj.map().instance_type(),
            c"i::JS_API_OBJECT_TYPE == js_obj->map()->instance_type()"
        );
        scope.escape(instance)
    }

    /// Resets the connection of a wrapper (JS) to its wrappable (C++), meaning
    /// that the wrappable object is not longer kept alive by the wrapper object.
    pub unsafe fn reset_wrappable_connection(isolate: Ptr<v8_isolate::Isolate>, api_object: Local<Object>) {
        let js_obj = Utils::open_direct_handle_object(api_object.deref());
        Ptr::to(&mut CppHeapObjectWrapper::from_js_object(cast::<JSObject, JSReceiver, _, _>(js_obj.deref())))
            .set_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate.cast()), Ptr::null(), TAG_FOR_TESTING);
    }

    /// Sets up the connection of a wrapper (JS) to its wrappable (C++). Does not
    /// emit any possibly needed write barrier.
    pub unsafe fn set_wrappable_connection(
        isolate: Ptr<v8_isolate::Isolate>,
        api_object: Local<Object>,
        instance: Ptr<rt::c_void>,
    ) {
        let js_obj = Utils::open_direct_handle_object(api_object.deref());
        Ptr::to(&mut CppHeapObjectWrapper::from_js_object(cast::<JSObject, JSReceiver, _, _>(js_obj.deref())))
            .set_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate.cast()), instance, TAG_FOR_TESTING);
    }

    pub unsafe fn read_wrappable_pointer(
        isolate: Ptr<v8_isolate::Isolate>,
        api_object: Local<Object>,
    ) -> Ptr<rt::c_void> {
        let js_obj = Utils::open_direct_handle_object(api_object.deref());
        CppHeapObjectWrapper::from_js_object(cast::<JSObject, JSReceiver, _, _>(js_obj.deref()))
            .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate.cast()), ANY_CPP_HEAP_POINTER)
    }
}
