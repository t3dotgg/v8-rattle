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
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0c3c, unique_ptr_1772, unique_ptr_1b26, unique_ptr_6aa3, unique_ptr_b1a9,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::test_::unittests::copies::include::v8_traced_handle::TracedReference_Object_IsDroppable;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithHeapInternalsAndContext;
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::WrapperHelper;
use crate::test_::unittests::heap::heap_utils::{
    IsNewObjectInCorrectGeneration_TracedReference_Object, ManualGCScope, TestWithHeapInternals,
};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryEmbedderRootsHandleScope {
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for TemporaryEmbedderRootsHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TemporaryEmbedderRootsHandleScope) { TemporaryEmbedderRootsHandleScope::dtor(this) }
}

impl TemporaryEmbedderRootsHandleScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, handler: *mut EmbedderRootsHandler) -> Self {
        let this = Self { isolate_: isolate };
        Isolate::SetEmbedderRootsHandler(this.isolate_, handler);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Isolate::SetEmbedderRootsHandler((*this).isolate_, std::ptr::null_mut::<EmbedderRootsHandler>());
    }
}

/// EmbedderRootsHandler that can optimize Scavenger handling when used with
/// TracedReference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearingEmbedderRootsHandler {
    pub base: EmbedderRootsHandler,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearingEmbedderRootsHandler_vtable {
    pub destroy: unsafe fn(*mut ClearingEmbedderRootsHandler),
    pub delete: unsafe fn(*mut ClearingEmbedderRootsHandler),
    pub ResetRoot: unsafe fn(*mut ClearingEmbedderRootsHandler, *const TracedReference<Value>),
    pub TryResetRoot: unsafe fn(*mut ClearingEmbedderRootsHandler, *const TracedReference<Value>) -> bool,
}

pub static ClearingEmbedderRootsHandler_VTABLE: rt::Const<(rt::VTable<ClearingEmbedderRootsHandler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ClearingEmbedderRootsHandler_vtable {
            destroy: ClearingEmbedderRootsHandler::dtor,
            delete: |p0| unsafe {
                ClearingEmbedderRootsHandler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ResetRoot: ClearingEmbedderRootsHandler::ResetRoot,
            TryResetRoot: |p0, p1| unsafe { EmbedderRootsHandler::TryResetRoot(p0 as *mut EmbedderRootsHandler, p1) },
        },
    },));

impl ClearingEmbedderRootsHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmbedderRootsHandler::dtor(this as *mut EmbedderRootsHandler); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { base: EmbedderRootsHandler::new(), isolate_: isolate };
        this.base.vptr = &raw const ClearingEmbedderRootsHandler_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ResetRoot(this: *mut Self, handle: *const TracedReference<Value>) {
        // Convention for test: Objects that are optimized have use a back pointer
        // in the wrappable field.
        let original_handle = Object::Unwrap_28416_void(
            (*this).isolate_,
            TracedReference::<Value>::As::<Object>(handle) as *const BasicTracedReference<Object>,
        ) as *mut BasicTracedReference<Value>;
        TracedReferenceBase::Reset(original_handle as *mut TracedReferenceBase);
    }
}

pub unsafe fn ConstructNonDroppableJSObject(
    isolate: *mut Isolate,
    context: Local<Context>,
    handle: *mut TracedReference<Object>,
) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::New(isolate);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(object.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    60,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"object.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        rt::local!(t_5, TracedReference<Object>);
        TracedReference::<Object>::ctor_Isolate_ptr(t_5, isolate, object);
        TracedReference::<Object>::v8_op_assign_T_fe425(handle, t_5);
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0((*handle).base.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_6, Message);
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_8, AssertHelper);
                Message::ctor(t_6.p());
                let a_7 = t_6.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_8.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    62,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_9.p(),
                            &raw const gtest_are_.assertion_result,
                            c"handle->IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_9.live()
                    }),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
    }
}

