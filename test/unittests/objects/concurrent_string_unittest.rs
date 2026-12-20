// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-string-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_6b22_c6b22, make_unique_T_712, unique_ptr_0965, unique_ptr_687a, unique_ptr_8ab4,
    unique_ptr_ConcurrentStringThread, unique_ptr_PersistentHandles,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_u16;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, allocation_type, kAcquireLoad, thread_kind};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::numbers::conversions::TryStringToDouble;
use crate::src::objects::heap_object::{
    IsExternalOneByteString_Tagged_HeapObject, IsExternalString_Tagged_HeapObject,
    IsExternalTwoByteString_Tagged_HeapObject, IsInternalizedString_Tagged_HeapObject, IsThinString_Tagged_HeapObject,
};
use crate::src::objects::string::{SeqTwoByteString, String_};
use crate::src::utils::allocation::{NewArray, StrDup, internal_DeleteArray_T_63_a7703, internal_DeleteArray_T_63_f1433};
use crate::src::utils::memcopy::CopyChars_u16_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_25aff,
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

/// Adapted from cctest/test-api.cc, and
/// test/cctest/heap/test-external-string-tracker.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: *const i8,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResource_vtable {
    pub destroy: unsafe fn(*mut TestOneByteResource),
    pub delete: unsafe fn(*mut TestOneByteResource),
    pub IsCacheable: unsafe fn(*const TestOneByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut TestOneByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const TestOneByteResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const TestOneByteResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut TestOneByteResource),
    pub Lock: unsafe fn(*const TestOneByteResource),
    pub Unlock: unsafe fn(*const TestOneByteResource),
    pub data: unsafe fn(*const TestOneByteResource) -> *const i8,
    pub length: unsafe fn(*const TestOneByteResource) -> usize,
}

pub static TestOneByteResource_VTABLE: rt::Const<(rt::VTable<TestOneByteResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestOneByteResource_vtable {
            destroy: TestOneByteResource::dtor,
            delete: |p0| unsafe {
                TestOneByteResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: TestOneByteResource::data,
            length: TestOneByteResource::length,
        },
    },));

impl TestOneByteResource {
    #[inline]
    pub unsafe fn new(data: *const i8) -> Self {
        let mut this =
            Self { base: String__ExternalOneByteStringResource::new(), data_: data, length_: rt::strlen(data) };
        this.base.base.vptr = &raw const TestOneByteResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestOneByteResource_VTABLE.0.0.slots as *const rt::Table;
        internal_DeleteArray_T_63_a7703::<i8>((*this).data_);
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}

/// Adapted from cctest/test-api.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTwoByteResource {
    pub base: String__ExternalStringResource,
    pub data_: *mut u16,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTwoByteResource_vtable {
    pub destroy: unsafe fn(*mut TestTwoByteResource),
    pub delete: unsafe fn(*mut TestTwoByteResource),
    pub IsCacheable: unsafe fn(*const TestTwoByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut TestTwoByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const TestTwoByteResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const TestTwoByteResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut TestTwoByteResource),
    pub Lock: unsafe fn(*const TestTwoByteResource),
    pub Unlock: unsafe fn(*const TestTwoByteResource),
    pub data: unsafe fn(*const TestTwoByteResource) -> *const u16,
    pub length: unsafe fn(*const TestTwoByteResource) -> usize,
}

pub static TestTwoByteResource_VTABLE: rt::Const<(rt::VTable<TestTwoByteResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestTwoByteResource_vtable {
            destroy: TestTwoByteResource::dtor,
            delete: |p0| unsafe {
                TestTwoByteResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: TestTwoByteResource::data,
            length: TestTwoByteResource::length,
        },
    },));

