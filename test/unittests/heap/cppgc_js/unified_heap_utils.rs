// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-utils.cc, test/unittests/heap/cppgc-js/unified-heap-utils.h

use crate::instance_types;
use crate::include::v8_isolate;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{EscapableHandleScope, Local, MaybeLocal};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, cmp_eq_impl, cmp_eq_impl_void, v8_fatal};
use crate::src::execution::isolate;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, Heap};
use crate::src::objects::casting::cast;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::tagged::Tagged;
use crate::src::sandbox::cppheap_pointer_tag::TAG_FOR_TESTING;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::test_::unittests::heap::heap_utils::{
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    WithHeapInternalsVtable,
};
use crate::test_::unittests::test_utils::{
    CountersMode, Isolate,
    WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals,
    WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals,
    WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2,
    WithContextMixinVtable, WithInternalIsolateMixin, WithIsolateMixin, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeapVtable<TMixin> {
    pub base: TMixin,
}

impl WithUnifiedHeapVtable<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals::construct(this as *mut WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals);
        *(this as *mut *const rt::Table) = &raw const WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_WITH_CONTEXT_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals::destroy(this as *mut WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals);
    }
}

impl
    WithUnifiedHeapVtable<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_UNIFIED_HEAP_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }

    #[inline]
    pub unsafe fn collect_garbage_with_embedder_stack(this: *mut Self, sweeping_type: HeapSweepingType) {
        rt::object!(stack_scope = EmbedderStackStateScope::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), EmbedderStackStateOrigin::ExplicitInvocation, EmbedderStackState::MayContainHeapPointers));
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        if matches!(sweeping_type, HeapSweepingType::Atomic) {
            Sweeper::finish_if_running(HeapBase::sweeper(CppHeap::as_base(Self::cpp_heap(this))));
        }
    }

    #[inline]
    pub unsafe fn collect_young_garbage_with_embedder_stack(this: *mut Self, sweeping_type: HeapSweepingType) {
        rt::object!(stack_scope = EmbedderStackStateScope::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), EmbedderStackStateOrigin::ExplicitInvocation, EmbedderStackState::MayContainHeapPointers));
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        if matches!(sweeping_type, HeapSweepingType::Atomic) {
            Sweeper::finish_if_running(HeapBase::sweeper(CppHeap::as_base(Self::cpp_heap(this))));
        }
    }

    #[inline]
    pub unsafe fn collect_young_garbage_without_embedder_stack(this: *mut Self, sweeping_type: HeapSweepingType) {
        rt::object!(stack_scope = EmbedderStackStateScope::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), EmbedderStackStateOrigin::ExplicitInvocation, EmbedderStackState::NoHeapPointers));
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        if matches!(sweeping_type, HeapSweepingType::Atomic) {
            Sweeper::finish_if_running(HeapBase::sweeper(CppHeap::as_base(Self::cpp_heap(this))));
        }
    }
}

impl WithUnifiedHeapVtable<WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals::construct(this as *mut WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals);
        *(this as *mut *const rt::Table) = &raw const WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_WITH_CONTEXT_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals::destroy(this as *mut WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals);
    }
}

impl WithUnifiedHeapVtable<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2::construct(this as *mut WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2);
        *(this as *mut *const rt::Table) = &raw const WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_WITH_CONTEXT_MIXIN_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2::destroy(this as *mut WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2);
    }
}

