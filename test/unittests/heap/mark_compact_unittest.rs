// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/mark-compact-unittest.cc

use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_context::ExtensionConfiguration;
use crate::include::v8_isolate::{Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local_Context, MaybeLocal_ObjectTemplate, MaybeLocal_Value};
use crate::include::v8_maybe::{Just_bool_148, Nothing_ShouldThrow};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::Global_Value;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize};
use crate::src::base::vector::Vector_const_u8;
use crate::src::common::globals::{
    AllocationHint, NEW_SPACE, OLD_SPACE, allocation_type, garbage_collection_reason, garbage_collector,
    kMaxRegularHeapObjectSize, kTaggedSize, new_js_object_type, store_origin,
};
use crate::src::copies::base::flags::GCFlags;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Allocator;
use crate::src::copies::lib::__optional::optional::optional_AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_JSAny, DirectHandle_JSFunction, DirectHandle_JSGlobalObject,
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object, DirectHandle_Smi,
    DirectHandle_String_, Handle_FixedArray, Handle_String_,
};
use crate::src::heap::allocation_result::{AllocationResult, allocation_origin};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{
    DisableConservativeStackScanningScopeForTesting, Heap, complete_sweeping_reason, gc_flag,
    heap_sweeping_forced_finalization_mode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::live_object_range::{LiveObjectRange_0, LiveObjectRange_0_iterator};
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::src::objects::casting::{
    Cast_FixedArray_Object_Tagged, Cast_JSFunction_Object_DirectHandle, Cast_JSObject_Object_DirectHandle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, IsFixedArray_Tagged_HeapObject, IsFreeSpaceOrFiller, IsJSFunction, IsJSObject,
};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::common::flag_utils::{FlagScope_bool, FlagScope_i32};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Handle_FixedArray_ptr, __wrap_iter_const_Handle_FixedArray_ptr,
    op_eq___wrap_iter_Handle_FixedArray_ptr_ref, op_eq___wrap_iter_const_Handle_FixedArray_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_253c_712_e253c, __Cr_make_unique_d69f_712_9d69f, __Cr_unique_ptr_07d4_507d4,
    __Cr_unique_ptr_9695_99695, make_unique_0ea1, make_unique_72d8, make_unique_78fe, make_unique_8088,
    make_unique_87e3, make_unique_99b4, make_unique_a312, make_unique_a9b2, make_unique_dd6e, unique_ptr_0e91,
    unique_ptr_17bd, unique_ptr_1e53, unique_ptr_4725, unique_ptr_9f0f, unique_ptr_aee8, unique_ptr_bc10,
    unique_ptr_de20, unique_ptr_ee4e,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Handle_FixedArray;
use crate::test_::unittests::copies::src::objects::casting::Cast_Object_FixedArray_DirectHandle;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_u32_u32, CmpHelperGE_usize_usize, CmpHelperNE_MemoryChunk_ptr_MemoryChunk_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithHeapInternalsAndContext, GetTypeId_TestWithPlatformAndHeapInternals,
    SuiteApiResolver_TestWithHeapInternalsAndContext, SuiteApiResolver_TestWithPlatformAndHeapInternals,
};
use crate::test_::unittests::heap::heap_utils::{
    FixedArrayLenFromSize, HeapInternalsBase, ManualEvacuationCandidatesSelectionScope, ManualGCScope,
    TestWithHeapInternals, TestWithPlatformAndHeapInternals,
};
use crate::test_::unittests::test_utils::{
    TestWithHeapInternalsAndContext, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin_0583,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_Promotion_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_Promotion_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_Promotion_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_Promotion_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_Promotion_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_Promotion_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_Promotion_Test),
    pub Setup: unsafe fn(*mut MarkCompactTest_Promotion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_Promotion_Test_VTABLE: rt::Const<(rt::VTable<MarkCompactTest_Promotion_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkCompactTest_Promotion_Test_vtable {
            destroy: MarkCompactTest_Promotion_Test::dtor,
            delete: |p0| unsafe {
                MarkCompactTest_Promotion_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MarkCompactTest_Promotion_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MarkCompactTest_Promotion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_Promotion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let heap = Isolate::heap(isolate);
        TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
        let array_length = FixedArrayLenFromSize(kMaxRegularHeapObjectSize);
        let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            array_length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Heap::InSpace(heap, array.op_deref().base, NEW_SPACE)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        49,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->InSpace(*array, NEW_SPACE)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Heap::InSpace(heap, array.op_deref().base, OLD_SPACE)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        52,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->InSpace(*array, OLD_SPACE)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkCompactTest_Promotion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_Promotion_Test_test_info_() {
    *MarkCompactTest_Promotion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc10);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Promotion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_bc10::release({
                *t_4.p() = __Cr_make_unique_d69f_712_9d69f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_Promotion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_MarkCompactCollector_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_MarkCompactCollector_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_MarkCompactCollector_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_MarkCompactCollector_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_MarkCompactCollector_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_MarkCompactCollector_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_MarkCompactCollector_Test),
    pub Setup: unsafe fn(*mut MarkCompactTest_MarkCompactCollector_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_MarkCompactCollector_Test_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTest_MarkCompactCollector_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactTest_MarkCompactCollector_Test_vtable {
        destroy: MarkCompactTest_MarkCompactCollector_Test::dtor,
        delete: |p0| unsafe {
            MarkCompactTest_MarkCompactCollector_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkCompactTest_MarkCompactCollector_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkCompactTest_MarkCompactCollector_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_MarkCompactCollector_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut no_incremental_marking = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut no_incremental_marking, &raw mut (*v8_flags.p()).incremental_marking, false);
        let _no_incremental_marking = rt::guard(&raw mut no_incremental_marking);
        let mut no_retain_maps = rt::room!(FlagScope_i32);
        FlagScope_i32::ctor(&raw mut no_retain_maps, &raw mut (*v8_flags.p()).retain_maps_for_n_gc, 0);
        let _no_retain_maps = rt::guard(&raw mut no_retain_maps);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let heap = Isolate::heap(isolate);
        let factory = Isolate::factory(isolate);
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let global =
            DirectHandle_JSGlobalObject::new(Context::global_object(Isolate::context(isolate).op_arrow()), isolate);
        // call mark-compact when heap is empty
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        let mut allocation = AllocationResult::new();
        if !FlagValues::single_generation.to_bool() {
            // keep allocating garbage in new space until it fails
            let arraysize: u32 = 100;
            loop {
                allocation = TestWithHeapInternals::AllocateFixedArrayForTest(
                    this as *mut TestWithHeapInternals,
                    heap,
                    arraysize,
                    allocation_type::kYoung,
                );
                if allocation.IsFailure() {
                    break;
                }
            }
            TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
            TestWithHeapInternals::AllocateFixedArrayForTest(
                this as *mut TestWithHeapInternals,
                heap,
                arraysize,
                allocation_type::kYoung,
            )
            .ToObjectChecked();
        }
        // keep allocating maps until it fails
        loop {
            allocation = TestWithHeapInternals::AllocateMapForTest(this as *mut TestWithHeapInternals, isolate);
            if allocation.IsFailure() {
                break;
            }
        }
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::AllocateMapForTest(this as *mut TestWithHeapInternals, isolate).ToObjectChecked();
        {
            let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            // allocate a garbage
            let func_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"theFunction".as_ptr(), __size_: 11 },
            ));
            let function = DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(factory, func_name));
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
                DirectHandle_Name::new_String__DirectHandle_String_(func_name),
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
                store_origin::kMaybeKeyed,
                Nothing_ShouldThrow(),
            )
            .Check();
            Factory::NewJSObject(
                factory,
                function,
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
        }
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        {
            let _scope_2 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let func_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"theFunction".as_ptr(), __size_: 11 },
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Maybe_bool_Maybe_bool(
                    &raw mut gtest_ar,
                    c"Just(true)".as_ptr(),
                    c"JSReceiver::HasOwnProperty(isolate, global, func_name)".as_ptr(),
                    &Just_bool_148(true),
                    &JSReceiver::HasOwnProperty_DirectHandle_Name(
                        isolate,
                        DirectHandle_JSReceiver::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
                        DirectHandle_Name::new_String__DirectHandle_String_(func_name),
                    ),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            110,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let func_value = DirectHandle_Object::new_Object(
                Object::GetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
                    DirectHandle_Name::new_String__DirectHandle_String_(func_name),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsJSFunction(func_value.op_deref())),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            113,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsJSFunction(*func_value)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            let function = Cast_JSFunction_Object_DirectHandle(func_value, SourceLocation::CurrentIfDebug());
            let obj = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
                factory,
                function,
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            let obj_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"theObject".as_ptr(), __size_: 9 },
            ));
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
                DirectHandle_Name::new_String__DirectHandle_String_(obj_name),
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(obj),
                store_origin::kMaybeKeyed,
                Nothing_ShouldThrow(),
            )
            .Check();
            let prop_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"theSlot".as_ptr(), __size_: 7 },
            ));
            let twenty_three = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(23), isolate);
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(obj),
                DirectHandle_Name::new_String__DirectHandle_String_(prop_name),
                DirectHandle_Object::new_Smi_DirectHandle_Smi(twenty_three),
                store_origin::kMaybeKeyed,
                Nothing_ShouldThrow(),
            )
            .Check();
        }
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        {
            let _scope_3 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let obj_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"theObject".as_ptr(), __size_: 9 },
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Maybe_bool_Maybe_bool(
                    &raw mut gtest_ar,
                    c"Just(true)".as_ptr(),
                    c"JSReceiver::HasOwnProperty(isolate, global, obj_name)".as_ptr(),
                    &Just_bool_148(true),
                    &JSReceiver::HasOwnProperty_DirectHandle_Name(
                        isolate,
                        DirectHandle_JSReceiver::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
                        DirectHandle_Name::new_String__DirectHandle_String_(obj_name),
                    ),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            130,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            let object = DirectHandle_Object::new_Object(
                Object::GetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
                    DirectHandle_Name::new_String__DirectHandle_String_(obj_name),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsJSObject(object.op_deref())),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, string);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            133,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsJSObject(*object)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                    return;
                }
            }
            let prop_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"theSlot".as_ptr(), __size_: 7 },
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Tagged_Object_Tagged_Smi(
                    &raw mut gtest_ar,
                    c"*Object::GetProperty(isolate, Cast<JSObject>(object), prop_name) .ToHandleChecked()".as_ptr(),
                    c"Smi::FromInt(23)".as_ptr(),
                    &Object::GetProperty_Isolate_ptr(
                        isolate,
                        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        )),
                        DirectHandle_Name::new_String__DirectHandle_String_(prop_name),
                    )
                    .ToHandleChecked()
                    .op_deref(),
                    &Smi::FromInt(23),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            137,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
        }
    }
}