pub unsafe fn ConstructNonDroppableJSObject_plain(p0: *mut Isolate, p1: usize, p2: *mut TracedReference<Object>) {
    ConstructNonDroppableJSObject(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn ConstructNonDroppableJSApiObject(
    isolate: *mut Isolate,
    context: Local<Context>,
    handle: *mut TracedReference<Object>,
) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = WrapperHelper::CreateWrapper(context, std::ptr::null_mut::<rt::c_void>(), std::ptr::null::<i8>());
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(object.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    70,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"object.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        rt::local!(t_5, TracedReference<Object>);
        TracedReference::<Object>::ctor_Isolate_ptr(t_5, isolate, object);
        TracedReference::<Object>::v8_op_assign_T_fe425(handle, t_5);
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0((*handle).base.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_6, Message);
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_8, AssertHelper);
                Message::ctor(t_6.p());
                let a_7 = t_6.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_8.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    72,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_9.p(),
                            &raw const gtest_are_.assertion_result,
                            c"handle->IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_9.live()
                    }),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
    }
}

pub unsafe fn ConstructNonDroppableJSApiObject_plain(p0: *mut Isolate, p1: usize, p2: *mut TracedReference<Object>) {
    ConstructNonDroppableJSApiObject(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn ConstructDroppableJSApiObject(
    isolate: *mut Isolate,
    context: Local<Context>,
    handle: *mut TracedReference<Object>,
) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = WrapperHelper::CreateWrapper(context, handle as *mut rt::c_void, std::ptr::null::<i8>());
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(object.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    80,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"object.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        rt::local!(t_5, TracedReference<Object>);
        TracedReference::<Object>::ctor_Object_Isolate_ptr_Local_Object_IsDroppable_206(
            t_5,
            isolate,
            object,
            TracedReference_Object_IsDroppable { _empty: 0 },
        );
        TracedReference::<Object>::v8_op_assign_T_fe425(handle, t_5);
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0((*handle).base.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_6, Message);
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_8, AssertHelper);
                Message::ctor(t_6.p());
                let a_7 = t_6.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_8.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    83,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_9.p(),
                            &raw const gtest_are_.assertion_result,
                            c"handle->IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_9.live()
                    }),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
    }
}

pub unsafe fn ConstructDroppableJSApiObject_plain(p0: *mut Isolate, p1: usize, p2: *mut TracedReference<Object>) {
    ConstructDroppableJSApiObject(p0, rt::same_bytes(p1), p2)
}

pub type SurvivalMode = i32;
pub mod survival_mode {
    pub const kSurvives: i32 = 0;
    pub const kDies: i32 = 1;
}

pub unsafe fn local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_0de81(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReference<Object>)>,
    modifier_function: internal_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_TestBody_Lambda_138_9013f,
    gc_function: internal_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_TestBody_Lambda_138_98011,
    survives: SurvivalMode,
) {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, i_isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
    DisableConservativeStackScanningScopeForTesting::ctor(
        no_stack_scanning,
        crate::src::execution::isolate::Isolate::heap(i_isolate),
    );
    let _no_stack_scanning = rt::guard(no_stack_scanning);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let traced_handles = crate::src::execution::isolate::Isolate::traced_handles(i_isolate);
    let initial_count = TracedHandles::used_node_count(traced_handles);
    // Store v8::TracedReference on the stack here on purpose. On Android storing
    // it on the heap is problematic. This is because the native memory allocator
    // on Android sets the top-byte of allocations for verification. However, in
    // same tests we store the address of the v8::TracedReference in the
    // CppHeapPointerTable to simulate a cppgc wrapper object. The table expectes
    // the hightest 16-bit to be 0 for all entries.
    let mut handle = TracedReference::<Object>::new();
    rt::known(construct_function)(isolate, rt::same_bytes(Isolate::GetCurrentContext(isolate)), &raw mut handle);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsNewObjectInCorrectGeneration_TracedReference_Object(
                isolate,
                &raw const handle,
            )),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    113,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"IsNewObjectInCorrectGeneration(isolate, handle)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
    let after_modification_count = TracedHandles::used_node_count(traced_handles);
    internal_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_TestBody_Lambda_138_98011::call(&raw const gc_function);
    // Cannot check the handle as it is not explicitly cleared by the GC. Instead
    // check the handles count.
    rt::check!(
        survives != survival_mode::kSurvives
            || after_modification_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies after_modification_count == traced_handles->used_node_count()"
    );
    rt::check!(
        survives != survival_mode::kDies || initial_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies initial_count == traced_handles->used_node_count()"
    );
}

