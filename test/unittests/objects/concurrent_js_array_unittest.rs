// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-js-array-unittest.cc

use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local_Value;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{kRelaxedLoad, thread_kind};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::src::copies::lib::__optional::optional::optional_Tagged_Object;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_FixedArrayBase, DirectHandle_JSArray, HandleScope};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::casting::{Cast_FixedArray_FixedArrayBase_Tagged, Cast_JSArray_Object_Handle};
use crate::src::objects::elements_kind::IsSmiOrObjectElementsKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::lookup::ConcurrentLookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_BackgroundThread_901d1, make_unique_c1fb, unique_ptr_cfb3,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Handle_JSArray;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_Tagged_Map_Tagged_ReadOnly_Map;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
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

pub const kNumArrays: i32 = 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub handles_: vector_Handle_JSArray,
    pub ph_: unique_ptr_PersistentHandles,
    pub sema_started_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread_vtable {
    pub destroy: unsafe fn(*mut BackgroundThread),
    pub delete: unsafe fn(*mut BackgroundThread),
    pub Run: unsafe fn(*mut BackgroundThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut BackgroundThread),
    pub Dispatch: unsafe fn(*mut BackgroundThread),
}

pub static BackgroundThread_VTABLE: rt::Const<(rt::VTable<BackgroundThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundThread_vtable {
        destroy: BackgroundThread::dtor,
        delete: |p0| unsafe {
            BackgroundThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: BackgroundThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl BackgroundThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PersistentHandles::dtor(&raw mut (*this).ph_);
        vector_Handle_JSArray::dtor(&raw mut (*this).handles_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        handles: *mut vector_Handle_JSArray,
        mut ph: unique_ptr_PersistentHandles,
        sema_started: *mut Semaphore,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const BackgroundThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).handles_ = vector_Handle_JSArray::new_vector_Handle_JSArray_ref(handles);
        (*this).ph_ = unique_ptr_PersistentHandles::new(&raw mut ph);
        (*this).sema_started_ = sema_started;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::large!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new(&raw mut (*this).ph_),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        let mut scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor(&raw mut scope, local_heap);
        let _scope = rt::guard(&raw mut scope);
        let isolate = Heap::isolate((*this).heap_);
        for i in 0..kNumArrays {
            *vector_Handle_JSArray::op_index(&raw mut (*this).handles_, i as usize) =
                LocalHeap::NewPersistentHandle_JSArray_Handle(
                    local_heap,
                    *vector_Handle_JSArray::op_index(&raw mut (*this).handles_, i as usize),
                );
        }
        Semaphore::Signal((*this).sema_started_);
        // Iterate in the opposite directions as the main thread to make a race at
        // some point more likely.
        for i in 0..kNumArrays {
            let x = DirectHandle_JSArray::new_JSArray(*vector_Handle_JSArray::op_index(
                &raw mut (*this).handles_,
                i as usize,
            ));
            let elements =
                DirectHandle_FixedArrayBase::new_FixedArrayBase(LocalHeap::NewPersistentHandle_FixedArrayBase(
                    local_heap,
                    JSObject::elements_RelaxedLoadTag(
                        x.op_arrow().op_arrow().op_arrow() as *const JSObject,
                        kRelaxedLoad,
                    ),
                ));
            let elements_kind = Map::elements_kind(
                HeapObject::map(&raw const (*x.op_arrow().op_arrow().op_arrow()).base.base.base).op_arrow(),
            );
            // Mirroring the conditions in JSArrayRef::GetOwnCowElement.
            if !IsSmiOrObjectElementsKind(elements_kind) {
                continue;
            }
            if HeapObject::map(elements.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                .base
                .base
                .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map().base.base.base)
            {
                continue;
            }
            let mut result = ConcurrentLookupIterator::TryGetOwnCowElement(
                isolate,
                Cast_FixedArray_FixedArrayBase_Tagged(elements.op_deref(), SourceLocation::CurrentIfDebug()),
                elements_kind,
                Smi::ToInt(JSArray::length_RelaxedLoadTag(x.op_arrow().op_arrow().op_arrow(), kRelaxedLoad).base),
                BackgroundThread_Run_kIndex as usize,
            );
            if result.base.base.base.base.base.has_value() {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsSmi_Tagged_Object(
                            *optional_Tagged_Object::value(&raw mut result),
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
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(),
                                    __size_: 60,
                                },
                                76,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSmi(result.value())".as_ptr(),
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
                let _cmp = CmpEQImpl_i32_i32(Smi::ToInt(*optional_Tagged_Object::value(&raw mut result)), 1);
                rt::check!(_cmp, V8_Fatal, c"Smi::ToInt(result.value()) == 1");
            }
        }
    }
}

// Iterate in the opposite directions as the main thread to make a race at
// some point more likely.
pub const BackgroundThread_Run_kIndex: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentJsArrayTest_ArrayWithCowElements_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentJsArrayTest_ArrayWithCowElements_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentJsArrayTest_ArrayWithCowElements_Test),
    pub delete: unsafe fn(*mut ConcurrentJsArrayTest_ArrayWithCowElements_Test),
    pub SetUp: unsafe fn(*mut ConcurrentJsArrayTest_ArrayWithCowElements_Test),
    pub TearDown: unsafe fn(*mut ConcurrentJsArrayTest_ArrayWithCowElements_Test),
    pub TestBody: unsafe fn(*mut ConcurrentJsArrayTest_ArrayWithCowElements_Test),
    pub Setup:
        unsafe fn(*mut ConcurrentJsArrayTest_ArrayWithCowElements_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentJsArrayTest_ArrayWithCowElements_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentJsArrayTest_ArrayWithCowElements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentJsArrayTest_ArrayWithCowElements_Test_vtable {
        destroy: ConcurrentJsArrayTest_ArrayWithCowElements_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentJsArrayTest_ArrayWithCowElements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentJsArrayTest_ArrayWithCowElements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentJsArrayTest_ArrayWithCowElements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentJsArrayTest_ArrayWithCowElements_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ph = Isolate::NewPersistentHandles(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _ph = rt::guard(&raw mut ph);
        let mut handles = vector_Handle_JSArray::new();
        let _handles = rt::guard(&raw mut handles);
        let mut persistent_handles = vector_Handle_JSArray::new();
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        let _handle_scope =
            rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
        // Create kNumArrays arrays with COW backing stores.
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"function f() { return [0,1,2,3,4]; }\nconst xs = [];\nlet i = 0;\n".as_ptr(),
        );
        for _ in 0..kNumArrays {
            let x = Cast_JSArray_Object_Handle(
                Utils::OpenHandle_Data_ptr(
                    Local_Value::op_deref(&v8_TestWithIsolate::RunJS(
                        this as *mut v8_TestWithIsolate,
                        c"xs[i++] = f();".as_ptr(),
                    )) as *const Data,
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Tagged_Map_Tagged_ReadOnly_Map(
                    &raw mut gtest_ar,
                    c"x->elements()->map()".as_ptr(),
                    c"ReadOnlyRoots(i_isolate()).fixed_cow_array_map()".as_ptr(),
                    &HeapObject::map(
                        JSObject::elements(x.op_arrow().op_arrow() as *const JSObject).op_arrow() as *const HeapObject
                    ),
                    &ReadOnlyRoots::new_Isolate_ptr(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
                        .fixed_cow_array_map(),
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
                            c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(),
                            106,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            vector_Handle_JSArray::__Cr_push_back_Handle_JSArray_ref_e9d62(&raw mut handles, &raw const x);
            vector_Handle_JSArray::__Cr_push_back_Handle_JSArray_ref_677a0(
                &raw mut persistent_handles,
                &mut PersistentHandles::NewHandle_JSArray(ph.op_arrow(), x),
            );
        }
        rt::large!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        // Pass persistent handles to background thread.
        let mut thread: __Cr_unique_ptr_BackgroundThread_901d1 = {
            rt::temp!(t_5, vector_Handle_JSArray);
            let p_4 = rt::operator_new(size_of::<BackgroundThread>()) as *mut BackgroundThread;
            BackgroundThread::ctor(
                p_4,
                Isolate::heap(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                {
                    vector_Handle_JSArray::ctor(t_5.p(), &raw const persistent_handles);
                    t_5.live()
                },
                unique_ptr_PersistentHandles::new(&raw mut ph),
                sema_started,
            );
            __Cr_unique_ptr_BackgroundThread_901d1::new_9bb2(p_4)
        };
        let _thread = rt::guard(&raw mut thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Thread::Start(thread.op_arrow() as *mut Thread)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, string);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        116,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        Semaphore::Wait(sema_started);
        // On the main thread, mutate the arrays, converting to a non-COW backing
        // store.
        let mut i: i32 = kNumArrays - 1;
        while i >= 0 {
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                *(ConcurrentJsArrayTest_ArrayWithCowElements_Test_TestBody_kMutators.p() as *const *const i8)
                    .offset((i % ConcurrentJsArrayTest_ArrayWithCowElements_Test_TestBody_kNumMutators) as isize),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_Tagged_Map_Tagged_ReadOnly_Map(
                    &raw mut gtest_ar,
                    c"handles[i]->elements()->map()".as_ptr(),
                    c"ReadOnlyRoots(i_isolate()).fixed_cow_array_map()".as_ptr(),
                    &HeapObject::map(
                        JSObject::elements(
                            (*vector_Handle_JSArray::op_index(&raw mut handles, i as usize)).op_arrow().op_arrow()
                                as *const JSObject,
                        )
                        .op_arrow() as *const HeapObject,
                    ),
                    &ReadOnlyRoots::new_Isolate_ptr(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
                        .fixed_cow_array_map(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(),
                            132,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            i = i.wrapping_sub(1);
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentJsArrayTest_ArrayWithCowElements_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentJsArrayTest_ArrayWithCowElements_Test_test_info_() {
    *ConcurrentJsArrayTest_ArrayWithCowElements_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cfb3);
        string::ctor_0(t_1.p(), c"ConcurrentJsArrayTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayWithCowElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_cfb3::release({
                *t_4.p() = make_unique_c1fb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentJsArrayTest_ArrayWithCowElements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

// On the main thread, mutate the arrays, converting to a non-COW backing
// store.
pub static ConcurrentJsArrayTest_ArrayWithCowElements_Test_TestBody_kMutators: rt::Const<[*const i8; 9]> =
    rt::Const::new([
        c"xs[--i].length--;".as_ptr(),
        c"xs[--i].length++;".as_ptr(),
        c"xs[--i].length = 0;".as_ptr(),
        c"xs[--i][1] = 42;".as_ptr(),
        c"delete xs[--i][1];".as_ptr(),
        c"xs[--i].push(42);".as_ptr(),
        c"xs[--i].pop();".as_ptr(),
        c"xs[--i][1] = 1.5;".as_ptr(),
        c"xs[--i][1] = {};".as_ptr(),
    ]);

pub const ConcurrentJsArrayTest_ArrayWithCowElements_Test_TestBody_kNumMutators: i32 = size_of::<[i8; 9]>() as i32;