impl<T: Copy>
    WithUnifiedHeapVtable<
        WithContextMixinVtable<
            WithHeapInternalsVtable<
                WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn collect_garbage_without_embedder_stack(this: *mut Self, sweeping_type: HeapSweepingType)
    where
        WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>:
            Isolate,
    {
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                WithHeapInternalsVtable::<
                    WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
                    >,
                >::heap(
                    this as *const WithHeapInternalsVtable<
                        WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
                        >,
                    >
                ),
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::NoHeapPointers
            )
        );
        WithHeapInternalsVtable::<
            WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
            >,
        >::invoke_major_gc(
            this as *mut WithHeapInternalsVtable<
                WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
                >,
            >,
        );
        if matches!(sweeping_type, HeapSweepingType::Atomic) {
            Sweeper::finish_if_running(HeapBase::sweeper(CppHeap::as_base(Self::cpp_heap(this))));
        }
    }

    #[inline]
    pub unsafe fn cpp_heap(this: *const Self) -> *mut CppHeap
    where
        WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>:
            Isolate,
    {
        CppHeap::from(Heap::cpp_heap(isolate::Isolate::heap(<WithInternalIsolateMixin<
            WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
        > as Isolate>::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
            >,
        ))))
    }

    #[inline]
    pub unsafe fn allocation_handle(this: *mut Self) -> *mut AllocationHandle
    where
        WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>:
            Isolate,
    {
        HeapBase::object_allocator(Self::cpp_heap(this) as *mut HeapBase) as *mut AllocationHandle
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithUnifiedHeapVtable_2<TMixin> {
    pub destroy: unsafe fn(*mut WithUnifiedHeapVtable<TMixin>),
    pub delete: unsafe fn(*mut WithUnifiedHeapVtable<TMixin>),
    pub set_up: unsafe fn(*mut WithUnifiedHeapVtable<TMixin>),
    pub tear_down: unsafe fn(*mut WithUnifiedHeapVtable<TMixin>),
    pub test_body: unsafe fn(*mut WithUnifiedHeapVtable<TMixin>),
    pub setup: unsafe fn(*mut WithUnifiedHeapVtable<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_WITH_CONTEXT_MIXIN_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeapVtable_2<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithUnifiedHeapVtable_2::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals> { destroy: WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals>::destroy, delete: |p0| unsafe {
        WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_UNIFIED_HEAP_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeapVtable_2<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithUnifiedHeapVtable_2::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>> { destroy: WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy, delete: |p0| unsafe {
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_WITH_CONTEXT_MIXIN_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeapVtable_2<WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithUnifiedHeapVtable_2::<WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals> { destroy: WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals>::destroy, delete: |p0| unsafe {
        WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_UNIFIED_HEAP_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_WITH_CONTEXT_MIXIN_2_VTABLE: rt::Const<(rt::VTable<WithUnifiedHeapVtable_2<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithUnifiedHeapVtable_2::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2> { destroy: WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>::destroy, delete: |p0| unsafe {
        WithUnifiedHeapVtable::<WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

/// Helpers for managed wrappers using a single header field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperHelper {
    pub _empty: u8,
}

impl WrapperHelper {
    #[inline]
    pub unsafe fn unwrap_as<T: Copy>(isolate: *mut v8_isolate::Isolate, api_object: Local<Object>) -> *mut T {
        Self::read_wrappable_pointer(isolate, api_object) as *mut T
    }

    /// Sets up a V8 API object so that it points back to a C++ object. The setup
    /// used is recognized by the GC and references will be followed for liveness
    /// analysis (marking) as well as tooling (snapshot).
    pub unsafe fn create_wrapper(
        context: Local<Context>,
        wrappable_object: *mut rt::c_void,
        class_name: *const i8,
    ) -> Local<Object> {
        let isolate = v8_isolate::Isolate::get_current();
        rt::object!(scope = EscapableHandleScope::construct(isolate));
        let function_t = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        if !class_name.is_null() && rt::strlen(class_name) != 0 {
            FunctionTemplate::set_class_name(
                Local::<FunctionTemplate>::arrow(&raw const function_t),
                MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    class_name,
                    NewStringType::Normal,
                    -1,
                )),
            );
        }
        let function = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const function_t),
            context,
        ));
        let instance = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const function),
            context,
        ));
        Self::set_wrappable_connection(isolate, instance, wrappable_object);
        check!(!instance.base.base.is_empty(), c"!instance.IsEmpty()");
        let _cmp = cmp_eq_impl_void(wrappable_object, Self::read_wrappable_pointer(isolate, instance));
        rt::check!(_cmp, v8_fatal, c"wrappable_object == ReadWrappablePointer(isolate, instance)");
        let js_obj = Utils::open_direct_handle_object(Local::<Object>::deref(&raw const instance));
        let _cmp = cmp_eq_impl(
            instance_types::JS_API_OBJECT_TYPE,
            Map::instance_type(HeapObject::map(js_obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"i::JS_API_OBJECT_TYPE == js_obj->map()->instance_type()");
        EscapableHandleScope::escape::<Object>(scope, instance)
    }

    /// Resets the connection of a wrapper (JS) to its wrappable (C++), meaning
    /// that the wrappable object is not longer kept alive by the wrapper object.
    pub unsafe fn reset_wrappable_connection(isolate: *mut v8_isolate::Isolate, api_object: Local<Object>) {
        let js_obj = Utils::open_direct_handle_object(Local::<Object>::deref(&raw const api_object));
        CppHeapObjectWrapper::set_cpp_heap_wrappable(
            &mut CppHeapObjectWrapper::from_js_object(
                cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(js_obj.deref()),
            ),
            IsolateForPointerCompression::new(isolate as *mut isolate::Isolate),
            std::ptr::null_mut::<rt::c_void>(),
            TAG_FOR_TESTING,
        );
    }

    /// Sets up the connection of a wrapper (JS) to its wrappable (C++). Does not
    /// emit any possibly needed write barrier.
    pub unsafe fn set_wrappable_connection(
        isolate: *mut v8_isolate::Isolate,
        api_object: Local<Object>,
        instance: *mut rt::c_void,
    ) {
        let js_obj = Utils::open_direct_handle_object(Local::<Object>::deref(&raw const api_object));
        CppHeapObjectWrapper::set_cpp_heap_wrappable(
            &mut CppHeapObjectWrapper::from_js_object(
                cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(js_obj.deref()),
            ),
            IsolateForPointerCompression::new(isolate as *mut isolate::Isolate),
            instance,
            TAG_FOR_TESTING,
        );
    }

    pub unsafe fn read_wrappable_pointer(
        isolate: *mut v8_isolate::Isolate,
        api_object: Local<Object>,
    ) -> *mut rt::c_void {
        let js_obj = Utils::open_direct_handle_object(Local::<Object>::deref(&raw const api_object));
        CppHeapObjectWrapper::from_js_object(cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(
            js_obj.deref(),
        ))
        .get_cpp_heap_wrappable(
            IsolateForPointerCompression::new(isolate as *mut isolate::Isolate),
            ANY_CPP_HEAP_POINTER,
        )
    }
}