pub unsafe fn local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_2ced3(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReference<Object>)>,
    modifier_function: EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_152,
    gc_function: EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_157,
    survives: SurvivalMode,
) {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, i_isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
    DisableConservativeStackScanningScopeForTesting::ctor(
        no_stack_scanning,
        crate::src::execution::isolate::Isolate::heap(i_isolate),
    );
    let _no_stack_scanning = rt::guard(no_stack_scanning);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let traced_handles = crate::src::execution::isolate::Isolate::traced_handles(i_isolate);
    let initial_count = TracedHandles::used_node_count(traced_handles);
    // Store v8::TracedReference on the stack here on purpose. On Android storing
    // it on the heap is problematic. This is because the native memory allocator
    // on Android sets the top-byte of allocations for verification. However, in
    // same tests we store the address of the v8::TracedReference in the
    // CppHeapPointerTable to simulate a cppgc wrapper object. The table expectes
    // the hightest 16-bit to be 0 for all entries.
    let mut handle = TracedReference::<Object>::new();
    rt::known(construct_function)(isolate, rt::same_bytes(Isolate::GetCurrentContext(isolate)), &raw mut handle);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsNewObjectInCorrectGeneration_TracedReference_Object(
                isolate,
                &raw const handle,
            )),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    113,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"IsNewObjectInCorrectGeneration(isolate, handle)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
    EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_152::call(
        &raw const modifier_function,
        &raw const handle,
    );
    let after_modification_count = TracedHandles::used_node_count(traced_handles);
    EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_157::call(
        &raw const gc_function,
    );
    // Cannot check the handle as it is not explicitly cleared by the GC. Instead
    // check the handles count.
    rt::check!(
        survives != survival_mode::kSurvives
            || after_modification_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies after_modification_count == traced_handles->used_node_count()"
    );
    rt::check!(
        survives != survival_mode::kDies || initial_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies initial_count == traced_handles->used_node_count()"
    );
}

pub unsafe fn local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_5a294(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReference<Object>)>,
    modifier_function: internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_TestBody_Lambda_173_808cd,
    gc_function: internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_TestBody_Lambda_173_4b8c3,
    survives: SurvivalMode,
) {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, i_isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
    DisableConservativeStackScanningScopeForTesting::ctor(
        no_stack_scanning,
        crate::src::execution::isolate::Isolate::heap(i_isolate),
    );
    let _no_stack_scanning = rt::guard(no_stack_scanning);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let traced_handles = crate::src::execution::isolate::Isolate::traced_handles(i_isolate);
    let initial_count = TracedHandles::used_node_count(traced_handles);
    // Store v8::TracedReference on the stack here on purpose. On Android storing
    // it on the heap is problematic. This is because the native memory allocator
    // on Android sets the top-byte of allocations for verification. However, in
    // same tests we store the address of the v8::TracedReference in the
    // CppHeapPointerTable to simulate a cppgc wrapper object. The table expectes
    // the hightest 16-bit to be 0 for all entries.
    let mut handle = TracedReference::<Object>::new();
    rt::known(construct_function)(isolate, rt::same_bytes(Isolate::GetCurrentContext(isolate)), &raw mut handle);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsNewObjectInCorrectGeneration_TracedReference_Object(
                isolate,
                &raw const handle,
            )),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    113,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"IsNewObjectInCorrectGeneration(isolate, handle)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
    let after_modification_count = TracedHandles::used_node_count(traced_handles);
    internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_TestBody_Lambda_173_4b8c3::call(&raw const gc_function);
    // Cannot check the handle as it is not explicitly cleared by the GC. Instead
    // check the handles count.
    rt::check!(
        survives != survival_mode::kSurvives
            || after_modification_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies after_modification_count == traced_handles->used_node_count()"
    );
    rt::check!(
        survives != survival_mode::kDies || initial_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies initial_count == traced_handles->used_node_count()"
    );
}