pub static MarkCompactTest_MarkCompactCollector_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_MarkCompactCollector_Test_test_info_() {
    *MarkCompactTest_MarkCompactCollector_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9695_99695);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkCompactCollector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                55,
            ),
            __Cr_unique_ptr_9695_99695::release({
                *t_4.p() = make_unique_78fe();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_MarkCompactCollector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_DoNotEvacuatePinnedPages_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_DoNotEvacuatePinnedPages_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_DoNotEvacuatePinnedPages_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_DoNotEvacuatePinnedPages_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_DoNotEvacuatePinnedPages_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_DoNotEvacuatePinnedPages_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_DoNotEvacuatePinnedPages_Test),
    pub Setup: unsafe fn(*mut MarkCompactTest_DoNotEvacuatePinnedPages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_DoNotEvacuatePinnedPages_Test_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTest_DoNotEvacuatePinnedPages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactTest_DoNotEvacuatePinnedPages_Test_vtable {
        destroy: MarkCompactTest_DoNotEvacuatePinnedPages_Test::dtor,
        delete: |p0| unsafe {
            MarkCompactTest_DoNotEvacuatePinnedPages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkCompactTest_DoNotEvacuatePinnedPages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkCompactTest_DoNotEvacuatePinnedPages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_DoNotEvacuatePinnedPages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool()
            || !FlagValues::single_generation.to_bool()
            || (*v8_flags.p()).precise_object_pinning.to_bool()
        {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut compact_on_every_full_gc = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(
            &raw mut compact_on_every_full_gc,
            &raw mut (*v8_flags.p()).compact_on_every_full_gc,
            true,
        );
        let _compact_on_every_full_gc = rt::guard(&raw mut compact_on_every_full_gc);
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let heap = Isolate::heap(isolate);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, heap);
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
        let mut handles = rt::room!(vector_Handle_FixedArray);
        TestWithHeapInternals::CreatePadding(
            &raw mut handles,
            this as *mut TestWithHeapInternals,
            MemoryChunkLayout::AllocatableMemoryInDataPage() as i32,
            allocation_type::kOld,
            kMaxRegularHeapObjectSize,
        );
        let _handles = rt::guard(&raw mut handles);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_Handle_FixedArray::empty(&raw const handles)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        161,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"handles.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let chunk =
            MemoryChunk::FromHeapObject_FixedArray((*vector_Handle_FixedArray::front(&raw mut handles)).op_deref());
        let page =
            MutablePage::FromHeapObject(isolate, (*vector_Handle_FixedArray::front(&raw mut handles)).op_deref().base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                    heap,
                    (*vector_Handle_FixedArray::front(&raw mut handles)).op_deref().base,
                    OLD_SPACE,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        166,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->InSpace(*handles.front(), OLD_SPACE)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        BasePage::set_is_pinned_for_testing(page as *mut BasePage, true);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        Heap::EnsureSweepingCompleted(
            heap,
            heap_sweeping_forced_finalization_mode::kV8Only,
            complete_sweeping_reason::kTesting,
        );
        // The pinned flag should prevent the page from moving.
        let mut begin_1 = vector_Handle_FixedArray::begin(&raw mut handles);
        let end_1 = vector_Handle_FixedArray::end(&raw mut handles);
        while !op_eq___wrap_iter_Handle_FixedArray_ptr_ref(begin_1, end_1) {
            let object = DirectHandle_FixedArray::new_FixedArray(*begin_1.op_deref());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_MemoryChunk_ptr_MemoryChunk_ptr(
                    &raw mut gtest_ar,
                    c"chunk".as_ptr(),
                    c"MemoryChunk::FromHeapObject(*object)".as_ptr(),
                    &raw const chunk,
                    &MemoryChunk::FromHeapObject_FixedArray(object.op_deref()),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            175,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            __wrap_iter_Handle_FixedArray_ptr::op_inc(&raw mut begin_1);
        }
        BasePage::set_is_pinned_for_testing(page as *mut BasePage, false);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        Heap::EnsureSweepingCompleted(
            heap,
            heap_sweeping_forced_finalization_mode::kV8Only,
            complete_sweeping_reason::kTesting,
        );
        // `compact_on_every_full_gc` ensures that this page is an evacuation
        // candidate, so with the pin flag cleared compaction should now move it.
        let mut begin_2 = vector_Handle_FixedArray::begin(&raw mut handles);
        let end_2 = vector_Handle_FixedArray::end(&raw mut handles);
        while !op_eq___wrap_iter_Handle_FixedArray_ptr_ref(begin_2, end_2) {
            let object = DirectHandle_FixedArray::new_FixedArray(*begin_2.op_deref());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_MemoryChunk_ptr_MemoryChunk_ptr(
                    &raw mut gtest_ar,
                    c"chunk".as_ptr(),
                    c"MemoryChunk::FromHeapObject(*object)".as_ptr(),
                    &raw const chunk,
                    &MemoryChunk::FromHeapObject_FixedArray(object.op_deref()),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            187,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            __wrap_iter_Handle_FixedArray_ptr::op_inc(&raw mut begin_2);
        }
    }
}

pub static MarkCompactTest_DoNotEvacuatePinnedPages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_DoNotEvacuatePinnedPages_Test_test_info_() {
    *MarkCompactTest_DoNotEvacuatePinnedPages_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e53);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoNotEvacuatePinnedPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                141,
            ),
            unique_ptr_1e53::release({
                *t_4.p() = make_unique_a9b2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_DoNotEvacuatePinnedPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_Regress5829_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_Regress5829_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_Regress5829_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_Regress5829_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_Regress5829_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_Regress5829_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_Regress5829_Test),
    pub Setup: unsafe fn(*mut MarkCompactTest_Regress5829_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_Regress5829_Test_VTABLE: rt::Const<(rt::VTable<MarkCompactTest_Regress5829_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkCompactTest_Regress5829_Test_vtable {
            destroy: MarkCompactTest_Regress5829_Test::dtor,
            delete: |p0| unsafe {
                MarkCompactTest_Regress5829_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MarkCompactTest_Regress5829_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MarkCompactTest_Regress5829_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_Regress5829_Test_VTABLE.0.0.slots as *const rt::Table;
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
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let heap = Isolate::heap(isolate);
        TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
        let marking = Heap::incremental_marking(heap);
        if Heap::sweeping_in_progress(heap) {
            Heap::EnsureSweepingCompleted(
                heap,
                heap_sweeping_forced_finalization_mode::kV8Only,
                complete_sweeping_reason::kTesting,
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IncrementalMarking::IsMarking(marking) || IncrementalMarking::IsStopped(marking),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        203,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsMarking() || marking->IsStopped()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        if IncrementalMarking::IsStopped(marking) {
            Heap::StartIncrementalMarking(
                heap,
                GCFlags::new_GCFlag(gc_flag::kNoFlags),
                garbage_collection_reason::kTesting,
                kNoGCCallbackFlags,
                garbage_collector::MARK_COMPACTOR,
                c"missing reason".as_ptr(),
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IncrementalMarking::IsMarking(marking)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        208,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsMarking()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IncrementalMarking::black_allocation(marking)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        209,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->black_allocation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            10,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let old_end: usize = HeapObject::address(&raw const (*array.op_arrow().op_arrow().op_arrow()).base.base.base)
            .wrapping_add(
                HeapObject::Size(&raw const (*array.op_arrow().op_arrow().op_arrow()).base.base.base) as usize
            );
        // Right trim the array without clearing the mark bits.
        FixedArrayBase::set_length(&raw mut (*array.op_arrow().op_arrow().op_arrow()).base.base, 9);
        Heap::CreateFillerObjectAt(
            heap,
            old_end.wrapping_sub(kTaggedSize as usize),
            kTaggedSize,
            ClearFreedMemoryMode::new(false),
            optional_AllocationType::new(),
        );
        Heap::FreeMainThreadLinearAllocationAreas(heap);
        let page = NormalPage::FromAddress(HeapObject::address(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base.base,
        ));
        let mut range_1 = LiveObjectRange_0::new(page);
        let mut begin_1 = LiveObjectRange_0::begin(&raw mut range_1);
        let end_1 = LiveObjectRange_0::end(&raw mut range_1);
        while LiveObjectRange_0_iterator::op_ne(&raw const begin_1, end_1) {
            let object_and_size = LiveObjectRange_0_iterator::op_deref(&raw mut begin_1);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsFreeSpaceOrFiller(object_and_size.first)),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, string);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            220,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsFreeSpaceOrFiller(object_and_size.first)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            LiveObjectRange_0_iterator::op_inc(&raw mut begin_1);
        }
    }
}

pub static MarkCompactTest_Regress5829_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_Regress5829_Test_test_info_() {
    *MarkCompactTest_Regress5829_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17bd);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress5829".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_17bd::release({
                *t_4.p() = make_unique_dd6e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_Regress5829_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_IncrementalMarkingUsingTasks_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_IncrementalMarkingUsingTasks_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_IncrementalMarkingUsingTasks_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_IncrementalMarkingUsingTasks_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_IncrementalMarkingUsingTasks_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_IncrementalMarkingUsingTasks_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_IncrementalMarkingUsingTasks_Test),
    pub Setup:
        unsafe fn(*mut MarkCompactTest_IncrementalMarkingUsingTasks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_IncrementalMarkingUsingTasks_Test_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTest_IncrementalMarkingUsingTasks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactTest_IncrementalMarkingUsingTasks_Test_vtable {
        destroy: MarkCompactTest_IncrementalMarkingUsingTasks_Test::dtor,
        delete: |p0| unsafe {
            MarkCompactTest_IncrementalMarkingUsingTasks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkCompactTest_IncrementalMarkingUsingTasks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkCompactTest_IncrementalMarkingUsingTasks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_IncrementalMarkingUsingTasks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut scope_stress_concurrent_allocation0 = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(
            &raw mut scope_stress_concurrent_allocation0,
            &raw mut (*v8_flags.p()).stress_concurrent_allocation,
            false,
        );
        let ___scope_stress_concurrent_allocation0 = rt::guard(&raw mut scope_stress_concurrent_allocation0);
        let mut scope_stress_incremental_marking1 = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(
            &raw mut scope_stress_incremental_marking1,
            &raw mut (*v8_flags.p()).stress_incremental_marking,
            false,
        );
        let ___scope_stress_incremental_marking1 = rt::guard(&raw mut scope_stress_incremental_marking1);
        let marking = Heap::incremental_marking(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        if IncrementalMarking::IsMarking(marking) {
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        }
        TestWithHeapInternals::SimulateFullSpace(Heap::old_space(TestWithHeapInternals::heap(
            this as *const TestWithHeapInternals,
        )) as *mut PagedSpace);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IncrementalMarking::IsStopped(marking)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        234,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsStopped()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Heap::StartIncrementalMarking(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            GCFlags::new_GCFlag(gc_flag::kNoFlags),
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            garbage_collector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IncrementalMarking::IsMajorMarking(marking)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        238,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsMajorMarking()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        while IncrementalMarking::IsMajorMarking(marking) {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(PumpMessageLoop(
                        V8::GetCurrentPlatform(),
                        WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                        ),
                        message_loop_behavior::kDoNotWait,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, string);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            241,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8::platform::PumpMessageLoop(V8::GetCurrentPlatform(), v8_isolate())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                    return;
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IncrementalMarking::IsStopped(marking)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        243,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsStopped()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static MarkCompactTest_IncrementalMarkingUsingTasks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_IncrementalMarkingUsingTasks_Test_test_info_() {
    *MarkCompactTest_IncrementalMarkingUsingTasks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aee8);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalMarkingUsingTasks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    224,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                224,
            ),
            unique_ptr_aee8::release({
                *t_4.p() = make_unique_99b4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_IncrementalMarkingUsingTasks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_ConcurrentMarkingMarkedBytes_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_ConcurrentMarkingMarkedBytes_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_ConcurrentMarkingMarkedBytes_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_ConcurrentMarkingMarkedBytes_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_ConcurrentMarkingMarkedBytes_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_ConcurrentMarkingMarkedBytes_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_ConcurrentMarkingMarkedBytes_Test),
    pub Setup:
        unsafe fn(*mut MarkCompactTest_ConcurrentMarkingMarkedBytes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_ConcurrentMarkingMarkedBytes_Test_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTest_ConcurrentMarkingMarkedBytes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactTest_ConcurrentMarkingMarkedBytes_Test_vtable {
        destroy: MarkCompactTest_ConcurrentMarkingMarkedBytes_Test::dtor,
        delete: |p0| unsafe {
            MarkCompactTest_ConcurrentMarkingMarkedBytes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkCompactTest_ConcurrentMarkingMarkedBytes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkCompactTest_ConcurrentMarkingMarkedBytes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_ConcurrentMarkingMarkedBytes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() || !(*v8_flags.p()).concurrent_marking.to_bool() {
            return;
        }
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let heap = Isolate::heap(isolate);
        let _sc = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        let root = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            1000000,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        if !IncrementalMarking::IsStopped(Heap::incremental_marking(heap)) {
            return;
        }
        // Store array in Global such that it is part of the root set when
        // starting incremental marking.
        let _global_root = rt::scoped(Global_Value::new_Value(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_DirectHandle_Object(Cast_Object_FixedArray_DirectHandle(
                root,
                SourceLocation::CurrentIfDebug(),
            )),
        ));
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, false);
        // Ensure that objects are published to the global marking worklist such that
        // the concurrent markers can pick it up.
        MarkingWorklists_Local::Publish(MarkCompactCollector::local_marking_worklists(Heap::mark_compact_collector(
            heap,
        )));
        ConcurrentMarking::JoinJobForTesting(Heap::concurrent_marking(heap));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"heap->concurrent_marking()->TotalMarkedBytes()".as_ptr(),
                c"static_cast<size_t>(root->Size())".as_ptr(),
                &ConcurrentMarking::TotalMarkedBytes(Heap::concurrent_marking(heap)),
                &(HeapObject::Size(&raw const (*root.op_arrow().op_arrow().op_arrow()).base.base.base) as usize),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        266,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MarkCompactTest_ConcurrentMarkingMarkedBytes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_ConcurrentMarkingMarkedBytes_Test_test_info_() {
    *MarkCompactTest_ConcurrentMarkingMarkedBytes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e91);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentMarkingMarkedBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                246,
            ),
            unique_ptr_0e91::release({
                *t_4.p() = make_unique_72d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_ConcurrentMarkingMarkedBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test {
    pub base: TestWithPlatformAndHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test),
    pub delete: unsafe fn(*mut MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test),
    pub SetUp: unsafe fn(*mut MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test),
    pub TearDown: unsafe fn(*mut MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test),
    pub TestBody: unsafe fn(*mut MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test),
    pub Setup: unsafe fn(
        *mut MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test_VTABLE: rt::Const<(
    rt::VTable<MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test_vtable {
        destroy: MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test::dtor,
        delete: |p0| unsafe {
            MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatformAndHeapInternals::ctor(this as *mut TestWithPlatformAndHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() || !(*v8_flags.p()).concurrent_marking.to_bool() {
            return;
        }
        // Create and dispose a standalone Isolate directly because IsolateWrapper
        // pumps the message loop before Dispose(), which would finish marking early.
        let mut allocator = unique_ptr_Allocator::new_default_delete_Allocator_0_Allocator_ptr(
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        let _allocator = rt::guard(&raw mut allocator);
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = allocator.get();
        let isolate = crate::include::v8_isolate::Isolate::New(create_params);
        {
            let i_isolate = isolate as *mut Isolate;
            let factory = Isolate::factory(i_isolate);
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            crate::include::v8_context::Context::Enter(Local_Context::op_arrow(
                &crate::include::v8_context::Context::New(
                    isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal_ObjectTemplate::new(),
                    MaybeLocal_Value::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                ),
            ));
            for _ in 0..10000i32 {
                Factory::NewJSWeakMap(factory);
            }
            let heap = Isolate::heap(i_isolate);
            HeapInternalsBase::SimulateIncrementalMarking(this as *mut HeapInternalsBase, heap, false);
        }
        crate::include::v8_isolate::Isolate::Dispose(isolate);
    }
}

pub static MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test_test_info_() {
    *MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee4e);
        string::ctor_0(t_1.p(), c"MarkCompactPlatformTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentMarkingStoppedOnTeardown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    269,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatformAndHeapInternals(),
            SuiteApiResolver_TestWithPlatformAndHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                269,
            ),
            SuiteApiResolver_TestWithPlatformAndHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                269,
            ),
            unique_ptr_ee4e::release({
                *t_4.p() = __Cr_make_unique_253c_712_e253c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithPlatformAndHeapInternals::dtor(this as *mut TestWithPlatformAndHeapInternals);
    }
}

pub unsafe fn CheckInvariantsOfAbortedPage(page: *mut NormalPage) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(MarkingBitmap::IsClean(MutablePage::marking_bitmap(
                page as *mut MutablePage,
            ))),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, string);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        __size_: 50,
                    },
                    306,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page->marking_bitmap()->IsClean()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(BasePage::is_evacuation_candidate(page as *const BasePage)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, string);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        __size_: 50,
                    },
                    307,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page->is_evacuation_candidate()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(BasePage::evacuation_was_aborted(page as *const BasePage)),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, string);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    string_view {
                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        __size_: 50,
                    },
                    308,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page->evacuation_was_aborted()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
}

pub unsafe fn CheckAllObjectsOnPage(handles: *const vector_Handle_FixedArray, page: *mut NormalPage) {
    let mut begin_1 = vector_Handle_FixedArray::begin_const(handles);
    let end_1 = vector_Handle_FixedArray::end_const(handles);
    while !op_eq___wrap_iter_const_Handle_FixedArray_ptr_ref(begin_1, end_1) {
        let fixed_array = DirectHandle_FixedArray::new_FixedArray(*begin_1.op_deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_NormalPage_ptr_NormalPage_ptr(
                &raw mut gtest_ar,
                c"NormalPage::FromHeapObject(*fixed_array)".as_ptr(),
                c"page".as_ptr(),
                &NormalPage::FromHeapObject(fixed_array.op_deref().base),
                &raw const page,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        __wrap_iter_const_Handle_FixedArray_ptr::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn GetObjectSize(objects_per_page: i32) -> i32 {
    let allocatable = MemoryChunkLayout::AllocatableMemoryInDataPage() as i32;
    // Make sure that object_size is a multiple of kTaggedSize.
    let object_size: i32 = rt::div(allocatable / kTaggedSize, objects_per_page).wrapping_mul(kTaggedSize);
    kMaxRegularHeapObjectSize.min(object_size)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionFullAbortedPage_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionFullAbortedPage_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_CompactionFullAbortedPage_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_CompactionFullAbortedPage_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_CompactionFullAbortedPage_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_CompactionFullAbortedPage_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_CompactionFullAbortedPage_Test),
    pub Setup:
        unsafe fn(*mut MarkCompactTest_CompactionFullAbortedPage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_CompactionFullAbortedPage_Test_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTest_CompactionFullAbortedPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactTest_CompactionFullAbortedPage_Test_vtable {
        destroy: MarkCompactTest_CompactionFullAbortedPage_Test::dtor,
        delete: |p0| unsafe {
            MarkCompactTest_CompactionFullAbortedPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkCompactTest_CompactionFullAbortedPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkCompactTest_CompactionFullAbortedPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_CompactionFullAbortedPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let heap = Isolate::heap(isolate);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(&raw mut manual_gc_scope));
        let reset_oom = MarkCompactTest_CompactionFullAbortedPage_Test_TestBody_Lambda { _empty: 0 };
        Heap::AddNearHeapLimitCallback(
            heap,
            MarkCompactTest_CompactionFullAbortedPage_Test_TestBody_Lambda::to_fn(&raw const reset_oom),
            this as *mut rt::c_void,
        );
        {
            let _scope1 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
            {
                let _scope2 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagedSpaceBase::TryExpand(
                            Heap::old_space(heap) as *mut PagedSpaceBase,
                            Heap::main_thread_local_heap(heap),
                            allocation_origin::kRuntime,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                354,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                let mut compaction_page_handles = rt::room!(vector_Handle_FixedArray);
                TestWithHeapInternals::CreatePadding(
                    &raw mut compaction_page_handles,
                    this as *mut TestWithHeapInternals,
                    MemoryChunkLayout::AllocatableMemoryInDataPage() as i32,
                    allocation_type::kOld,
                    kMaxRegularHeapObjectSize,
                );
                let _compaction_page_handles = rt::guard(&raw mut compaction_page_handles);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(vector_Handle_FixedArray::empty(
                            &raw const compaction_page_handles,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, string);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                358,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"compaction_page_handles.empty()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_8.live()
                                }),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                        return;
                    }
                }
                let to_be_aborted_page = NormalPage::FromHeapObject(
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles)).op_deref().base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                CheckAllObjectsOnPage(&raw const compaction_page_handles, to_be_aborted_page);
                TestWithHeapInternals::SetForceOOM(this as *mut TestWithHeapInternals, true);
                TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
                Heap::EnsureSweepingCompleted(
                    heap,
                    heap_sweeping_forced_finalization_mode::kV8Only,
                    complete_sweeping_reason::kTesting,
                );
                // Check that all handles still point to the same page, i.e., compaction
                // has been aborted on the page.
                let mut begin_1 = vector_Handle_FixedArray::begin(&raw mut compaction_page_handles);
                let end_1 = vector_Handle_FixedArray::end(&raw mut compaction_page_handles);
                while !op_eq___wrap_iter_Handle_FixedArray_ptr_ref(begin_1, end_1) {
                    let object = DirectHandle_FixedArray::new_FixedArray(*begin_1.op_deref());
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_NormalPage_ptr_NormalPage_ptr(
                            &raw mut gtest_ar,
                            c"to_be_aborted_page".as_ptr(),
                            c"NormalPage::FromHeapObject(*object)".as_ptr(),
                            &raw const to_be_aborted_page,
                            &NormalPage::FromHeapObject(object.op_deref().base),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_9, Message);
                                rt::temp!(t_11, AssertHelper);
                                Message::ctor(t_9.p());
                                let a_10 = t_9.live() as *const Message;
                                AssertHelper::ctor(
                                    t_11.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    373,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_11.live(), a_10);
                            }
                        }
                    }
                    __wrap_iter_Handle_FixedArray_ptr::op_inc(&raw mut begin_1);
                }
                CheckInvariantsOfAbortedPage(to_be_aborted_page);
            }
        }
        Heap::RemoveNearHeapLimitCallback(
            heap,
            MarkCompactTest_CompactionFullAbortedPage_Test_TestBody_Lambda::to_fn(&raw const reset_oom),
            0,
        );
    }
}

pub static MarkCompactTest_CompactionFullAbortedPage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_CompactionFullAbortedPage_Test_test_info_() {
    *MarkCompactTest_CompactionFullAbortedPage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_07d4_507d4);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompactionFullAbortedPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    329,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                329,
            ),
            __Cr_unique_ptr_07d4_507d4::release({
                *t_4.p() = make_unique_0ea1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_CompactionFullAbortedPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionFullAbortedPage_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MarkCompactTest_CompactionFullAbortedPage_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), data, limit, p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        TestWithHeapInternals::SetForceOOM(data as *mut TestWithHeapInternals, false);
        limit
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionPartiallyAbortedPage_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionPartiallyAbortedPage_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPage_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPage_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPage_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPage_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPage_Test),
    pub Setup:
        unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_CompactionPartiallyAbortedPage_Test_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTest_CompactionPartiallyAbortedPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactTest_CompactionPartiallyAbortedPage_Test_vtable {
        destroy: MarkCompactTest_CompactionPartiallyAbortedPage_Test::dtor,
        delete: |p0| unsafe {
            MarkCompactTest_CompactionPartiallyAbortedPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkCompactTest_CompactionPartiallyAbortedPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkCompactTest_CompactionPartiallyAbortedPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_CompactionPartiallyAbortedPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let heap = Isolate::heap(isolate);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(&raw mut manual_gc_scope));
        let objects_per_page: i32 = 10;
        let object_size = GetObjectSize(objects_per_page);
        let reset_oom = MarkCompactTest_CompactionPartiallyAbortedPage_Test_TestBody_Lambda { _empty: 0 };
        Heap::AddNearHeapLimitCallback(
            heap,
            MarkCompactTest_CompactionPartiallyAbortedPage_Test_TestBody_Lambda::to_fn(&raw const reset_oom),
            this as *mut rt::c_void,
        );
        {
            let _scope1 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
            {
                let _scope2 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagedSpaceBase::TryExpand(
                            Heap::old_space(heap) as *mut PagedSpaceBase,
                            Heap::main_thread_local_heap(heap),
                            allocation_origin::kRuntime,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                412,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                let mut compaction_page_handles = rt::room!(vector_Handle_FixedArray);
                TestWithHeapInternals::CreatePadding(
                    &raw mut compaction_page_handles,
                    this as *mut TestWithHeapInternals,
                    MemoryChunkLayout::AllocatableMemoryInDataPage() as i32,
                    allocation_type::kOld,
                    object_size,
                );
                let _compaction_page_handles = rt::guard(&raw mut compaction_page_handles);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(vector_Handle_FixedArray::empty(
                            &raw const compaction_page_handles,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, string);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                416,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"compaction_page_handles.empty()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_8.live()
                                }),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                        return;
                    }
                }
                let to_be_aborted_page = NormalPage::FromHeapObject(
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles)).op_deref().base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                CheckAllObjectsOnPage(&raw const compaction_page_handles, to_be_aborted_page);
                {
                    // Add another page that is filled with {num_objects} objects of size
                    // {object_size}.
                    let _scope3 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(PagedSpaceBase::TryExpand(
                                Heap::old_space(heap) as *mut PagedSpaceBase,
                                Heap::main_thread_local_heap(heap),
                                allocation_origin::kRuntime,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_9, Message);
                                rt::temp!(t_12, string);
                                rt::temp!(t_11, AssertHelper);
                                Message::ctor(t_9.p());
                                let a_10 = t_9.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_11.p(),
                                    TestPartResult::kFatalFailure,
                                    string_view {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                    },
                                    427,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                        t_12.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_11.live(), a_10);
                            }
                            return;
                        }
                    }
                    let num_objects: i32 = 3;
                    let mut page_to_fill_handles = rt::room!(vector_Handle_FixedArray);
                    TestWithHeapInternals::CreatePadding(
                        &raw mut page_to_fill_handles,
                        this as *mut TestWithHeapInternals,
                        object_size.wrapping_mul(num_objects),
                        allocation_type::kOld,
                        object_size,
                    );
                    let _page_to_fill_handles = rt::guard(&raw mut page_to_fill_handles);
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(vector_Handle_FixedArray::empty(
                                &raw const page_to_fill_handles,
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_13, Message);
                                rt::temp!(t_16, string);
                                rt::temp!(t_15, AssertHelper);
                                Message::ctor(t_13.p());
                                let a_14 = t_13.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_15.p(),
                                    TestPartResult::kFatalFailure,
                                    string_view {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                    },
                                    431,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_16.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"page_to_fill_handles.empty()".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_16.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_15.live(), a_14);
                            }
                            return;
                        }
                    }
                    let page_to_fill = NormalPage::FromAddress(HeapObject::address(
                        &raw const (*(*vector_Handle_FixedArray::front(&raw mut page_to_fill_handles))
                            .op_arrow()
                            .op_arrow())
                        .base
                        .base
                        .base,
                    ));
                    TestWithHeapInternals::SetForceOOM(this as *mut TestWithHeapInternals, true);
                    TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
                    Heap::EnsureSweepingCompleted(
                        heap,
                        heap_sweeping_forced_finalization_mode::kV8Only,
                        complete_sweeping_reason::kTesting,
                    );
                    let mut migration_aborted: bool = false;
                    let mut begin_1 = vector_Handle_FixedArray::begin(&raw mut compaction_page_handles);
                    let end_1 = vector_Handle_FixedArray::end(&raw mut compaction_page_handles);
                    while !op_eq___wrap_iter_Handle_FixedArray_ptr_ref(begin_1, end_1) {
                        let object = DirectHandle_FixedArray::new_FixedArray(*begin_1.op_deref());
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(
                                    !migration_aborted
                                        || NormalPage::FromHeapObject(object.op_deref().base) == to_be_aborted_page,
                                ),
                                expected_result: true,
                            };
                            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_20, string);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        string_view {
                                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                            __size_: 50,
                                        },
                                        447,
                                        string::to_string_view({
                                            GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"!migration_aborted || (NormalPage::FromHeapObject(*object) == to_be_aborted_page)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                            t_20.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
                                }
                            }
                        }
                        if NormalPage::FromHeapObject(object.op_deref().base) == to_be_aborted_page {
                            // This object has not been migrated.
                            migration_aborted = true;
                        } else {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_NormalPage_ptr_NormalPage_ptr(
                                    &raw mut gtest_ar,
                                    c"NormalPage::FromHeapObject(*object)".as_ptr(),
                                    c"page_to_fill".as_ptr(),
                                    &NormalPage::FromHeapObject(object.op_deref().base),
                                    &raw const page_to_fill,
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_21, Message);
                                        rt::temp!(t_23, AssertHelper);
                                        Message::ctor(t_21.p());
                                        let a_22 = t_21.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_23.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                            452,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_23.live(), a_22);
                                    }
                                }
                            }
                        }
                        __wrap_iter_Handle_FixedArray_ptr::op_inc(&raw mut begin_1);
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(migration_aborted),
                            expected_result: true,
                        };
                        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_24, Message);
                                rt::temp!(t_27, string);
                                rt::temp!(t_26, AssertHelper);
                                Message::ctor(t_24.p());
                                let a_25 = t_24.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_26.p(),
                                    TestPartResult::kNonFatalFailure,
                                    string_view {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                    },
                                    457,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_27.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"migration_aborted".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_27.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_26.live(), a_25);
                            }
                        }
                    }
                    CheckInvariantsOfAbortedPage(to_be_aborted_page);
                }
            }
        }
        Heap::RemoveNearHeapLimitCallback(
            heap,
            MarkCompactTest_CompactionPartiallyAbortedPage_Test_TestBody_Lambda::to_fn(&raw const reset_oom),
            0,
        );
    }
}

