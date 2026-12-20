// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-descriptor-array-unittest.cc

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_ConcurrentSearchThread_5e1dc, make_unique_T_712, unique_ptr_8c83, unique_ptr_PersistentHandles,
    unique_ptr_aaa7,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_Handle_JSObject;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{allocation_type, kAcquireLoad, new_js_object_type, thread_kind};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::kHandleBlockSize;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::{IsUniqueName, Name};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String_};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGT_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub const kNumHandles: i32 = kHandleBlockSize * 2 + kHandleBlockSize / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub handles_: vector_Handle_JSObject,
    pub ph_: unique_ptr_PersistentHandles,
    pub name_: Handle<Name>,
    pub sema_started_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSearchThread),
    pub delete: unsafe fn(*mut ConcurrentSearchThread),
    pub Run: unsafe fn(*mut ConcurrentSearchThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentSearchThread),
    pub Dispatch: unsafe fn(*mut ConcurrentSearchThread),
}

pub static ConcurrentSearchThread_VTABLE: rt::Const<(rt::VTable<ConcurrentSearchThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentSearchThread_vtable {
            destroy: ConcurrentSearchThread::dtor,
            delete: |p0| unsafe {
                ConcurrentSearchThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentSearchThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ConcurrentSearchThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
        vector_Handle_JSObject::__Cr_dtor_6810b(&raw mut (*this).handles_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        handles: *mut vector_Handle_JSObject,
        mut ph: unique_ptr_PersistentHandles,
        name: Handle<Name>,
        sema_started: *mut Semaphore,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentSearchThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).handles_ = vector_Handle_JSObject::__Cr_new_T_8c437(handles);
        (*this).ph_ = unique_ptr_PersistentHandles::new(&raw mut ph);
        (*this).name_ = name;
        (*this).sema_started_ = sema_started;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new(&raw mut (*this).ph_),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        rt::local!(scope, LocalHandleScope);
        LocalHandleScope::ctor(scope, local_heap);
        let _scope = rt::guard(scope);
        for _ in 0..kNumHandles {
            vector_Handle_JSObject::__Cr_push_back_T_780bf(
                &raw mut (*this).handles_,
                LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<JSObject>(
                    local_heap,
                    *vector_Handle_JSObject::op_index(&raw mut (*this).handles_, 0),
                ),
            );
        }
        Semaphore::Signal((*this).sema_started_);
        let mut begin_1 = vector_Handle_JSObject::begin(&raw mut (*this).handles_);
        let end_1 = vector_Handle_JSObject::end(&raw mut (*this).handles_);
        while !__Cr_op_eq_T_T_bc68b::<Handle<JSObject>>(begin_1, end_1) {
            let handle = DirectHandle::<JSObject>::internal_new_T_674_f08ef(*begin_1.op_deref());
            // Lookup the named property on the {map}.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsUniqueName(
                        (*this).name_.internal_op_deref_const_a21ff(),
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
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                                _of: std::marker::PhantomData,
                            },
                            53,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsUniqueName(*name_)".as_ptr(),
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
            let map = DirectHandle::<Map>::new_T_LocalHeap_ptr(
                HeapObject::map(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                local_heap,
            );
            let descriptors = DirectHandle::<DescriptorArray>::new_T_LocalHeap_ptr(
                Map::instance_descriptors_AcquireLoadTag(
                    map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kAcquireLoad,
                ),
                local_heap,
            );
            let is_background_thread = true;
            let number = DescriptorArray::Search_Tagged_Map(
                descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).name_.internal_op_deref_const_a21ff(),
                map.internal_op_deref_const_6bcd5(),
                is_background_thread,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(number.is_found()),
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
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc"
                                    .as_ptr(),
                                __size_: 68,
                                _of: std::marker::PhantomData,
                            },
                            61,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"number.is_found()".as_ptr(),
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
            __wrap_iter::<*mut Handle<JSObject>>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"static_cast<int>(handles_.size())".as_ptr(),
                c"kNumHandles * 2".as_ptr(),
                &(vector_Handle_JSObject::size(&raw const (*this).handles_) as i32),
                &(kNumHandles * 2),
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
                        c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

/// Uses linear search on a flat object, with up to 8 elements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test),
    pub delete: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test),
    pub SetUp: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test),
    pub TearDown: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test),
    pub TestBody: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test_vtable {
        destroy: ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test_VTABLE.0.0.slots as *const rt::Table;
        // Uses linear search on a flat object, with up to 8 elements.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let mut handles = vector_Handle_JSObject::new();
        let _handles = rt::guard(&raw mut handles);
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let js_object = Factory::NewJSObject(
            factory,
            function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"property".as_ptr(),
        );
        let value = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"dummy_value".as_ptr(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(js_object),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
            value,
            NONE,
        )
        .Check();
        for _ in 0..kNumHandles {
            vector_Handle_JSObject::__Cr_push_back_T_780bf(
                &raw mut handles,
                PersistentHandles::NewHandle_44::<JSObject>(ph.op_arrow(), js_object),
            );
        }
        let persistent_name =
            Handle::<Name>::new_T_172::<String_>(PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), name));
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        // Pass persistent handles to background thread.
        let mut thread: __Cr_unique_ptr_ConcurrentSearchThread_5e1dc = {
            rt::temp!(t_2, vector_Handle_JSObject);
            let p_1 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
            ConcurrentSearchThread::ctor(
                p_1,
                Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                {
                    *t_2.p() = vector_Handle_JSObject::__Cr_new_T_8c437(&raw mut handles);
                    t_2.live()
                },
                unique_ptr_PersistentHandles::new(&raw mut ph),
                persistent_name,
                sema_started,
            );
            __Cr_unique_ptr_ConcurrentSearchThread_5e1dc::new_165(p_1)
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        Semaphore::Wait(sema_started);
        // Exercise descriptor in main thread too.
        for i in 0..7i32 {
            let filler_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"filler_property_".as_ptr(),
                i,
            );
            let filler_value = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::MakeString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"dummy_value".as_ptr(),
            ));
            JSObject::DefinePropertyOrElementIgnoreAttributes(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(js_object),
                DirectHandle::<Name>::new_T_669::<String_>(filler_name),
                filler_value,
                NONE,
            )
            .Check();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"js_object->map()->NumberOfOwnDescriptors()".as_ptr(),
                c"8".as_ptr(),
                &Map::NumberOfOwnDescriptors(
                    HeapObject::map(js_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
                &8,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test_test_info_() {
    *ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8c83);
        string::ctor_0(t_1.p(), c"ConcurrentDescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LinearSearchFlatObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                76,
            ),
            unique_ptr_8c83::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test>,
                >(TestFactoryImpl::<
                    ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test,
                >::internal_new_e7cf2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentDescriptorArrayTest_LinearSearchFlatObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Uses linear search on a flat object, which has more than 8 elements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test),
    pub delete: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test),
    pub SetUp: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test),
    pub TearDown: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test),
    pub TestBody: unsafe fn(*mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test_vtable {
        destroy: ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Uses linear search on a flat object, which has more than 8 elements.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let mut handles = vector_Handle_JSObject::new();
        let _handles = rt::guard(&raw mut handles);
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let js_object = Factory::NewJSObject(
            factory,
            function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"property".as_ptr(),
        );
        let value = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"dummy_value".as_ptr(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(js_object),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
            value,
            NONE,
        )
        .Check();
        // If we have more than 8 properties we would do a binary search. However,
        // since we are going search in a background thread, we force a linear search
        // that is safe to do in the background.
        for i in 0..10i32 {
            let filler_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"filler_property_".as_ptr(),
                i,
            );
            let filler_value = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::MakeString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"dummy_value".as_ptr(),
            ));
            JSObject::DefinePropertyOrElementIgnoreAttributes(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(js_object),
                DirectHandle::<Name>::new_T_669::<String_>(filler_name),
                filler_value,
                NONE,
            )
            .Check();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"js_object->map()->NumberOfOwnDescriptors()".as_ptr(),
                c"8".as_ptr(),
                &Map::NumberOfOwnDescriptors(
                    HeapObject::map(js_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
                &8,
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
                        c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        for _ in 0..kNumHandles {
            vector_Handle_JSObject::__Cr_push_back_T_780bf(
                &raw mut handles,
                PersistentHandles::NewHandle_44::<JSObject>(ph.op_arrow(), js_object),
            );
        }
        let persistent_name =
            Handle::<Name>::new_T_172::<String_>(PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), name));
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        // Pass persistent handles to background thread.
        let mut thread: __Cr_unique_ptr_ConcurrentSearchThread_5e1dc = {
            rt::temp!(t_5, vector_Handle_JSObject);
            let p_4 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
            ConcurrentSearchThread::ctor(
                p_4,
                Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                {
                    *t_5.p() = vector_Handle_JSObject::__Cr_new_T_8c437(&raw mut handles);
                    t_5.live()
                },
                unique_ptr_PersistentHandles::new(&raw mut ph),
                persistent_name,
                sema_started,
            );
            __Cr_unique_ptr_ConcurrentSearchThread_5e1dc::new_165(p_4)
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                            __size_: 68,
                            _of: std::marker::PhantomData,
                        },
                        166,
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
        // Exercise descriptor in main thread too.
        for i in 10..20i32 {
            let filler_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"filler_property_".as_ptr(),
                i,
            );
            let filler_value = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::MakeString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"dummy_value".as_ptr(),
            ));
            JSObject::DefinePropertyOrElementIgnoreAttributes(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(js_object),
                DirectHandle::<Name>::new_T_669::<String_>(filler_name),
                filler_value,
                NONE,
            )
            .Check();
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test_test_info_() {
    *ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aaa7);
        string::ctor_0(t_1.p(), c"ConcurrentDescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LinearSearchFlatObject_ManyElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_aaa7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test>,
                >(TestFactoryImpl::<
                    ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test,
                >::internal_new_59701());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentDescriptorArrayTest_LinearSearchFlatObject_ManyElements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