pub unsafe fn local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_53e95(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReference<Object>)>,
    modifier_function: internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_TestBody_Lambda_186_ec167,
    gc_function: internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_TestBody_Lambda_186_cea59,
    survives: SurvivalMode,
) {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, i_isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
    DisableConservativeStackScanningScopeForTesting::ctor(
        no_stack_scanning,
        crate::src::execution::isolate::Isolate::heap(i_isolate),
    );
    let _no_stack_scanning = rt::guard(no_stack_scanning);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let traced_handles = crate::src::execution::isolate::Isolate::traced_handles(i_isolate);
    let initial_count = TracedHandles::used_node_count(traced_handles);
    // Store v8::TracedReference on the stack here on purpose. On Android storing
    // it on the heap is problematic. This is because the native memory allocator
    // on Android sets the top-byte of allocations for verification. However, in
    // same tests we store the address of the v8::TracedReference in the
    // CppHeapPointerTable to simulate a cppgc wrapper object. The table expectes
    // the hightest 16-bit to be 0 for all entries.
    let mut handle = TracedReference::<Object>::new();
    rt::known(construct_function)(isolate, rt::same_bytes(Isolate::GetCurrentContext(isolate)), &raw mut handle);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsNewObjectInCorrectGeneration_TracedReference_Object(
                isolate,
                &raw const handle,
            )),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    113,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"IsNewObjectInCorrectGeneration(isolate, handle)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
    let after_modification_count = TracedHandles::used_node_count(traced_handles);
    internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_TestBody_Lambda_186_cea59::call(&raw const gc_function);
    // Cannot check the handle as it is not explicitly cleared by the GC. Instead
    // check the handles count.
    rt::check!(
        survives != survival_mode::kSurvives
            || after_modification_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies after_modification_count == traced_handles->used_node_count()"
    );
    rt::check!(
        survives != survival_mode::kDies || initial_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies initial_count == traced_handles->used_node_count()"
    );
}

