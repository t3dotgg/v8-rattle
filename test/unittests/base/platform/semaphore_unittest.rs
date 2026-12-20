// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/semaphore-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_5a85, unique_ptr_6c15, unique_ptr_a92e};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

pub static kAlphabet: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"XKOAD"));

pub const kAlphabetSize: usize = size_of::<[i8; 6]>() - 1;

/// GCD(buffer size, alphabet size) = 1
pub const kBufferSize: usize = 987;

pub const kDataSize: usize = kBufferSize * kAlphabetSize * 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducerThread {
    pub base: Thread,
    pub buffer_: *mut i8,
    pub free_space_: *mut Semaphore,
    pub used_space_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducerThread_vtable {
    pub destroy: unsafe fn(*mut ProducerThread),
    pub delete: unsafe fn(*mut ProducerThread),
    pub Run: unsafe fn(*mut ProducerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ProducerThread),
    pub Dispatch: unsafe fn(*mut ProducerThread),
}

impl rt::Destroy for ProducerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProducerThread) { ProducerThread::dtor(this) }
}

pub static ProducerThread_VTABLE: rt::Const<(rt::VTable<ProducerThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProducerThread_vtable {
        destroy: ProducerThread::dtor,
        delete: |p0| unsafe {
            ProducerThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ProducerThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ProducerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, buffer: *mut i8, free_space: *mut Semaphore, used_space: *mut Semaphore) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ProducerThread".as_ptr(), 0));
        (*this).base.vptr = &raw const ProducerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).buffer_ = buffer;
        (*this).free_space_ = free_space;
        (*this).used_space_ = used_space;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        for n in 0..kDataSize {
            Semaphore::Wait((*this).free_space_);
            *(*this).buffer_.add(n % kBufferSize) = *(kAlphabet.p() as *const i8).add(n % kAlphabetSize);
            Semaphore::Signal((*this).used_space_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumerThread {
    pub base: Thread,
    pub buffer_: *const i8,
    pub free_space_: *mut Semaphore,
    pub used_space_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumerThread_vtable {
    pub destroy: unsafe fn(*mut ConsumerThread),
    pub delete: unsafe fn(*mut ConsumerThread),
    pub Run: unsafe fn(*mut ConsumerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConsumerThread),
    pub Dispatch: unsafe fn(*mut ConsumerThread),
}

impl rt::Destroy for ConsumerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConsumerThread) { ConsumerThread::dtor(this) }
}

pub static ConsumerThread_VTABLE: rt::Const<(rt::VTable<ConsumerThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsumerThread_vtable {
        destroy: ConsumerThread::dtor,
        delete: |p0| unsafe {
            ConsumerThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ConsumerThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ConsumerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, buffer: *const i8, free_space: *mut Semaphore, used_space: *mut Semaphore) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ConsumerThread".as_ptr(), 0));
        (*this).base.vptr = &raw const ConsumerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).buffer_ = buffer;
        (*this).free_space_ = free_space;
        (*this).used_space_ = used_space;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        for n in 0..kDataSize {
            Semaphore::Wait((*this).used_space_);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_f8d31(
                    &raw mut gtest_ar,
                    c"kAlphabet[n % kAlphabetSize]".as_ptr(),
                    c"buffer_[n % kBufferSize]".as_ptr(),
                    (kAlphabet.p() as *const i8).add(n % kAlphabetSize),
                    (*this).buffer_.add(n % kBufferSize),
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
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            58,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            Semaphore::Signal((*this).free_space_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitAndSignalThread {
    pub base: Thread,
    pub semaphore_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitAndSignalThread_vtable {
    pub destroy: unsafe fn(*mut WaitAndSignalThread),
    pub delete: unsafe fn(*mut WaitAndSignalThread),
    pub Run: unsafe fn(*mut WaitAndSignalThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut WaitAndSignalThread),
    pub Dispatch: unsafe fn(*mut WaitAndSignalThread),
}

impl rt::Destroy for WaitAndSignalThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WaitAndSignalThread) { WaitAndSignalThread::dtor(this) }
}

pub static WaitAndSignalThread_VTABLE: rt::Const<(rt::VTable<WaitAndSignalThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WaitAndSignalThread_vtable {
            destroy: WaitAndSignalThread::dtor,
            delete: |p0| unsafe {
                WaitAndSignalThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: WaitAndSignalThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl WaitAndSignalThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, semaphore: *mut Semaphore) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"WaitAndSignalThread".as_ptr(), 0));
        (*this).base.vptr = &raw const WaitAndSignalThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).semaphore_ = semaphore;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        for _ in 0..100i32 {
            Semaphore::Wait((*this).semaphore_);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Semaphore::WaitFor(
                        (*this).semaphore_,
                        &TimeDelta::FromMicroseconds(1),
                    )),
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
                                __data_: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            78,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"semaphore_->WaitFor(TimeDelta::FromMicroseconds(1))".as_ptr(),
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
            Semaphore::Signal((*this).semaphore_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Semaphore_ProducerConsumer_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Semaphore_ProducerConsumer_Test_vtable {
    pub destroy: unsafe fn(*mut Semaphore_ProducerConsumer_Test),
    pub delete: unsafe fn(*mut Semaphore_ProducerConsumer_Test),
    pub SetUp: unsafe fn(*mut Semaphore_ProducerConsumer_Test),
    pub TearDown: unsafe fn(*mut Semaphore_ProducerConsumer_Test),
    pub TestBody: unsafe fn(*mut Semaphore_ProducerConsumer_Test),
    pub Setup: unsafe fn(*mut Semaphore_ProducerConsumer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Semaphore_ProducerConsumer_Test_VTABLE: rt::Const<(rt::VTable<Semaphore_ProducerConsumer_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Semaphore_ProducerConsumer_Test_vtable {
            destroy: Semaphore_ProducerConsumer_Test::dtor,
            delete: |p0| unsafe {
                Semaphore_ProducerConsumer_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Semaphore_ProducerConsumer_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Semaphore_ProducerConsumer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Semaphore_ProducerConsumer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, [i8; kBufferSize]);
        rt::memset_inline(buffer as *mut rt::c_void, 0i32, size_of::<[i8; kBufferSize]>());
        rt::local!(free_space, Semaphore);
        Semaphore::ctor(free_space, kBufferSize as i32);
        let _free_space = rt::guard(free_space);
        rt::local!(used_space, Semaphore);
        Semaphore::ctor(used_space, 0);
        let _used_space = rt::guard(used_space);
        rt::local!(producer_thread, ProducerThread);
        ProducerThread::ctor(producer_thread, buffer as *mut i8, free_space, used_space);
        let _producer_thread = rt::guard(producer_thread);
        rt::local!(consumer_thread, ConsumerThread);
        ConsumerThread::ctor(consumer_thread, buffer as *const i8, free_space, used_space);
        let _consumer_thread = rt::guard(consumer_thread);
        rt::check!(Thread::Start(producer_thread as *mut Thread), V8_Fatal, c"producer_thread.Start()");
        rt::check!(Thread::Start(consumer_thread as *mut Thread), V8_Fatal, c"consumer_thread.Start()");
        Thread::Join(producer_thread as *mut Thread);
        Thread::Join(consumer_thread as *mut Thread);
    }
}

pub static Semaphore_ProducerConsumer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Semaphore_ProducerConsumer_Test_test_info_() {
    *Semaphore_ProducerConsumer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a85);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Semaphore".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProducerConsumer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                90,
            ),
            unique_ptr_5a85::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Semaphore_ProducerConsumer_Test>>(TestFactoryImpl::<
                    Semaphore_ProducerConsumer_Test,
                >::internal_new_1320d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Semaphore_ProducerConsumer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Semaphore_WaitAndSignal_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Semaphore_WaitAndSignal_Test_vtable {
    pub destroy: unsafe fn(*mut Semaphore_WaitAndSignal_Test),
    pub delete: unsafe fn(*mut Semaphore_WaitAndSignal_Test),
    pub SetUp: unsafe fn(*mut Semaphore_WaitAndSignal_Test),
    pub TearDown: unsafe fn(*mut Semaphore_WaitAndSignal_Test),
    pub TestBody: unsafe fn(*mut Semaphore_WaitAndSignal_Test),
    pub Setup: unsafe fn(*mut Semaphore_WaitAndSignal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Semaphore_WaitAndSignal_Test_VTABLE: rt::Const<(rt::VTable<Semaphore_WaitAndSignal_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Semaphore_WaitAndSignal_Test_vtable {
            destroy: Semaphore_WaitAndSignal_Test::dtor,
            delete: |p0| unsafe {
                Semaphore_WaitAndSignal_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Semaphore_WaitAndSignal_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Semaphore_WaitAndSignal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Semaphore_WaitAndSignal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(semaphore, Semaphore);
        Semaphore::ctor(semaphore, 0);
        let _semaphore = rt::guard(semaphore);
        rt::local!(t1, WaitAndSignalThread);
        WaitAndSignalThread::ctor(t1, semaphore);
        let _t1 = rt::guard(t1);
        rt::local!(t2, WaitAndSignalThread);
        WaitAndSignalThread::ctor(t2, semaphore);
        let _t2 = rt::guard(t2);
        rt::check!(Thread::Start(t1 as *mut Thread), V8_Fatal, c"t1.Start()");
        rt::check!(Thread::Start(t2 as *mut Thread), V8_Fatal, c"t2.Start()");
        // Make something available.
        Semaphore::Signal(semaphore);
        Thread::Join(t1 as *mut Thread);
        Thread::Join(t2 as *mut Thread);
        Semaphore::Wait(semaphore);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Semaphore::WaitFor(
                    semaphore,
                    &TimeDelta::FromMicroseconds(1),
                )),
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
                            __data_: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(1))".as_ptr(),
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
    }
}

pub static Semaphore_WaitAndSignal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Semaphore_WaitAndSignal_Test_test_info_() {
    *Semaphore_WaitAndSignal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c15);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Semaphore".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WaitAndSignal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_6c15::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Semaphore_WaitAndSignal_Test>>(TestFactoryImpl::<
                    Semaphore_WaitAndSignal_Test,
                >::internal_new_0f2be(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Semaphore_WaitAndSignal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Semaphore_WaitFor_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Semaphore_WaitFor_Test_vtable {
    pub destroy: unsafe fn(*mut Semaphore_WaitFor_Test),
    pub delete: unsafe fn(*mut Semaphore_WaitFor_Test),
    pub SetUp: unsafe fn(*mut Semaphore_WaitFor_Test),
    pub TearDown: unsafe fn(*mut Semaphore_WaitFor_Test),
    pub TestBody: unsafe fn(*mut Semaphore_WaitFor_Test),
    pub Setup: unsafe fn(*mut Semaphore_WaitFor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Semaphore_WaitFor_Test_VTABLE: rt::Const<(rt::VTable<Semaphore_WaitFor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Semaphore_WaitFor_Test_vtable {
            destroy: Semaphore_WaitFor_Test::dtor,
            delete: |p0| unsafe {
                Semaphore_WaitFor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Semaphore_WaitFor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Semaphore_WaitFor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Semaphore_WaitFor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(semaphore, Semaphore);
        Semaphore::ctor(semaphore, 0);
        let _semaphore = rt::guard(semaphore);
        // Semaphore not signalled - timeout.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Semaphore::WaitFor(
                    semaphore,
                    &TimeDelta::FromMicroseconds(0),
                )),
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
                            __data_: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(0))".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Semaphore::WaitFor(
                    semaphore,
                    &TimeDelta::FromMicroseconds(100),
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
                            __data_: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(100))".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Semaphore::WaitFor(
                    semaphore,
                    &TimeDelta::FromMicroseconds(1000),
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(1000))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        // Semaphore signalled - no timeout.
        Semaphore::Signal(semaphore);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Semaphore::WaitFor(
                    semaphore,
                    &TimeDelta::FromMicroseconds(0),
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(0))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        Semaphore::Signal(semaphore);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Semaphore::WaitFor(
                    semaphore,
                    &TimeDelta::FromMicroseconds(100),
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
                            __data_: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(100))".as_ptr(),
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
        Semaphore::Signal(semaphore);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Semaphore::WaitFor(
                    semaphore,
                    &TimeDelta::FromMicroseconds(1000),
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(1000))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
    }
}

pub static Semaphore_WaitFor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Semaphore_WaitFor_Test_test_info_() {
    *Semaphore_WaitFor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a92e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Semaphore".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WaitFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_a92e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Semaphore_WaitFor_Test>>(TestFactoryImpl::<
                    Semaphore_WaitFor_Test,
                >::internal_new_f498d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Semaphore_WaitFor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
