// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-string-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
};
use crate::lib::memory::{
    UniquePtrConcurrentStringTestInspectOneByteExternalizingTest,
    UniquePtrConcurrentStringTestInspectOneByteExternalizingThinStringTest,
    UniquePtrConcurrentStringTestInspectTwoByteExternalizingTest,
    UniquePtrConcurrentStringTestInspectTwoByteExternalizingThinStringTest, UniquePtrConcurrentStringThread,
    UniquePtrPersistentHandles, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorU16Allocator;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationHint, AllocationType, ThreadKind};
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::numbers::conversions::try_string_to_double;
use crate::src::objects::heap_object::{
    is_external_one_byte_string_heap_object, is_external_string_heap_object, is_external_two_byte_string_heap_object,
    is_internalized_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::string::{SeqTwoByteString, String};
use crate::src::utils::allocation::{delete_array, delete_array_const, new_array, str_dup};
use crate::src::utils::memcopy::copy_chars_u16_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_tagged,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

/// Adapted from cctest/test-api.cc, and
/// test/cctest/heap/test-external-string-tracker.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: *const i8,
    pub length: usize,
}

impl TestOneByteResource {
    #[inline]
    pub unsafe fn new(data: *const i8) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length: rt::strlen(data) };
        this.base.base.vptr = &raw const TEST_ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const TEST_ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        delete_array_const::<i8>((*this).data);
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResourceVtable {
    pub destroy: unsafe fn(*mut TestOneByteResource),
    pub delete: unsafe fn(*mut TestOneByteResource),
    pub is_cacheable: unsafe fn(*const TestOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut TestOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestOneByteResource),
    pub lock: unsafe fn(*const TestOneByteResource),
    pub unlock: unsafe fn(*const TestOneByteResource),
    pub data: unsafe fn(*const TestOneByteResource) -> *const i8,
    pub length: unsafe fn(*const TestOneByteResource) -> usize,
}

pub static TEST_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestOneByteResourceVtable {
            destroy: TestOneByteResource::destroy,
            delete: |p0| unsafe {
                TestOneByteResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: TestOneByteResource::data,
            length: TestOneByteResource::length,
        },
    },));

/// Adapted from cctest/test-api.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTwoByteResource {
    pub base: ExternalStringResource,
    pub data: *mut u16,
    pub length: usize,
}