pub unsafe fn local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_db83d(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReference<Object>)>,
    modifier_function: internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_TestBody_Lambda_201_a61de,
    gc_function: internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_TestBody_Lambda_201_344d6,
    survives: SurvivalMode,
) {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, i_isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
    DisableConservativeStackScanningScopeForTesting::ctor(
        no_stack_scanning,
        crate::src::execution::isolate::Isolate::heap(i_isolate),
    );
    let _no_stack_scanning = rt::guard(no_stack_scanning);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let traced_handles = crate::src::execution::isolate::Isolate::traced_handles(i_isolate);
    let initial_count = TracedHandles::used_node_count(traced_handles);
    // Store v8::TracedReference on the stack here on purpose. On Android storing
    // it on the heap is problematic. This is because the native memory allocator
    // on Android sets the top-byte of allocations for verification. However, in
    // same tests we store the address of the v8::TracedReference in the
    // CppHeapPointerTable to simulate a cppgc wrapper object. The table expectes
    // the hightest 16-bit to be 0 for all entries.
    let mut handle = TracedReference::<Object>::new();
    rt::known(construct_function)(isolate, rt::same_bytes(Isolate::GetCurrentContext(isolate)), &raw mut handle);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(IsNewObjectInCorrectGeneration_TracedReference_Object(
                isolate,
                &raw const handle,
            )),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                        __size_: 69,
                        _of: std::marker::PhantomData,
                    },
                    113,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"IsNewObjectInCorrectGeneration(isolate, handle)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
    let after_modification_count = TracedHandles::used_node_count(traced_handles);
    internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_TestBody_Lambda_201_344d6::call(&raw const gc_function);
    // Cannot check the handle as it is not explicitly cleared by the GC. Instead
    // check the handles count.
    rt::check!(
        survives != survival_mode::kSurvives
            || after_modification_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies after_modification_count == traced_handles->used_node_count()"
    );
    rt::check!(
        survives != survival_mode::kDies || initial_count == TracedHandles::used_node_count(traced_handles),
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies initial_count == traced_handles->used_node_count()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_vtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test),
    pub delete: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test),
    pub SetUp: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test),
    pub TearDown: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test),
    pub TestBody: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test),
    pub Setup: unsafe fn(
        *mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_VTABLE: rt::Const<(
    rt::VTable<EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_vtable {
        destroy: EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test::dtor,
        delete: |p0| unsafe {
            EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::op_shl_i8_array_ref::<79>(
                    t_1.live(),
                    c"When stressing incremental marking, a write barrier may keep the object alive.".as_ptr()
                        as *const [i8; 79],
                ) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                    130,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_0de81(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform), Some(ConstructNonDroppableJSObject_plain), internal_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_TestBody_Lambda_138_9013f { _empty: 0 }, internal_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_TestBody_Lambda_138_98011 { this_: this }, survival_mode::kDies);
    }
}

pub static EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_test_info_() {
    *EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c3c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"FullGC_UnreachableTracedReferenceToNonDroppableDies".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 128);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 128), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 128), unique_ptr_0c3c::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test>>(TestFactoryImpl::<EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test>::internal_new_0acd7());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_TestBody_Lambda_138_98011
{
    pub this_: *mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_TestBody_Lambda_138_9013f
{
    pub _empty: u8,
}

impl
    internal_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies_Test_TestBody_Lambda_138_98011
{
    #[inline]
    pub unsafe fn call(this: *const Self) {
        TestWithHeapInternals::InvokeMajorGC((*this).this_ as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_vtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test),
    pub delete: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test),
    pub SetUp: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test),
    pub TearDown: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test),
    pub TestBody: unsafe fn(*mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test),
    pub Setup: unsafe fn(
        *mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_VTABLE: rt::Const<(
    rt::VTable<EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_vtable {
        destroy: EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test::dtor,
        delete: |p0| unsafe {
            EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gcs, ManualGCScope);
        ManualGCScope::ctor(
            manual_gcs,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gcs = rt::guard(manual_gcs);
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        // The TracedReference itself will die as it's not found by the full GC. The
        // pointee will be kept alive through other means.
        let mut strong_global = Global::<Object>::new();
        let _strong_global = rt::guard(&raw mut strong_global);
        local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_2ced3(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Some(ConstructNonDroppableJSObject_plain),
            EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_152 {
                this_: this,
                strong_global: &raw mut strong_global,
            },
            EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_157 {
                this_: this,
                strong_global: &raw mut strong_global,
            },
            survival_mode::kDies,
        );
    }
}

pub static EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_test_info_() {
    *EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1772);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"FullGC_UnreachableTracedReferenceToNonDroppableDies2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 143);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 143), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 143), unique_ptr_1772::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test>>(TestFactoryImpl::<EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test>::internal_new_6441e());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_152 {
    pub this_: *mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test,
    pub strong_global: *mut Global<Object>,
}

impl EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_152 {
    #[inline]
    pub unsafe fn call(this: *const Self, handle: *const TracedReference<Object>) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            (*this).this_ as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        Global::<Object>::op_assign(
            (*this).strong_global,
            &mut rt::scoped(Global::<Object>::new_Isolate_ptr_T_367(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    (*this).this_ as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                BasicTracedReference::<Object>::Get(
                    handle as *const BasicTracedReference<Object>,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        (*this).this_ as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                ),
            ))
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_157 {
    pub this_: *mut EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test,
    pub strong_global: *mut Global<Object>,
}

impl EmbedderRootsHandlerTest_FullGC_UnreachableTracedReferenceToNonDroppableDies2_Test_TestBody_Lambda_157 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        TestWithHeapInternals::InvokeMajorGC((*this).this_ as *mut TestWithHeapInternals);
        PersistentBase::<Object>::Reset((*this).strong_global as *mut PersistentBase<Object>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_vtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test),
    pub delete: unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test),
    pub SetUp: unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test),
    pub TearDown:
        unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test),
    pub TestBody:
        unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test),
    pub Setup: unsafe fn(
        *mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_VTABLE: rt::Const<(
    rt::VTable<EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_vtable {
        destroy: EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test::dtor,
        delete: |p0| unsafe {
            EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                    166,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_5a294(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform), Some(ConstructNonDroppableJSObject_plain), internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_TestBody_Lambda_173_808cd { _empty: 0 }, internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_TestBody_Lambda_173_4b8c3 { this_: this }, survival_mode::kSurvives);
    }
}

pub static EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_test_info_()
{
    *EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b1a9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"YoungGC_UnreachableTracedReferenceToNonDroppableSurvives".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 165);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 165), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 165), unique_ptr_b1a9::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test>>(TestFactoryImpl::<EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test>::internal_new_69099());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_TestBody_Lambda_173_4b8c3
{
    pub this_: *mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_TestBody_Lambda_173_808cd
{
    pub _empty: u8,
}

impl internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableSurvives_Test_TestBody_Lambda_173_4b8c3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        TestWithHeapInternals::InvokeMinorGC((*this).this_ as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_vtable {
    pub destroy:
        unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test),
    pub delete:
        unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test),
    pub SetUp:
        unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test),
    pub TearDown:
        unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test),
    pub TestBody:
        unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test),
    pub Setup: unsafe fn(
        *mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_VTABLE:
    rt::Const<(
        rt::VTable<
            EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_vtable,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_vtable {
        destroy: EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test::dtor,
        delete: |p0| unsafe {
            EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) = &raw const EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                    179,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_53e95(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform), Some(ConstructNonDroppableJSApiObject_plain), internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_TestBody_Lambda_186_ec167 { _empty: 0 }, internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_TestBody_Lambda_186_cea59 { this_: this }, survival_mode::kSurvives);
    }
}

