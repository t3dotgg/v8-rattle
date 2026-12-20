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
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{v8_Just_T_148_b0ff5, v8_Nothing_135_f3b17};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_07d4_507d4, __Cr_unique_ptr_9695_99695, make_unique_T_712, unique_ptr_0e91, unique_ptr_17bd,
    unique_ptr_1e53, unique_ptr_4725, unique_ptr_9f0f, unique_ptr_Allocator, unique_ptr_aee8, unique_ptr_bc10,
    unique_ptr_de20, unique_ptr_ee4e,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_Handle_FixedArray;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag};
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::{
    AllocationHint, NEW_SPACE, OLD_SPACE, allocation_type, garbage_collection_reason, garbage_collector,
    kMaxRegularHeapObjectSize, kTaggedSize, new_js_object_type, store_origin,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::allocation_result::{AllocationResult, allocation_origin};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{
    DisableConservativeStackScanningScopeForTesting, Heap, complete_sweeping_reason, gc_flag,
    heap_sweeping_forced_finalization_mode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::live_object_range::{LiveObjectRange, LiveObjectRange_iterator};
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
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, IsFixedArray_Tagged_HeapObject, IsFreeSpaceOrFiller, IsJSFunction, IsJSObject,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_u32_u32, CmpHelperGE_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithHeapInternalsAndContext, GetTypeId_TestWithPlatformAndHeapInternals,
};
use crate::test_::unittests::heap::heap_utils::{
    FixedArrayLenFromSize, HeapInternalsBase, ManualEvacuationCandidatesSelectionScope, ManualGCScope,
    TestWithHeapInternals, TestWithPlatformAndHeapInternals,
};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_3c793,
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
pub struct MarkCompactTest_Promotion_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_Promotion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let heap = Isolate::heap(isolate);
        TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
        let array_length = FixedArrayLenFromSize(kMaxRegularHeapObjectSize);
        let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                array_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        // Array should be in the new space.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                    heap,
                    array.internal_op_deref_const_6bcd5().base,
                    NEW_SPACE,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        49,
                        <basic_string<i8>>::to_string_view({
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
                assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                    heap,
                    array.internal_op_deref_const_6bcd5().base,
                    OLD_SPACE,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc10);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Promotion".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 35);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 35), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 35), unique_ptr_bc10::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_Promotion_Test>>(TestFactoryImpl::<MarkCompactTest_Promotion_Test>::internal_new_303b5());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_Promotion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_MarkCompactCollector_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_MarkCompactCollector_Test_VTABLE.0.0.slots as *const rt::Table;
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
        rt::local!(no_incremental_marking, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_incremental_marking,
            &raw mut (*v8_flags.p()).incremental_marking,
            false,
        );
        let _no_incremental_marking = rt::guard(no_incremental_marking);
        rt::local!(no_retain_maps, FlagScope<i32>);
        FlagScope::<i32>::ctor(no_retain_maps, &raw mut (*v8_flags.p()).retain_maps_for_n_gc, 0);
        let _no_retain_maps = rt::guard(no_retain_maps);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        let factory = Isolate::factory(isolate);
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            Context::global_object(Isolate::context(isolate).op_arrow()),
            isolate,
        );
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
            let func_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"theFunction".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
            ));
            let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
                factory, func_name,
            ));
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSGlobalObject>(global),
                DirectHandle::<Name>::new_T_669::<String_>(func_name),
                DirectHandle::<Object>::new_T_669::<JSFunction>(function),
                store_origin::kMaybeKeyed,
                v8_Nothing_135_f3b17(),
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
            let func_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"theFunction".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Maybe_bool_Maybe_bool(
                    &raw mut gtest_ar,
                    c"Just(true)".as_ptr(),
                    c"JSReceiver::HasOwnProperty(isolate, global, func_name)".as_ptr(),
                    &v8_Just_T_148_b0ff5::<bool>(true),
                    &JSReceiver::HasOwnProperty_DirectHandle_Name(
                        isolate,
                        DirectHandle::<JSReceiver>::new_T_669::<JSGlobalObject>(global),
                        DirectHandle::<Name>::new_T_669::<String_>(func_name),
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
            let func_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                Object::GetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSGlobalObject>(global),
                    DirectHandle::<Name>::new_T_669::<String_>(func_name),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsJSFunction(
                        func_value.internal_op_deref_const_1a7e3(),
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            113,
                            <basic_string<i8>>::to_string_view({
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
            let function = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
                func_value,
                SourceLocation::CurrentIfDebug(),
            );
            let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                factory,
                function,
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            let obj_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"theObject".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ));
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSGlobalObject>(global),
                DirectHandle::<Name>::new_T_669::<String_>(obj_name),
                DirectHandle::<Object>::new_T_669::<JSObject>(obj),
                store_origin::kMaybeKeyed,
                v8_Nothing_135_f3b17(),
            )
            .Check();
            let prop_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"theSlot".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ));
            let twenty_three = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(23), isolate);
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(obj),
                DirectHandle::<Name>::new_T_669::<String_>(prop_name),
                DirectHandle::<Object>::new_T_669::<Smi>(twenty_three),
                store_origin::kMaybeKeyed,
                v8_Nothing_135_f3b17(),
            )
            .Check();
        }
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        {
            let _scope_3 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let obj_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"theObject".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Maybe_bool_Maybe_bool(
                    &raw mut gtest_ar,
                    c"Just(true)".as_ptr(),
                    c"JSReceiver::HasOwnProperty(isolate, global, obj_name)".as_ptr(),
                    &v8_Just_T_148_b0ff5::<bool>(true),
                    &JSReceiver::HasOwnProperty_DirectHandle_Name(
                        isolate,
                        DirectHandle::<JSReceiver>::new_T_669::<JSGlobalObject>(global),
                        DirectHandle::<Name>::new_T_669::<String_>(obj_name),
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
            let object = DirectHandle::<Object>::internal_new_T_674_f08ef(
                Object::GetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSGlobalObject>(global),
                    DirectHandle::<Name>::new_T_669::<String_>(obj_name),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsJSObject(object.internal_op_deref_const_1a7e3())),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, basic_string<i8>);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            133,
                            <basic_string<i8>>::to_string_view({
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
            let prop_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"theSlot".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Tagged_Object_Tagged_Smi(
                    &raw mut gtest_ar,
                    c"*Object::GetProperty(isolate, Cast<JSObject>(object), prop_name) .ToHandleChecked()".as_ptr(),
                    c"Smi::FromInt(23)".as_ptr(),
                    &Object::GetProperty_Isolate_ptr(
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<JSObject>(internal_Cast_T_SourceLocation_520_cef79::<
                            Object,
                            JSObject,
                        >(
                            object, SourceLocation::CurrentIfDebug()
                        )),
                        DirectHandle::<Name>::new_T_669::<String_>(prop_name),
                    )
                    .ToHandleChecked()
                    .internal_op_deref_const_2e33d(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9695_99695);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"MarkCompactCollector".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 55);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 55), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 55), __Cr_unique_ptr_9695_99695::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_MarkCompactCollector_Test>>(TestFactoryImpl::<MarkCompactTest_MarkCompactCollector_Test>::internal_new_b9cb2());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_MarkCompactCollector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_DoNotEvacuatePinnedPages_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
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
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        rt::local!(compact_on_every_full_gc, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            compact_on_every_full_gc,
            &raw mut (*v8_flags.p()).compact_on_every_full_gc,
            true,
        );
        let _compact_on_every_full_gc = rt::guard(compact_on_every_full_gc);
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
        let _no_stack_scanning = rt::guard(no_stack_scanning);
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
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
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
        let chunk = MemoryChunk::FromHeapObject::<FixedArray>(
            (*vector_Handle_FixedArray::front(&raw mut handles)).internal_op_deref_const_a21ff(),
        );
        let page = MutablePage::FromHeapObject(
            isolate,
            (*vector_Handle_FixedArray::front(&raw mut handles)).internal_op_deref_const_a21ff().base,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                    heap,
                    (*vector_Handle_FixedArray::front(&raw mut handles)).internal_op_deref_const_a21ff().base,
                    OLD_SPACE,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        166,
                        <basic_string<i8>>::to_string_view({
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
        while !__Cr_op_eq_T_T_bc68b::<Handle<FixedArray>>(begin_1, end_1) {
            let object = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(*begin_1.op_deref());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<MemoryChunk>(
                    &raw mut gtest_ar,
                    c"chunk".as_ptr(),
                    c"MemoryChunk::FromHeapObject(*object)".as_ptr(),
                    &raw const chunk,
                    &MemoryChunk::FromHeapObject::<FixedArray>(object.internal_op_deref_const_6bcd5()),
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
            __wrap_iter::<*mut Handle<FixedArray>>::__Cr_op_inc_0be8d(&raw mut begin_1);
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
        while !__Cr_op_eq_T_T_bc68b::<Handle<FixedArray>>(begin_2, end_2) {
            let object = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(*begin_2.op_deref());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_3c793::<MemoryChunk>(
                    &raw mut gtest_ar,
                    c"chunk".as_ptr(),
                    c"MemoryChunk::FromHeapObject(*object)".as_ptr(),
                    &raw const chunk,
                    &MemoryChunk::FromHeapObject::<FixedArray>(object.internal_op_deref_const_6bcd5()),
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
            __wrap_iter::<*mut Handle<FixedArray>>::__Cr_op_inc_0be8d(&raw mut begin_2);
        }
    }
}

pub static MarkCompactTest_DoNotEvacuatePinnedPages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_DoNotEvacuatePinnedPages_Test_test_info_() {
    *MarkCompactTest_DoNotEvacuatePinnedPages_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e53);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"DoNotEvacuatePinnedPages".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 141);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 141), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 141), unique_ptr_1e53::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_DoNotEvacuatePinnedPages_Test>>(TestFactoryImpl::<MarkCompactTest_DoNotEvacuatePinnedPages_Test>::internal_new_b5c9f());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_DoNotEvacuatePinnedPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_Regress5829_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_Regress5829_Test_VTABLE.0.0.slots as *const rt::Table;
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
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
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
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        203,
                        <basic_string<i8>>::to_string_view({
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
                <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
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
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        209,
                        <basic_string<i8>>::to_string_view({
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
        let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let old_end =
            HeapObject::address(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .wrapping_add(HeapObject::Size(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                ) as usize);
        // Right trim the array without clearing the mark bits.
        FixedArrayBase::set_length(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut FixedArrayBase,
            9,
        );
        Heap::CreateFillerObjectAt(
            heap,
            old_end.wrapping_sub(kTaggedSize as usize),
            kTaggedSize,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        Heap::FreeMainThreadLinearAllocationAreas(heap);
        let page = NormalPage::FromAddress(HeapObject::address(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
        ));
        let mut range_1 = LiveObjectRange::<0>::new(page);
        let mut begin_1 = LiveObjectRange::<0>::internal_begin_129a0(&raw mut range_1);
        let end_1 = LiveObjectRange::<0>::end(&raw mut range_1);
        while LiveObjectRange_iterator::<0>::op_ne(&raw const begin_1, end_1) {
            let object_and_size = LiveObjectRange_iterator::<0>::op_deref(&raw mut begin_1);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsFreeSpaceOrFiller(object_and_size.first)),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, basic_string<i8>);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            220,
                            <basic_string<i8>>::to_string_view({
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
            LiveObjectRange_iterator::<0>::internal_op_inc_a3102(&raw mut begin_1);
        }
    }
}

pub static MarkCompactTest_Regress5829_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkCompactTest_Regress5829_Test_test_info_() {
    *MarkCompactTest_Regress5829_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17bd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Regress5829".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 191);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 191), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 191), unique_ptr_17bd::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_Regress5829_Test>>(TestFactoryImpl::<MarkCompactTest_Regress5829_Test>::internal_new_3929f());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_Regress5829_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_IncrementalMarkingUsingTasks_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_IncrementalMarkingUsingTasks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        rt::local!(scope_stress_concurrent_allocation0, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            scope_stress_concurrent_allocation0,
            &raw mut (*v8_flags.p()).stress_concurrent_allocation,
            false,
        );
        let _scope_stress_concurrent_allocation0 = rt::guard(scope_stress_concurrent_allocation0);
        rt::local!(scope_stress_incremental_marking1, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            scope_stress_incremental_marking1,
            &raw mut (*v8_flags.p()).stress_incremental_marking,
            false,
        );
        let _scope_stress_incremental_marking1 = rt::guard(scope_stress_incremental_marking1);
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
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        234,
                        <basic_string<i8>>::to_string_view({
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
            <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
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
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        238,
                        <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_12, basic_string<i8>);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            241,
                            <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aee8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"IncrementalMarkingUsingTasks".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 224);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 224), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 224), unique_ptr_aee8::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_IncrementalMarkingUsingTasks_Test>>(TestFactoryImpl::<MarkCompactTest_IncrementalMarkingUsingTasks_Test>::internal_new_df350());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_IncrementalMarkingUsingTasks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTest_ConcurrentMarkingMarkedBytes_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_ConcurrentMarkingMarkedBytes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() || !(*v8_flags.p()).concurrent_marking.to_bool() {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        let _sc = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        let root = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1000000,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        if !IncrementalMarking::IsStopped(Heap::incremental_marking(heap)) {
            return;
        }
        // Store array in Global such that it is part of the root set when
        // starting incremental marking.
        let _global_root = rt::scoped(Global::<Value>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_DirectHandle_Object(internal_Cast_T_SourceLocation_520_cef79::<FixedArray, Object>(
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
                &(HeapObject::Size(root.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    as usize),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e91);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"ConcurrentMarkingMarkedBytes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 246);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 246), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 246), unique_ptr_0e91::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_ConcurrentMarkingMarkedBytes_Test>>(TestFactoryImpl::<MarkCompactTest_ConcurrentMarkingMarkedBytes_Test>::internal_new_b6509());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_ConcurrentMarkingMarkedBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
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
        let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        let _allocator = rt::guard(&raw mut allocator);
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = allocator.get();
        let isolate = crate::include::v8_isolate::Isolate::New(create_params);
        {
            let i_isolate = isolate as *mut Isolate;
            let factory = Isolate::factory(i_isolate);
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            crate::include::v8_context::Context::Enter(Local::<crate::include::v8_context::Context>::op_arrow(
                &crate::include::v8_context::Context::New(
                    isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee4e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentMarkingStoppedOnTeardown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    269,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatformAndHeapInternals(),
            SuiteApiResolver::<TestWithPlatformAndHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                269,
            ),
            SuiteApiResolver::<TestWithPlatformAndHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                269,
            ),
            unique_ptr_ee4e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test>,
                >(TestFactoryImpl::<
                    MarkCompactPlatformTest_ConcurrentMarkingStoppedOnTeardown_Test,
                >::internal_new_d6e70());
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
    // Check invariants:
    // 1) Markbits are cleared
    // 2) The page is not marked as evacuation candidate anymore
    // 3) The page is not marked as aborted compaction anymore.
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
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    306,
                    <basic_string<i8>>::to_string_view({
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
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    307,
                    <basic_string<i8>>::to_string_view({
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
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    308,
                    <basic_string<i8>>::to_string_view({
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
    while !__Cr_op_eq_T_T_1f82b::<Handle<FixedArray>>(begin_1, end_1) {
        let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(*begin_1.op_deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<NormalPage>(
                &raw mut gtest_ar,
                c"NormalPage::FromHeapObject(*fixed_array)".as_ptr(),
                c"page".as_ptr(),
                &NormalPage::FromHeapObject(fixed_array.internal_op_deref_const_6bcd5().base),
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
        __wrap_iter::<*const Handle<FixedArray>>::__Cr_op_inc_9f5ff(&raw mut begin_1);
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
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_CompactionFullAbortedPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and the whole page
        // is aborted.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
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
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                354,
                                <basic_string<i8>>::to_string_view({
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
                            rt::temp!(t_8, basic_string<i8>);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                358,
                                <basic_string<i8>>::to_string_view({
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
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles))
                        .internal_op_deref_const_a21ff()
                        .base,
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
                while !__Cr_op_eq_T_T_bc68b::<Handle<FixedArray>>(begin_1, end_1) {
                    let object = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(*begin_1.op_deref());
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<NormalPage>(
                            &raw mut gtest_ar,
                            c"to_be_aborted_page".as_ptr(),
                            c"NormalPage::FromHeapObject(*object)".as_ptr(),
                            &raw const to_be_aborted_page,
                            &NormalPage::FromHeapObject(object.internal_op_deref_const_6bcd5().base),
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
                    __wrap_iter::<*mut Handle<FixedArray>>::__Cr_op_inc_0be8d(&raw mut begin_1);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_07d4_507d4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CompactionFullAbortedPage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 329);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 329), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 329), __Cr_unique_ptr_07d4_507d4::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_CompactionFullAbortedPage_Test>>(TestFactoryImpl::<MarkCompactTest_CompactionFullAbortedPage_Test>::internal_new_69759());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_CompactionFullAbortedPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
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
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_CompactionPartiallyAbortedPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and parts of the
        // page have already been migrated to a new one.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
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
                // Fill another page with objects of size {object_size} (last one is
                // properly adjusted).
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
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                412,
                                <basic_string<i8>>::to_string_view({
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
                            rt::temp!(t_8, basic_string<i8>);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                416,
                                <basic_string<i8>>::to_string_view({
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
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles))
                        .internal_op_deref_const_a21ff()
                        .base,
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
                                rt::temp!(t_12, basic_string<i8>);
                                rt::temp!(t_11, AssertHelper);
                                Message::ctor(t_9.p());
                                let a_10 = t_9.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_11.p(),
                                    TestPartResult::kFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                        _of: std::marker::PhantomData,
                                    },
                                    427,
                                    <basic_string<i8>>::to_string_view({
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
                                rt::temp!(t_16, basic_string<i8>);
                                rt::temp!(t_15, AssertHelper);
                                Message::ctor(t_13.p());
                                let a_14 = t_13.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_15.p(),
                                    TestPartResult::kFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                        _of: std::marker::PhantomData,
                                    },
                                    431,
                                    <basic_string<i8>>::to_string_view({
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
                        (*vector_Handle_FixedArray::front(&raw mut page_to_fill_handles))
                            .internal_op_arrow_const_e867b()
                            .op_arrow() as *const HeapObject,
                    ));
                    TestWithHeapInternals::SetForceOOM(this as *mut TestWithHeapInternals, true);
                    TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
                    Heap::EnsureSweepingCompleted(
                        heap,
                        heap_sweeping_forced_finalization_mode::kV8Only,
                        complete_sweeping_reason::kTesting,
                    );
                    let mut migration_aborted = false;
                    let mut begin_1 = vector_Handle_FixedArray::begin(&raw mut compaction_page_handles);
                    let end_1 = vector_Handle_FixedArray::end(&raw mut compaction_page_handles);
                    while !__Cr_op_eq_T_T_bc68b::<Handle<FixedArray>>(begin_1, end_1) {
                        let object = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(*begin_1.op_deref());
                        // Once compaction has been aborted, all following objects still have
                        // to be on the initial page.
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(
                                    !migration_aborted
                                        || NormalPage::FromHeapObject(object.internal_op_deref_const_6bcd5().base)
                                            == to_be_aborted_page,
                                ),
                                expected_result: true,
                            };
                            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_20, basic_string<i8>);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                            __size_: 50,
                                            _of: std::marker::PhantomData,
                                        },
                                        447,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"!migration_aborted || (NormalPage::FromHeapObject(*object) == to_be_aborted_page)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                            t_20.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
                                }
                            }
                        }
                        if NormalPage::FromHeapObject(object.internal_op_deref_const_6bcd5().base) == to_be_aborted_page
                        {
                            // This object has not been migrated.
                            migration_aborted = true;
                        } else {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<NormalPage>(
                                    &raw mut gtest_ar,
                                    c"NormalPage::FromHeapObject(*object)".as_ptr(),
                                    c"page_to_fill".as_ptr(),
                                    &NormalPage::FromHeapObject(object.internal_op_deref_const_6bcd5().base),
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
                        __wrap_iter::<*mut Handle<FixedArray>>::__Cr_op_inc_0be8d(&raw mut begin_1);
                    }
                    // Check that we actually created a scenario with a partially aborted
                    // page.
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(migration_aborted),
                            expected_result: true,
                        };
                        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_24, Message);
                                rt::temp!(t_27, basic_string<i8>);
                                rt::temp!(t_26, AssertHelper);
                                Message::ctor(t_24.p());
                                let a_25 = t_24.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_26.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                        _of: std::marker::PhantomData,
                                    },
                                    457,
                                    <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4725);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CompactionPartiallyAbortedPage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 381);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 381), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 381), unique_ptr_4725::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_CompactionPartiallyAbortedPage_Test>>(TestFactoryImpl::<MarkCompactTest_CompactionPartiallyAbortedPage_Test>::internal_new_e0a02());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_CompactionPartiallyAbortedPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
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
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and parts of the
        // page have already been migrated to a new one. Objects on the aborted page
        // are linked together. This test makes sure that intra-aborted page pointers
        // get properly updated.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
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
            let root_array = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
            let to_be_aborted_page: *mut NormalPage;
            {
                let _temporary_scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                // Fill a fresh page with objects of size {object_size} (last one is
                // properly adjusted).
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
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                501,
                                <basic_string<i8>>::to_string_view({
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
                            rt::temp!(t_8, basic_string<i8>);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                505,
                                <basic_string<i8>>::to_string_view({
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
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles))
                        .internal_op_deref_const_a21ff()
                        .base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                let mut i = vector_Handle_FixedArray::size(&raw const compaction_page_handles).wrapping_sub(1);
                while i > 0 {
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        (*vector_Handle_FixedArray::op_index(&raw mut compaction_page_handles, i))
                            .internal_op_arrow_const_e867b()
                            .op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        0,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            (*vector_Handle_FixedArray::op_index(&raw mut compaction_page_handles, i.wrapping_sub(1)))
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                        ),
                        kDefaultMode,
                    );
                    i = i.wrapping_sub(1);
                }
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    root_array.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    0,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        (*vector_Handle_FixedArray::back(&raw mut compaction_page_handles))
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    kDefaultMode,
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
                            rt::temp!(t_12, basic_string<i8>);
                            rt::temp!(t_11, AssertHelper);
                            Message::ctor(t_9.p());
                            let a_10 = t_9.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_11.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                520,
                                <basic_string<i8>>::to_string_view({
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
                let used_memory = object_size.wrapping_mul(num_objects);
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
                            rt::temp!(t_16, basic_string<i8>);
                            rt::temp!(t_15, AssertHelper);
                            Message::ctor(t_13.p());
                            let a_14 = t_13.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_15.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                525,
                                <basic_string<i8>>::to_string_view({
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
                    (*vector_Handle_FixedArray::front(&raw mut page_to_fill_handles))
                        .internal_op_deref_const_a21ff()
                        .base,
                );
                // We need to invoke GC without stack, otherwise no compaction is
                // performed.
                rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
                let _no_stack_scanning = rt::guard(no_stack_scanning);
                TestWithHeapInternals::SetForceOOM(this as *mut TestWithHeapInternals, true);
                TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
                Heap::EnsureSweepingCompleted(
                    heap,
                    heap_sweeping_forced_finalization_mode::kV8Only,
                    complete_sweeping_reason::kTesting,
                );
                // The following check makes sure that we compacted "some" objects, while
                // leaving others in place.
                let mut in_place = true;
                let mut current = root_array;
                while <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    current.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    0,
                )
                .base
                .op_ne::<1>(ReadOnlyRoots::new(heap).undefined_value().base.base.base)
                {
                    current = Handle::<FixedArray>::internal_new_T_Isolate_ptr_8d6f3(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                                current.internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase<FixedArray, Object>,
                                0,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(IsFixedArray_Tagged_HeapObject(
                                current.internal_op_deref_const_a21ff().base,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_17, Message);
                                rt::temp!(t_20, basic_string<i8>);
                                rt::temp!(t_19, AssertHelper);
                                Message::ctor(t_17.p());
                                let a_18 = t_17.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_19.p(),
                                    TestPartResult::kFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                        _of: std::marker::PhantomData,
                                    },
                                    546,
                                    <basic_string<i8>>::to_string_view({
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
                    if NormalPage::FromHeapObject(current.internal_op_deref_const_a21ff().base) != to_be_aborted_page {
                        in_place = false;
                    }
                    let on_aborted_page =
                        NormalPage::FromHeapObject(current.internal_op_deref_const_a21ff().base) == to_be_aborted_page;
                    let on_fill_page =
                        NormalPage::FromHeapObject(current.internal_op_deref_const_a21ff().base) == page_to_fill;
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
                                rt::temp!(t_24, basic_string<i8>);
                                rt::temp!(t_23, AssertHelper);
                                Message::ctor(t_21.p());
                                let a_22 = t_21.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_23.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                        _of: std::marker::PhantomData,
                                    },
                                    555,
                                    <basic_string<i8>>::to_string_view({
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
                // Check that we at least migrated one object, as otherwise the test would
                // not trigger.
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(in_place),
                        expected_result: false,
                    };
                    let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_25, Message);
                            rt::temp!(t_28, basic_string<i8>);
                            rt::temp!(t_27, AssertHelper);
                            Message::ctor(t_25.p());
                            let a_26 = t_25.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_27.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                559,
                                <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de20);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CompactionPartiallyAbortedPageIntraAbortedPointers".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 465);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 465), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 465), unique_ptr_de20::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test>>(TestFactoryImpl::<MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test>::internal_new_d68bc());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_CompactionPartiallyAbortedPageIntraAbortedPointers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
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
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() || FlagValues::single_generation.to_bool() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and parts of the
        // page have already been migrated to a new one. Objects on the aborted page
        // are linked together and the very first object on the aborted page points
        // into new space. The test verifies that the remembered set entries are
        // properly cleared and rebuilt after aborting a page. Failing to do so can
        // result in other objects being allocated in the free space where their
        // payload looks like a valid new space pointer.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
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
            let root_array = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
            let to_be_aborted_page: *mut NormalPage;
            {
                let _temporary_scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                // Fill another page with objects of size {object_size} (last one is
                // properly adjusted).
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
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                605,
                                <basic_string<i8>>::to_string_view({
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
                            rt::temp!(t_8, basic_string<i8>);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                609,
                                <basic_string<i8>>::to_string_view({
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
                // Sanity check that we have enough space for linking up arrays.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperGE_u32_u32(
                        &raw mut gtest_ar,
                        c"compaction_page_handles.front()->length().value()".as_ptr(),
                        c"2u".as_ptr(),
                        StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                            (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles))
                                .internal_op_arrow_const_e867b()
                                .op_arrow() as *const FixedArrayBase,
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
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles))
                        .internal_op_deref_const_a21ff()
                        .base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                let mut i = vector_Handle_FixedArray::size(&raw const compaction_page_handles).wrapping_sub(1);
                while i > 0 {
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        (*vector_Handle_FixedArray::op_index(&raw mut compaction_page_handles, i))
                            .internal_op_arrow_const_e867b()
                            .op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        0,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            (*vector_Handle_FixedArray::op_index(&raw mut compaction_page_handles, i.wrapping_sub(1)))
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                        ),
                        kDefaultMode,
                    );
                    i = i.wrapping_sub(1);
                }
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    root_array.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    0,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        (*vector_Handle_FixedArray::back(&raw mut compaction_page_handles))
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    kDefaultMode,
                );
                let new_space_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        1,
                        allocation_type::kYoung,
                        AllocationHint::new(),
                    ),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(HeapLayout::InYoungGeneration_Tagged_HeapObject(
                            new_space_array.internal_op_deref_const_6bcd5().base,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_12, Message);
                            rt::temp!(t_15, basic_string<i8>);
                            rt::temp!(t_14, AssertHelper);
                            Message::ctor(t_12.p());
                            let a_13 = t_12.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_14.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                622,
                                <basic_string<i8>>::to_string_view({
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
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    (*vector_Handle_FixedArray::front(&raw mut compaction_page_handles))
                        .internal_op_arrow_const_e867b()
                        .op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    1,
                    Tagged_Object::new_TaggedImpl_1_usize(new_space_array.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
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
                            rt::temp!(t_19, basic_string<i8>);
                            rt::temp!(t_18, AssertHelper);
                            Message::ctor(t_16.p());
                            let a_17 = t_16.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_18.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                632,
                                <basic_string<i8>>::to_string_view({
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
                let used_memory = object_size.wrapping_mul(num_objects);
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
                            rt::temp!(t_23, basic_string<i8>);
                            rt::temp!(t_22, AssertHelper);
                            Message::ctor(t_20.p());
                            let a_21 = t_20.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_22.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                637,
                                <basic_string<i8>>::to_string_view({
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
                    (*vector_Handle_FixedArray::front(&raw mut page_to_fill_handles))
                        .internal_op_deref_const_a21ff()
                        .base,
                );
                // We need to invoke GC without stack, otherwise no compaction is
                // performed.
                rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
                let _no_stack_scanning = rt::guard(no_stack_scanning);
                TestWithHeapInternals::SetForceOOM(this as *mut TestWithHeapInternals, true);
                TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
                Heap::EnsureSweepingCompleted(
                    heap,
                    heap_sweeping_forced_finalization_mode::kV8Only,
                    complete_sweeping_reason::kTesting,
                );
                // The following check makes sure that we compacted "some" objects, while
                // leaving others in place.
                let mut in_place = true;
                let mut current = root_array;
                while <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    current.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    0,
                )
                .base
                .op_ne::<1>(ReadOnlyRoots::new(heap).undefined_value().base.base.base)
                {
                    current = Handle::<FixedArray>::internal_new_T_Isolate_ptr_8d6f3(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                                current.internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase<FixedArray, Object>,
                                0,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                HeapLayout::InYoungGeneration_Tagged_HeapObject(
                                    current.internal_op_deref_const_a21ff().base,
                                ),
                            ),
                            expected_result: false,
                        };
                        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_24, Message);
                                rt::temp!(t_27, basic_string<i8>);
                                rt::temp!(t_26, AssertHelper);
                                Message::ctor(t_24.p());
                                let a_25 = t_24.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_26.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                        _of: std::marker::PhantomData,
                                    },
                                    658,
                                    <basic_string<i8>>::to_string_view({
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
                                current.internal_op_deref_const_a21ff().base,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_28, Message);
                                rt::temp!(t_31, basic_string<i8>);
                                rt::temp!(t_30, AssertHelper);
                                Message::ctor(t_28.p());
                                let a_29 = t_28.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_30.p(),
                                    TestPartResult::kFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                        _of: std::marker::PhantomData,
                                    },
                                    659,
                                    <basic_string<i8>>::to_string_view({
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
                    if NormalPage::FromHeapObject(current.internal_op_deref_const_a21ff().base) != to_be_aborted_page {
                        in_place = false;
                    }
                    let on_aborted_page =
                        NormalPage::FromHeapObject(current.internal_op_deref_const_a21ff().base) == to_be_aborted_page;
                    let on_fill_page =
                        NormalPage::FromHeapObject(current.internal_op_deref_const_a21ff().base) == page_to_fill;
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
                                rt::temp!(t_35, basic_string<i8>);
                                rt::temp!(t_34, AssertHelper);
                                Message::ctor(t_32.p());
                                let a_33 = t_32.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_34.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                        __size_: 50,
                                        _of: std::marker::PhantomData,
                                    },
                                    668,
                                    <basic_string<i8>>::to_string_view({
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
                // Check that we at least migrated one object, as otherwise the test would
                // not trigger.
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(in_place),
                        expected_result: false,
                    };
                    let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_36, Message);
                            rt::temp!(t_39, basic_string<i8>);
                            rt::temp!(t_38, AssertHelper);
                            Message::ctor(t_36.p());
                            let a_37 = t_36.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_38.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    __size_: 50,
                                    _of: std::marker::PhantomData,
                                },
                                672,
                                <basic_string<i8>>::to_string_view({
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
                let holder = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    10,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                );
                // Create a broken address that looks like a tagged pointer to a new space
                // object.
                let mut broken_address =
                    HeapObject::address(holder.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .wrapping_add((2 * kTaggedSize) as usize)
                        .wrapping_add(1);
                // Convert it to a vector to create a string from it.
                let string_to_broken_address =
                    base_Vector_d161b::<u8>::new_T_usize(&raw mut broken_address as *const u8, kTaggedSize as usize);
                let mut string = Handle::<String_>::new();
                loop {
                    // We know that the interesting slot will be on the aborted page and
                    // hence we allocate until we get our string on the aborted page.
                    // We used slot 1 in the fixed size array which corresponds to the
                    // the first word in the string. Since the first object definitely
                    // migrated we can just allocate until we hit the aborted page.
                    string =
                        FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            string_to_broken_address,
                            allocation_type::kOld,
                        )
                        .ToHandleChecked();
                    if NormalPage::FromHeapObject(string.internal_op_deref_const_a21ff().base) == to_be_aborted_page {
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f0f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CompactionPartiallyAbortedPageWithRememberedSetEntries".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 567);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 567), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 567), unique_ptr_9f0f::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test>>(TestFactoryImpl::<MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test>::internal_new_fe59b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MarkCompactTest_CompactionPartiallyAbortedPageWithRememberedSetEntries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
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