impl TestTwoByteResource {
    #[inline]
    pub unsafe fn new(data: *mut u16) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length: 0 };
        this.base.base.vptr = &raw const TEST_TWO_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        while *data.add(this.length) != 0 {
            this.length = this.length.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const TEST_TWO_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        delete_array::<u16>((*this).data);
        ExternalStringResource::destroy(this as *mut ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTwoByteResourceVtable {
    pub destroy: unsafe fn(*mut TestTwoByteResource),
    pub delete: unsafe fn(*mut TestTwoByteResource),
    pub is_cacheable: unsafe fn(*const TestTwoByteResource) -> bool,
    pub unaccount: unsafe fn(*mut TestTwoByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestTwoByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestTwoByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestTwoByteResource),
    pub lock: unsafe fn(*const TestTwoByteResource),
    pub unlock: unsafe fn(*const TestTwoByteResource),
    pub data: unsafe fn(*const TestTwoByteResource) -> *const u16,
    pub length: unsafe fn(*const TestTwoByteResource) -> usize,
}

pub static TEST_TWO_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestTwoByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestTwoByteResourceVtable {
            destroy: TestTwoByteResource::destroy,
            delete: |p0| unsafe {
                TestTwoByteResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: TestTwoByteResource::data,
            length: TestTwoByteResource::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringThread {
    pub base: Thread,
    pub isolate: *mut isolate::Isolate,
    pub str_: Handle<String>,
    pub ph: UniquePtrPersistentHandles,
    pub sema_started: *mut Semaphore,
    pub length: usize,
    pub chars: VectorU16Allocator,
}

impl ConcurrentStringThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorU16Allocator::destroy(&raw mut (*this).chars);
        UniquePtrPersistentHandles::destroy_2::<()>(&raw mut (*this).ph);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        str_: Handle<String>,
        mut ph: UniquePtrPersistentHandles,
        sema_started: *mut Semaphore,
        chars: *mut VectorU16Allocator,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const CONCURRENT_STRING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).str_ = str_;
        (*this).ph = UniquePtrPersistentHandles::new_move(&raw mut ph);
        (*this).sema_started = sema_started;
        (*this).length = VectorU16Allocator::size(chars);
        VectorU16Allocator::construct_copy(&raw mut (*this).chars, chars);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_isolate = LocalIsolate::construct(
                (*this).isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        LocalHeap::attach_persistent_handles(
            LocalIsolate::heap(local_isolate),
            UniquePtrPersistentHandles::new_move(&raw mut (*this).ph),
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(LocalIsolate::heap(local_isolate)));
        Semaphore::signal((*this).sema_started);
        // Check the three operations we do from the StringRef concurrently: get the
        // string, the nth character, and convert into a double.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"str_->length(kAcquireLoad)".as_ptr(),
                c"static_cast<uint32_t>(length_)".as_ptr(),
                &String::length_with_acquire_load_tag((*this).str_.arrow().arrow(), ACQUIRE_LOAD),
                &((*this).length as u32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i: u32 = 0;
        while (i as usize) < (*this).length {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u16, u16>(
                    &raw mut gtest_ar,
                    c"str_->Get(i, &local_isolate)".as_ptr(),
                    c"chars_[i]".as_ptr(),
                    &String::get_with_local_isolate((*this).str_.arrow().arrow(), i, local_isolate),
                    VectorU16Allocator::index(&raw mut (*this).chars, i as usize),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            96,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"TryStringToDouble(&local_isolate, str_).value()".as_ptr(),
                c"28.123456789".as_ptr(),
                optional::<f64>::value_mut_3(&mut try_string_to_double(
                    local_isolate,
                    DirectHandle::<String>::from_handle((*this).str_),
                    23,
                )),
                &28.123456789,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringThread),
    pub delete: unsafe fn(*mut ConcurrentStringThread),
    pub run: unsafe fn(*mut ConcurrentStringThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentStringThread),
    pub dispatch: unsafe fn(*mut ConcurrentStringThread),
}

pub static CONCURRENT_STRING_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentStringThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentStringThreadVtable {
            destroy: ConcurrentStringThread::destroy,
            delete: |p0| unsafe {
                ConcurrentStringThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentStringThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

/// Inspect a one byte string, while the main thread externalizes it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectOneByteExternalizingTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentStringTestInspectOneByteExternalizingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = isolate::Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Crate an internalized one-byte string.
        let raw_string: *const i8 = c"28.123456789".as_ptr();
        let one_byte_string = Factory::internalize_string_string(
            factory,
            FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                raw_string,
                AllocationType::Young,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        one_byte_string.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"one_byte_string->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_external_string_heap_object(
                        one_byte_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*one_byte_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        one_byte_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*one_byte_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let persistent_string = PersistentHandles::new_handle_handle::<String>(ph.arrow(), one_byte_string);
        rt::scoped!(VectorU16Allocator, chars = VectorU16Allocator::new());
        let mut i: u32 = 0;
        while i < String::length(one_byte_string.arrow().arrow()) {
            VectorU16Allocator::push_back_move_move(&raw mut chars, String::get(one_byte_string.arrow().arrow(), i));
            i += 1;
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrConcurrentStringThread,
            thread = {
                rt::temp!(t, VectorU16Allocator);
                let p = rt::operator_new(size_of::<ConcurrentStringThread>()) as *mut ConcurrentStringThread;
                ConcurrentStringThread::construct(p, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), persistent_string, UniquePtrPersistentHandles::new_move(&raw mut ph), sema_started, {
                VectorU16Allocator::construct_copy(t.p(), &raw const chars);
                t.live()
            });
                UniquePtrConcurrentStringThread::with_p(p)
            }
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Semaphore::wait(sema_started);
        // Externalize it to a one-byte external string.
        // We need to use str_dup in this case since the TestOneByteResource will get
        // ownership of raw_string otherwise.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        String::make_external_external_one_byte_string_resource(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            DirectHandle::<String>::from_handle(one_byte_string),
                            rt::new_at(
                                rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                                TestOneByteResource::new(str_dup(raw_string))
                            ) as *mut ExternalOneByteStringResource
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"String::MakeExternal(i_isolate(), one_byte_string, new TestOneByteResource(i::StrDup(raw_string)))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_external_one_byte_string_heap_object(
                        one_byte_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsExternalOneByteString(*one_byte_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        one_byte_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*one_byte_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentStringTestInspectOneByteExternalizingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InspectOneByteExternalizing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrConcurrentStringTestInspectOneByteExternalizingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentStringTestInspectOneByteExternalizingTest>>(TestFactoryImplVtable::<ConcurrentStringTestInspectOneByteExternalizingTest>::new_concurrent_string_test_inspect_one_byte_externalizing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentStringTestInspectOneByteExternalizingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Inspect a one byte string, while the main thread externalizes it.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectOneByteExternalizingTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub delete: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub set_up: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub tear_down: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub test_body: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub setup:
        unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTestInspectOneByteExternalizingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentStringTestInspectOneByteExternalizingTestVtable {
        destroy: ConcurrentStringTestInspectOneByteExternalizingTest::destroy,
        delete: |p0| unsafe {
            ConcurrentStringTestInspectOneByteExternalizingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentStringTestInspectOneByteExternalizingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Inspect a two byte string, while the main thread externalizes it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectTwoByteExternalizingTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentStringTestInspectTwoByteExternalizingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = isolate::Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Create an internalized two-byte string. Content includes a non-ASCII
        // char to keep the two-byte representation through internalization.
        let length: i32 = 13;
        let raw = FactoryBase::<Factory>::new_raw_two_byte_string(
            factory as *mut FactoryBase<Factory>,
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to_handle_checked();
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        copy_chars_u16_u16(
            SeqTwoByteString::get_chars(raw.arrow().arrow(), no_gc),
            TWO_BYTE_ARRAY.p() as *const u16,
            length as usize,
        );
        let mut two_bytes_string = Handle::<String>::from_handle::<SeqTwoByteString>(raw);
        two_bytes_string = Factory::internalize_string_string(factory, two_bytes_string);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        two_bytes_string.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"two_bytes_string->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_external_string_heap_object(
                        two_bytes_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*two_bytes_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        two_bytes_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*two_bytes_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let persistent_string = PersistentHandles::new_handle_handle::<String>(ph.arrow(), two_bytes_string);
        rt::scoped!(VectorU16Allocator, chars = VectorU16Allocator::new());
        let mut i: u32 = 0;
        while i < String::length(two_bytes_string.arrow().arrow()) {
            VectorU16Allocator::push_back_move_move(&raw mut chars, String::get(two_bytes_string.arrow().arrow(), i));
            i += 1;
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrConcurrentStringThread,
            thread = {
                rt::temp!(t, VectorU16Allocator);
                let p = rt::operator_new(size_of::<ConcurrentStringThread>()) as *mut ConcurrentStringThread;
                ConcurrentStringThread::construct(p, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), persistent_string, UniquePtrPersistentHandles::new_move(&raw mut ph), sema_started, {
                VectorU16Allocator::construct_copy(t.p(), &raw const chars);
                t.live()
            });
                UniquePtrConcurrentStringThread::with_p(p)
            }
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Semaphore::wait(sema_started);
        // Externalize it to a two-bytes external string. The resource needs to
        // match the string content so we copy the array into a NUL-terminated
        // heap buffer that the resource takes ownership of.
        let resource_data = new_array::<u16>((length + 1) as usize);
        rt::memmove_inline(resource_data, TWO_BYTE_ARRAY.p() as *const u16, 26usize);
        *resource_data.offset(length as isize) = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ =
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(String::make_external(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            DirectHandle::<String>::from_handle(two_bytes_string),
                            rt::new_at(
                                rt::operator_new(size_of::<TestTwoByteResource>()) as *mut TestTwoByteResource,
                                TestTwoByteResource::new(resource_data)
                            ) as *mut ExternalStringResource
                        )),
                        expected_result: true
                    }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"String::MakeExternal(i_isolate(), two_bytes_string, new TestTwoByteResource(resource_data))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_external_two_byte_string_heap_object(
                        two_bytes_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsExternalTwoByteString(*two_bytes_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        two_bytes_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        198,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*two_bytes_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_string_test_inspect_two_byte_externalizing_test_test_info() {
    *CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentStringTestInspectTwoByteExternalizingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InspectTwoByteExternalizing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                153,
            ),
            UniquePtrConcurrentStringTestInspectTwoByteExternalizingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentStringTestInspectTwoByteExternalizingTest>>(TestFactoryImplVtable::<ConcurrentStringTestInspectTwoByteExternalizingTest>::new_concurrent_string_test_inspect_two_byte_externalizing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TWO_BYTE_ARRAY: rt::Const<[u16; 13]> = rt::Const::new([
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

impl ConcurrentStringTestInspectTwoByteExternalizingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Inspect a two byte string, while the main thread externalizes it.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectTwoByteExternalizingTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub delete: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub set_up: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub tear_down: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub test_body: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub setup:
        unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTestInspectTwoByteExternalizingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentStringTestInspectTwoByteExternalizingTestVtable {
        destroy: ConcurrentStringTestInspectTwoByteExternalizingTest::destroy,
        delete: |p0| unsafe {
            ConcurrentStringTestInspectTwoByteExternalizingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentStringTestInspectTwoByteExternalizingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Inspect a one byte string, while the main thread externalizes it. Same as
/// InspectOneByteExternalizing, but using thin strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectOneByteExternalizingThinStringTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentStringTestInspectOneByteExternalizingThinStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We will not create a thin string if single_generation is turned on.
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // We don't create ThinStrings immediately when using the forwarding table.
        if FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_bool() {
            return;
        }
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = isolate::Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Create a string.
        let raw_string: *const i8 = c"28.123456789".as_ptr();
        let thin_string = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            raw_string,
            AllocationType::Young,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_external_string_heap_object(
                        thin_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_internalized_string_heap_object(
                        thin_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        219,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsInternalizedString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Crate an internalized one-byte version of that string string.
        let internalized_string =
            DirectHandle::<String>::from_handle(Factory::internalize_string_string(factory, thin_string));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized_string.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_string->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_external_string_heap_object(
                        internalized_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        226,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // We now should have an internalized string, and a thin string pointing to
        // it.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_thin_string_heap_object(thin_string.deref().base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        230,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsThinString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_tagged::<String>(
                &raw mut gtest_ar,
                c"*thin_string".as_ptr(),
                c"*internalized_string".as_ptr(),
                &thin_string.deref(),
                &internalized_string.deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let persistent_string = PersistentHandles::new_handle_handle::<String>(ph.arrow(), thin_string);
        rt::scoped!(VectorU16Allocator, chars = VectorU16Allocator::new());
        let mut i: u32 = 0;
        while i < String::length(thin_string.arrow().arrow()) {
            VectorU16Allocator::push_back_move_move(&raw mut chars, String::get(thin_string.arrow().arrow(), i));
            i += 1;
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrConcurrentStringThread,
            thread = {
                rt::temp!(t, VectorU16Allocator);
                let p = rt::operator_new(size_of::<ConcurrentStringThread>()) as *mut ConcurrentStringThread;
                ConcurrentStringThread::construct(p, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), persistent_string, UniquePtrPersistentHandles::new_move(&raw mut ph), sema_started, {
                VectorU16Allocator::construct_copy(t.p(), &raw const chars);
                t.live()
            });
                UniquePtrConcurrentStringThread::with_p(p)
            }
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Semaphore::wait(sema_started);
        // Externalize it to a one-byte external string.
        // We need to use str_dup in this case since the TestOneByteResource will get
        // ownership of raw_string otherwise.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        String::make_external_external_one_byte_string_resource(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            internalized_string,
                            rt::new_at(
                                rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                                TestOneByteResource::new(str_dup(raw_string))
                            ) as *mut ExternalOneByteStringResource
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        253,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"String::MakeExternal(i_isolate(), internalized_string, new TestOneByteResource(i::StrDup(raw_string)))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_external_one_byte_string_heap_object(
                        internalized_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        254,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsExternalOneByteString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        255,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Check that the thin string is unmodified.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_external_string_heap_object(
                        thin_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        258,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_internalized_string_heap_object(
                        thin_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        259,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsInternalizedString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_thin_string_heap_object(thin_string.deref().base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsThinString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_THIN_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_string_test_inspect_one_byte_externalizing_thin_string_test_test_info() {
    *CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_THIN_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentStringTestInspectOneByteExternalizingThinStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InspectOneByteExternalizing_ThinString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrConcurrentStringTestInspectOneByteExternalizingThinStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentStringTestInspectOneByteExternalizingThinStringTest>>(TestFactoryImplVtable::<ConcurrentStringTestInspectOneByteExternalizingThinStringTest>::new_concurrent_string_test_inspect_one_byte_externalizing_thin_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentStringTestInspectOneByteExternalizingThinStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_THIN_STRING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Inspect a one byte string, while the main thread externalizes it. Same as
        // InspectOneByteExternalizing, but using thin strings.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectOneByteExternalizingThinStringTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub delete: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub set_up: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub tear_down: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub test_body: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub setup: unsafe fn(
        *mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_THIN_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTestInspectOneByteExternalizingThinStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentStringTestInspectOneByteExternalizingThinStringTestVtable {
        destroy: ConcurrentStringTestInspectOneByteExternalizingThinStringTest::destroy,
        delete: |p0| unsafe {
            ConcurrentStringTestInspectOneByteExternalizingThinStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentStringTestInspectOneByteExternalizingThinStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Inspect a two byte string, while the main thread externalizes it. Same as
/// InspectTwoByteExternalizing, but using thin strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectTwoByteExternalizingThinStringTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentStringTestInspectTwoByteExternalizingThinStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We will not create a thin string if single_generation is turned on.
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // We don't create ThinStrings immediately when using the forwarding table.
        if FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_bool() {
            return;
        }
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = isolate::Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Create an internalized two-byte string. Content includes a non-ASCII
        // char to keep the two-byte representation through internalization.
        let length: i32 = 13;
        let raw = FactoryBase::<Factory>::new_raw_two_byte_string(
            factory as *mut FactoryBase<Factory>,
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to_handle_checked();
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        copy_chars_u16_u16(
            SeqTwoByteString::get_chars(raw.arrow().arrow(), no_gc),
            TEST_BODY_TWO_BYTE_ARRAY.p() as *const u16,
            length as usize,
        );
        let thin_string = Handle::<String>::from_handle::<SeqTwoByteString>(raw);
        let internalized_string =
            DirectHandle::<String>::from_handle(Factory::internalize_string_string(factory, thin_string));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        internalized_string.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        292,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_string->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_external_string_heap_object(
                        internalized_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        293,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        294,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let persistent_string = PersistentHandles::new_handle_handle::<String>(ph.arrow(), thin_string);
        rt::scoped!(VectorU16Allocator, chars = VectorU16Allocator::new());
        let mut i: u32 = 0;
        while i < String::length(thin_string.arrow().arrow()) {
            VectorU16Allocator::push_back_move_move(&raw mut chars, String::get(thin_string.arrow().arrow(), i));
            i += 1;
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrConcurrentStringThread,
            thread = {
                rt::temp!(t, VectorU16Allocator);
                let p = rt::operator_new(size_of::<ConcurrentStringThread>()) as *mut ConcurrentStringThread;
                ConcurrentStringThread::construct(p, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), persistent_string, UniquePtrPersistentHandles::new_move(&raw mut ph), sema_started, {
                VectorU16Allocator::construct_copy(t.p(), &raw const chars);
                t.live()
            });
                UniquePtrConcurrentStringThread::with_p(p)
            }
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        305,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Semaphore::wait(sema_started);
        // Externalize it to a two-bytes external string. The resource needs to
        // match the string content so we copy the array into a NUL-terminated
        // heap buffer that the resource takes ownership of.
        let resource_data = new_array::<u16>((length + 1) as usize);
        rt::memmove_inline(resource_data, TEST_BODY_TWO_BYTE_ARRAY.p() as *const u16, 26usize);
        *resource_data.offset(length as isize) = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ =
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(String::make_external(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            internalized_string,
                            rt::new_at(
                                rt::operator_new(size_of::<TestTwoByteResource>()) as *mut TestTwoByteResource,
                                TestTwoByteResource::new(resource_data)
                            ) as *mut ExternalStringResource
                        )),
                        expected_result: true
                    }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        316,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"String::MakeExternal(i_isolate(), internalized_string, new TestTwoByteResource(resource_data))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_external_two_byte_string_heap_object(
                        internalized_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        317,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsExternalTwoByteString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Check that the thin string is unmodified.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_external_string_heap_object(
                        thin_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        321,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsExternalString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!is_internalized_string_heap_object(
                        thin_string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        322,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!IsInternalizedString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_thin_string_heap_object(thin_string.deref().base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsThinString(*thin_string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_THIN_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_string_test_inspect_two_byte_externalizing_thin_string_test_test_info() {
    *CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_THIN_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentStringTestInspectTwoByteExternalizingThinStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InspectTwoByteExternalizing_ThinString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-string-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrConcurrentStringTestInspectTwoByteExternalizingThinStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentStringTestInspectTwoByteExternalizingThinStringTest>>(TestFactoryImplVtable::<ConcurrentStringTestInspectTwoByteExternalizingThinStringTest>::new_concurrent_string_test_inspect_two_byte_externalizing_thin_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_TWO_BYTE_ARRAY: rt::Const<[u16; 13]> = rt::Const::new([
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

impl ConcurrentStringTestInspectTwoByteExternalizingThinStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_THIN_STRING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Inspect a two byte string, while the main thread externalizes it. Same as
        // InspectTwoByteExternalizing, but using thin strings.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectTwoByteExternalizingThinStringTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub delete: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub set_up: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub tear_down: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub test_body: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub setup: unsafe fn(
        *mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_THIN_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTestInspectTwoByteExternalizingThinStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentStringTestInspectTwoByteExternalizingThinStringTestVtable {
        destroy: ConcurrentStringTestInspectTwoByteExternalizingThinStringTest::destroy,
        delete: |p0| unsafe {
            ConcurrentStringTestInspectTwoByteExternalizingThinStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentStringTestInspectTwoByteExternalizingThinStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