pub static EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_test_info_()
 {
    *EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_test_info_
        .start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b26);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 178);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 178), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 178), unique_ptr_1b26::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test>>(TestFactoryImpl::<EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test>::internal_new_e5d4e());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_TestBody_Lambda_186_cea59
{
    pub this_: *mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_TestBody_Lambda_186_ec167
{
    pub _empty: u8,
}

impl internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToNonDroppableAPIObjectSurvives_Test_TestBody_Lambda_186_cea59 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        TestWithHeapInternals::InvokeMinorGC((*this).this_ as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_vtable {
    pub destroy: unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test),
    pub delete: unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test),
    pub SetUp: unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test),
    pub TearDown: unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test),
    pub TestBody: unsafe fn(*mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test),
    pub Setup: unsafe fn(
        *mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_VTABLE: rt::Const<(
    rt::VTable<EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_vtable {
        destroy: EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test::dtor,
        delete: |p0| unsafe {
            EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() || !(*v8_flags.p()).reclaim_unmodified_wrappers.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(),
                    193,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        let mut handler = ClearingEmbedderRootsHandler::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        let _roots_handler_scope = rt::scoped(TemporaryEmbedderRootsHandleScope::new(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            &raw mut handler as *mut EmbedderRootsHandler,
        ));
        local_TracedReferenceTest_Lambda_fn_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_94_db83d(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform), Some(ConstructDroppableJSApiObject_plain), internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_TestBody_Lambda_201_a61de { _empty: 0 }, internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_TestBody_Lambda_201_344d6 { this_: this }, survival_mode::kDies);
    }
}

pub static EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_test_info_() {
    *EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6aa3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EmbedderRootsHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"YoungGC_UnreachableTracedReferenceToDroppableDies".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 191);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 191), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/cppgc-js/embedder-roots-handler-unittest.cc".as_ptr(), 191), unique_ptr_6aa3::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test>>(TestFactoryImpl::<EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test>::internal_new_1ee75());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_TestBody_Lambda_201_344d6
{
    pub this_: *mut EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_TestBody_Lambda_201_a61de
{
    pub _empty: u8,
}

impl
    internal_EmbedderRootsHandlerTest_YoungGC_UnreachableTracedReferenceToDroppableDies_Test_TestBody_Lambda_201_344d6
{
    #[inline]
    pub unsafe fn call(this: *const Self) {
        TestWithHeapInternals::InvokeMinorGC((*this).this_ as *mut TestWithHeapInternals);
    }
}