pub static MarkCompactTest_CompactionPartiallyAbortedPage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_CompactionPartiallyAbortedPage_Test_test_info_() {
    *MarkCompactTest_CompactionPartiallyAbortedPage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4725);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompactionPartiallyAbortedPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_4725::release({
                *t_4.p() = make_unique_87e3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_CompactionPartiallyAbortedPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionPartiallyAbortedPage_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MarkCompactTest_CompactionPartiallyAbortedPage_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), data, limit, p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        TestWithHeapInternals::SetForceOOM(data as *mut TestWithHeapInternals, false);
        limit
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test),
    pub Setup: unsafe fn(
        *mut MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_vtable {
        destroy: MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test::dtor,
        delete: |p0| unsafe {
            MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let heap = Isolate::heap(isolate);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(&raw mut manual_gc_scope));
        let objects_per_page: i32 = 10;
        let object_size = GetObjectSize(objects_per_page);
        let reset_oom =
            MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_TestBody_Lambda { _empty: 0 };
        Heap::AddNearHeapLimitCallback(
            heap,
            MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_TestBody_Lambda::to_fn(
                &raw const reset_oom,
            ),
            this as *mut rt::c_void,
        );
        {
            let _scope1 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let root_array = FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
            let mut to_be_aborted_page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
            {
                let _temporary_scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagedSpaceBase::TryExpand(
                            Heap::old_space(heap) as *mut PagedSpaceBase,
                            Heap::main_thread_local_heap(heap),
                            allocation_origin::kRuntime,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                501,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                let mut compaction_page_handles = rt::room!(vector_Handle_FixedArray);
                TestWithHeapInternals::CreatePadding(
                    &raw mut compaction_page_handles,
                    this as *mut TestWithHeapInternals,
                    MemoryChunkLayout::AllocatableMemoryInDataPage() as i32,
                    allocation_type::kOld,
                    object_size,
                );
                let _compaction_page_handles = rt::guard(&raw mut compaction_page_handles);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(vector_Handle_FixedArray::empty(
                            &raw const compaction_page_handles,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, string);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                505,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"compaction_page_handles.empty()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_8.live()
                                }),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                        return;
                    }
                }
                to_be_aborted_page = NormalPage::FromHeapObject(
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles)).op_deref().base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                let mut i: usize = vector_Handle_FixedArray::size(&raw const compaction_page_handles).wrapping_sub(1);
                while i > 0 {
                    TaggedArrayBase_FixedArray_Object::set(
                        (*vector_Handle_FixedArray::op_index(&raw mut compaction_page_handles, i)).op_arrow().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        0,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            (*vector_Handle_FixedArray::op_index(&raw mut compaction_page_handles, i.wrapping_sub(1)))
                                .op_deref()
                                .base
                                .base,
                        ),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                    i = i.wrapping_sub(1);
                }
                TaggedArrayBase_FixedArray_Object::set(
                    root_array.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    0,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        (*vector_Handle_FixedArray::back(&raw mut compaction_page_handles)).op_deref().base.base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                CheckAllObjectsOnPage(&raw const compaction_page_handles, to_be_aborted_page);
            }
            {
                // Add another page that is filled with {num_objects} objects of size
                // {object_size}.
                let _scope3 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagedSpaceBase::TryExpand(
                            Heap::old_space(heap) as *mut PagedSpaceBase,
                            Heap::main_thread_local_heap(heap),
                            allocation_origin::kRuntime,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_9, Message);
                            rt::temp!(t_12, string);
                            rt::temp!(t_11, AssertHelper);
                            Message::ctor(t_9.p());
                            let a_10 = t_9.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_11.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                520,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_12.live()
                                }),
                            );
                            AssertHelper::op_assign(t_11.live(), a_10);
                        }
                        return;
                    }
                }
                let num_objects: i32 = 2;
                let used_memory: i32 = object_size.wrapping_mul(num_objects);
                let mut page_to_fill_handles = rt::room!(vector_Handle_FixedArray);
                TestWithHeapInternals::CreatePadding(
                    &raw mut page_to_fill_handles,
                    this as *mut TestWithHeapInternals,
                    used_memory,
                    allocation_type::kOld,
                    object_size,
                );
                let _page_to_fill_handles = rt::guard(&raw mut page_to_fill_handles);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(vector_Handle_FixedArray::empty(
                            &raw const page_to_fill_handles,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_13, Message);
                            rt::temp!(t_16, string);
                            rt::temp!(t_15, AssertHelper);
                            Message::ctor(t_13.p());
                            let a_14 = t_13.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_15.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                525,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_16.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"page_to_fill_handles.empty()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_16.live()
                                }),
                            );
                            AssertHelper::op_assign(t_15.live(), a_14);
                        }
                        return;
                    }
                }
                let page_to_fill = NormalPage::FromHeapObject(
                    (*vector_Handle_FixedArray::front(&raw mut page_to_fill_handles)).op_deref().base,
                );
                // We need to invoke GC without stack, otherwise no compaction is
                // performed.
                let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, heap);
                let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
                TestWithHeapInternals::SetForceOOM(this as *mut TestWithHeapInternals, true);
                TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
                Heap::EnsureSweepingCompleted(
                    heap,
                    heap_sweeping_forced_finalization_mode::kV8Only,
                    complete_sweeping_reason::kTesting,
                );
                // The following check makes sure that we compacted "some" objects, while
                // leaving others in place.
                let mut in_place: bool = true;
                let mut current = root_array;
                while TaggedArrayBase_FixedArray_Object::get(
                    current.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    0,
                )
                .base
                .op_ne_1_usize(ReadOnlyRoots::new(heap).undefined_value().base.base.base)
                {
                    current = Handle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                        Cast_FixedArray_Object_Tagged(
                            TaggedArrayBase_FixedArray_Object::get(
                                current.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                0,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(IsFixedArray_Tagged_HeapObject(
                                current.op_deref().base,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_17, Message);
                                rt::temp!(t_20, string);
                                rt::temp!(t_19, AssertHelper);
                                Message::ctor(t_17.p());
                                let a_18 = t_17.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_19.p(),
                                    TestPartResult::kFatalFailure,
                                    string_view {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                    },
                                    546,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_20.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsFixedArray(*current)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_20.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_19.live(), a_18);
                            }
                            return;
                        }
                    }
                    if NormalPage::FromHeapObject(current.op_deref().base) != to_be_aborted_page {
                        in_place = false;
                    }
                    let on_aborted_page: bool =
                        NormalPage::FromHeapObject(current.op_deref().base) == to_be_aborted_page;
                    let on_fill_page: bool = NormalPage::FromHeapObject(current.op_deref().base) == page_to_fill;
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                (in_place && on_aborted_page) || (!in_place && on_fill_page),
                            ),
                            expected_result: true,
                        };
                        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_21, Message);
                                rt::temp!(t_24, string);
                                rt::temp!(t_23, AssertHelper);
                                Message::ctor(t_21.p());
                                let a_22 = t_21.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_23.p(),
                                    TestPartResult::kNonFatalFailure,
                                    string_view {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                    },
                                    555,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_24.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"(in_place && on_aborted_page) || (!in_place && on_fill_page)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_24.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_23.live(), a_22);
                            }
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(in_place),
                        expected_result: false,
                    };
                    let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_25, Message);
                            rt::temp!(t_28, string);
                            rt::temp!(t_27, AssertHelper);
                            Message::ctor(t_25.p());
                            let a_26 = t_25.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_27.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                559,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_28.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"in_place".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_28.live()
                                }),
                            );
                            AssertHelper::op_assign(t_27.live(), a_26);
                        }
                    }
                }
                CheckInvariantsOfAbortedPage(to_be_aborted_page);
            }
        }
        Heap::RemoveNearHeapLimitCallback(
            heap,
            MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_TestBody_Lambda::to_fn(
                &raw const reset_oom,
            ),
            0,
        );
    }
}

