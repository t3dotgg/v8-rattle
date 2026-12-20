// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference, TracedReferenceBase};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrEmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test,
    UniquePtrEmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest,
    UniquePtrEmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest,
    UniquePtrEmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest,
    UniquePtrEmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::check_implies;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::test_::unittests::copies::include::v8_traced_handle::IsDroppable;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::WrapperHelper;
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope, TestWithHeapInternals, WithCppHeap, is_new_object_in_correct_generation_isolate,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryEmbedderRootsHandleScope {
    pub isolate: *mut Isolate,
}

impl TemporaryEmbedderRootsHandleScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, handler: *mut EmbedderRootsHandler) -> Self {
        let this = Self { isolate };
        Isolate::set_embedder_roots_handler(this.isolate, handler);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_embedder_roots_handler((*this).isolate, std::ptr::null_mut::<EmbedderRootsHandler>());
    }
}

impl rt::Destroy for TemporaryEmbedderRootsHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TemporaryEmbedderRootsHandleScope) { TemporaryEmbedderRootsHandleScope::destroy(this) }
}

/// EmbedderRootsHandler that can optimize Scavenger handling when used with
/// TracedReference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearingEmbedderRootsHandler {
    pub base: EmbedderRootsHandler,
    pub isolate: *mut Isolate,
}

impl ClearingEmbedderRootsHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmbedderRootsHandler::destroy(this as *mut EmbedderRootsHandler); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { base: EmbedderRootsHandler::new(), isolate };
        this.base.vptr = rt::table!(CLEARING_EMBEDDER_ROOTS_HANDLER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn reset_root(this: *mut Self, handle: *const TracedReference<Value>) {
        // Convention for test: Objects that are optimized have use a back pointer
        // in the wrappable field.
        let original_handle = Object::unwrap_basic_traced_reference(
            (*this).isolate,
            TracedReference::<Value>::as_::<Object>(handle) as *const BasicTracedReference<Object>,
        ) as *mut BasicTracedReference<Value>;
        TracedReferenceBase::reset(original_handle as *mut TracedReferenceBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearingEmbedderRootsHandlerVtable {
    pub destroy: unsafe fn(*mut ClearingEmbedderRootsHandler),
    pub delete: unsafe fn(*mut ClearingEmbedderRootsHandler),
    pub reset_root: unsafe fn(*mut ClearingEmbedderRootsHandler, *const TracedReference<Value>),
    pub try_reset_root: unsafe fn(*mut ClearingEmbedderRootsHandler, *const TracedReference<Value>) -> bool,
}

pub static CLEARING_EMBEDDER_ROOTS_HANDLER_VTABLE: rt::Const<(rt::VTable<ClearingEmbedderRootsHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ClearingEmbedderRootsHandlerVtable {
            destroy: ClearingEmbedderRootsHandler::destroy,
            delete: |p0| unsafe {
                ClearingEmbedderRootsHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reset_root: ClearingEmbedderRootsHandler::reset_root,
            try_reset_root: |p0, p1| unsafe {
                EmbedderRootsHandler::try_reset_root(p0 as *mut EmbedderRootsHandler, p1)
            },
        },
    },));

pub unsafe fn construct_non_droppable_js_object(
    isolate: *mut Isolate,
    context: Local<Context>,
    handle: *mut TracedReference<Object>,
) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(object.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc"),
                    60,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"object.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    {
        rt::local!(t = TracedReference::<Object>::construct_with_isolate(isolate, object));
        TracedReference::<Object>::assign_move(handle, t);
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool((*handle).base.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc"),
                    62,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"handle->IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
}

pub unsafe fn construct_non_droppable_js_object_plain(p0: *mut Isolate, p1: usize, p2: *mut TracedReference<Object>) {
    construct_non_droppable_js_object(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn construct_non_droppable_js_api_object(
    isolate: *mut Isolate,
    context: Local<Context>,
    handle: *mut TracedReference<Object>,
) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = WrapperHelper::create_wrapper(context, std::ptr::null_mut::<rt::c_void>(), std::ptr::null::<i8>());
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(object.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc"),
                    70,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"object.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    {
        rt::local!(t = TracedReference::<Object>::construct_with_isolate(isolate, object));
        TracedReference::<Object>::assign_move(handle, t);
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool((*handle).base.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc"),
                    72,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"handle->IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
}

pub unsafe fn construct_non_droppable_js_api_object_plain(
    p0: *mut Isolate,
    p1: usize,
    p2: *mut TracedReference<Object>,
) {
    construct_non_droppable_js_api_object(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn construct_droppable_js_api_object(
    isolate: *mut Isolate,
    context: Local<Context>,
    handle: *mut TracedReference<Object>,
) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = WrapperHelper::create_wrapper(context, handle as *mut rt::c_void, std::ptr::null::<i8>());
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(object.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc"),
                    80,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"object.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    {
        rt::local!(
            t = TracedReference::<Object>::construct_with_isolate_object(isolate, object, IsDroppable { _empty: 0 })
        );
        TracedReference::<Object>::assign_move(handle, t);
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool((*handle).base.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc"),
                    83,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"handle->IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
}

pub unsafe fn construct_droppable_js_api_object_plain(p0: *mut Isolate, p1: usize, p2: *mut TracedReference<Object>) {
    construct_droppable_js_api_object(p0, rt::same_bytes(p1), p2)
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SurvivalMode {
    Survives,
    Dies,
}

pub unsafe fn traced_reference_test<T: Copy>(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReference<Object>)>,
    modifier_function: impl Fn(T) + Copy,
    gc_function: impl Fn() + Copy,
    survives: SurvivalMode,
) {
    let i_isolate = isolate as *mut isolate::Isolate;
    rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
    rt::object!(
        no_stack_scanning =
            DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
    );
    let _scope = rt::scoped(HandleScope::new(isolate));
    let traced_handles = isolate::Isolate::traced_handles(i_isolate);
    let initial_count = TracedHandles::used_node_count(traced_handles);
    // Store v8::TracedReference on the stack here on purpose. On Android storing
    // it on the heap is problematic. This is because the native memory allocator
    // on Android sets the top-byte of allocations for verification. However, in
    // same tests we store the address of the v8::TracedReference in the
    // CppHeapPointerTable to simulate a cppgc wrapper object. The table expectes
    // the hightest 16-bit to be 0 for all entries.
    let mut handle = TracedReference::<Object>::new();
    rt::known(construct_function)(isolate, rt::same_bytes(Isolate::get_current_context(isolate)), &raw mut handle);
    assert_true!(
        a,
        is_new_object_in_correct_generation_isolate::<TracedReference<Object>, BasicTracedReference<Object>>(
            isolate,
            &raw const handle
        ),
        c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc",
        c"IsNewObjectInCorrectGeneration(isolate, handle)"
    );
    let after_modification_count = TracedHandles::used_node_count(traced_handles);
    gc_function();
    // Cannot check the handle as it is not explicitly cleared by the GC. Instead
    // check the handles count.
    check_implies!(
        matches!(survives, SurvivalMode::Survives),
        after_modification_count == TracedHandles::used_node_count(traced_handles),
        c"survives == SurvivalMode::kSurvives implies after_modification_count == traced_handles->used_node_count()"
    );
    check_implies!(
        matches!(survives, SurvivalMode::Dies),
        initial_count == TracedHandles::used_node_count(traced_handles),
        c"survives == SurvivalMode::kDies implies initial_count == traced_handles->used_node_count()"
    );
}

pub unsafe fn traced_reference_test_2(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReference<Object>)>,
    modifier_function: impl Fn(*const TracedReference<Object>) + Copy,
    gc_function: impl Fn() + Copy,
    survives: SurvivalMode,
) {
    let i_isolate = isolate as *mut isolate::Isolate;
    rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
    rt::object!(
        no_stack_scanning =
            DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
    );
    let _scope = rt::scoped(HandleScope::new(isolate));
    let traced_handles = isolate::Isolate::traced_handles(i_isolate);
    let initial_count = TracedHandles::used_node_count(traced_handles);
    // Store v8::TracedReference on the stack here on purpose. On Android storing
    // it on the heap is problematic. This is because the native memory allocator
    // on Android sets the top-byte of allocations for verification. However, in
    // same tests we store the address of the v8::TracedReference in the
    // CppHeapPointerTable to simulate a cppgc wrapper object. The table expectes
    // the hightest 16-bit to be 0 for all entries.
    let mut handle = TracedReference::<Object>::new();
    rt::known(construct_function)(isolate, rt::same_bytes(Isolate::get_current_context(isolate)), &raw mut handle);
    assert_true!(
        a,
        is_new_object_in_correct_generation_isolate::<TracedReference<Object>, BasicTracedReference<Object>>(
            isolate,
            &raw const handle
        ),
        c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc",
        c"IsNewObjectInCorrectGeneration(isolate, handle)"
    );
    modifier_function(&raw const handle);
    let after_modification_count = TracedHandles::used_node_count(traced_handles);
    gc_function();
    // Cannot check the handle as it is not explicitly cleared by the GC. Instead
    // check the handles count.
    check_implies!(
        matches!(survives, SurvivalMode::Survives),
        after_modification_count == TracedHandles::used_node_count(traced_handles),
        c"survives == SurvivalMode::kSurvives implies after_modification_count == traced_handles->used_node_count()"
    );
    check_implies!(
        matches!(survives, SurvivalMode::Dies),
        initial_count == TracedHandles::used_node_count(traced_handles),
        c"survives == SurvivalMode::kDies implies initial_count == traced_handles->used_node_count()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.stress_incremental_marking.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<79>(
                    t.live(),
                    rt::literal(b"When stressing incremental marking, a write barrier may keep the object alive.\0"),
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                    130,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        traced_reference_test::<*const TracedReference<Object>>(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Some(construct_non_droppable_js_object_plain),
            |_: *const TracedReference<Object>| {},
            move || {
                TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            },
            SurvivalMode::Dies,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FullGC_UnreachableTracedReferenceToNonDroppableDies".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 128)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 128), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 128), UniquePtrEmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest>, UniquePtrEmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest>(TestFactoryImpl::<EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest>::new_embedder_roots_handler_test_full_gc_unreachable_traced_reference_to_non_droppable_dies_test())).0) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            EMBEDDER_ROOTS_HANDLER_TEST_FULL_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_DIES_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTestVtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest),
    pub delete: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest),
    pub set_up: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest),
    pub tear_down: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest),
    pub test_body: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest),
    pub setup: unsafe fn(
        *mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EMBEDDER_ROOTS_HANDLER_TEST_FULL_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_DIES_TEST_VTABLE:
    rt::Const<(rt::VTable<EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTestVtable {
            destroy: EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest::destroy,
            delete: |p0| unsafe {
                EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDiesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test {
    pub base: TestWithHeapInternalsAndContext,
}

impl EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gcs = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        // The TracedReference itself will die as it's not found by the full GC. The
        // pointee will be kept alive through other means.
        rt::scoped!(Global<Object>, strong_global = Global::<Object>::new());
        traced_reference_test_2(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Some(construct_non_droppable_js_object_plain),
            {
                let strong_global = &raw mut strong_global;
                move |handle: *const TracedReference<Object>| {
                    let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                        WithCppHeap<TestWithPlatform>,
                        { CountersMode::NoCounters as u32 },
                    >::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    )));
                    Global::<Object>::assign(strong_global, &mut rt::scoped(Global::<Object>::with_isolate(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>), BasicTracedReference::<Object>::get(handle as *const BasicTracedReference<Object>, WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>)))).0);
                }
            },
            {
                let strong_global = &raw mut strong_global;
                move || {
                    TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
                    PersistentBase::<Object>::reset(strong_global as *mut PersistentBase<Object>);
                }
            },
            SurvivalMode::Dies,
        );
    }
}

pub static EMBEDDER_ROOTS_HANDLER_TEST_FULL_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_DIES2_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_embedder_roots_handler_test_full_gc_unreachable_traced_reference_to_non_droppable_dies2_test_test_info()
 {
    *EMBEDDER_ROOTS_HANDLER_TEST_FULL_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_DIES2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FullGC_UnreachableTracedReferenceToNonDroppableDies2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 143)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 143), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 143), UniquePtrEmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test>, UniquePtrEmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test>(TestFactoryImpl::<EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test>::new_embedder_roots_handler_test_full_gc_unreachable_traced_reference_to_non_droppable_dies2_test())).0) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            EMBEDDER_ROOTS_HANDLER_TEST_FULL_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_DIES2_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2TestVtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test),
    pub delete: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test),
    pub set_up: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test),
    pub tear_down: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test),
    pub test_body: unsafe fn(*mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test),
    pub setup: unsafe fn(
        *mut EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EMBEDDER_ROOTS_HANDLER_TEST_FULL_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_DIES2_TEST_VTABLE:
    rt::Const<(rt::VTable<EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2TestVtable {
            destroy: EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test::destroy,
            delete: |p0| unsafe {
                EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: EmbedderRootsHandlerTestFullGCUnreachableTracedReferenceToNonDroppableDies2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                    166,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        traced_reference_test::<*const TracedReference<Object>>(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Some(construct_non_droppable_js_object_plain),
            |_: *const TracedReference<Object>| {},
            move || {
                TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
            },
            SurvivalMode::Survives,
        );
    }
}

pub static EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_SURVIVES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_embedder_roots_handler_test_young_gc_unreachable_traced_reference_to_non_droppable_survives_test_test_info()
 {
    *EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_SURVIVES_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"YoungGC_UnreachableTracedReferenceToNonDroppableSurvives".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 165)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 165), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 165), UniquePtrEmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest>, UniquePtrEmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest>(TestFactoryImpl::<EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest>::new_embedder_roots_handler_test_young_gc_unreachable_traced_reference_to_non_droppable_survives_test())).0) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_SURVIVES_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTestVtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest),
    pub delete: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest),
    pub set_up: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest),
    pub tear_down: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest),
    pub test_body: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest),
    pub setup: unsafe fn(
        *mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_SURVIVES_TEST_VTABLE:
    rt::Const<(rt::VTable<EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTestVtable {
            destroy: EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest::destroy,
            delete: |p0| unsafe {
                EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableSurvivesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                    179,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        traced_reference_test::<*const TracedReference<Object>>(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Some(construct_non_droppable_js_api_object_plain),
            |_: *const TracedReference<Object>| {},
            move || {
                TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
            },
            SurvivalMode::Survives,
        );
    }
}

pub static EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_API_OBJECT_SURVIVES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_embedder_roots_handler_test_young_gc_unreachable_traced_reference_to_non_droppable_api_object_survives_test_test_info()
 {
    *EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_API_OBJECT_SURVIVES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 178)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 178), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 178), UniquePtrEmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest>, UniquePtrEmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest>(TestFactoryImpl::<EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest>::new_embedder_roots_handler_test_young_gc_unreachable_traced_reference_to_non_droppable_api_object_survives_test())).0) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_API_OBJECT_SURVIVES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTestVtable {
    pub destroy:
        unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest),
    pub delete:
        unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest),
    pub set_up:
        unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest),
    pub tear_down:
        unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest),
    pub test_body:
        unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest),
    pub setup: unsafe fn(
        *mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_NON_DROPPABLE_API_OBJECT_SURVIVES_TEST_VTABLE: rt::Const<(rt::VTable<EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTestVtable { destroy: EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest::destroy, delete: |p0| unsafe {
        EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToNonDroppableAPIObjectSurvivesTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() || !V8_FLAGS.reclaim_unmodified_wrappers.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                    193,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        traced_reference_test::<*mut TracedReference<Object>>(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Some(construct_droppable_js_api_object_plain),
            |handle: *mut TracedReference<Object>| {},
            move || {
                TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
            },
            SurvivalMode::Dies,
        );
    }
}

pub static EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_DROPPABLE_DIES_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_embedder_roots_handler_test_young_gc_unreachable_traced_reference_to_droppable_dies_test_test_info()
{
    *EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_DROPPABLE_DIES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"YoungGC_UnreachableTracedReferenceToDroppableDies".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 191)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 191), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 191), UniquePtrEmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest>, UniquePtrEmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest>(TestFactoryImpl::<EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest>::new_embedder_roots_handler_test_young_gc_unreachable_traced_reference_to_droppable_dies_test())).0) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_DROPPABLE_DIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTestVtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest),
    pub delete: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest),
    pub set_up: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest),
    pub tear_down: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest),
    pub test_body: unsafe fn(*mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest),
    pub setup: unsafe fn(
        *mut EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EMBEDDER_ROOTS_HANDLER_TEST_YOUNG_GC_UNREACHABLE_TRACED_REFERENCE_TO_DROPPABLE_DIES_TEST_VTABLE: rt::Const<
    (rt::VTable<EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTestVtable {
        destroy: EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest::destroy,
        delete: |p0| unsafe {
            EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EmbedderRootsHandlerTestYoungGCUnreachableTracedReferenceToDroppableDiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