impl TestTwoByteResource {
    #[inline]
    pub unsafe fn new(data: *mut u16) -> Self {
        let mut this = Self { base: String__ExternalStringResource::new(), data_: data, length_: 0 };
        this.base.base.vptr = &raw const TestTwoByteResource_VTABLE.0.0.slots as *const rt::Table;
        while *data.add(this.length_) != 0 {
            this.length_ = this.length_.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestTwoByteResource_VTABLE.0.0.slots as *const rt::Table;
        internal_DeleteArray_T_63_f1433::<u16>((*this).data_);
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringThread {
    pub base: Thread,
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub str_: Handle<String_>,
    pub ph_: unique_ptr_PersistentHandles,
    pub sema_started_: *mut Semaphore,
    pub length_: usize,
    pub chars_: vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentStringThread),
    pub delete: unsafe fn(*mut ConcurrentStringThread),
    pub Run: unsafe fn(*mut ConcurrentStringThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentStringThread),
    pub Dispatch: unsafe fn(*mut ConcurrentStringThread),
}

pub static ConcurrentStringThread_VTABLE: rt::Const<(rt::VTable<ConcurrentStringThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentStringThread_vtable {
            destroy: ConcurrentStringThread::dtor,
            delete: |p0| unsafe {
                ConcurrentStringThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentStringThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ConcurrentStringThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_u16::__Cr_dtor_6810b(&raw mut (*this).chars_);
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        str_: Handle<String_>,
        mut ph: unique_ptr_PersistentHandles,
        sema_started: *mut Semaphore,
        chars: *mut vector_u16,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentStringThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).str_ = str_;
        (*this).ph_ = unique_ptr_PersistentHandles::new(&raw mut ph);
        (*this).sema_started_ = sema_started;
        (*this).length_ = vector_u16::size(chars);
        vector_u16::__Cr_ctor_T_b7b0f(&raw mut (*this).chars_, chars);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_isolate, LocalIsolate);
        LocalIsolate::ctor(
            local_isolate,
            (*this).isolate_,
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_isolate = rt::guard(local_isolate);
        LocalHeap::AttachPersistentHandles(
            LocalIsolate::heap(local_isolate),
            unique_ptr_PersistentHandles::new(&raw mut (*this).ph_),
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(LocalIsolate::heap(local_isolate)));
        Semaphore::Signal((*this).sema_started_);
        // Check the three operations we do from the StringRef concurrently: get the
        // string, the nth character, and convert into a double.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"str_->length(kAcquireLoad)".as_ptr(),
                c"static_cast<uint32_t>(length_)".as_ptr(),
                &String_::length_AcquireLoadTag((*this).str_.internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad),
                &((*this).length_ as u32),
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
                        c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut i: u32 = 0;
        while (i as usize) < (*this).length_ {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u16_u16(
                    &raw mut gtest_ar,
                    c"str_->Get(i, &local_isolate)".as_ptr(),
                    c"chars_[i]".as_ptr(),
                    &String_::Get_LocalIsolate_ptr(
                        (*this).str_.internal_op_arrow_const_e867b().op_arrow(),
                        i,
                        local_isolate,
                    ),
                    vector_u16::op_index(&raw mut (*this).chars_, i as usize),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            96,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"TryStringToDouble(&local_isolate, str_).value()".as_ptr(),
                c"28.123456789".as_ptr(),
                __Cr_optional_15d95::<f64>::__Cr_value_35947(&mut TryStringToDouble(
                    local_isolate,
                    DirectHandle::<String_>::internal_new_T_674_f08ef((*this).str_),
                    23,
                )),
                &28.123456789,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

/// Inspect a one byte string, while the main thread externalizes it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTest_InspectOneByteExternalizing_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTest_InspectOneByteExternalizing_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_Test),
    pub delete: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_Test),
    pub SetUp: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_Test),
    pub TearDown: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_Test),
    pub TestBody: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentStringTest_InspectOneByteExternalizing_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentStringTest_InspectOneByteExternalizing_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTest_InspectOneByteExternalizing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentStringTest_InspectOneByteExternalizing_Test_vtable {
        destroy: ConcurrentStringTest_InspectOneByteExternalizing_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentStringTest_InspectOneByteExternalizing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentStringTest_InspectOneByteExternalizing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentStringTest_InspectOneByteExternalizing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentStringTest_InspectOneByteExternalizing_Test_VTABLE.0.0.slots as *const rt::Table;
        // Inspect a one byte string, while the main thread externalizes it.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ph = crate::src::execution::isolate::Isolate::NewPersistentHandles(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _ph = rt::guard(&raw mut ph);
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        // Crate an internalized one-byte string.
        let raw_string: *const i8 = c"28.123456789".as_ptr();
        let one_byte_string = Factory::InternalizeString_String_(
            factory,
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                raw_string,
                allocation_type::kYoung,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    one_byte_string.internal_op_arrow_const_e867b().op_arrow(),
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
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"one_byte_string->IsOneByteRepresentation()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(!IsExternalString_Tagged_HeapObject(
                    one_byte_string.internal_op_deref_const_a21ff().base,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*one_byte_string)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    one_byte_string.internal_op_deref_const_a21ff().base,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*one_byte_string)".as_ptr(),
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
        let persistent_string = PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), one_byte_string);
        let mut chars = vector_u16::new();
        let _chars = rt::guard(&raw mut chars);
        let mut i: u32 = 0;
        while i < String_::length(one_byte_string.internal_op_arrow_const_e867b().op_arrow()) {
            vector_u16::__Cr_push_back_T_780bf(
                &raw mut chars,
                String_::Get(one_byte_string.internal_op_arrow_const_e867b().op_arrow(), i),
            );
            i = i.wrapping_add(1);
        }
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        let mut thread: unique_ptr_ConcurrentStringThread = {
            rt::temp!(t_14, vector_u16);
            let p_13 = rt::operator_new(size_of::<ConcurrentStringThread>()) as *mut ConcurrentStringThread;
            ConcurrentStringThread::ctor(
                p_13,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                persistent_string,
                unique_ptr_PersistentHandles::new(&raw mut ph),
                sema_started,
                {
                    vector_u16::__Cr_ctor_T_b7b0f(t_14.p(), &raw const chars);
                    t_14.live()
                },
            );
            unique_ptr_ConcurrentStringThread::new_165(p_13)
        };
        let _thread = rt::guard(&raw mut thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Thread::Start(thread.op_arrow() as *mut Thread)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        Semaphore::Wait(sema_started);
        // Externalize it to a one-byte external string.
        // We need to use StrDup in this case since the TestOneByteResource will get
        // ownership of raw_string otherwise.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::MakeExternal_ExternalOneByteStringResource_ptr(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<String_>::internal_new_T_674_f08ef(one_byte_string),
                    rt::new_at(
                        rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                        TestOneByteResource::new(StrDup(raw_string)),
                    ) as *mut String__ExternalOneByteStringResource,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_23.p(), &raw const gtest_are_.assertion_result, c"String::MakeExternal(i_isolate(), one_byte_string, new TestOneByteResource(i::StrDup(raw_string)))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsExternalOneByteString_Tagged_HeapObject(
                    one_byte_string.internal_op_deref_const_a21ff().base,
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsExternalOneByteString(*one_byte_string)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    one_byte_string.internal_op_deref_const_a21ff().base,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_31.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*one_byte_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_31.live()
                        }),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentStringTest_InspectOneByteExternalizing_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentStringTest_InspectOneByteExternalizing_Test_test_info_() {
    *ConcurrentStringTest_InspectOneByteExternalizing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_687a);
        string::ctor_0(t_1.p(), c"ConcurrentStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InspectOneByteExternalizing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_687a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentStringTest_InspectOneByteExternalizing_Test>>(
                    TestFactoryImpl::<ConcurrentStringTest_InspectOneByteExternalizing_Test>::internal_new_51fcf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentStringTest_InspectOneByteExternalizing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Inspect a two byte string, while the main thread externalizes it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTest_InspectTwoByteExternalizing_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTest_InspectTwoByteExternalizing_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_Test),
    pub delete: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_Test),
    pub SetUp: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_Test),
    pub TearDown: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_Test),
    pub TestBody: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentStringTest_InspectTwoByteExternalizing_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentStringTest_InspectTwoByteExternalizing_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTest_InspectTwoByteExternalizing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentStringTest_InspectTwoByteExternalizing_Test_vtable {
        destroy: ConcurrentStringTest_InspectTwoByteExternalizing_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentStringTest_InspectTwoByteExternalizing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentStringTest_InspectTwoByteExternalizing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentStringTest_InspectTwoByteExternalizing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentStringTest_InspectTwoByteExternalizing_Test_VTABLE.0.0.slots as *const rt::Table;
        // Inspect a two byte string, while the main thread externalizes it.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ph = crate::src::execution::isolate::Isolate::NewPersistentHandles(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _ph = rt::guard(&raw mut ph);
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        // Create an internalized two-byte string. Content includes a non-ASCII
        // char to keep the two-byte representation through internalization.
        let kLength: i32 = 13;
        let raw = FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            factory as *mut FactoryBase<Factory>,
            kLength as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        CopyChars_u16_u16(
            SeqTwoByteString::GetChars(raw.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            ConcurrentStringTest_InspectTwoByteExternalizing_Test_TestBody_two_byte_array.p() as *const u16,
            kLength as usize,
        );
        let mut two_bytes_string = Handle::<String_>::new_T_172::<SeqTwoByteString>(raw);
        two_bytes_string = Factory::InternalizeString_String_(factory, two_bytes_string);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    two_bytes_string.internal_op_arrow_const_e867b().op_arrow(),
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
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"two_bytes_string->IsTwoByteRepresentation()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(!IsExternalString_Tagged_HeapObject(
                    two_bytes_string.internal_op_deref_const_a21ff().base,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*two_bytes_string)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    two_bytes_string.internal_op_deref_const_a21ff().base,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*two_bytes_string)".as_ptr(),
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
        let persistent_string = PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), two_bytes_string);
        let mut chars = vector_u16::new();
        let _chars = rt::guard(&raw mut chars);
        let mut i: u32 = 0;
        while i < String_::length(two_bytes_string.internal_op_arrow_const_e867b().op_arrow()) {
            vector_u16::__Cr_push_back_T_780bf(
                &raw mut chars,
                String_::Get(two_bytes_string.internal_op_arrow_const_e867b().op_arrow(), i),
            );
            i = i.wrapping_add(1);
        }
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        let mut thread: unique_ptr_ConcurrentStringThread = {
            rt::temp!(t_14, vector_u16);
            let p_13 = rt::operator_new(size_of::<ConcurrentStringThread>()) as *mut ConcurrentStringThread;
            ConcurrentStringThread::ctor(
                p_13,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                persistent_string,
                unique_ptr_PersistentHandles::new(&raw mut ph),
                sema_started,
                {
                    vector_u16::__Cr_ctor_T_b7b0f(t_14.p(), &raw const chars);
                    t_14.live()
                },
            );
            unique_ptr_ConcurrentStringThread::new_165(p_13)
        };
        let _thread = rt::guard(&raw mut thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Thread::Start(thread.op_arrow() as *mut Thread)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        Semaphore::Wait(sema_started);
        // Externalize it to a two-bytes external string. The resource needs to
        // match the string content so we copy the array into a NUL-terminated
        // heap buffer that the resource takes ownership of.
        let resource_data = NewArray::<u16>(kLength.wrapping_add(1) as usize);
        rt::memmove_inline(
            resource_data,
            ConcurrentStringTest_InspectTwoByteExternalizing_Test_TestBody_two_byte_array.p() as *const u16,
            26usize,
        );
        *resource_data.offset(kLength as isize) = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::MakeExternal(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<String_>::internal_new_T_674_f08ef(two_bytes_string),
                    rt::new_at(
                        rt::operator_new(size_of::<TestTwoByteResource>()) as *mut TestTwoByteResource,
                        TestTwoByteResource::new(resource_data),
                    ) as *mut String__ExternalStringResource,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_23.p(), &raw const gtest_are_.assertion_result, c"String::MakeExternal(i_isolate(), two_bytes_string, new TestTwoByteResource(resource_data))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsExternalTwoByteString_Tagged_HeapObject(
                    two_bytes_string.internal_op_deref_const_a21ff().base,
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsExternalTwoByteString(*two_bytes_string)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    two_bytes_string.internal_op_deref_const_a21ff().base,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        198,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_31.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*two_bytes_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_31.live()
                        }),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentStringTest_InspectTwoByteExternalizing_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentStringTest_InspectTwoByteExternalizing_Test_test_info_() {
    *ConcurrentStringTest_InspectTwoByteExternalizing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6b22_c6b22);
        string::ctor_0(t_1.p(), c"ConcurrentStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InspectTwoByteExternalizing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    153,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                153,
            ),
            __Cr_unique_ptr_6b22_c6b22::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentStringTest_InspectTwoByteExternalizing_Test>>(
                    TestFactoryImpl::<ConcurrentStringTest_InspectTwoByteExternalizing_Test>::internal_new_6602a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentStringTest_InspectTwoByteExternalizing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static ConcurrentStringTest_InspectTwoByteExternalizing_Test_TestBody_two_byte_array: rt::Const<[u16; 13]> =
    rt::Const::new([
        0x2028,
        b'2' as u16,
        b'8' as u16,
        b'.' as u16,
        b'1' as u16,
        b'2' as u16,
        b'3' as u16,
        b'4' as u16,
        b'5' as u16,
        b'6' as u16,
        b'7' as u16,
        b'8' as u16,
        b'9' as u16,
    ]);

/// Inspect a one byte string, while the main thread externalizes it. Same as
/// InspectOneByteExternalizing, but using thin strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test),
    pub delete: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test),
    pub SetUp: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test),
    pub TearDown: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test),
    pub TestBody: unsafe fn(*mut ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test_vtable {
        destroy: ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Inspect a one byte string, while the main thread externalizes it. Same as
        // InspectOneByteExternalizing, but using thin strings.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We will not create a thin string if single_generation is turned on.
        if FlagValues::single_generation.to_bool() {
            return;
        }
        // We don't create ThinStrings immediately when using the forwarding table.
        if FlagValues::always_use_string_forwarding_table.to_bool() {
            return;
        }
        let mut ph = crate::src::execution::isolate::Isolate::NewPersistentHandles(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _ph = rt::guard(&raw mut ph);
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        // Create a string.
        let raw_string: *const i8 = c"28.123456789".as_ptr();
        let thin_string = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            raw_string,
            allocation_type::kYoung,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!IsExternalString_Tagged_HeapObject(
                    thin_string.internal_op_deref_const_a21ff().base,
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
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*thin_string)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(!IsInternalizedString_Tagged_HeapObject(
                    thin_string.internal_op_deref_const_a21ff().base,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        219,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsInternalizedString(*thin_string)".as_ptr(),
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
        // Crate an internalized one-byte version of that string string.
        let internalized_string =
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeString_String_(factory, thin_string));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_string->IsOneByteRepresentation()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!IsExternalString_Tagged_HeapObject(
                    internalized_string.internal_op_deref_const_6bcd5().base,
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*internalized_string)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized_string.internal_op_deref_const_6bcd5().base,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        226,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        // We now should have an internalized string, and a thin string pointing to
        // it.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsThinString_Tagged_HeapObject(
                    thin_string.internal_op_deref_const_a21ff().base,
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        230,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsThinString(*thin_string)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_25aff::<String_>(
                &raw mut gtest_ar,
                c"*thin_string".as_ptr(),
                c"*internalized_string".as_ptr(),
                &thin_string.internal_op_deref_const_a21ff(),
                &internalized_string.internal_op_deref_const_6bcd5(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let persistent_string = PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), thin_string);
        let mut chars = vector_u16::new();
        let _chars = rt::guard(&raw mut chars);
        let mut i: u32 = 0;
        while i < String_::length(thin_string.internal_op_arrow_const_e867b().op_arrow()) {
            vector_u16::__Cr_push_back_T_780bf(
                &raw mut chars,
                String_::Get(thin_string.internal_op_arrow_const_e867b().op_arrow(), i),
            );
            i = i.wrapping_add(1);
        }
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        let mut thread: unique_ptr_ConcurrentStringThread = {
            rt::temp!(t_29, vector_u16);
            let p_28 = rt::operator_new(size_of::<ConcurrentStringThread>()) as *mut ConcurrentStringThread;
            ConcurrentStringThread::ctor(
                p_28,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                persistent_string,
                unique_ptr_PersistentHandles::new(&raw mut ph),
                sema_started,
                {
                    vector_u16::__Cr_ctor_T_b7b0f(t_29.p(), &raw const chars);
                    t_29.live()
                },
            );
            unique_ptr_ConcurrentStringThread::new_165(p_28)
        };
        let _thread = rt::guard(&raw mut thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Thread::Start(thread.op_arrow() as *mut Thread)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, string);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        Semaphore::Wait(sema_started);
        // Externalize it to a one-byte external string.
        // We need to use StrDup in this case since the TestOneByteResource will get
        // ownership of raw_string otherwise.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::MakeExternal_ExternalOneByteStringResource_ptr(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    internalized_string,
                    rt::new_at(
                        rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                        TestOneByteResource::new(StrDup(raw_string)),
                    ) as *mut String__ExternalOneByteStringResource,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_38, string);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        253,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_38.p(), &raw const gtest_are_.assertion_result, c"String::MakeExternal(i_isolate(), internalized_string, new TestOneByteResource(i::StrDup(raw_string)))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_38.live()
                        }),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsExternalOneByteString_Tagged_HeapObject(
                    internalized_string.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, string);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        254,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsExternalOneByteString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized_string.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, string);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        255,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        // Check that the thin string is unmodified.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!IsExternalString_Tagged_HeapObject(
                    thin_string.internal_op_deref_const_a21ff().base,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_50, string);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        258,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_50.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_50.live()
                        }),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!IsInternalizedString_Tagged_HeapObject(
                    thin_string.internal_op_deref_const_a21ff().base,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_54, string);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        259,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_54.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsInternalizedString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_54.live()
                        }),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsThinString_Tagged_HeapObject(
                    thin_string.internal_op_deref_const_a21ff().base,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_58, string);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_58.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsThinString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_58.live()
                        }),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test_test_info_() {
    *ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ab4);
        string::ctor_0(t_1.p(), c"ConcurrentStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InspectOneByteExternalizing_ThinString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_8ab4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test>,
                >(TestFactoryImpl::<
                    ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test,
                >::internal_new_a28f9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentStringTest_InspectOneByteExternalizing_ThinString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Inspect a two byte string, while the main thread externalizes it. Same as
/// InspectTwoByteExternalizing, but using thin strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test),
    pub delete: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test),
    pub SetUp: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test),
    pub TearDown: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test),
    pub TestBody: unsafe fn(*mut ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_vtable {
        destroy: ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Inspect a two byte string, while the main thread externalizes it. Same as
        // InspectTwoByteExternalizing, but using thin strings.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We will not create a thin string if single_generation is turned on.
        if FlagValues::single_generation.to_bool() {
            return;
        }
        // We don't create ThinStrings immediately when using the forwarding table.
        if FlagValues::always_use_string_forwarding_table.to_bool() {
            return;
        }
        let mut ph = crate::src::execution::isolate::Isolate::NewPersistentHandles(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _ph = rt::guard(&raw mut ph);
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        // Create an internalized two-byte string. Content includes a non-ASCII
        // char to keep the two-byte representation through internalization.
        let kLength: i32 = 13;
        let raw = FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            factory as *mut FactoryBase<Factory>,
            kLength as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        CopyChars_u16_u16(
            SeqTwoByteString::GetChars(raw.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_TestBody_two_byte_array.p() as *const u16,
            kLength as usize,
        );
        let thin_string = Handle::<String_>::new_T_172::<SeqTwoByteString>(raw);
        let internalized_string =
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeString_String_(factory, thin_string));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    internalized_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        292,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_string->IsTwoByteRepresentation()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(!IsExternalString_Tagged_HeapObject(
                    internalized_string.internal_op_deref_const_6bcd5().base,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        293,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*internalized_string)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized_string.internal_op_deref_const_6bcd5().base,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        294,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_string)".as_ptr(),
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
        let persistent_string = PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), thin_string);
        let mut chars = vector_u16::new();
        let _chars = rt::guard(&raw mut chars);
        let mut i: u32 = 0;
        while i < String_::length(thin_string.internal_op_arrow_const_e867b().op_arrow()) {
            vector_u16::__Cr_push_back_T_780bf(
                &raw mut chars,
                String_::Get(thin_string.internal_op_arrow_const_e867b().op_arrow(), i),
            );
            i = i.wrapping_add(1);
        }
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        let mut thread: unique_ptr_ConcurrentStringThread = {
            rt::temp!(t_14, vector_u16);
            let p_13 = rt::operator_new(size_of::<ConcurrentStringThread>()) as *mut ConcurrentStringThread;
            ConcurrentStringThread::ctor(
                p_13,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                persistent_string,
                unique_ptr_PersistentHandles::new(&raw mut ph),
                sema_started,
                {
                    vector_u16::__Cr_ctor_T_b7b0f(t_14.p(), &raw const chars);
                    t_14.live()
                },
            );
            unique_ptr_ConcurrentStringThread::new_165(p_13)
        };
        let _thread = rt::guard(&raw mut thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Thread::Start(thread.op_arrow() as *mut Thread)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        305,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        Semaphore::Wait(sema_started);
        // Externalize it to a two-bytes external string. The resource needs to
        // match the string content so we copy the array into a NUL-terminated
        // heap buffer that the resource takes ownership of.
        let resource_data = NewArray::<u16>(kLength.wrapping_add(1) as usize);
        rt::memmove_inline(
            resource_data,
            ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_TestBody_two_byte_array.p() as *const u16,
            26usize,
        );
        *resource_data.offset(kLength as isize) = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::MakeExternal(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    internalized_string,
                    rt::new_at(
                        rt::operator_new(size_of::<TestTwoByteResource>()) as *mut TestTwoByteResource,
                        TestTwoByteResource::new(resource_data),
                    ) as *mut String__ExternalStringResource,
                )),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        316,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_23.p(), &raw const gtest_are_.assertion_result, c"String::MakeExternal(i_isolate(), internalized_string, new TestTwoByteResource(resource_data))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsExternalTwoByteString_Tagged_HeapObject(
                    internalized_string.internal_op_deref_const_6bcd5().base,
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        317,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsExternalTwoByteString(*internalized_string)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized_string.internal_op_deref_const_6bcd5().base,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_31.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_31.live()
                        }),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        // Check that the thin string is unmodified.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!IsExternalString_Tagged_HeapObject(
                    thin_string.internal_op_deref_const_a21ff().base,
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        321,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_35.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*thin_string)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!IsInternalizedString_Tagged_HeapObject(
                    thin_string.internal_op_deref_const_a21ff().base,
                )),
                expected_result: true,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        322,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsInternalizedString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsThinString_Tagged_HeapObject(
                    thin_string.internal_op_deref_const_a21ff().base,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_43, string);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_43.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsThinString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_43.live()
                        }),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_test_info_() {
    *ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0965);
        string::ctor_0(t_1.p(), c"ConcurrentStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InspectTwoByteExternalizing_ThinString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_0965::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test>,
                >(TestFactoryImpl::<
                    ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test,
                >::internal_new_f68ba());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static ConcurrentStringTest_InspectTwoByteExternalizing_ThinString_Test_TestBody_two_byte_array: rt::Const<
    [u16; 13],
> = rt::Const::new([
    0x2028,
    b'2' as u16,
    b'8' as u16,
    b'.' as u16,
    b'1' as u16,
    b'2' as u16,
    b'3' as u16,
    b'4' as u16,
    b'5' as u16,
    b'6' as u16,
    b'7' as u16,
    b'8' as u16,
    b'9' as u16,
]);