pub static MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_test_info_() {
    *MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de20);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompactionPartiallyAbortedPageIntraAbortedPointers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                465,
            ),
            unique_ptr_de20::release({
                *t_4.p() = make_unique_a312();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), data, limit, p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        TestWithHeapInternals::SetForceOOM(data as *mut TestWithHeapInternals, false);
        limit
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_vtable {
    pub destroy: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test),
    pub delete: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test),
    pub SetUp: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test),
    pub TearDown: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test),
    pub TestBody: unsafe fn(*mut MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test),
    pub Setup: unsafe fn(
        *mut MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_vtable {
        destroy: MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test::dtor,
        delete: |p0| unsafe {
            MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() || FlagValues::single_generation.to_bool() {
            return;
        }
        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let heap = Isolate::heap(isolate);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(&raw mut manual_gc_scope));
        let objects_per_page: i32 = 10;
        let object_size = GetObjectSize(objects_per_page);
        let reset_oom =
            MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_TestBody_Lambda { _empty: 0 };
        Heap::AddNearHeapLimitCallback(
            heap,
            MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_TestBody_Lambda::to_fn(
                &raw const reset_oom,
            ),
            this as *mut rt::c_void,
        );
        {
            let _scope1 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let root_array = FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
            let mut to_be_aborted_page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
            {
                let _temporary_scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagedSpaceBase::TryExpand(
                            Heap::old_space(heap) as *mut PagedSpaceBase,
                            Heap::main_thread_local_heap(heap),
                            allocation_origin::kRuntime,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                605,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                let mut compaction_page_handles = rt::room!(vector_Handle_FixedArray);
                TestWithHeapInternals::CreatePadding(
                    &raw mut compaction_page_handles,
                    this as *mut TestWithHeapInternals,
                    MemoryChunkLayout::AllocatableMemoryInDataPage() as i32,
                    allocation_type::kOld,
                    object_size,
                );
                let _compaction_page_handles = rt::guard(&raw mut compaction_page_handles);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(vector_Handle_FixedArray::empty(
                            &raw const compaction_page_handles,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, string);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                609,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"compaction_page_handles.empty()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_8.live()
                                }),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperGE_u32_u32(
                        &raw mut gtest_ar,
                        c"compaction_page_handles.front()->length().value()".as_ptr(),
                        c"2u".as_ptr(),
                        SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                            &raw const (*(*vector_Handle_FixedArray::front(&raw mut compaction_page_handles))
                                .op_arrow()
                                .op_arrow())
                            .base
                            .base,
                        )),
                        &2,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_9, Message);
                            rt::temp!(t_11, AssertHelper);
                            Message::ctor(t_9.p());
                            let a_10 = t_9.live() as *const Message;
                            AssertHelper::ctor(
                                t_11.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                611,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_11.live(), a_10);
                        }
                        return;
                    }
                }
                to_be_aborted_page = NormalPage::FromHeapObject(
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles)).op_deref().base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                let mut i: usize = vector_Handle_FixedArray::size(&raw const compaction_page_handles).wrapping_sub(1);
                while i > 0 {
                    TaggedArrayBase_FixedArray_Object::set(
                        (*vector_Handle_FixedArray::op_index(&raw mut compaction_page_handles, i)).op_arrow().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        0,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            (*vector_Handle_FixedArray::op_index(&raw mut compaction_page_handles, i.wrapping_sub(1)))
                                .op_deref()
                                .base
                                .base,
                        ),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                    i = i.wrapping_sub(1);
                }
                TaggedArrayBase_FixedArray_Object::set(
                    root_array.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    0,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        (*vector_Handle_FixedArray::back(&raw mut compaction_page_handles)).op_deref().base.base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                let new_space_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    1,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ));
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(HeapLayout::InYoungGeneration_Tagged_HeapObject(
                            new_space_array.op_deref().base,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_12, Message);
                            rt::temp!(t_15, string);
                            rt::temp!(t_14, AssertHelper);
                            Message::ctor(t_12.p());
                            let a_13 = t_12.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_14.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                622,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_15.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"HeapLayout::InYoungGeneration(*new_space_array)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_15.live()
                                }),
                            );
                            AssertHelper::op_assign(t_14.live(), a_13);
                        }
                    }
                }
                TaggedArrayBase_FixedArray_Object::set(
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles)).op_arrow().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    1,
                    Tagged_Object::new_TaggedImpl_1_usize(new_space_array.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                CheckAllObjectsOnPage(&raw const compaction_page_handles, to_be_aborted_page);
            }
            {
                // Add another page that is filled with {num_objects} objects of size
                // {object_size}.
                let _scope3 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagedSpaceBase::TryExpand(
                            Heap::old_space(heap) as *mut PagedSpaceBase,
                            Heap::main_thread_local_heap(heap),
                            allocation_origin::kRuntime,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_16, Message);
                            rt::temp!(t_19, string);
                            rt::temp!(t_18, AssertHelper);
                            Message::ctor(t_16.p());
                            let a_17 = t_16.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_18.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                632,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(t_19.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_19.live()
                                }),
                            );
                            AssertHelper::op_assign(t_18.live(), a_17);
                        }
                        return;
                    }
                }
                let num_objects: i32 = 2;
                let used_memory: i32 = object_size.wrapping_mul(num_objects);
                let mut page_to_fill_handles = rt::room!(vector_Handle_FixedArray);
                TestWithHeapInternals::CreatePadding(
                    &raw mut page_to_fill_handles,
                    this as *mut TestWithHeapInternals,
                    used_memory,
                    allocation_type::kOld,
                    object_size,
                );
                let _page_to_fill_handles = rt::guard(&raw mut page_to_fill_handles);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(vector_Handle_FixedArray::empty(
                            &raw const page_to_fill_handles,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_20, Message);
                            rt::temp!(t_23, string);
                            rt::temp!(t_22, AssertHelper);
                            Message::ctor(t_20.p());
                            let a_21 = t_20.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_22.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                637,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_23.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"page_to_fill_handles.empty()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_23.live()
                                }),
                            );
                            AssertHelper::op_assign(t_22.live(), a_21);
                        }
                        return;
                    }
                }
                let page_to_fill = NormalPage::FromHeapObject(
                    (*vector_Handle_FixedArray::front(&raw mut page_to_fill_handles)).op_deref().base,
                );
                // We need to invoke GC without stack, otherwise no compaction is
                // performed.
                let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, heap);
                let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
                TestWithHeapInternals::SetForceOOM(this as *mut TestWithHeapInternals, true);
                TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
                Heap::EnsureSweepingCompleted(
                    heap,
                    heap_sweeping_forced_finalization_mode::kV8Only,
                    complete_sweeping_reason::kTesting,
                );
                // The following check makes sure that we compacted "some" objects, while
                // leaving others in place.
                let mut in_place: bool = true;
                let mut current = root_array;
                while TaggedArrayBase_FixedArray_Object::get(
                    current.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    0,
                )
                .base
                .op_ne_1_usize(ReadOnlyRoots::new(heap).undefined_value().base.base.base)
                {
                    current = Handle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                        Cast_FixedArray_Object_Tagged(
                            TaggedArrayBase_FixedArray_Object::get(
                                current.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                0,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                HeapLayout::InYoungGeneration_Tagged_HeapObject(current.op_deref().base),
                            ),
                            expected_result: false,
                        };
                        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_24, Message);
                                rt::temp!(t_27, string);
                                rt::temp!(t_26, AssertHelper);
                                Message::ctor(t_24.p());
                                let a_25 = t_24.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_26.p(),
                                    TestPartResult::kNonFatalFailure,
                                    string_view {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                    },
                                    658,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_27.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"HeapLayout::InYoungGeneration(*current)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_27.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_26.live(), a_25);
                            }
                        }
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(IsFixedArray_Tagged_HeapObject(
                                current.op_deref().base,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_28, Message);
                                rt::temp!(t_31, string);
                                rt::temp!(t_30, AssertHelper);
                                Message::ctor(t_28.p());
                                let a_29 = t_28.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_30.p(),
                                    TestPartResult::kFatalFailure,
                                    string_view {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                    },
                                    659,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_31.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsFixedArray(*current)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_31.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_30.live(), a_29);
                            }
                            return;
                        }
                    }
                    if NormalPage::FromHeapObject(current.op_deref().base) != to_be_aborted_page {
                        in_place = false;
                    }
                    let on_aborted_page: bool =
                        NormalPage::FromHeapObject(current.op_deref().base) == to_be_aborted_page;
                    let on_fill_page: bool = NormalPage::FromHeapObject(current.op_deref().base) == page_to_fill;
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                (in_place && on_aborted_page) || (!in_place && on_fill_page),
                            ),
                            expected_result: true,
                        };
                        let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_32, Message);
                                rt::temp!(t_35, string);
                                rt::temp!(t_34, AssertHelper);
                                Message::ctor(t_32.p());
                                let a_33 = t_32.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_34.p(),
                                    TestPartResult::kNonFatalFailure,
                                    string_view {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                    },
                                    668,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_35.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"(in_place && on_aborted_page) || (!in_place && on_fill_page)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_35.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_34.live(), a_33);
                            }
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(in_place),
                        expected_result: false,
                    };
                    let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_36, Message);
                            rt::temp!(t_39, string);
                            rt::temp!(t_38, AssertHelper);
                            Message::ctor(t_36.p());
                            let a_37 = t_36.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_38.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                672,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_39.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"in_place".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_39.live()
                                }),
                            );
                            AssertHelper::op_assign(t_38.live(), a_37);
                        }
                    }
                }
                CheckInvariantsOfAbortedPage(to_be_aborted_page);
                // Allocate a new object in new space.
                let holder = FactoryBase_Factory::NewFixedArray(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    10,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                );
                // Create a broken address that looks like a tagged pointer to a new space
                // object.
                let mut broken_address: usize =
                    HeapObject::address(&raw const (*holder.op_arrow().op_arrow()).base.base.base)
                        .wrapping_add((2 * kTaggedSize) as usize)
                        .wrapping_add(1);
                // Convert it to a vector to create a string from it.
                let string_to_broken_address =
                    Vector_const_u8::new_u8_ptr(&raw mut broken_address as *const u8, kTaggedSize as usize);
                let mut string = Handle_String_::new();
                loop {
                    // We know that the interesting slot will be on the aborted page and
                    // hence we allocate until we get our string on the aborted page.
                    // We used slot 1 in the fixed size array which corresponds to the
                    // the first word in the string. Since the first object definitely
                    // migrated we can just allocate until we hit the aborted page.
                    string = FactoryBase_Factory::NewStringFromOneByte(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        string_to_broken_address,
                        allocation_type::kOld,
                    )
                    .ToHandleChecked();
                    if NormalPage::FromHeapObject(string.op_deref().base) == to_be_aborted_page {
                        break;
                    }
                }
                // If remembered set entries are not properly filtered/reset for aborted
                // pages we have now a broken address at an object slot in old space and
                // the following scavenge will crash.
                TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
            }
        }
        Heap::RemoveNearHeapLimitCallback(
            heap,
            MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_TestBody_Lambda::to_fn(
                &raw const reset_oom,
            ),
            0,
        );
    }
}

pub static MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_test_info_() {
    *MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f0f);
        string::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompactionPartiallyAbortedPageWithRememberedSetEntries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    567,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                567,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                567,
            ),
            unique_ptr_9f0f::release({
                *t_4.p() = make_unique_8088();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), data, limit, p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        TestWithHeapInternals::SetForceOOM(data as *mut TestWithHeapInternals, false);
        limit
    }
}
